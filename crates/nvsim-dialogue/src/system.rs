// SPDX-License-Identifier: GPL-3.0-only

//! What is said next.

use std::collections::BTreeSet;

use nvdata_resolve::FormId;
use nvdata_script::unit::UnitOwner;
use nvsim_core::{Access, Change, SimSystem, SystemId};
use nvsim_quests::stores::players::{PLAYERS, everyone};
use nvsim_quests::{Script, run_results};

use crate::Talking;
use crate::choice::Look;
use crate::events::passed::Why as Reason;
use crate::events::{ended::Why, passed, said};
use crate::forms::line::{Line, LineMark};
use crate::forms::topic::Role;
use crate::lines::{HOME, LINES};
use crate::stores::said::{SAID, Said};
use crate::stores::talks::{MOST_TALKS, TALKS, break_off, end, end_led_by, say, who_speaks};
use crate::talk::{Now, Speech, Talk};

/// Moves the conversation on: looks for the line that is said next and for what the player can answer, and runs the
/// scripts of the lines. It runs alone, because scripts and the functions of conditions can touch everything, and it runs
/// while the world [`rests`](crate::stores::talks::rests).
pub struct Talks<A>(pub A);

/// The name of the system [`Talks`].
pub const ID: SystemId = SystemId("dialogue.talks");

impl<A: Talking> SimSystem<A::Event> for Talks<A> {
    fn id(&self) -> SystemId {
        ID
    }

    /// After the quests, so that a stage that a command has set is done when a condition asks for it.
    fn access(&self) -> Access {
        Access::new().runs_scripts().after(nvsim_quests::ID)
    }

    fn run(&self, change: &mut Change<'_, A::Event>) {
        end_unanswered(change);
        // One that ends makes room for the next in the same tick. A script can end one and begin one, so there is a limit.
        for _ in 0..MOST_TALKS {
            let Some(speaker) = who_speaks(change) else {
                return;
            };
            move_on(change, &self.0, speaker);
            let talk = change.read(TALKS).get(speaker);
            if talk.is_some_and(|talk| !is_broken_off(talk)) {
                return;
            }
        }
    }
}

/// Whether a conversation ends as soon as its line is finished.
const fn is_broken_off(talk: &Talk) -> bool {
    matches!(
        talk.now,
        Now::Saying {
            speech: Speech::BrokenOff(_),
            ..
        }
    )
}

/// Ends the conversations that nobody answers, so that the world never rests for ever: those whose leader has left, all of
/// them when no player is here, and the one of which all others have enough.
fn end_unanswered<E: From<crate::DialogueEvent>>(change: &mut Change<'_, E>) {
    if change.read(TALKS).is_empty() {
        return;
    }
    let everyone: BTreeSet<_> = everyone(change.read(PLAYERS)).into_iter().collect();
    let talks = change.read(TALKS).iter();
    let gone: BTreeSet<_> = talks
        .filter_map(|(_, talk)| talk.leader)
        .filter(|leader| !everyone.contains(leader))
        .collect();
    for player in gone {
        end_led_by(change, player);
    }
    let talks = change.read(TALKS).iter();
    let left: Vec<_> = talks.map(|(id, talk)| (id, talk.leader)).collect();
    for (speaker, leader) in left {
        if everyone.is_empty() {
            break_off(change, speaker, Why::NobodyHere);
            continue;
        }
        let talk = change.read(TALKS).get(speaker);
        let enough = talk.map(|talk| &talk.enough);
        let Some(enough) = enough.filter(|enough| !enough.is_empty()) else {
            continue;
        };
        // Whoever has left does not count any more.
        let still: BTreeSet<_> = enough.intersection(&everyone).copied().collect();
        let mut others = everyone.iter().filter(|player| leader != Some(**player));
        let have_all = !still.is_empty() && others.all(|player| still.contains(player));
        if have_all {
            break_off(change, speaker, Why::Enough);
        } else if still != *enough
            && let Some(talk) = change.write(TALKS).get_mut(speaker)
        {
            talk.enough = still;
        }
    }
}

/// Moves the conversation on by at most one line. It waits for a player after each line, so lines that lead to each other
/// never go on by themselves.
fn move_on<A: Talking>(change: &mut Change<'_, A::Event>, around: &A, speaker: FormId) {
    let Some(talk) = change.read(TALKS).get(speaker) else {
        return;
    };
    let leader = talk.leader;
    match talk.now {
        Now::Looking { topic, offered } => {
            look_for(change, around, speaker, leader, (topic, offered));
        }
        Now::Saying {
            speech: Speech::Over | Speech::BrokenOff(_),
            ..
        } => after(change, around, speaker),
        // It waits for a player.
        Now::Waiting { .. } | Now::Saying { .. } | Now::Open(_) => {}
    }
}

/// Finds a line of a topic and begins to say it.
fn look_for<A: Talking>(
    change: &mut Change<'_, A::Event>,
    around: &A,
    speaker: FormId,
    leader: Option<FormId>,
    (topic, offered): (FormId, Option<FormId>),
) {
    let mut look = Look::new(around, change, speaker, leader);
    let mut line = look.line(topic, offered);
    let mut passed = std::mem::take(&mut look.passed);
    if let Some(chosen) = line
        && let Some(form) = change.forms().get::<Line>(chosen)
        && form.has(LineMark::SpeechChallenge)
    {
        // Claim C33. Which line of the topic belongs to which challenge is not read yet, so the first one that can be
        // said is it.
        let succeeds = around.challenge(change, speaker, leader, form.difficulty);
        if let Err(why) = succeeds {
            passed.push((chosen, Reason::Challenge(why)));
        }
        if succeeds != Ok(true) {
            let failure = change.read(LINES).get(HOME);
            let failure = failure.and_then(|lines| lines.with_role(Role::Failure));
            let mut look = Look::new(around, change, speaker, leader);
            line = failure.and_then(|failure| look.line(failure, None));
            passed.append(&mut look.passed);
        }
    }
    tell(change, speaker, passed);
    match line {
        Some(line) => begin(change, around, speaker, leader, (topic, line)),
        None => end(change, speaker, Why::NothingToSay),
    }
}

/// Begins to say a line: it counts as said, and its script runs. With the mark Run Immediately the one for the end runs
/// as well (claim C30).
fn begin<A: Talking>(
    change: &mut Change<'_, A::Event>,
    around: &A,
    speaker: FormId,
    leader: Option<FormId>,
    (topic, line): (FormId, FormId),
) {
    let Some(form) = change.forms().get::<Line>(line) else {
        return end(change, speaker, Why::NothingToSay);
    };
    let (begins, is_due) = (form.has_begin_script, form.has_end_script);
    let is_immediate = form.has(LineMark::RunImmediately);
    let now = Now::Saying {
        topic,
        line,
        is_due,
        speech: Speech::GoesOn,
    };
    let Some(turn) = turn_to(change, speaker, now) else {
        return;
    };
    if change.read(SAID).get(line).is_none() {
        change.write(SAID).insert(line, Said);
    }
    say(
        change,
        said::Event {
            speaker,
            turn,
            line,
        },
    );
    if begins {
        run(change, around, speaker, leader, (line, false));
    }
    if is_immediate {
        finish(change, around, speaker);
    }
}

/// Runs the second script of the line that is said, when it has still to run.
///
/// When the player who led is not here any more, the first one who is here stands in for him: he acts and pays. He chooses
/// nothing, because the conversation ends right after.
fn finish<A: Talking>(change: &mut Change<'_, A::Event>, around: &A, speaker: FormId) {
    let now = change.read(TALKS).get(speaker).map(|talk| &talk.now);
    let Some(&Now::Saying {
        line, is_due: true, ..
    }) = now
    else {
        return;
    };
    let everyone = everyone(change.read(PLAYERS));
    let mut leader = None;
    if let Some(talk) = change.write(TALKS).get_mut(speaker) {
        if let Now::Saying { is_due, .. } = &mut talk.now {
            *is_due = false;
        }
        if talk.leader.is_some_and(|led| !everyone.contains(&led)) {
            talk.leader = everyone.first().copied();
        }
        leader = talk.leader;
    }
    run(change, around, speaker, leader, (line, true));
}

/// Does what comes after a line: its script, and then the end or what the player can answer.
fn after<A: Talking>(change: &mut Change<'_, A::Event>, around: &A, speaker: FormId) {
    finish(change, around, speaker);
    // The script can have ended the conversation, and begun another one.
    let Some(talk) = change.read(TALKS).get(speaker) else {
        return;
    };
    let leader = talk.leader;
    let (topic, line) = match talk.now {
        Now::Saying {
            speech: Speech::BrokenOff(why),
            ..
        } => return end(change, speaker, why),
        Now::Saying { topic, line, .. } => (topic, line),
        _ => return,
    };
    let form = change.forms().get::<Line>(line);
    let is_goodbye = form.is_some_and(|form| form.has(LineMark::Goodbye));
    let goodbye = change.read(LINES).get(HOME);
    let goodbye = goodbye.and_then(|lines| lines.with_role(Role::Goodbye));
    // Claim C18: a line of the topic for a goodbye ends it as well.
    if is_goodbye || goodbye == Some(topic) {
        return end(change, speaker, Why::Goodbye);
    }
    let mut look = Look::new(around, change, speaker, leader);
    let answers = look.answers(line);
    let passed = std::mem::take(&mut look.passed);
    tell(change, speaker, passed);
    if !answers.is_empty() {
        turn_to(change, speaker, Now::Open(answers));
        return;
    }
    // Nothing is left to say.
    match goodbye {
        Some(goodbye) => look_for(change, around, speaker, leader, (goodbye, None)),
        None => end(change, speaker, Why::NothingToSay),
    }
}

/// The next turn of a conversation. Returns its number, and `None` when the conversation is over.
fn turn_to<E>(change: &mut Change<'_, E>, speaker: FormId, now: Now) -> Option<u32> {
    let mut talks = change.write(TALKS);
    let talk = talks.get_mut(speaker)?;
    talk.turn = talk.turn.wrapping_add(1);
    talk.now = now;
    Some(talk.turn)
}

/// Runs one of the two scripts of a line on the one who speaks, and what the script starts in the quests, so that the
/// conditions after it find that done.
fn run<A: Talking>(
    change: &mut Change<'_, A::Event>,
    around: &A,
    speaker: FormId,
    acting: Option<FormId>,
    (line, end): (FormId, bool),
) {
    let players = everyone(change.read(PLAYERS));
    let script = Script {
        owner: UnitOwner::Info { form: line, end },
        on: Some(speaker),
        acting,
        players,
    };
    if let Err(reason) = around.run(&mut change.for_script(line), &script) {
        tell(change, speaker, vec![(line, Reason::Script(reason))]);
    }
    run_results(change, around);
}

/// Says what did not happen, and why.
fn tell<E: From<crate::DialogueEvent>>(
    change: &mut Change<'_, E>,
    speaker: FormId,
    passed: Vec<(FormId, Reason)>,
) {
    for (line, why) in passed {
        say(change, passed::Event { speaker, line, why });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DialogueEvent;
    use crate::events::chosen;
    use crate::rests;
    use crate::testing::{
        ANN, Act, Acts, BOB, CAT, COOK, FAILURE, GOODBYE, GREETING, GUARD, Game, QUEST, SMITH,
        choices, has, line, line_of, never, of, scripts, topic, unknown,
    };
    use nvdata_testkit::plugin_file::RecordSpec;

    const GOODBYE_MARK: u16 = LineMark::Goodbye as u16;

    /// The numbers of the topics of the tests.
    const WORK: u32 = 0x200;
    const PAY: u32 = 0x300;
    const NEWS: u32 = 0x400;
    const BYE: u32 = 0x500;

    /// The smith greets, asks for work or tells his news, and pays the players when the work is taken.
    fn smith() -> Game {
        let greeting = line(GREETING + 2, 0);
        let greets = choices(greeting, &[WORK, PAY, NEWS, WORK]);
        let work = scripts(choices(line(WORK + 1, 0), &[PAY]));
        let records = [
            topic(WORK, false, 10.0),
            topic(PAY, false, 30.0),
            topic(NEWS, true, 50.0),
            topic(BYE, true, 1.0),
            line(BYE + 1, GOODBYE_MARK),
            line(GREETING + 1, 0).sub(b"CTDA", &never()),
            greets,
            work,
            line(PAY + 1, 0).sub(b"CTDA", &has(50.0)),
            line(PAY + 2, 0).sub(b"CTDA", &has(5.0)),
            choices(line(NEWS + 1, 0), &[BYE, NEWS]),
        ];
        let acts = Acts::from([
            ((WORK + 1, false), vec![Act::Give(2)]),
            ((WORK + 1, true), vec![Act::Give(5), Act::Stage(QUEST, 5)]),
        ]);
        Game::of(&records, acts)
    }

    #[test]
    fn a_conversation_with_conditions_and_a_choice_runs_to_its_goodbye() {
        let mut game = smith();
        game.starts(Some(1), SMITH).unwrap();
        assert_eq!(
            game.line(SMITH),
            Some(GREETING + 2),
            "the first one never holds"
        );
        assert!(game.open(SMITH).is_empty(), "he still speaks");
        game.over(Some(1), SMITH).unwrap();
        // Nobody has enough for the topic of the pay, and the highest priority comes first.
        assert_eq!(game.open(SMITH), [NEWS, WORK]);
        let row = game.row(SMITH).unwrap();
        assert_eq!((row.leader, row.line), (Some(of(ANN)), None));

        game.chooses(Some(1), SMITH, WORK).unwrap();
        assert_eq!(game.line(SMITH), Some(WORK + 1));
        assert_eq!(
            (game.purses(), game.stage(QUEST)),
            ([2, 2], None),
            "it runs when it begins"
        );
        game.over(Some(1), SMITH).unwrap();
        // The end script gives 5 and sets a stage, whose script gives 5 more. That is done before the pay is asked for.
        assert_eq!((game.purses(), game.stage(QUEST)), ([12, 12], Some(5)));
        assert_eq!(game.open(SMITH), [PAY]);

        // Nobody has enough for the first line of the pay.
        game.chooses(Some(1), SMITH, PAY).unwrap();
        assert_eq!(game.line(SMITH), Some(PAY + 2));
        game.over(Some(1), SMITH).unwrap();
        // This line has no choices, so the top-level topics are offered.
        assert_eq!(game.open(SMITH), [NEWS, BYE]);
        // A topic that leads to itself goes on as often as the player wants.
        for _ in 0..5 {
            game.chooses(Some(1), SMITH, NEWS).unwrap();
            game.tick();
            assert_eq!(game.line(SMITH), Some(NEWS + 1));
            game.over(Some(1), SMITH).unwrap();
            assert_eq!(game.open(SMITH), [NEWS, BYE]);
        }
        game.chooses(Some(1), SMITH, BYE).unwrap();
        game.over(Some(1), SMITH).unwrap();
        assert_eq!(game.row(SMITH), None);
        let (speaker, player) = (of(SMITH), Some(of(ANN)));
        let (topic, turn, line) = (of(BYE), 17, of(BYE + 1));
        let why = Why::Goodbye;
        let last = [
            chosen::Event {
                speaker,
                player,
                topic,
            }
            .into(),
            said::Event {
                speaker,
                turn,
                line,
            }
            .into(),
            crate::events::ended::Event { speaker, why }.into(),
        ];
        assert!(game.said().ends_with(&last), "{:?}", game.said());
    }

    #[test]
    fn a_goodbye_ends_it_and_so_does_a_line_of_the_general_goodbye() {
        let greets = |quest, marks| choices(line_of(GREETING + 1, marks, quest), &[WORK]);
        let general = || line(GOODBYE + 1, 0);
        let why = |mut game: Game| {
            game.starts(Some(1), SMITH).unwrap();
            let mut lines = Vec::new();
            while let Some(line) = game.line(SMITH) {
                lines.push(line);
                game.over(Some(1), SMITH).unwrap();
            }
            assert!(game.stores().get(TALKS).is_empty());
            let last = game.said().pop();
            let Some(DialogueEvent::Ended(event)) = last else {
                panic!("{last:?}");
            };
            (lines, event.why)
        };
        let work = || line(WORK + 1, 0);
        let marked = [greets(QUEST, GOODBYE_MARK), topic(WORK, false, 0.0), work()];
        assert_eq!(
            why(Game::of(&marked, Acts::new())),
            (vec![GREETING + 1], Why::Goodbye)
        );
        // The topic that is named is not there, or has no line, and there is no top-level topic.
        let bare = [greets(QUEST, 0), topic(WORK, true, 0.0), general()];
        let both = vec![GREETING + 1, GOODBYE + 1];
        assert_eq!(why(Game::of(&bare, Acts::new())), (both, Why::Goodbye));
        assert_eq!(
            why(Game::of(&bare[..1], Acts::new())),
            (vec![GREETING + 1], Why::NothingToSay)
        );
        // Nothing passes for a greeting. The quest of the line does not run.
        let other = RecordSpec::new(b"QUST", 0x11);
        assert_eq!(
            why(Game::of(&[greets(0x11, 0), other], Acts::new())),
            (vec![], Why::NothingToSay)
        );
        assert_eq!(why(Game::of(&[], Acts::new())), (vec![], Why::NothingToSay));
    }

    #[test]
    fn it_ends_without_a_choice_when_the_leader_leaves() {
        let mut game = smith();
        game.starts(Some(1), SMITH).unwrap();
        game.over(Some(1), SMITH).unwrap();
        // Bob sees the same and cannot choose.
        let refusal = game.chooses(Some(2), SMITH, WORK).unwrap_err();
        assert!(refusal.contains("leads this conversation"), "{refusal}");
        game.seat(ANN, None);
        assert_eq!(game.row(SMITH), None);
        let events = game.said();
        let (speaker, why) = (of(SMITH), Why::LeaderLeft);
        assert_eq!(
            events.last(),
            Some(&crate::events::ended::Event { speaker, why }.into())
        );
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, DialogueEvent::Chosen(_)))
        );
        assert_eq!(game.purses(), [0, 0]);
        // Bob talks to him next.
        game.starts(Some(2), SMITH).unwrap();
        assert_eq!(game.line(SMITH), Some(GREETING + 2));
    }

    /// The line of the smith gives 1 when it begins. Its second script does what is asked, and `marks` are its marks.
    fn tells(second: Vec<Act>, marks: u16) -> Game {
        let records = [
            scripts(line(GREETING + 1, marks)),
            line_of(GREETING + 2, 0, QUEST),
        ];
        let acts = Acts::from([
            ((GREETING + 1, false), vec![Act::Give(1)]),
            ((GREETING + 1, true), second),
        ]);
        let mut game = Game::of(&records, acts);
        game.starts(Some(1), SMITH).unwrap();
        assert_eq!(
            (game.line(SMITH), game.purses()),
            (Some(GREETING + 1), [1, 1])
        );
        game
    }

    fn reasons(game: &Game) -> Vec<Why> {
        let events = game.said().into_iter();
        let ended = events.filter_map(|event| match event {
            DialogueEvent::Ended(event) => Some(event.why),
            _ => None,
        });
        ended.collect()
    }

    fn enough(game: &mut Game, seat: u16) {
        let (speaker, player, turn) = (of(SMITH), None, game.row(SMITH).unwrap().turn);
        let command = crate::commands::enough::Command {
            speaker,
            player,
            turn,
        };
        game.does(Some(seat), command).unwrap();
    }

    #[test]
    fn a_line_that_has_begun_is_finished_before_the_conversation_ends() {
        // Everyone gets 10 and 5 more for the stage, and one of them pays 3.
        let pays = || vec![Act::Give(10), Act::Give(-3), Act::Stage(QUEST, 5)];
        let once = LineMark::SayOnce as u16;
        let ends = |end: fn(&mut Game)| {
            let mut game = tells(pays(), once);
            end(&mut game);
            assert_eq!((game.row(SMITH), game.stage(QUEST)), (None, Some(5)));
            let purses = game.purses();
            game.tick();
            assert_eq!(game.purses(), purses, "it runs once");
            let said = game.said();
            let is_chosen = |event: &DialogueEvent| matches!(event, DialogueEvent::Chosen(_));
            assert!(!said.iter().any(is_chosen));
            (purses, reasons(&game))
        };
        // Ann leads and is here, so she pays.
        let stops = ends(|game| game.stops(Some(1), SMITH).unwrap());
        assert_eq!(stops, ([13, 16], vec![Why::Stopped]));
        let all_others = ends(|game| enough(game, 2));
        assert_eq!(all_others, ([13, 16], vec![Why::Enough]));
        // She has left, so she gets nothing, and Bob is the first one who is here.
        let left = ends(|game| {
            game.seat(CAT, Some(3));
            game.seat(ANN, None);
        });
        assert_eq!(left, ([1, 13], vec![Why::LeaderLeft]));
        // Nobody is left. The quest goes on all the same.
        let nobody = ends(|game| {
            game.seat(BOB, None);
            game.seat(ANN, None);
        });
        assert_eq!(nobody, ([1, 1], vec![Why::LeaderLeft]));
        // With the mark for it, the second script has run already when the line begins.
        let mut game = tells(vec![], LineMark::RunImmediately as u16);
        game.seat(ANN, None);
        assert_eq!(reasons(&game), [Why::LeaderLeft]);
    }

    #[test]
    fn a_line_that_is_over_when_its_leader_leaves_is_finished_once() {
        for is_first in [true, false] {
            let mut game = tells(vec![Act::Give(10)], 0);
            let (speaker, player, turn) = (of(SMITH), None, 1);
            let over = crate::commands::over::Command {
                speaker,
                player,
                turn,
            };
            let over = crate::testing::Command::Dialogue(over.into());
            let (character, seat) = (of(ANN), None);
            let leaves = nvsim_quests::commands::player::Command { character, seat };
            let leaves = crate::testing::Command::Quest(leaves.into());
            let mut commands = [over, leaves];
            if !is_first {
                commands.reverse();
            }
            for command in commands {
                game.send(nvsim_core::CommandSource::Lab, command);
            }
            assert_eq!(game.tick(), Vec::<String>::new());
            game.tick();
            assert_eq!(game.purses(), [1, 11]);
            assert_eq!(reasons(&game), [Why::LeaderLeft]);
        }
    }

    #[test]
    fn the_last_script_can_end_the_conversation_and_begin_another() {
        // The script ends what ends already, and begins the next one with the cook.
        for acts in [
            vec![Act::Give(10), Act::End, Act::Start(COOK)],
            vec![Act::Give(10), Act::Start(COOK)],
        ] {
            let mut game = tells(acts, LineMark::SayOnce as u16);
            game.seat(ANN, None);
            assert_eq!(game.purses(), [1, 11]);
            assert_eq!(reasons(&game), [Why::LeaderLeft]);
            let row = game.row(COOK).unwrap();
            assert_eq!((row.leader, row.is_waiting), (Some(of(BOB)), false));
            assert_eq!(game.line(COOK), Some(GREETING + 2), "in the same tick");
        }
        // The first script ends the conversation, and the second one still runs, once and in the same tick.
        for marks in [0, LineMark::RunImmediately as u16] {
            let records = [scripts(line(GREETING + 1, marks))];
            let acts = Acts::from([
                ((GREETING + 1, false), vec![Act::End]),
                ((GREETING + 1, true), vec![Act::Give(10)]),
            ]);
            let mut game = Game::of(&records, acts);
            game.starts(Some(1), SMITH).unwrap();
            assert_eq!((game.row(SMITH), game.purses()), (None, [10, 10]));
            assert_eq!(reasons(&game), [Why::Stopped]);
        }
    }

    #[test]
    fn the_world_rests_until_the_last_conversation_that_waits_is_over() {
        let waits = |game: &Game| {
            [SMITH, COOK, GUARD].map(|speaker| {
                let row = game.row(speaker);
                row.map(|row| row.is_waiting)
            })
        };
        let is_resting = |game: &Game| rests(game.stores().get(TALKS));
        let mut game = smith();
        assert!(!is_resting(&game));
        game.starts(Some(1), SMITH).unwrap();
        game.starts(Some(2), GUARD).unwrap();
        game.starts(None, COOK).unwrap();
        assert_eq!(waits(&game), [Some(false), Some(true), Some(true)]);
        assert!(
            game.over(Some(2), GUARD)
                .unwrap_err()
                .contains("says nothing now")
        );
        // The guard came before the cook.
        game.stops(Some(1), SMITH).unwrap();
        assert_eq!(waits(&game), [None, Some(true), Some(false)]);
        assert_eq!(game.line(GUARD), Some(GREETING + 2));
        // One that begins now comes after the cook.
        game.starts(Some(1), SMITH).unwrap();
        game.seat(BOB, None);
        assert_eq!(
            waits(&game),
            [Some(true), Some(false), None],
            "Bob led the guard's"
        );
        assert!(is_resting(&game));
        // Nobody leads the cook's, and Ann the smith's. When no player is left nobody can answer.
        game.seat(ANN, None);
        assert_eq!(waits(&game), [None; 3]);
        assert!(!is_resting(&game));
        let reasons = game.said().into_iter().filter_map(|event| match event {
            DialogueEvent::Ended(event) => Some(event.why),
            _ => None,
        });
        let last: Vec<_> = reasons.skip(2).collect();
        assert_eq!(last, [Why::LeaderLeft, Why::NobodyHere]);
        let refusal = game.starts(None, SMITH).unwrap_err();
        assert!(refusal.contains("no player is here"), "{refusal}");
    }

    #[test]
    fn a_leader_who_went_away_holds_nobody() {
        let mut game = smith();
        game.seat(CAT, Some(3));
        game.starts(Some(1), SMITH).unwrap();
        game.starts(None, COOK).unwrap();
        let wants = |game: &mut Game, seat, speaker| {
            let turn = game.row(speaker).unwrap().turn;
            let (speaker, player) = (of(speaker), None);
            let command = crate::commands::enough::Command {
                speaker,
                player,
                turn,
            };
            game.does(seat, command)
        };
        let refusal = wants(&mut game, Some(1), SMITH).unwrap_err();
        assert!(refusal.contains("leads this conversation"), "{refusal}");
        let refusal = wants(&mut game, Some(2), COOK).unwrap_err();
        assert!(refusal.contains("does not talk yet"), "{refusal}");
        assert!(wants(&mut game, None, SMITH).is_err(), "the lab is nobody");
        wants(&mut game, Some(2), SMITH).unwrap();
        assert_eq!(game.row(SMITH).unwrap().enough, [of(BOB)]);
        // Whatever the leader does takes it back, and one that comes after that is too late.
        game.over(Some(1), SMITH).unwrap();
        let late = crate::commands::enough::Command {
            speaker: of(SMITH),
            player: None,
            turn: 1,
        };
        assert!(
            game.does(Some(2), late)
                .unwrap_err()
                .contains("it is turn 2")
        );
        wants(&mut game, Some(3), SMITH).unwrap();
        assert_eq!(game.row(SMITH).unwrap().enough, [of(CAT)]);
        // Who leaves does not count any more, neither with those who want it nor with those who do not.
        game.seat(CAT, None);
        assert_eq!(game.row(SMITH).unwrap().enough, []);
        wants(&mut game, Some(2), SMITH).unwrap();
        assert_eq!(game.row(SMITH), None);
        let (speaker, why) = (of(SMITH), Why::Enough);
        let ended = crate::events::ended::Event { speaker, why }.into();
        assert!(game.said().contains(&ended));
        // The cook begins in the same tick, so no tick of the world lies between them.
        assert_eq!(game.line(COOK), Some(GREETING + 2));
    }

    #[test]
    fn without_a_leader_the_first_who_answers_leads() {
        let mut game = smith();
        game.starts(None, SMITH).unwrap();
        assert_eq!(game.row(SMITH).unwrap().leader, None);
        // Anyone can skip the line, and that does not make him the leader.
        game.over(Some(1), SMITH).unwrap();
        assert_eq!(game.row(SMITH).unwrap().leader, None);
        // Both answer in one tick.
        let speaker = of(SMITH);
        let turn = game.row(SMITH).unwrap().turn;
        for (seat, topic) in [(2, WORK), (1, NEWS)] {
            let command = crate::commands::choose::Command {
                speaker,
                player: None,
                turn,
                topic: of(topic),
            };
            let peer = nvsim_core::CommandSource::Peer(nvsim_core::PeerId(seat));
            game.send(peer, crate::testing::Command::Dialogue(command.into()));
        }
        let refused = game.tick();
        assert_eq!(refused.len(), 1);
        let row = game.row(SMITH).unwrap();
        assert!(row.leader == Some(of(ANN)) || row.leader == Some(of(BOB)));
        let expected = if row.leader == Some(of(ANN)) {
            NEWS
        } else {
            WORK
        };
        assert_eq!(row.line, Some(of(expected + 1)));
    }

    #[test]
    fn without_a_leader_a_line_is_said_when_it_can_be_said_to_one_of_them() {
        let greets = line(GREETING + 1, 0).sub(b"CTDA", &has(3.0));
        let gift = Act::Give(3);
        let cook = scripts(line_of(GREETING + 2, 0, QUEST));
        let mut game = Game::of(
            &[greets, cook],
            Acts::from([((GREETING + 2, false), vec![gift])]),
        );
        game.starts(None, COOK).unwrap();
        assert_eq!(game.line(COOK), Some(GREETING + 2));
        assert_eq!(game.purses(), [3, 3]);
        game.stops(None, COOK).unwrap();
        game.starts(None, SMITH).unwrap();
        assert_eq!(game.line(SMITH), Some(GREETING + 1));
    }

    #[test]
    fn a_line_is_said_once_for_all_players_when_it_says_so() {
        let once = line(GREETING + 1, LineMark::SayOnce as u16 | GOODBYE_MARK);
        let mut game = Game::of(&[once, line(GREETING + 2, 0)], Acts::new());
        game.starts(Some(1), SMITH).unwrap();
        assert_eq!(game.line(SMITH), Some(GREETING + 1));
        // It counts from when it begins, also for somebody else who has it.
        game.stops(Some(1), SMITH).unwrap();
        game.starts(Some(2), COOK).unwrap();
        assert_eq!(game.line(COOK), Some(GREETING + 2));
    }

    #[test]
    fn a_challenge_that_fails_is_answered_with_a_line_for_that() {
        let hard = |local, difficulty: u32| {
            let line = line(local, LineMark::SpeechChallenge as u16 | GOODBYE_MARK);
            scripts(line.sub(b"DNAM", &difficulty.to_le_bytes()))
        };
        let failure = line(FAILURE + 1, 0);
        let acts = Acts::from([((GREETING + 1, false), vec![Act::Give(4)])]);
        let mut game = Game::of(&[hard(GREETING + 1, 4), failure.clone()], acts.clone());
        game.starts(Some(1), SMITH).unwrap();
        assert_eq!(game.line(SMITH), Some(FAILURE + 1));
        assert_eq!(
            game.purses(),
            [0, 0],
            "the line was not said, so nothing of it runs"
        );
        let mut game = Game::of(&[hard(GREETING + 1, 0)], acts.clone());
        game.starts(Some(1), SMITH).unwrap();
        assert_eq!(game.line(SMITH), Some(GREETING + 1));
        // Nobody knows who succeeds in this one, and nobody has a line for a failure.
        let mut game = Game::of(&[hard(GREETING + 1, 5)], acts);
        game.starts(Some(1), SMITH).unwrap();
        assert_eq!(game.row(SMITH), None);
        let told = game.said();
        let told = told.iter().find_map(|event| match event {
            DialogueEvent::Passed(event) => Some(event.to_string()),
            _ => None,
        });
        assert!(told.unwrap().contains("challenge counts as failed"));
    }

    #[test]
    fn one_of_a_group_is_drawn_and_every_one_that_can_be_said_has_its_turn() {
        let random = LineMark::Random as u16;
        let last = LineMark::RandomEnd as u16;
        let records = [
            line(GREETING + 1, random).sub(b"CTDA", &never()),
            line(GREETING + 2, random),
            line(GREETING + 3, random),
            line(GREETING + 4, random | last),
            line(GREETING + 5, 0),
        ];
        let mut game = Game::of(&records, Acts::new());
        let mut said = std::collections::BTreeMap::new();
        for _ in 0..60 {
            game.starts(Some(1), SMITH).unwrap();
            *said.entry(game.line(SMITH).unwrap()).or_insert(0) += 1;
            game.stops(Some(1), SMITH).unwrap();
        }
        let expected = [2, 3, 4].map(|line| GREETING + line);
        assert_eq!(said.keys().copied().collect::<Vec<_>>(), expected);
        // The line whose text the player sees is the one that he gets.
        let first = choices(line(GREETING + 1, 0), &[WORK]);
        let last = random | last;
        let work = [(1, random), (2, random), (3, last)];
        let work = work.map(|(place, marks)| line(WORK + place, marks));
        let mut records = vec![first, topic(WORK, false, 0.0)];
        records.extend(work);
        let mut game = Game::of(&records, Acts::new());
        for _ in 0..20 {
            game.starts(Some(1), SMITH).unwrap();
            game.over(Some(1), SMITH).unwrap();
            let offered = game.row(SMITH).unwrap().answers[0].line;
            game.chooses(Some(1), SMITH, WORK).unwrap();
            assert_eq!(game.row(SMITH).unwrap().line, Some(offered));
            game.stops(Some(1), SMITH).unwrap();
        }
        assert!(said.values().all(|times| *times > 5), "{said:?}");
    }

    #[test]
    fn what_nobody_can_judge_is_passed_over_with_the_reason() {
        // Its lines come first.
        let strange = RecordSpec::new(b"QUST", 0x11).sub(b"DATA", &[1, 90]);
        let records = [
            strange.sub(b"CTDA", &unknown()),
            line(GREETING + 1, 0).sub(b"CTDA", &unknown()),
            line_of(GREETING + 2, 0, 0x11),
            line_of(GREETING + 3, 0, 0x11),
            scripts(line(GREETING + 4, 0)),
        ];
        let acts = Acts::from([((GREETING + 4, false), vec![Act::Give(1), Act::Stop])]);
        let mut game = Game::of(&records, acts);
        game.starts(Some(1), SMITH).unwrap();
        assert_eq!(game.line(SMITH), Some(GREETING + 4));
        assert_eq!(game.purses(), [1, 1]);
        let told: Vec<_> = game
            .said()
            .iter()
            .filter_map(|event| match event {
                DialogueEvent::Passed(event) => Some(event.to_string()),
                _ => None,
            })
            .collect();
        assert_eq!(told.len(), 3, "{told:?}");
        assert!(
            told.iter()
                .any(|it| it.contains("00000101") && it.contains("function 77"))
        );
        assert!(
            told.iter().any(|it| it.contains("all lines of its quest")),
            "once for both"
        );
        assert!(told[2].contains("its script stopped, it was told to"));
        // A topic list that is full of it does not fill the log.
        let mut many: Vec<_> = (1..0x90)
            .map(|place| line(GREETING + place, 0).sub(b"CTDA", &unknown()))
            .collect();
        many.push(line(GREETING + 0x90, 0));
        let mut game = Game::of(&many, Acts::new());
        game.starts(Some(1), SMITH).unwrap();
        assert_eq!(game.line(SMITH), Some(GREETING + 0x90));
        assert_eq!(game.said().len(), 32 + 2);
    }

    #[test]
    fn a_script_can_end_its_conversation_and_begin_another() {
        let immediate = LineMark::RunImmediately as u16;
        let records = [
            scripts(line(GREETING + 1, 0)).sub(b"CTDA", &has(0.0)),
            scripts(line(WORK + 1, immediate)),
            topic(WORK, true, 0.0),
        ];
        let acts = Acts::from([
            ((GREETING + 1, true), vec![Act::End, Act::Start(GUARD)]),
            ((WORK + 1, false), vec![Act::Give(1)]),
            ((WORK + 1, true), vec![Act::Give(10)]),
        ]);
        let mut game = Game::of(&records, acts);
        game.starts(Some(1), SMITH).unwrap();
        // The guard begins only after the smith is done, and Ann leads that as well.
        game.over(Some(1), SMITH).unwrap();
        assert_eq!(game.row(SMITH), None);
        assert_eq!(game.row(GUARD).unwrap().leader, Some(of(ANN)));
        assert!(
            rests(game.stores().get(TALKS)),
            "not one tick lies between them"
        );
        game.tick();
        assert_eq!(game.line(GUARD), Some(GREETING + 1));
        // The script would begin the same one again. Who stops it is out of it.
        game.stops(Some(1), GUARD).unwrap();
        assert_eq!(game.row(GUARD), None);
        // With the mark both scripts run at the start, and none runs when it is over.
        let command = crate::commands::start::Command {
            speaker: of(SMITH),
            player: Some(of(BOB)),
            topic: Some(of(WORK)),
        };
        game.does(None, command).unwrap();
        assert_eq!(game.purses(), [11, 11]);
        game.over(Some(2), SMITH).unwrap();
        assert_eq!(game.purses(), [11, 11]);
        assert_eq!(game.open(SMITH), [WORK]);
    }
}
