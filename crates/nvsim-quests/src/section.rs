// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Start, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
    Upgrade,
};
use nvsim_script::quest_script;

use crate::Progress;
use crate::forms::quest::{Quest, quest};
use crate::stores::followed::FOLLOWED;
use crate::stores::players::{PLAYERS, Seat};
use crate::stores::progress::{QUESTS, is_running};
use crate::stores::scripts::{SCRIPTS, Scripts};
use crate::stores::waiting::{Due, HOME, WAITING, Waiting};

/// The section `quests`: how far every quest is that the game has met, what stages have started and nobody has done
/// yet, who plays, when the scripts of the quests run, and which quest each player follows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestsSection {
    quests: BTreeMap<StableKey, Progress>,
    /// In the order in which the stages were reached.
    waiting: Vec<Waits>,
    /// Nobody plays in what sleeps.
    players: BTreeMap<StableKey, Seat>,
    /// The delay in seconds that play set for the script of a quest.
    changed: BTreeMap<StableKey, f32>,
    /// The tick in which the script of a quest runs next.
    next: BTreeMap<StableKey, u64>,
    /// The quest that each player follows, under his character. One whose character or quest is gone sleeps, like a
    /// quest whose plugin is missing.
    followed: BTreeMap<StableKey, StableKey>,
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
        // When the scripts of the quests run, and the delay that play set for them. The quests that wait for their
        // first run are not kept: they follow from what runs, as after a load.
        if let Some(scripts) = stores.get(SCRIPTS).get(HOME) {
            for (quest, seconds) in &scripts.changed {
                section.changed.insert(stable(*quest)?, *seconds);
            }
            for (quest, at) in &scripts.next {
                section.next.insert(stable(*quest)?, *at);
            }
        }
        for (character, quest) in stores.get(FOLLOWED).iter() {
            section.followed.insert(stable(character)?, stable(*quest)?);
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
        // One whose character or quest is gone sleeps, and comes back when they are there again.
        self.followed.retain(|character, followed| {
            let body = keys.from_stable(character);
            let body = body.filter(|id| stores.forms().record_kind(*id).is_some());
            let (Some(body), Some(quest)) = (body, there(stores, followed)) else {
                return true;
            };
            let mut store = stores.get_mut(FOLLOWED).at(Tick(0), &Start::ORIGIN);
            store.insert(body, quest);
            false
        });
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
        // When the scripts of the quests run, and the delay that play set for them. The whole state is set, also when
        // it is empty: what the registers put in for a quest that runs from the start must not outlast a save that
        // says the quest does not run.
        let mut scripts = Scripts::default();
        self.changed.retain(|key, seconds| {
            let Some(id) = there(stores, key) else {
                return true;
            };
            scripts.changed.insert(id, *seconds);
            false
        });
        self.next.retain(|key, at| {
            let Some(id) = there(stores, key) else {
                return true;
            };
            scripts.next.insert(id, *at);
            false
        });
        // The due quests index the next runs again.
        scripts.due = scripts.next.iter().map(|(id, at)| (*at, *id)).collect();
        // A quest that runs and has a script but no run scheduled begins its delay now. That is every one of them in
        // a save from before the runs were kept, and one that began running after the last tick of the system.
        let forms = stores.forms();
        let quests = stores.get(QUESTS);
        let starts: BTreeSet<FormId> = forms
            .ids_of::<Quest>()
            .filter(|id| {
                is_running(quests, forms, *id)
                    && !scripts.next.contains_key(id)
                    && quest_script(forms, *id).is_some()
            })
            .collect();
        scripts.starts = starts;
        let mut store = stores.get_mut(SCRIPTS).at(Tick(0), &Start::ORIGIN);
        if scripts == Scripts::default() {
            store.remove(HOME);
        } else {
            store.insert(HOME, scripts);
        }
        self
    }
}

/// Version 1 has three lists. An item of the first is a quest, its marks as `u8`, the list of the stages that it reached
/// as `i32`, and the list of its objectives: the number as `i32`, whether it is shown and completed, whether its targets
/// are known, and the list of their places as `u32`. An item of the second is a stage that waits: the quest, the stage as
/// `i32`, the next entry as `u32`, whether a player acts and who, and the depth as `u32`. An item of the third is a
/// character, and whether he is a peer with which number. Version 2 adds three lists behind them: the delays that play
/// set for the scripts of the quests, each the quest and the seconds as `f32`; the next runs of those scripts, each the
/// quest and the tick as `u64`; and the quest that each player follows, each a character and a quest as two forms.
impl SaveSection for QuestsSection {
    type State = Self;
    const ID: SectionId = SectionId::new("quests");
    const VERSION: u32 = 2;
    const UPGRADES: &'static [Upgrade] = &[with_quest_scripts_and_a_followed_quest];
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
        })?;
        out.list(&state.changed, |out, (quest, seconds)| {
            out.form(quest)?;
            out.f32(*seconds);
            Ok(())
        })?;
        out.list(&state.next, |out, (quest, at)| {
            out.form(quest)?;
            out.u64(*at);
            Ok(())
        })?;
        out.list(&state.followed, |out, (character, quest)| {
            out.form(character)?;
            out.form(quest)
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
        let mut seen = BTreeSet::new();
        section.changed = input
            .list(|input| {
                let quest = input.form()?;
                let seconds = input.f32()?;
                if !seconds.is_finite() {
                    return Err(input.wrong("a delay is not a number"));
                }
                if !seen.insert(quest.clone()) {
                    return Err(input.wrong(format!("the quest {quest} is there twice")));
                }
                Ok((quest, seconds))
            })?
            .into_iter()
            .collect();
        let mut seen = BTreeSet::new();
        section.next = input
            .list(|input| {
                let quest = input.form()?;
                let at = input.u64()?;
                if !seen.insert(quest.clone()) {
                    return Err(input.wrong(format!("the quest {quest} is there twice")));
                }
                Ok((quest, at))
            })?
            .into_iter()
            .collect();
        input.list(|input| {
            let character = input.form()?;
            let quest = input.form()?;
            if section.followed.contains_key(&character) {
                return Err(input.wrong(format!("{character} follows twice")));
            }
            section.followed.insert(character, quest);
            Ok(())
        })?;
        Ok(section)
    }
}

/// From version 1 to 2. Until then a save did not keep the delay that play set for the script of a quest, nor when
/// its runs fall, nor which quest a player follows.
fn with_quest_scripts_and_a_followed_quest(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    // The three lists of version 1, byte for byte.
    input.list_into(out, |input, out| {
        out.form(&input.form()?)?;
        copy_progress(input, out)
    })?;
    input.list_into(out, |input, out| {
        out.form(&input.form()?)?;
        out.i32(input.i32()?);
        out.u32(input.u32()?);
        let is_named = input.bool()?;
        out.bool(is_named);
        if is_named {
            out.form(&input.form()?)?;
        }
        out.u32(input.u32()?);
        Ok(())
    })?;
    input.list_into(out, |input, out| {
        out.form(&input.form()?)?;
        copy_seat(input, out)
    })?;
    // New in version 2: the delays that play set, the next runs, and the followed quests. All three are empty.
    out.list([(); 0], |_, ()| Ok(()))?;
    out.list([(); 0], |_, ()| Ok(()))?;
    out.list([(); 0], |_, ()| Ok(()))
}

/// Copies the progress of a quest as version 1 wrote it: the marks as `u8`, the reached stages as `i32`, and the
/// objectives with their two marks and their targets.
fn copy_progress(input: &mut SectionReader<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
    out.u8(input.u8()?);
    input.list_into(out, |input, out| {
        out.i32(input.i32()?);
        Ok(())
    })?;
    input.list_into(out, |input, out| {
        out.i32(input.i32()?);
        out.bool(input.bool()?);
        out.bool(input.bool()?);
        out.bool(input.bool()?);
        input.list_into(out, |input, out| {
            out.u32(input.u32()?);
            Ok(())
        })
    })
}

/// Copies a seat as version 1 wrote it: whether it is a peer, and then his number as `u16`.
fn copy_seat(input: &mut SectionReader<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
    let is_peer = input.bool()?;
    out.bool(is_peer);
    if is_peer {
        out.u16(input.u16()?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{follow, mark_objective, mark_quest, player, set_stage};
    use crate::stores::scripts::{schedule, set_delay, with_scripts};
    use crate::testing::{ANN, Act, Acts, BOB, ByHand, Game, bare, entry, of, stage, target};
    use crate::{Mark, Objective, ObjectiveMark, QuestCommand, QuestEvent};
    use nvsim_core::{Change, CommandSource, EventLog, EventSeq, Origin, PeerId, SystemId};
    use nvsim_save::Section;
    use nvsim_script::vm::rules::GAME_MODE;
    use nvsim_testkit::script::{Script, count};

    const QUEST: u32 = 0x10;
    const LOOPS: u32 = 0x11;
    const SCRIPT: u32 = 0x20;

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
    fn two_players_follow_their_own_quest_and_a_save_keeps_it() {
        let mut game = game().with_players();
        let follows = |character, quest| follow::Command {
            character: of(character),
            quest: Some(of(quest)),
        };
        game.send_as(CommandSource::Peer(PeerId(1)), follows(ANN, QUEST));
        game.send_as(CommandSource::Peer(PeerId(2)), follows(BOB, LOOPS));
        game.tick();
        let followed = game.stores().get(FOLLOWED);
        assert_eq!(followed.get(of(ANN)), Some(&of(QUEST)));
        assert_eq!(followed.get(of(BOB)), Some(&of(LOOPS)));

        let mut next = self::game().with_players();
        next.load(&game.save(), game.purses());
        let followed = next.stores().get(FOLLOWED);
        assert_eq!(followed.get(of(ANN)), Some(&of(QUEST)));
        assert_eq!(followed.get(of(BOB)), Some(&of(LOOPS)));
        assert_eq!(next.hash(), game.hash());
    }

    #[test]
    fn a_followed_quest_of_a_plugin_that_is_missing_sleeps() {
        let players = [ANN, BOB].map(|local| bare(*b"ACHR", local));
        let own = [entry(
            stage(bare(*b"QUST", 0x0100_0020).sub(b"DATA", &[1, 0]), 1),
            0,
        )];
        let with = [
            ("Base.esm", &[][..], &players[..]),
            ("Mod.esp", &["Base.esm"], &own),
        ];
        let mut game = Game::from(&with, ByHand::default()).with_players();
        let quest = nvsim_testkit::id(1, 0x20);
        game.does(follow::Command {
            character: of(ANN),
            quest: Some(quest),
        })
        .unwrap();

        let mut without = Game::from(&with[..1], ByHand::default()).with_players();
        without.load(&game.save(), [0, 0]);
        assert!(without.stores().get(FOLLOWED).is_empty());
        assert_eq!(without.asleep().followed.len(), 1);

        // When the plugin is there again, he follows it again.
        let mut back = Game::from(&with, ByHand::default()).with_players();
        back.load(&without.save(), [0, 0]);
        assert_eq!(back.stores().get(FOLLOWED).get(of(ANN)), Some(&quest));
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
        let commands: [QuestCommand; 8] = [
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
            follow::Command {
                character: of(ANN),
                quest: Some(quest),
            }
            .into(),
            follow::Command {
                character: of(ANN),
                quest: None,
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

    /// A game with one quest that names a script, and the script with the block `GameMode`. `flags` are the flags of the
    /// record of the quest, and `delay` its delay in seconds.
    fn scripted(flags: u8, delay: f32) -> Game {
        let script = Script::new()
            .int("n")
            .block(GAME_MODE, [count("n")])
            .record(SCRIPT);
        let data: Vec<u8> = [flags, 0, 0, 0]
            .into_iter()
            .chain(delay.to_le_bytes())
            .collect();
        let quest = bare(*b"QUST", QUEST)
            .sub(b"SCRI", &SCRIPT.to_le_bytes())
            .sub(b"DATA", &data);
        Game::of(&[script, quest])
    }

    /// What the scripts of the quests keep in the stores of this game.
    fn kept(game: &Game) -> Scripts {
        game.stores()
            .get(SCRIPTS)
            .get(HOME)
            .cloned()
            .unwrap_or_default()
    }

    #[test]
    fn the_runs_and_the_delay_that_play_set_are_written_and_read() {
        let game = scripted(0, 1.0);
        let mut stores = game.first_stores();
        let quest = of(QUEST);
        // Play sets a delay, and a run is scheduled, as the system schedules it.
        {
            let mut events: EventLog<QuestEvent> = EventLog::new(4, EventSeq(0));
            let origin = Origin::System(SystemId("test"));
            let mut change = Change::new(&mut stores, &mut events, Tick(7), origin);
            set_delay(&mut change, quest, 2.5).unwrap();
            with_scripts(&mut change, |scripts| schedule(scripts, quest, 70));
        }
        let keys = game.keys();
        let section = QuestsSection::of(&stores, &keys, QuestsSection::default()).unwrap();
        assert_eq!(section.changed.len(), 1);
        assert_eq!(section.next.len(), 1);
        // Written and read back from the bytes, and restored into a new game, everything is back.
        let mut save = game.save();
        save.put::<QuestsSection>(&section, &keys).unwrap();
        let mut next = scripted(0, 1.0);
        next.load(&save, [0, 0]);
        let kept = kept(&next);
        assert_eq!(kept.changed.get(&quest), Some(&2.5));
        assert_eq!(kept.next.get(&quest), Some(&70));
        // The due quests index the next runs again, and no first run waits for a quest that does not run.
        assert_eq!(kept.due, [(70, quest)].into());
        assert!(kept.starts.is_empty());
    }

    #[test]
    fn a_save_from_before_the_runs_were_kept_loads() {
        // The quest runs from the start, which is bit 0 of the flags, and names a script.
        let mut game = scripted(1, 1.0);
        let mut save = game.save();
        let body = save.section(&QuestsSection::ID).unwrap().body().to_vec();
        // Version 2 with three empty lists behind the three of version 1 is version 1 itself.
        let (body, tail) = body.split_at(body.len() - 12);
        assert_eq!(tail, &[0; 12]);
        save.insert(Section::new(QuestsSection::ID, 1, body.to_vec()));
        game.load(&save, [0, 0]);
        // The quest runs, and its first run waits, as it did before the save.
        assert!(game.has(QUEST, Mark::Running));
        let kept = kept(&game);
        assert_eq!(kept.starts, [of(QUEST)].into());
        assert!(kept.changed.is_empty());
        assert!(kept.next.is_empty());
        assert!(kept.due.is_empty());
    }

    /// Version 1 had no list of the followed quests.
    #[test]
    fn a_save_from_before_a_followed_quest_loads() {
        let mut game = game().with_players();
        game.sets(1, QUEST, 1);
        game.tick();
        // A stage that a script sets waits and says who acts, so that the upgrade copies a waiting list that is not
        // empty. The lab sends it, because a player acts himself and his name would not be written.
        game.does(set_stage::Command {
            quest: of(LOOPS),
            stage: 1,
            acting: Some(of(ANN)),
        })
        .unwrap();
        let waiting = game.stores().get(WAITING).get(HOME).unwrap();
        assert!(waiting.stages.iter().any(|due| due.acting == Some(of(ANN))));
        let mut save = game.save();
        let body = save.section(&QuestsSection::ID).unwrap().body().to_vec();
        // Version 2 ends with three lists that are empty here: the delays, the next runs and the followed quests.
        let (before, tail) = body.split_at(body.len() - 12);
        assert_eq!(tail, [0; 12]);
        save.insert(Section::new(QuestsSection::ID, 1, before.to_vec()));
        let mut next = self::game().with_players();
        next.load(&save, game.purses());
        assert_eq!(next.hash(), game.hash());
        // Written again as version 2, byte for byte.
        let again = next.save();
        assert_eq!(again.section(&QuestsSection::ID).unwrap().body(), body);
    }

    #[test]
    fn a_quest_that_was_stopped_before_the_save_waits_for_no_run() {
        // The quest runs from the start, which is bit 0 of the flags, and names a script.
        let mut game = scripted(1, 1.0);
        assert_eq!(kept(&game).starts, [of(QUEST)].into());
        // It is stopped before the save, and nothing else is kept.
        game.does(mark_quest::Command {
            quest: of(QUEST),
            mark: Mark::Running,
            on: false,
        })
        .unwrap();
        assert_eq!(kept(&game), Scripts::default());
        // Saved and loaded, the registers put the quest in again, and the restore takes it out: nothing is kept, so
        // the loaded game hashes like the one that went on.
        let mut next = scripted(1, 1.0);
        next.load(&game.save(), [0, 0]);
        assert!(!next.has(QUEST, Mark::Running));
        assert_eq!(kept(&next), Scripts::default());
        assert_eq!(next.hash(), game.hash());
    }
}
