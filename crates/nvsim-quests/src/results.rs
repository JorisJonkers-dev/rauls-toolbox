// SPDX-License-Identifier: GPL-3.0-only

//! What a stage starts, and where the objectives lead.

use nvdata_resolve::FormId;
use nvdata_script::unit::UnitOwner;
use nvsim_conditions::Asked;
use nvsim_core::{Access, Change, SimSystem, SystemId};

use crate::events::{entry, passed};
use crate::forms::quest::quest as quest_form;
use crate::stores::players::{PLAYERS, everyone, if_here};
use crate::stores::progress::{QUESTS, mark_quest, say};
use crate::stores::waiting::{Due, WAITING, waiting, with_waiting};
use crate::{Around, Mark, Script, holds_for};

/// How many entries of stages are taken at once. The others wait for the next tick.
const MOST_ENTRIES: u32 = 1_000;

/// After how many ticks the targets of an objective are asked for again. Each quest has its own turn, so that not all
/// come in one tick. No page says how often the original asks.
const TARGETS_AFTER: u64 = 60;

/// Does what the stages of the quests started, and asks which targets the objectives have. It runs alone, because scripts
/// and the functions of conditions can touch everything.
pub struct Quests<A>(pub A);

/// The name of the system [`Quests`].
pub const ID: SystemId = SystemId("quests.results");

impl<A: Around> SimSystem<A::Event> for Quests<A> {
    fn id(&self) -> SystemId {
        ID
    }

    fn access(&self) -> Access {
        Access::new().runs_scripts()
    }

    fn run(&self, change: &mut Change<'_, A::Event>) {
        run_results(change, &self.0);
        ask_for_targets(change, &self.0);
    }
}

/// Takes the entries of all stages that wait, in the order in which the stages were reached, until none is left or
/// 1,000 were taken. A domain that runs a script itself calls it after that, so that what the script started is done
/// before anybody asks for it.
///
/// Every entry whose conditions hold counts, from the first to the last: its event, its script, and then its marks. The
/// conditions of an entry are asked after the script of the one before. `[hypothesis]`, claim C19 of
/// `specs/quests/stages-and-objectives.md`, with the request `quest-stage-items`. A stage that a script sets waits until
/// the entries of this one are done; no page says whether the original does it at once.
///
/// The script of an entry that completes the quest runs like any other: claim C17, which claim C16 contradicts, with the
/// request `quest-complete-stage`.
pub fn run_results<A: Around>(change: &mut Change<'_, A::Event>, around: &A) {
    for _ in 0..MOST_ENTRIES {
        let Some(due) = next(change) else { return };
        let form = quest_form(change.forms(), due.quest);
        let entries = form.and_then(|form| form.stages.get(&due.stage));
        let place = usize::try_from(due.entry).unwrap_or(usize::MAX);
        let Some(next) = entries.and_then(|entries| entries.get(place)) else {
            // After the last entry the stage is done.
            with_waiting(change, |waiting| waiting.stages.pop_front());
            continue;
        };
        let (script, completes, fails) = (next.script, next.completes, next.fails);
        let acting = if_here(change, due.acting);
        let holds = holds_for(around, change, &next.conditions, acting, about);
        let (quest, stage, entry) = (due.quest, due.stage, due.entry);
        let passed = |why| passed::Event {
            quest,
            stage,
            entry,
            why,
        };
        match holds {
            Ok(true) => {}
            Ok(false) => continue,
            Err(doubt) => {
                say(change, passed(passed::Why::Doubt(doubt)));
                continue;
            }
        }
        say(
            change,
            entry::Event {
                quest,
                stage,
                entry,
            },
        );
        if let Some(number) = script {
            let owner = UnitOwner::QuestStage {
                form: quest,
                stage: i64::from(stage),
                entry: number,
            };
            let players = everyone(change.read(PLAYERS));
            let script = Script {
                owner,
                on: None,
                acting,
                players,
            };
            with_waiting(change, |waiting| waiting.running = due.depth);
            let ran = around.run(&mut change.for_script(quest), &script);
            with_waiting(change, |waiting| waiting.running = 0);
            if let Err(reason) = ran {
                say(change, passed(passed::Why::Script(reason)));
            }
        }
        for (mark, on) in [(Mark::Completed, completes), (Mark::Failed, fails)] {
            if on {
                // The quest is there, because its entry is.
                let _ = mark_quest(change, quest, mark, true);
            }
        }
    }
}

/// The entry that is next, and moves on to the one after it. So a script that sets stages finds everything as it is after
/// its own entry.
fn next<E>(change: &mut Change<'_, E>) -> Option<Due> {
    waiting(change.read(WAITING))?.stages.front()?;
    with_waiting(change, |waiting| {
        let first = waiting.stages.front_mut()?;
        let due = first.clone();
        // A damaged save can have any number here.
        first.entry = first.entry.saturating_add(1);
        Some(due)
    })
}

/// Whom the conditions of a quest are about: the player is the subject. `[hypothesis]`: no page says it for the entries
/// of a stage and for targets.
const fn about(player: Option<FormId>) -> Asked {
    Asked {
        subject: player,
        target: None,
    }
}

/// Asks which targets of the objectives that are shown have conditions that hold for one of the players.
fn ask_for_targets<A: Around>(change: &mut Change<'_, A::Event>, around: &A) {
    let turn = change.tick().0 % TARGETS_AFTER;
    let mut found = Vec::new();
    for (id, progress) in change.read(QUESTS).iter() {
        let is_turn = id.as_u64() % TARGETS_AFTER == turn;
        for (number, objective) in &progress.objectives {
            if !is_turn && objective.targets.is_some() {
                continue;
            }
            let mut targets = Vec::new();
            if progress.is_running() && objective.has_targets() {
                let form = quest_form(change.forms(), id);
                let goal = form.and_then(|form| form.objectives.get(number));
                let all = (0..).zip(goal.iter().flat_map(|goal| &goal.targets));
                let holding = all.filter(|(_, target)| {
                    let holds = holds_for(around, change, &target.conditions, None, about);
                    // A target that nobody can answer for has no marker.
                    holds.unwrap_or(false)
                });
                targets.extend(holding.map(|(place, _)| place));
            }
            let targets = Some(targets);
            if targets != objective.targets {
                found.push((id, *number, targets));
            }
        }
    }
    for (id, number, targets) in found {
        let mut quests = change.write(QUESTS);
        let progress = quests.get_mut(id);
        let objective = progress.and_then(|progress| progress.objectives.get_mut(&number));
        if let Some(objective) = objective {
            objective.targets = targets;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{objective, quest, stage};
    use crate::testing::{
        ANN, Act, Acts, BOB, Game, asks, bare, entry, of, says, stage as begin, target,
    };
    use crate::{ObjectiveMark, QuestEvent};
    use nvdata_testkit::plugin_file::RecordSpec;

    const QUEST: u32 = 0x10;
    const OTHER: u32 = 0x11;
    const GOAL: i32 = 7;

    /// Three stages. The first shows the objective, the second pays both players and costs one of them, and starts the
    /// third, which completes the quest. Its mark is set after its script.
    fn quest_of_three() -> (Vec<RecordSpec>, Acts) {
        let quest = bare(*b"QUST", QUEST);
        let quest = entry(begin(quest, 10), 0);
        let quest = entry(begin(quest, 20), 0);
        let quest = entry(begin(quest, 30), 1).sub(b"QOBJ", &GOAL.to_le_bytes());
        let quest = quest
            .sub(b"QSTA", &target(ANN, 1))
            .sub(b"CTDA", &says(false))
            .sub(b"QSTA", &target(BOB, 0));
        let show = Act::Objective(GOAL, ObjectiveMark::Shown, true);
        let done = Act::Objective(GOAL, ObjectiveMark::Completed, true);
        let acts = Acts::from([
            ((QUEST, 10, 0), vec![show]),
            (
                (QUEST, 20, 0),
                vec![Act::Give(50), Act::Take(8), done, Act::Stage(QUEST, 30)],
            ),
            ((QUEST, 30, 0), vec![Act::Give(1)]),
        ]);
        (vec![quest], acts)
    }

    #[test]
    fn a_quest_runs_from_start_to_end_and_everyone_is_rewarded_once() {
        let (records, acts) = quest_of_three();
        let mut game = Game::with(&records, acts).with_players();
        let quest = of(QUEST);
        game.sets(1, QUEST, 10);
        game.tick();
        let row = |game: &Game| {
            let (_, rows) = game.sim.world().subscribe::<crate::rows::quest::QuestRow>();
            rows.added[0].1.clone()
        };
        let now = row(&game);
        assert!(now.marks.has(Mark::Running) && now.marks.has(Mark::Listed));
        assert_eq!(now.objectives[0].number, GOAL);
        let targets = &now.objectives[0].targets;
        assert_eq!(targets.len(), 1, "the conditions of the other do not hold");
        assert_eq!(
            (targets[0].reference, targets[0].ignores_locks),
            (of(BOB), false)
        );

        // Both reach the second stage in one tick, and Bob is the first.
        game.sets(2, QUEST, 20);
        game.sets(1, QUEST, 20);
        for answer in game.tick() {
            assert!(matches!(answer, nvsim_core::Answer::Applied { .. }));
        }
        assert_eq!(
            game.purses(),
            [51 - 8, 51],
            "Ann acts: her command is the first of the batch"
        );
        assert!(game.has(QUEST, Mark::Completed) && game.has(QUEST, Mark::Running));
        assert_eq!(game.progress(QUEST).stage(), Some(30));
        assert!(row(&game).objectives[0].targets.is_empty(), "it is done");
        let reached = |number| {
            let acting = Some(of(ANN));
            let stage = number;
            QuestEvent::from(stage::Event {
                quest,
                stage,
                acting,
            })
        };
        let counts = |stage| {
            QuestEvent::from(entry::Event {
                quest,
                stage,
                entry: 0,
            })
        };
        let (objective, mark, on) = (GOAL, ObjectiveMark::Completed, true);
        let done = objective::Event {
            quest,
            objective,
            mark,
            on,
        };
        let mark = Mark::Completed;
        let expected = [
            reached(20),
            counts(20),
            done.into(),
            reached(30),
            counts(30),
            quest::Event { quest, mark, on }.into(),
        ];
        assert!(game.said().ends_with(&expected), "{:?}", game.said());

        // Nothing comes twice, whoever tries it.
        for (seat, stage) in [(1, 10), (2, 20), (2, 30)] {
            game.sets(seat, QUEST, stage);
        }
        game.tick();
        assert_eq!(game.purses(), [43, 51]);
    }

    #[test]
    fn who_is_not_here_gets_nothing_and_who_comes_later_does_not_get_it_afterwards() {
        let (records, acts) = quest_of_three();
        let mut game = Game::with(&records, acts);
        game.seat(BOB, Some(2)).unwrap();
        // Ann has no character here, so nobody acts, and each of those who are here pays.
        game.sets(1, QUEST, 20);
        game.tick();
        game.seat(ANN, Some(1)).unwrap();
        game.sets(1, QUEST, 20);
        game.tick();
        assert_eq!(game.purses(), [0, 43]);
        // Ann takes the seat of Bob, so he is gone. Nobody can play a character that is not there.
        game.seat(ANN, Some(2)).unwrap();
        let players = game.stores().get(PLAYERS);
        assert_eq!(everyone(players), [of(ANN)]);
        assert!(
            game.seat(0x999, Some(3))
                .unwrap_err()
                .contains("no character")
        );
        game.seat(ANN, None).unwrap();
        assert!(game.stores().get(PLAYERS).is_empty());
    }

    #[test]
    fn every_entry_is_asked_after_the_script_of_the_one_before() {
        // The second entry counts when somebody has 5, which the first one gives. The third asks what nobody knows, and
        // the fourth stops in its script. The fifth fails the quest all the same.
        let quest = begin(bare(*b"QUST", QUEST), 1);
        let quest = entry(quest, 0)
            .sub(b"QSDT", &[0])
            .sub(b"CTDA", &asks(2, 5.0));
        let quest = quest.sub(b"SCHR", &[0; 20]).sub(b"SCDA", &[1]);
        let quest = quest.sub(b"QSDT", &[1]).sub(b"CTDA", &asks(77, 0.0));
        let quest = entry(quest, 0).sub(b"QSDT", &[2]);
        let acts = Acts::from([
            ((QUEST, 1, 0), vec![Act::Give(5)]),
            ((QUEST, 1, 1), vec![Act::Give(100)]),
            (
                (QUEST, 1, 2),
                vec![Act::Give(1000), Act::Stop, Act::Give(1)],
            ),
        ]);
        let mut game = Game::with(&[quest], acts).with_players();
        game.sets(1, QUEST, 1);
        game.tick();
        assert_eq!(game.purses(), [1105, 1105]);
        let passed = game.said().into_iter().filter_map(|event| match event {
            QuestEvent::Passed(event) => Some(event.to_string()),
            _ => None,
        });
        let passed: Vec<_> = passed.collect();
        assert_eq!(passed.len(), 2);
        assert!(passed[0].contains("entry 2: passed over, condition 1 asks function 77"));
        assert!(passed[1].contains("entry 3: its script stopped, it was told to"));
        assert!(game.has(QUEST, Mark::Failed) && !game.has(QUEST, Mark::Completed));
        assert!(game.progress(QUEST).is_over());
    }

    #[test]
    fn without_an_acting_player_conditions_hold_for_one_of_those_who_are_here() {
        // Bob alone has something. Nobody acts, because the lab sends it.
        let quest = |local, needs| {
            let quest = begin(bare(*b"QUST", local), 1).sub(b"QSDT", &[0]);
            let quest = quest.sub(b"CTDA", &asks(2, needs));
            quest.sub(b"SCHR", &[0; 20]).sub(b"SCDA", &[1])
        };
        let acts = Acts::from([
            ((QUEST, 1, 0), vec![Act::Give(3)]),
            ((OTHER, 1, 0), vec![Act::Give(20)]),
        ]);
        let records = [quest(QUEST, 0.0), quest(OTHER, 2.0)];
        let mut game = Game::with(&records, acts.clone());
        let nobody = |quest| crate::commands::set_stage::Command {
            quest: of(quest),
            stage: 1,
            acting: None,
        };
        // Nobody is here, so the question is about nobody, which gives 0.
        game.does(nobody(OTHER)).unwrap();
        assert_eq!(game.progress(OTHER).stage(), Some(1));
        assert_eq!(game.purses(), [0, 0]);
        let mut game = Game::with(&records, acts);
        game.seat(BOB, Some(2)).unwrap();
        game.does(nobody(QUEST)).unwrap();
        game.seat(ANN, Some(1)).unwrap();
        assert_eq!(game.purses(), [0, 3]);
        // Ann alone could not do it. With nobody who acts it holds for Bob, and both get it.
        game.does(nobody(OTHER)).unwrap();
        assert_eq!(game.purses(), [20, 23]);
    }

    #[test]
    fn stages_that_set_each_other_come_to_an_end() {
        // With the mark for repeated stages. Two stages set each other, and one sets itself twice.
        let quest = |local| bare(*b"QUST", local).sub(b"DATA", &[8, 0]);
        let first = entry(begin(entry(begin(quest(QUEST), 1), 0), 2), 0);
        let second = entry(begin(quest(OTHER), 1), 0);
        let acts = Acts::from([
            ((QUEST, 1, 0), vec![Act::Give(1), Act::Stage(QUEST, 2)]),
            ((QUEST, 2, 0), vec![Act::Give(1), Act::Stage(QUEST, 1)]),
            (
                (OTHER, 1, 0),
                vec![Act::Stage(OTHER, 1), Act::Stage(OTHER, 1)],
            ),
        ]);
        let mut game = Game::with(&[first, second], acts).with_players();
        game.sets(1, QUEST, 1);
        game.tick();
        assert_eq!(game.purses(), [100, 100]);
        let last = game.said().pop();
        let Some(QuestEvent::Passed(event)) = last else {
            panic!("{last:?}");
        };
        assert!(event.to_string().contains("without an end"), "{event}");
        // A player sets it again, and it does everything again.
        game.sets(1, QUEST, 1);
        game.tick();
        assert_eq!(game.purses(), [200, 200]);
        // The other one grows. A tick takes 1,000 entries, and what waits of one quest has a limit.
        game.sets(1, OTHER, 1);
        for _ in 0..20 {
            game.tick();
            let waiting = game.stores().get(WAITING).get(crate::stores::waiting::HOME);
            assert!(waiting.unwrap().stages.len() <= 1_000);
        }
        // It stops no other quest.
        game.sets(1, QUEST, 1);
        for _ in 0..3 {
            game.tick();
        }
        let purse = game.purses()[0];
        assert!(purse > 200, "{purse}");
    }

    #[test]
    fn targets_are_asked_for_again_about_once_a_second() {
        let quest = bare(*b"QUST", QUEST).sub(b"QOBJ", &GOAL.to_le_bytes());
        let quest = quest
            .sub(b"QSTA", &target(BOB, 0))
            .sub(b"CTDA", &asks(3, 70.0));
        let mut game = Game::with(&[quest], Acts::new());
        let targets = |game: &Game| game.progress(QUEST).objectives[&GOAL].targets.clone();
        let shows = crate::commands::mark_objective::Command {
            quest: of(QUEST),
            objective: GOAL,
            mark: ObjectiveMark::Shown,
            on: true,
        };
        game.does(shows).unwrap();
        assert_eq!(targets(&game), Some(vec![]));
        for _ in 0..68 {
            game.tick();
            assert_eq!(targets(&game), Some(vec![]));
        }
        for _ in 0..60 {
            game.tick();
        }
        assert_eq!(targets(&game), Some(vec![0]));
        let stops = crate::commands::mark_quest::Command {
            quest: of(QUEST),
            mark: Mark::Running,
            on: false,
        };
        game.does(stops.clone()).unwrap();
        assert_eq!(
            targets(&game),
            Some(vec![]),
            "a quest that does not run leads nowhere"
        );
        game.does(crate::commands::mark_quest::Command { on: true, ..stops })
            .unwrap();
        assert_eq!(targets(&game), Some(vec![0]), "at once");
    }
}
