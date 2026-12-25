// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Start, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use crate::forms::line::Line;
use crate::forms::topic::Topic;
use crate::stores::said::{SAID, Said};
use crate::stores::talks::TALKS;
use crate::talk::{Answer, Now, Speech, Talk};

/// The section `dialogue`: the conversations as they stand, and with them whether the world rests, and which lines were
/// said.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DialogueSection {
    /// No conversation sleeps.
    talks: BTreeMap<StableKey, SavedTalk>,
    said: BTreeSet<StableKey>,
}

/// A [`Talk`] by the names that outlast a load order.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SavedTalk {
    leader: Option<StableKey>,
    turn: u32,
    now: SavedNow,
    enough: BTreeSet<StableKey>,
}

/// A [`Now`].
#[derive(Debug, Clone, PartialEq, Eq)]
enum SavedNow {
    Waiting(StableKey, u32),
    Looking(StableKey, Option<StableKey>),
    Saying(StableKey, StableKey, bool, Speech),
    Open(Vec<(StableKey, StableKey)>),
}

impl SavedTalk {
    fn of(talk: &Talk, keys: SessionKeys<'_>) -> Result<Self, SaveError> {
        let stable = |id: FormId| keys.to_stable(id);
        let now = match &talk.now {
            Now::Waiting { topic, place } => SavedNow::Waiting(stable(*topic)?, *place),
            Now::Looking { topic, offered } => {
                SavedNow::Looking(stable(*topic)?, offered.map(stable).transpose()?)
            }
            Now::Saying {
                topic,
                line,
                is_due,
                speech,
            } => SavedNow::Saying(stable(*topic)?, stable(*line)?, *is_due, *speech),
            Now::Open(answers) => {
                let answers = answers.iter();
                let answers = answers.map(|it| Ok((stable(it.topic)?, stable(it.line)?)));
                SavedNow::Open(answers.collect::<Result<_, SaveError>>()?)
            }
        };
        Ok(Self {
            leader: talk.leader.map(stable).transpose()?,
            turn: talk.turn,
            now,
            enough: talk
                .enough
                .iter()
                .copied()
                .map(stable)
                .collect::<Result<_, _>>()?,
        })
    }

    /// The conversation, when everything that it names is still there.
    fn restore(&self, stores: &Stores, keys: SessionKeys<'_>) -> Option<Talk> {
        let forms = stores.forms();
        let topic = |key| {
            let id = keys.from_stable(key)?;
            forms.get::<Topic>(id).map(|_| id)
        };
        let line = |key| {
            let id = keys.from_stable(key)?;
            forms.get::<Line>(id).map(|_| id)
        };
        let now = match &self.now {
            SavedNow::Waiting(key, place) => Now::Waiting {
                topic: topic(key)?,
                place: *place,
            },
            SavedNow::Looking(key, offered) => Now::Looking {
                topic: topic(key)?,
                // Another line of the topic can be said when it is gone.
                offered: offered.as_ref().and_then(line),
            },
            SavedNow::Saying(of, key, is_due, speech) => Now::Saying {
                topic: topic(of)?,
                line: line(key)?,
                is_due: *is_due,
                speech: *speech,
            },
            SavedNow::Open(answers) => {
                let answers = answers.iter().map(|(of, key)| {
                    Some(Answer {
                        topic: topic(of)?,
                        line: line(key)?,
                    })
                });
                Now::Open(answers.collect::<Option<_>>()?)
            }
        };
        let leader = match &self.leader {
            Some(key) => Some(keys.from_stable(key)?),
            None => None,
        };
        // One who is gone does not count any more.
        let enough = self.enough.iter().filter_map(|key| keys.from_stable(key));
        Some(Talk {
            leader,
            turn: self.turn,
            now,
            enough: enough.collect(),
        })
    }
}

impl DomainSection for DialogueSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let mut section = asleep;
        for (id, talk) in stores.get(TALKS).iter() {
            let talk = SavedTalk::of(talk, *keys)?;
            section.talks.insert(keys.to_stable(id)?, talk);
        }
        for (id, _) in stores.get(SAID).iter() {
            section.said.insert(keys.to_stable(id)?);
        }
        Ok(section)
    }

    /// A conversation with somebody, or about something, that a missing plugin has is over: nobody can go on with it, and
    /// nothing is chosen. That a line was said sleeps with its plugin.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        for (key, talk) in std::mem::take(&mut self.talks) {
            let speaker = keys.from_stable(&key);
            let speaker = speaker.filter(|id| stores.forms().record_kind(*id).is_some());
            if let Some((speaker, talk)) = speaker.zip(talk.restore(stores, *keys)) {
                let mut talks = stores.get_mut(TALKS).at(Tick(0), &Start::ORIGIN);
                talks.insert(speaker, talk);
            }
        }
        self.said.retain(|key| {
            let line = keys.from_stable(key);
            let line = line.filter(|line| stores.forms().get::<Line>(*line).is_some());
            if let Some(line) = line {
                let mut said = stores.get_mut(SAID).at(Tick(0), &Start::ORIGIN);
                said.insert(line, Said);
            }
            line.is_none()
        });
        self
    }
}

/// Version 1 has two lists. An item of the first is the one who speaks, whether somebody leads and who, the turn as
/// `u32`, the list of the players who have enough of it, and where it stands: 0 with a topic, whether a line of it was
/// offered and which, 1 with a topic, a line, whether its second script is due, and how far it is as `u8`, 2 with
/// a list of topics and lines, or 3 with a topic and the place as `u32`. An item of the second is a line that was said.
impl SaveSection for DialogueSection {
    type State = Self;
    const ID: SectionId = SectionId::new("dialogue");
    const VERSION: u32 = 1;
    // Without it the lines that are said once would be said again.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.talks, |out, (speaker, talk)| {
            out.form(speaker)?;
            out.bool(talk.leader.is_some());
            if let Some(leader) = &talk.leader {
                out.form(leader)?;
            }
            out.u32(talk.turn);
            out.list(&talk.enough, SectionWriter::form)?;
            match &talk.now {
                SavedNow::Looking(topic, offered) => {
                    out.u8(0);
                    out.form(topic)?;
                    out.bool(offered.is_some());
                    offered.as_ref().map_or(Ok(()), |line| out.form(line))
                }
                SavedNow::Waiting(topic, place) => {
                    out.u8(3);
                    out.form(topic)?;
                    out.u32(*place);
                    Ok(())
                }
                SavedNow::Saying(topic, line, is_due, speech) => {
                    out.u8(1);
                    out.form(topic)?;
                    out.form(line)?;
                    out.bool(*is_due);
                    out.u8(speech.code());
                    Ok(())
                }
                SavedNow::Open(answers) => {
                    out.u8(2);
                    out.list(answers, |out, (topic, line)| {
                        out.form(topic)?;
                        out.form(line)
                    })
                }
            }
        })?;
        out.list(&state.said, SectionWriter::form)
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut section = Self::default();
        input.list(|input| {
            let speaker = input.form()?;
            let is_led = input.bool()?;
            let leader = is_led.then(|| input.form()).transpose()?;
            let turn = input.u32()?;
            let enough = input.list(SectionReader::form)?.into_iter().collect();
            let now = match input.u8()? {
                0 => {
                    let topic = input.form()?;
                    let is_offered = input.bool()?;
                    let offered = is_offered.then(|| input.form()).transpose()?;
                    SavedNow::Looking(topic, offered)
                }
                1 => {
                    let (topic, line) = (input.form()?, input.form()?);
                    let is_due = input.bool()?;
                    let speech = Speech::from_code(input.u8()?);
                    let speech =
                        speech.ok_or_else(|| input.wrong("a line is at no known place"))?;
                    SavedNow::Saying(topic, line, is_due, speech)
                }
                2 => SavedNow::Open(input.list(|input| Ok((input.form()?, input.form()?)))?),
                3 => SavedNow::Waiting(input.form()?, input.u32()?),
                other => {
                    return Err(input.wrong(format!("a conversation stands at {other}")));
                }
            };
            if matches!(&now, SavedNow::Open(answers) if answers.is_empty()) {
                return Err(input.wrong("a conversation has no answer to choose"));
            }
            let goes_on = |now: &SavedNow| !matches!(now, SavedNow::Waiting(..));
            let mut others = section.talks.values();
            if goes_on(&now) && others.any(|other| goes_on(&other.now)) {
                return Err(input.wrong("two conversations go on at once"));
            }
            let talk = SavedTalk {
                leader,
                turn,
                now,
                enough,
            };
            if section.talks.insert(speaker, talk).is_some() {
                return Err(input.wrong("somebody is in two conversations"));
            }
            Ok(())
        })?;
        section.said = input.list(SectionReader::form)?.into_iter().collect();
        Ok(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DialogueCommand;
    use crate::commands::{choose, enough, over, start, stop};
    use crate::events::ended::Why;
    use crate::forms::line::LineMark;
    use crate::stores::talks::{end, end_led_by};
    use crate::testing::{
        ANN, Act, Acts, BOB, COOK, Command, Event, GREETING, GUARD, Game, QUEST, SMITH, choices,
        line, of, scripts, topic,
    };
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::{Change, CommandSource, EventLog, EventSeq, PeerId};
    use nvsim_quests::stores::players::set_player;
    use nvsim_testkit::id;

    const WORK: u32 = 0x200;

    fn records() -> Vec<RecordSpec> {
        let random = LineMark::Random as u16;
        let work = |place, marks| scripts(choices(line(WORK + place, marks), &[WORK]));
        vec![
            choices(line(GREETING + 1, LineMark::SayOnce as u16), &[WORK]),
            choices(line(GREETING + 2, 0), &[WORK]),
            topic(WORK, true, 1.0),
            work(1, random),
            work(2, random),
            work(3, random | LineMark::RandomEnd as u16),
        ]
    }

    fn game() -> Game {
        let acts = Acts::from([
            ((WORK + 1, false), vec![Act::Give(1)]),
            ((WORK + 2, true), vec![Act::Stage(QUEST, 5), Act::Give(-2)]),
            (
                (WORK + 3, true),
                vec![Act::Give(3), Act::End, Act::Start(COOK)],
            ),
        ]);
        Game::of(&records(), acts)
    }

    /// One round of the same play: whoever talks is answered, and others begin.
    fn play(game: &mut Game, round: u32) {
        match round {
            0 => game.starts(Some(1), SMITH).unwrap(),
            2 => game.starts(None, GUARD).unwrap(),
            10 => {
                let (speaker, player) = (of(SMITH), of(BOB));
                let command = enough::Command {
                    speaker,
                    player: Some(player),
                    turn: game.row(SMITH).map_or(0, |row| row.turn),
                };
                // Whether Ann leads the smith then follows from what was drawn.
                let _ = game.does(None, command);
            }
            20 => game.seat(ANN, None),
            24 => game.seat(ANN, Some(3)),
            _ => {}
        }
        for speaker in [SMITH, COOK, GUARD] {
            let Some(row) = game.row(speaker) else {
                continue;
            };
            let (speaker, player, turn) = (of(speaker), None, row.turn);
            // The guard is led by whoever answers first, which is Bob.
            let player_or = |player| row.leader.or(player);
            let command: DialogueCommand = if row.line.is_some() {
                over::Command {
                    speaker,
                    player,
                    turn,
                }
                .into()
            } else if row.answers.is_empty() {
                continue;
            } else {
                let player = player_or(Some(of(BOB)));
                let topic = of(WORK);
                choose::Command {
                    speaker,
                    player,
                    turn,
                    topic,
                }
                .into()
            };
            game.send(CommandSource::Lab, Command::Dialogue(command));
        }
        game.tick();
    }

    #[test]
    fn a_game_that_was_saved_goes_on_like_one_that_was_not() {
        let hashes = |saves: bool| {
            let mut game = game();
            let mut hashes = Vec::new();
            for round in 0..40 {
                play(&mut game, round);
                hashes.push((game.hash(), game.purses()));
                if saves {
                    let mut next = self::game();
                    next.load(&game.save(), game.purses());
                    game = next;
                }
            }
            hashes
        };
        let (saved, played) = (hashes(true), hashes(false));
        assert_eq!(saved, played);
        let last = played.last().unwrap().1;
        assert!(last[1] > 2, "the scripts have run: {last:?}");
    }

    #[test]
    fn a_line_is_finished_after_a_load_as_well() {
        let game = || {
            let acts = Acts::from([((GREETING + 1, true), vec![Act::Give(3), Act::Give(-1)])]);
            Game::of(&[scripts(line(GREETING + 1, 0))], acts)
        };
        let mut played = game();
        played.starts(Some(1), SMITH).unwrap();
        // Ann dies or leaves after the system of this tick, so what is left to do is in the save.
        let mut stores = played.restore(&mut played.save());
        let mut events = EventLog::<Event>::new(4, EventSeq(0));
        let mut change = Change::new(&mut stores, &mut events, Tick(9), Start::ORIGIN);
        set_player(&mut change, of(ANN), None).unwrap();
        end_led_by(&mut change, of(ANN));
        let save = played.save_of(&stores);
        let mut once = game();
        once.load(&save, [0, 0]);
        assert_eq!(once.line(SMITH), Some(GREETING + 1), "not yet");
        let mut twice = game();
        twice.load(&once.save(), [0, 0]);
        for _ in 0..2 {
            for game in [&mut once, &mut twice] {
                game.tick();
                assert_eq!((game.row(SMITH), game.purses()), (None, [0, 2]));
            }
            assert_eq!(once.hash(), twice.hash());
        }
        // The one who speaks is gone before it, and there is nobody to run it on.
        let mut change = Change::new(&mut stores, &mut events, Tick(10), Start::ORIGIN);
        end(&mut change, of(SMITH), Why::SpeakerGone);
        let mut gone = game();
        gone.load(&played.save_of(&stores), [0, 0]);
        gone.tick();
        assert_eq!((gone.row(SMITH), gone.purses()), (None, [0, 0]));
    }

    #[test]
    fn what_a_missing_plugin_has_is_over_or_sleeps() {
        // The mod has a topic with a line that is said once, and somebody who says it.
        let base = Game::records(&[line(GREETING + 1, 0)]);
        let own = [
            RecordSpec::new(b"ACHR", 0x0100_B010),
            topic(0x0100_0300, false, 0.0),
            line(0x0100_0301, LineMark::SayOnce as u16),
        ];
        let with = [
            ("Base.esm", &[][..], &base[..]),
            ("Mod.esp", &["Base.esm"], &own),
        ];
        let mut game = Game::from(&with, Acts::new());
        game.seat(ANN, Some(1));
        let (player, topic) = (None, Some(id(1, 0x300)));
        let speaker = id(1, 0xB010);
        game.does(
            Some(1),
            start::Command {
                speaker,
                player,
                topic,
            },
        )
        .unwrap();
        game.starts(None, SMITH).unwrap();
        assert!(game.row(SMITH).unwrap().is_waiting);
        assert_eq!(game.stores().get(SAID).len(), 1);

        let mut without = Game::from(&with[..1], Acts::new());
        without.load(&game.save(), [0, 0]);
        // The one who spoke is gone, so the smith begins.
        assert_eq!(without.stores().get(TALKS).len(), 1);
        without.tick();
        assert_eq!(without.line(SMITH), Some(GREETING + 1));
        let asleep = without.asleep();
        assert!(asleep.talks.is_empty());
        assert_eq!(asleep.said.len(), 1);
        let mut back = Game::from(&with, Acts::new());
        back.load(&without.save(), [0, 0]);
        assert_eq!(back.stores().get(SAID).len(), 2);
        assert_eq!(back.asleep(), DialogueSection::default());
    }

    #[test]
    fn damaged_bytes_are_refused() {
        let mut game = game();
        play(&mut game, 0);
        game.starts(Some(2), GUARD).unwrap();
        assert_eq!(game.open(SMITH), [WORK]);
        game.starts(None, COOK).unwrap();
        let save = game.save();
        let body = save.section(&DialogueSection::ID).unwrap().body().to_vec();
        assert_eq!(game.read(body.clone()).unwrap().talks.len(), 3);
        for end in 0..body.len() {
            assert!(game.read(body[..end].to_vec()).is_err(), "cut at {end}");
        }
        // No byte that is another one makes it panic, neither when it is read nor when it is played.
        for at in 0..body.len() {
            let mut other = body.clone();
            other[at] ^= 0x03;
            if let Ok(section) = game.read(other) {
                let mut save = save.clone();
                let mut next = self::game();
                next.put(&mut save, &section);
                next.load(&save, [0, 0]);
                next.tick();
            }
        }
    }

    #[test]
    fn a_command_that_waits_is_written_and_read() {
        let (speaker, turn) = (of(SMITH), 7);
        let (player, topic) = (Some(of(ANN)), of(WORK));
        let commands: [DialogueCommand; 6] = [
            enough::Command {
                speaker,
                player,
                turn,
            }
            .into(),
            start::Command {
                speaker,
                player,
                topic: Some(topic),
            }
            .into(),
            start::Command {
                speaker,
                player: None,
                topic: None,
            }
            .into(),
            choose::Command {
                speaker,
                player,
                turn,
                topic,
            }
            .into(),
            over::Command {
                speaker,
                player,
                turn,
            }
            .into(),
            stop::Command { speaker, player }.into(),
        ];
        let base = Game::records(&records());
        // Without players, whose events would count in the number of the next one.
        let empty = || Game::from(&[("Base.esm", &[], &base)], Acts::new());
        let mut game = empty();
        for command in commands {
            game.send(CommandSource::Peer(PeerId(1)), Command::Dialogue(command));
        }
        let mut next = empty();
        next.load(&game.save(), [0, 0]);
        let waiting = |game: &Game| format!("{:?}", game.sim.core());
        assert_eq!(waiting(&next), waiting(&game));
    }
}
