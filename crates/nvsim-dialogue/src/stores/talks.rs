// SPDX-License-Identifier: GPL-3.0-only

//! The conversations, and the functions that change them.
//!
//! Commands, script functions and code mods all call these. Each looks at everything first and writes after that. What
//! is said next is not found here but by the system [`Talks`](crate::Talks), later in the same tick.
//!
//! One conversation goes on at a time, every player who is here is in it, and the world rests meanwhile (P21 in
//! `docs/design/README.md`), because a conversation can be forced on a player in the middle of a fight. [`rests`] says so.

use std::collections::BTreeSet;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, Store, StoreKey};
use nvsim_quests::stores::players::PLAYERS;

use crate::events::{chosen, ended, opened};
use crate::forms::topic::{Role, Topic};
use crate::lines::{HOME, LINES};
use crate::talk::{Now, Speech, Talk};
use crate::{DialogueEvent, Lines};

/// The conversation that goes on and those that wait, each under the one who speaks.
pub const TALKS: StoreKey<Talk> = StoreKey::new("dialogue.talks");

/// How many conversations there can be, those that wait included. A script that begins one after the other ends there.
pub(crate) const MOST_TALKS: usize = 32;

/// Whether the world rests, because somebody talks to the players or waits to.
///
/// Whoever joins the domains asks it. While it does, the ticks go on, and so do commands for a conversation and what
/// scripts of quests and lines do. The clock, the scripts of the world and everything that moves or fights stand still.
#[must_use]
pub fn rests(talks: &Store<Talk>) -> bool {
    !talks.is_empty()
}

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(TALKS, []);
}

/// Somebody begins to talk to the players, with the topic for a greeting (claim C18) or with the one that is named.
///
/// `leader` is the player who leads. A script that no player started names nobody, and then the first one who answers
/// leads (P17 in `docs/design/README.md`). While a conversation goes on this one waits until it is over, so a script at the
/// end of a line can already begin the next.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such person or topic, when he is a player or talks already, also when
/// his last line has still to be finished, when the leader is not here or no player is, and when too many wait. Nothing is
/// changed then.
pub fn start<E: From<DialogueEvent>>(
    change: &mut Change<'_, E>,
    speaker: FormId,
    leader: Option<FormId>,
    topic: Option<FormId>,
) -> Result<(), Refusal> {
    let greeting = change.read(LINES).get(HOME);
    let greeting = greeting.and_then(|lines: &Lines| lines.with_role(Role::Greeting));
    let topic = topic.or(greeting).ok_or_else(|| {
        impossible("no plugin has a topic for greetings, and none was named".to_owned())
    })?;
    if change.forms().get::<Topic>(topic).is_none() {
        return Err(impossible(format!("there is no topic {topic}")));
    }
    if change.forms().record_kind(speaker).is_none() {
        return Err(impossible(format!("there is nobody {speaker} to talk to")));
    }
    if change.read(PLAYERS).get(speaker).is_some() {
        return Err(impossible(format!("{speaker} is a player")));
    }
    if change.read(TALKS).get(speaker).is_some() {
        return Err(impossible(format!("{speaker} talks already")));
    }
    if let Some(player) = leader {
        is_here(change, player)?;
    } else if change.read(PLAYERS).is_empty() {
        return Err(impossible("no player is here to talk to".to_owned()));
    }
    let talks = change.read(TALKS);
    if talks.len() >= MOST_TALKS {
        return Err(impossible(format!("{MOST_TALKS} conversations wait")));
    }
    let places = talks.iter().map(|(_, talk)| match talk.now {
        Now::Waiting { place, .. } => place.saturating_add(1),
        _ => 0,
    });
    let place = places.max();
    let now = place.map_or(
        Now::Looking {
            topic,
            offered: None,
        },
        |place| Now::Waiting { topic, place },
    );
    let talk = Talk {
        leader,
        turn: 0,
        now,
        enough: BTreeSet::new(),
    };
    change.write(TALKS).insert(speaker, talk);
    if place.is_none() {
        say(change, opened::Event { speaker, leader });
    }
    Ok(())
}

/// Who speaks in the conversation that goes on. When none does, the one that has waited longest begins.
pub(crate) fn who_speaks<E: From<DialogueEvent>>(change: &mut Change<'_, E>) -> Option<FormId> {
    let talks = change.read(TALKS).iter();
    let next = talks.min_by_key(|(_, talk)| match talk.now {
        Now::Waiting { place, .. } => Some(place),
        _ => None,
    });
    let (speaker, talk) = next?;
    if let Now::Waiting { topic, .. } = talk.now {
        let leader = talk.leader;
        if let Some(talk) = change.write(TALKS).get_mut(speaker) {
            let offered = None;
            talk.now = Now::Looking { topic, offered };
        }
        say(change, opened::Event { speaker, leader });
    }
    Some(speaker)
}

/// The leader chooses an answer. `turn` is the number that he saw. Without a leader the player becomes it. When no player
/// is named, as by a code mod, it counts as the answer of whoever leads.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such conversation or answer now, when the turn is over, when somebody
/// else leads, and when the player is not here. Nothing is changed then.
pub fn choose<E: From<DialogueEvent>>(
    change: &mut Change<'_, E>,
    speaker: FormId,
    player: Option<FormId>,
    turn: u32,
    topic: FormId,
) -> Result<(), Refusal> {
    let talk = talk_of(change, speaker)?;
    let leader = talk.leader;
    may(talk, player)?;
    in_turn(talk, turn)?;
    let answer = match &talk.now {
        Now::Open(answers) => answers.iter().find(|it| it.topic == topic),
        _ => None,
    };
    let refusal = || impossible(format!("{topic} is no answer to {speaker} now"));
    let offered = Some(answer.ok_or_else(refusal)?.line);
    if let (None, Some(player)) = (leader, player) {
        is_here(change, player)?;
    }
    let mut talks = change.write(TALKS);
    if let Some(talk) = talks.get_mut(speaker) {
        talk.leader = leader.or(player);
        talk.now = Now::Looking { topic, offered };
        talk.enough.clear();
    }
    let player = leader.or(player);
    say(
        change,
        chosen::Event {
            speaker,
            player,
            topic,
        },
    );
    Ok(())
}

/// The line that is being said is over: its sound has ended, or the player has skipped the rest. `turn` is the number of
/// the line. The leader says it, and while nobody leads any player does. A code mod can say it without naming one.
///
/// The simulation does not know how long a line takes, because that is the length of a sound file of the player.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when nothing is being said in this turn, and when somebody else leads.
pub fn over<E>(
    change: &mut Change<'_, E>,
    speaker: FormId,
    player: Option<FormId>,
    turn: u32,
) -> Result<(), Refusal> {
    let talk = talk_of(change, speaker)?;
    may(talk, player)?;
    in_turn(talk, turn)?;
    let Now::Saying {
        speech: Speech::GoesOn,
        ..
    } = talk.now
    else {
        return Err(impossible(format!("{speaker} says nothing now")));
    };
    if let Some(talk) = change.write(TALKS).get_mut(speaker)
        && let Now::Saying { speech, .. } = &mut talk.now
    {
        *speech = Speech::Over;
        talk.enough.clear();
    }
    Ok(())
}

/// The leader goes away, which ends the conversation without a choice. While nobody leads any player can end it, and a
/// code mod can always, without naming one. A line that has begun is finished first.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such conversation, and when somebody else leads it.
pub fn stop<E: From<DialogueEvent>>(
    change: &mut Change<'_, E>,
    speaker: FormId,
    player: Option<FormId>,
) -> Result<(), Refusal> {
    may(talk_of(change, speaker)?, player)?;
    break_off(change, speaker, ended::Why::Stopped);
    Ok(())
}

/// A player who does not lead wants the conversation to end. When every player who is here and does not lead it wants
/// that, it ends without a choice, later in the same tick. So a leader who has gone away holds nobody (P21). `turn` is the
/// number that he saw, because the leader may just have done something.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when this conversation does not go on, when the turn is over, when the player leads it
/// himself, and when he is not here. Nothing is changed then.
pub fn enough<E>(
    change: &mut Change<'_, E>,
    speaker: FormId,
    player: FormId,
    turn: u32,
) -> Result<(), Refusal> {
    let talk = talk_of(change, speaker)?;
    if matches!(talk.now, Now::Waiting { .. }) {
        return Err(impossible(format!("{speaker} does not talk yet")));
    }
    if talk.leader == Some(player) {
        return Err(impossible(format!("{player} leads this conversation")));
    }
    in_turn(talk, turn)?;
    is_here(change, player)?;
    if !change
        .read(TALKS)
        .get(speaker)
        .is_some_and(|talk| talk.enough.contains(&player))
        && let Some(talk) = change.write(TALKS).get_mut(speaker)
    {
        talk.enough.insert(player);
    }
    Ok(())
}

/// Ends the conversation with somebody without a choice, and finishes a line that has begun: its second script runs
/// first, later in the same tick, or in the next one when the system has run already. What it does could be lost for good
/// otherwise, with a quest that then never goes on.
///
/// One that ends already ends for the first reason, also when that script asks for it once more. So the script cannot
/// begin the same conversation again, and a player who stops it is out of it.
pub(crate) fn break_off<E: From<DialogueEvent>>(
    change: &mut Change<'_, E>,
    speaker: FormId,
    why: ended::Why,
) {
    let now = change.read(TALKS).get(speaker).map(|talk| &talk.now);
    match now {
        Some(Now::Saying {
            speech: Speech::BrokenOff(_),
            ..
        }) => {}
        Some(Now::Saying { is_due: true, .. }) => {
            if let Some(talk) = change.write(TALKS).get_mut(speaker)
                && let Now::Saying { speech, .. } = &mut talk.now
            {
                *speech = Speech::BrokenOff(why);
            }
        }
        _ => end(change, speaker, why),
    }
}

/// Ends the conversation with somebody at once, when there is one. A domain calls it when he can talk no more, because he
/// has died or is not in the world any more. Nothing is chosen, and no script runs, because there is nobody to run it on.
pub fn end<E: From<DialogueEvent>>(change: &mut Change<'_, E>, speaker: FormId, why: ended::Why) {
    // Asked first, because a store remembers every removal.
    if change.read(TALKS).get(speaker).is_some() {
        change.write(TALKS).remove(speaker);
        say(change, ended::Event { speaker, why });
    }
}

/// Ends the conversations that a player leads, also those that wait. A domain calls it when he has died (P17), and the
/// system when he has left. A line that has begun is finished first.
pub fn end_led_by<E: From<DialogueEvent>>(change: &mut Change<'_, E>, player: FormId) {
    let talks = change.read(TALKS).iter();
    let led = talks.filter(|(_, talk)| talk.leader == Some(player));
    let led: Vec<_> = led.map(|(speaker, _)| speaker).collect();
    for speaker in led {
        break_off(change, speaker, ended::Why::LeaderLeft);
    }
}

/// Whether a player has a character in the world.
fn is_here<E>(change: &Change<'_, E>, player: FormId) -> Result<(), Refusal> {
    let is_here = change.read(PLAYERS).get(player).is_some();
    let refusal = || impossible(format!("no player has the character {player}"));
    is_here.then_some(()).ok_or_else(refusal)
}

fn talk_of<'c, E>(change: &'c Change<'_, E>, speaker: FormId) -> Result<&'c Talk, Refusal> {
    let talk = change.read(TALKS).get(speaker);
    talk.ok_or_else(|| impossible(format!("{speaker} talks to nobody")))
}

/// Whether a player may act in a conversation. One who is not named may: whoever sends that acts for the leader.
fn may(talk: &Talk, player: Option<FormId>) -> Result<(), Refusal> {
    match (talk.leader, player) {
        (Some(leader), Some(player)) if leader != player => Err(impossible(format!(
            "{leader} leads this conversation, and the others vote"
        ))),
        _ => Ok(()),
    }
}

fn in_turn(talk: &Talk, turn: u32) -> Result<(), Refusal> {
    if talk.turn == turn {
        return Ok(());
    }
    Err(impossible(format!(
        "it is turn {} of this conversation, and not {turn}",
        talk.turn
    )))
}

/// Says that something has happened.
pub(crate) fn say<E: From<DialogueEvent>>(
    change: &mut Change<'_, E>,
    event: impl Into<DialogueEvent>,
) {
    change.emit(event.into().into());
}

fn impossible(reason: String) -> Refusal {
    Refusal::Impossible { reason }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{choose, over, start};
    use crate::testing::{
        ANN, Acts, BOB, CAT, COOK, Event, GREETING, GUARD, Game, SMITH, choices, line, of, topic,
    };
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::{EventLog, EventSeq, Tick};

    const WORK: u32 = 0x200;

    fn game() -> Game {
        let greets = choices(line(GREETING + 1, 0), &[WORK]);
        Game::of(
            &[greets, topic(WORK, false, 0.0), line(WORK + 1, 0)],
            Acts::new(),
        )
    }

    fn starts(speaker: u32, player: Option<u32>, topic: Option<u32>) -> start::Command {
        let (player, topic) = (player.map(of), topic.map(of));
        let speaker = of(speaker);
        start::Command {
            speaker,
            player,
            topic,
        }
    }

    #[test]
    fn what_cannot_be_is_refused_with_the_reason() {
        let mut game = game();
        game.starts(Some(1), SMITH).unwrap();
        let refusals = [
            (game.starts(Some(2), SMITH), "talks already"),
            (game.starts(Some(1), BOB), "is a player"),
            (game.starts(Some(2), 0x999), "there is nobody"),
            (game.starts(Some(3), COOK), "a player without a character"),
            (
                game.does(None, starts(COOK, Some(CAT), None)),
                "no player has the character",
            ),
            (
                game.does(None, starts(COOK, None, Some(WORK + 1))),
                "there is no topic",
            ),
            (game.over(Some(2), SMITH), "leads this conversation"),
            (game.stops(Some(2), SMITH), "leads this conversation"),
            (game.stops(Some(2), COOK), "talks to nobody"),
            (game.chooses(Some(1), SMITH, WORK), "is no answer"),
        ];
        for (refusal, told) in refusals {
            let refusal = refusal.unwrap_err();
            assert!(refusal.contains(told), "{refusal}");
        }
        game.over(Some(1), SMITH).unwrap();
        // An answer that comes twice, or late, hits nothing else.
        let (speaker, player, topic) = (of(SMITH), None, of(WORK));
        let turn = 1;
        let late = game.does(
            Some(1),
            choose::Command {
                speaker,
                player,
                turn,
                topic,
            },
        );
        assert!(late.unwrap_err().contains("it is turn 2"));
        let late = game.does(
            Some(1),
            over::Command {
                speaker,
                player,
                turn: 2,
            },
        );
        assert!(late.unwrap_err().contains("says nothing now"));
        assert!(
            game.chooses(Some(1), SMITH, GREETING)
                .unwrap_err()
                .contains("is no answer")
        );
        // A code mod chooses for her.
        game.chooses(None, SMITH, WORK).unwrap();
        assert_eq!(game.line(SMITH), Some(WORK + 1));
        assert_eq!(game.row(SMITH).unwrap().leader, Some(of(ANN)));
    }

    #[test]
    fn a_domain_ends_the_conversation_of_somebody_who_has_died() {
        let mut game = game();
        game.starts(Some(1), SMITH).unwrap();
        game.starts(Some(1), GUARD).unwrap();
        game.starts(Some(2), COOK).unwrap();
        let mut stores = game.restore(&mut game.save());
        let mut events = EventLog::<Event>::new(4, EventSeq(0));
        let mut change = Change::new(&mut stores, &mut events, Tick(9), Start::ORIGIN);
        end(&mut change, of(SMITH), ended::Why::SpeakerGone);
        end(&mut change, of(SMITH), ended::Why::SpeakerGone);
        assert_eq!(
            change.events().end(),
            EventSeq(1),
            "the second time nothing ends"
        );
        end_led_by(&mut change, of(ANN));
        let left = change.read(TALKS).iter().map(|(speaker, _)| speaker);
        assert_eq!(left.collect::<Vec<_>>(), [of(COOK)]);
    }

    #[test]
    fn only_so_many_conversations_wait() {
        let people: Vec<_> = (0..=MOST_TALKS)
            .map(|place| 0xC000 + u32::try_from(place).unwrap())
            .collect();
        let records: Vec<_> = people
            .iter()
            .map(|local| RecordSpec::new(b"ACHR", *local))
            .collect();
        let mut game = Game::of(&records, Acts::new());
        let origin = Start::ORIGIN;
        let mut stores = game.restore(&mut game.save());
        let mut events = EventLog::<Event>::new(4, EventSeq(0));
        let mut change = Change::new(&mut stores, &mut events, Tick(9), origin);
        for local in &people[..MOST_TALKS] {
            super::start(&mut change, of(*local), None, None).unwrap();
        }
        let refusal = super::start(&mut change, of(people[MOST_TALKS]), None, None).unwrap_err();
        assert!(refusal.to_string().contains("32 conversations wait"));
        assert!(rests(change.read(TALKS)));
        game.tick();
    }
}
