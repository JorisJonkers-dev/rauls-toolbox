// SPDX-License-Identifier: GPL-3.0-only

//! The world at rest: P21 in `docs/design/README.md`.
//!
//! While somebody talks to the players, or while a player who is alone has the pause menu open, the ticks go on and
//! nothing of the world happens in them. This is the one question about it. [`Phase::rests`](crate::parts::Phase::rests)
//! says who obeys it.

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Refusal};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_quests::stores::players::PLAYERS;
use nvsim_time::stores::pause::{PAUSE, is_paused};

use crate::Event;
use crate::reads::Reads;

/// Whether the world rests. It follows from the state, so a save and a machine that joins have it too, and it counts from
/// the moment in a tick in which it begins.
///
/// A pause counts only while nobody else plays: with others the menu is open and the time goes on. So it is no fault
/// when somebody joins a game that is paused.
pub fn rests(now: &impl Reads) -> bool {
    let is_alone = now.store(PLAYERS).len() <= 1;
    nvsim_dialogue::rests(now.store(TALKS)) || is_alone && is_paused(now.store(PAUSE))
}

/// Why nobody uses this now: nothing of the world happens while it rests.
pub fn refusal(change: &Change<'_, Event>, thing: FormId) -> Option<Refusal> {
    let reason = if change.read(TALKS).get(thing).is_some() {
        format!("{thing} talks already")
    } else if rests(change) {
        "nobody uses anything while the world stands still".to_owned()
    } else {
        return None;
    };
    Some(Refusal::Impossible { reason })
}

/// Adds what [`rests`] reads.
pub fn reads(access: Access) -> Access {
    access.reads(TALKS).reads(PLAYERS).reads(PAUSE)
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_actors::commands::{join, leave};
    use nvsim_actors::{ActorCommand, CharacterId};
    use nvsim_core::{PeerId, SimSystem, SystemId};
    use nvsim_items::ItemCommand;
    use nvsim_items::commands::look;
    use nvsim_items::stores::held::HELD;
    use nvsim_testkit::{Plugins, id};
    use nvsim_time::TimeCommand;
    use nvsim_time::commands::expire;
    use nvsim_time::stores::cells::CELLS;
    use nvsim_time::stores::pause::pause;
    use nvsim_world::Space;
    use nvsim_world::stores::positions::POSITIONS;

    use super::*;
    use crate::parts::Phase;
    use crate::testing::{lab, room, setup};
    use crate::{Command, Parts, Simulation};

    /// Opens the menu in the tick in which a cell is reset, as a script does that begins a conversation then.
    struct Interrupts;

    impl SimSystem<Event> for Interrupts {
        fn id(&self) -> SystemId {
            SystemId("test.interrupts")
        }

        fn access(&self) -> Access {
            Access::new().reads(CELLS).writes(PAUSE)
        }

        fn run(&self, change: &mut Change<'_, Event>) {
            let now = change.tick();
            let mut cells = change.read(CELLS).iter();
            let is_reset = cells.any(|(_, cell)| cell.reset_in == Some(now));
            drop(cells);
            if is_reset {
                pause(change, true);
            }
        }
    }

    #[test]
    fn what_a_tick_has_reset_is_filled_again_when_the_rest_begins_in_that_tick() {
        const CHEST: u32 = 8;
        const PERSON: u32 = 9;
        let records = [
            // The mark that its things come again.
            RecordSpec::new(b"CONT", CHEST).sub(b"DATA", &[2, 0, 0, 0, 0]),
            RecordSpec::new(b"NPC_", PERSON),
            room(),
        ];
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let mut parts = Parts::of_every_domain();
        parts.systems.push((Phase::Scripts, Box::new(Interrupts)));
        let started = Simulation::of(parts, setup(&plugins), |plugin| plugins.open(plugin));
        let mut game = started.unwrap().0;
        let mut seq = 0;
        let mut does = |game: &mut Simulation, command: Command| {
            seq += 1;
            lab::send(game, seq, command);
            game.sim_mut().run(1, |_| ());
        };
        let at = [1.0; 3];
        does(&mut game, lab::made(id(0, CHEST), at));
        let positions = game.sim().world().stores().get(POSITIONS);
        let (chest, _) = positions.iter().next().unwrap();
        let cell = id(0, 0x80);
        let joins = || {
            let command = join::Command {
                player: PeerId(0),
                character: CharacterId(1),
                base: id(0, PERSON),
                space: Space::Inside(cell),
                at,
                around: 0,
            };
            ActorCommand::from(command).into()
        };
        does(&mut game, joins());
        let looks = look::Command { holder: chest };
        does(&mut game, ItemCommand::from(looks).into());
        let leaves = leave::Command { player: PeerId(0) };
        does(&mut game, ActorCommand::from(leaves).into());
        let expires = expire::Command { cell };
        does(&mut game, TimeCommand::from(expires).into());
        let is_known = |game: &Simulation| {
            let held = game.sim().world().stores().get(HELD);
            held.get(chest).is_some()
        };
        assert!(is_known(&game));
        does(&mut game, joins());
        assert!(is_paused(game.sim().world().stores().get(PAUSE)));
        assert!(!is_known(&game));
    }
}
