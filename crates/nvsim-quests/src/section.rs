// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Start, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use crate::Progress;
use crate::forms::quest::quest;
use crate::stores::players::{PLAYERS, Seat};
use crate::stores::progress::QUESTS;
use crate::stores::waiting::{Due, HOME, WAITING, Waiting};

/// The section `quests`: how far every quest is that the game has met, what stages have started and nobody has done yet,
/// and who plays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestsSection {
    quests: BTreeMap<StableKey, Progress>,
    /// In the order in which the stages were reached.
    waiting: Vec<Waits>,
    /// Nobody plays in what sleeps.
    players: BTreeMap<StableKey, Seat>,
}

/// A [`Due`] by the names that outlast a load order.
#[derive(Debug, Clone, PartialEq)]
struct Waits {
    quest: StableKey,
    stage: i16,
    entry: u32,
    acting: Option<StableKey>,
    depth: u32,
}

impl DomainSection for QuestsSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let stable = |id: FormId| keys.to_stable(id);
        let mut section = asleep;
        for (id, progress) in stores.get(QUESTS).iter() {
            section.quests.insert(stable(id)?, progress.clone());
        }
        let waiting = stores.get(WAITING).get(HOME);
        for due in waiting.iter().flat_map(|waiting| &waiting.stages) {
            section.waiting.push(Waits {
                quest: stable(due.quest)?,
                stage: due.stage,
                entry: due.entry,
                acting: due.acting.map(stable).transpose()?,
                depth: due.depth,
            });
        }
        for (character, seat) in stores.get(PLAYERS).iter() {
            section.players.insert(stable(character)?, *seat);
        }
        Ok(section)
    }

    /// A quest whose plugin is missing sleeps, with what its stages have started. A player whose character is gone does
    /// not play.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        let there = |stores: &Stores, key: &StableKey| {
            let id = keys.from_stable(key);
            id.filter(|id| quest(stores.forms(), *id).is_some())
        };
        self.quests.retain(|key, progress| {
            let Some(id) = there(stores, key) else {
                return true;
            };
            let mut progress = std::mem::take(progress);
            // A newer plugin can have fewer targets.
            let form = quest(stores.forms(), id);
            for (number, objective) in &mut progress.objectives {
                let goal = form.and_then(|form| form.objectives.get(number));
                let count = goal.map_or(0, |goal| goal.targets.len());
                let is_there = |place: &u32| usize::try_from(*place).is_ok_and(|it| it < count);
                objective
                    .targets
                    .iter_mut()
                    .for_each(|it| it.retain(is_there));
            }
            let mut quests = stores.get_mut(QUESTS).at(Tick(0), &Start::ORIGIN);
            quests.insert(id, progress);
            false
        });
        for (key, seat) in std::mem::take(&mut self.players) {
            let id = keys.from_stable(&key);
            let id = id.filter(|id| stores.forms().record_kind(*id).is_some());
            if let Some(id) = id {
                let mut players = stores.get_mut(PLAYERS).at(Tick(0), &Start::ORIGIN);
                players.insert(id, seat);
            }
        }
        let mut waiting = Waiting::default();
        self.waiting.retain(|waits| {
            let Some(quest) = there(stores, &waits.quest) else {
                return true;
            };
            waiting.stages.push_back(Due {
                quest,
                stage: waits.stage,
                entry: waits.entry,
                acting: waits.acting.as_ref().and_then(|key| keys.from_stable(key)),
                depth: waits.depth,
            });
            false
        });
        if !waiting.stages.is_empty() {
            let mut store = stores.get_mut(WAITING).at(Tick(0), &Start::ORIGIN);
            store.insert(HOME, waiting);
        }
        self
    }
}

/// Version 1 has three lists. An item of the first is a quest, its marks as `u8`, the list of the stages that it reached
/// as `i32`, and the list of its objectives: the number as `i32`, whether it is shown and completed, whether its targets
/// are known, and the list of their places as `u32`. An item of the second is a stage that waits: the quest, the stage as
/// `i32`, the next entry as `u32`, whether a player acts and who, and the depth as `u32`. An item of the third is a
/// character, and whether he is a peer with which number.
impl SaveSection for QuestsSection {
    type State = Self;
    const ID: SectionId = SectionId::new("quests");
    const VERSION: u32 = 1;
    // Without it every quest would begin again in a world that is played already.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.quests, |out, (quest, progress)| {
            out.form(quest)?;
            progress.write(out)
        })?;
        out.list(&state.waiting, |out, waits| {
            out.form(&waits.quest)?;
            out.i32(i32::from(waits.stage));
            out.u32(waits.entry);
            out.bool(waits.acting.is_some());
            if let Some(acting) = &waits.acting {
                out.form(acting)?;
            }
            out.u32(waits.depth);
            Ok(())
        })?;
        out.list(&state.players, |out, (character, seat)| {
            out.form(character)?;
            seat.write(out);
            Ok(())
        })
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut section = Self::default();
        input.list(|input| {
            let quest = input.form()?;
            let progress = Progress::read(input)?;
            if section.quests.contains_key(&quest) {
                return Err(input.wrong(format!("the quest {quest} is there twice")));
            }
            section.quests.insert(quest, progress);
            Ok(())
        })?;
        section.waiting = input.list(|input| {
            let quest = input.form()?;
            let stage = i16::try_from(input.i32()?);
            let stage = stage.map_err(|_| input.wrong("a stage has a number that is too large"))?;
            let entry = input.u32()?;
            let is_named = input.bool()?;
            Ok(Waits {
                quest,
                stage,
                entry,
                acting: is_named.then(|| input.form()).transpose()?,
                depth: input.u32()?,
            })
        })?;
        input.list(|input| {
            let character = input.form()?;
            let seat = Seat::read(input)?;
            if section.players.values().any(|other| *other == seat)
                || section.players.contains_key(&character)
            {
                return Err(input.wrong(format!("{character} plays twice, or from a taken seat")));
            }
            section.players.insert(character, seat);
            Ok(())
        })?;
        Ok(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{mark_objective, mark_quest, player, set_stage};
    use crate::testing::{ANN, Act, Acts, BOB, ByHand, Game, bare, entry, of, stage, target};
    use crate::{Mark, Objective, ObjectiveMark, QuestCommand};
    use nvsim_core::{CommandSource, PeerId};

    const QUEST: u32 = 0x10;
    const LOOPS: u32 = 0x11;

    /// A quest with an objective, and one whose stage sets itself twice, so that more waits at the end of a tick than
    /// the tick has room for.
    fn game() -> Game {
        let quest = |local| bare(*b"QUST", local).sub(b"DATA", &[9, 0]);
        let first = entry(entry(stage(quest(QUEST), 1), 0), 1).sub(b"QOBJ", &3_i32.to_le_bytes());
        let first = first.sub(b"QSTA", &target(BOB, 0));
        let second = entry(stage(quest(LOOPS), 1), 0);
        let again = Act::Stage(LOOPS, 1);
        let acts = Acts::from([
            (
                (QUEST, 1, 0),
                vec![Act::Give(5), Act::Objective(3, ObjectiveMark::Shown, true)],
            ),
            ((QUEST, 1, 1), vec![Act::Take(2)]),
            ((LOOPS, 1, 0), vec![Act::Give(1), again, again]),
        ]);
        Game::with(&[first, second], acts)
    }

    #[test]
    fn a_game_that_was_saved_goes_on_like_one_that_was_not() {
        let play = |saves: bool| {
            let mut game = game().with_players();
            let mut hashes = Vec::new();
            for round in 0..24_u32 {
                match round {
                    2 => game.sets(2, QUEST, 1),
                    3 => game.sets(1, LOOPS, 1),
                    8 => game.seat(BOB, None).unwrap(),
                    12 => game.seat(BOB, Some(4)).unwrap(),
                    _ => {}
                }
                game.tick();
                hashes.push((game.hash(), game.purses()));
                if saves {
                    let mut next = self::game();
                    next.load(&game.save(), game.purses());
                    game = next;
                }
            }
            hashes
        };
        let (saved, played) = (play(true), play(false));
        assert_eq!(saved, played);
        // Something waited at the end of ticks, or this shows less than it says.
        assert_ne!(played[20].1, played[21].1);
    }

    #[test]
    fn a_quest_of_a_plugin_that_is_missing_sleeps_and_one_that_is_new_starts() {
        let players = [ANN, BOB].map(|local| bare(*b"ACHR", local));
        let own = [entry(
            stage(bare(*b"QUST", 0x0100_0020).sub(b"DATA", &[1, 0]), 1),
            0,
        )];
        let with = [
            ("Base.esm", &[][..], &players[..]),
            ("Mod.esp", &["Base.esm"], &own),
        ];
        let mut game = Game::from(&with, ByHand::default());
        let quest = nvsim_testkit::id(1, 0x20);
        let (stage, acting) = (1, None);
        game.does(set_stage::Command {
            quest,
            stage,
            acting,
        })
        .unwrap();
        let progress = game.stores().get(QUESTS).get(quest).unwrap().clone();

        let mut without = Game::from(&with[..1], ByHand::default());
        // The mod is new in a game that was saved without it.
        let mut new = Game::from(&with, ByHand::default());
        new.load(&without.save(), [0, 0]);
        assert!(new.stores().get(QUESTS).get(quest).unwrap().is_running());

        without.load(&game.save(), [0, 0]);
        assert!(without.stores().get(QUESTS).is_empty());
        assert_eq!(without.asleep().quests.len(), 1);
        without.tick();
        let mut back = Game::from(&with, ByHand::default());
        back.load(&without.save(), [0, 0]);
        assert_eq!(back.stores().get(QUESTS).get(quest), Some(&progress));
        assert_eq!(back.asleep(), QuestsSection::default());
    }

    #[test]
    fn damaged_bytes_are_refused() {
        let mut game = game().with_players();
        game.sets(1, LOOPS, 1);
        game.sets(1, QUEST, 1);
        game.tick();
        let save = game.save();
        let body = save.section(&QuestsSection::ID).unwrap().body().to_vec();
        assert!(game.read(body.clone()).is_ok());
        for end in 0..body.len() {
            assert!(game.read(body[..end].to_vec()).is_err(), "cut at {end}");
        }
        // No byte that is another one makes it panic.
        for at in 0..body.len().min(400) {
            let mut other = body.clone();
            other[at] ^= 0x81;
            let _ = game.read(other);
        }
    }

    #[test]
    fn numbers_that_no_game_writes_do_no_harm() {
        let mut game = game().with_players();
        let mut save = game.save();
        let keys = nvdata_resolve::LoadOrder::from_names(["Base.esm"]).unwrap();
        let keys = SessionKeys::new(&keys);
        let mut section = save.get::<QuestsSection>(&keys).unwrap().unwrap();
        let waits = |entry, depth| Waits {
            quest: keys.to_stable(of(LOOPS)).unwrap(),
            stage: 1,
            entry,
            acting: None,
            depth,
        };
        section.waiting = vec![waits(u32::MAX, 1), waits(0, u32::MAX), waits(7, 0)];
        let quest = keys.to_stable(of(QUEST)).unwrap();
        let shown = Objective {
            is_shown: true,
            is_completed: false,
            targets: Some(vec![0, 1, u32::MAX]),
        };
        let objectives = &mut section.quests.entry(quest).or_default().objectives;
        objectives.insert(3, shown);
        save.put::<QuestsSection>(&section, &keys).unwrap();
        game.load(&save, [0, 0]);
        let targets = &game.progress(QUEST).objectives[&3].targets;
        assert_eq!(*targets, Some(vec![0]), "it has one target");
        game.tick();
        // The first and the last have no such entry. The second sets its stage, which nobody has reached here, and the
        // script of that one is too deep to set it again.
        assert_eq!(game.purses(), [2, 2]);
        assert!(game.stores().get(WAITING).is_empty());
    }

    #[test]
    fn a_command_that_waits_is_written_and_read() {
        let quest = of(QUEST);
        let (objective, on, acting) = (3, true, Some(of(ANN)));
        let commands: [QuestCommand; 6] = [
            set_stage::Command {
                quest,
                stage: -7,
                acting,
            }
            .into(),
            mark_quest::Command {
                quest,
                mark: Mark::Failed,
                on,
            }
            .into(),
            mark_objective::Command {
                quest,
                objective,
                mark: ObjectiveMark::Completed,
                on,
            }
            .into(),
            mark_objective::Command {
                quest,
                objective,
                mark: ObjectiveMark::Shown,
                on: false,
            }
            .into(),
            player::Command {
                character: of(ANN),
                seat: Some(Seat::Peer(PeerId(9))),
            }
            .into(),
            player::Command {
                character: of(ANN),
                seat: None,
            }
            .into(),
        ];
        let mut game = game();
        for command in &commands {
            game.send_as(CommandSource::Lab, command.clone());
        }
        let mut next = self::game();
        next.load(&game.save(), [0, 0]);
        let waiting = |game: &Game| format!("{:?}", game.sim.core());
        assert_eq!(waiting(&next), waiting(&game));
    }
}
