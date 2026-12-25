// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share.

use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{CommandEnvelope, CommandSource, Grants};
use nvsim_testkit::{Plugins, cell, id, object, placed, schema};
use nvsim_world::commands::{move_, place};
use nvsim_world::{Space, WorldCommand};

use crate::{Command, Setup, Simulation};

/// What these plugins start.
pub fn setup(plugins: &Plugins) -> Setup<'_> {
    Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    }
}

/// One plugin with the references 10 and 11.
pub fn two_places() -> Plugins {
    let records = [placed(0x10, 7, [1.0; 3]), placed(0x11, 8, [2.0; 3])];
    Plugins::new(&[("Base.esm", &[], &records)])
}

/// One plugin with the object 7, a reference to it, and a [`room`].
pub fn one_object() -> Plugins {
    let records = [object(7), placed(0x10, 7, [1.0; 3]), room()];
    Plugins::new(&[("Base.esm", &[], &records)])
}

/// The simulation of these plugins, which have no problem.
pub fn simulation(plugins: &Plugins) -> Simulation {
    let started = Simulation::start(setup(plugins), |plugin| plugins.open(plugin));
    let (simulation, problems) = started.unwrap();
    assert_eq!(problems, []);
    simulation
}

/// A command that moves a reference.
pub fn moved(reference: FormId, to: [f32; 3]) -> Command {
    WorldCommand::from(move_::Command { reference, to }).into()
}

const ROOM: u32 = 0x80;

/// The cell in which [`made`] places a reference. The first plugin has to have it.
pub fn room() -> RecordSpec {
    cell(ROOM, None)
}

/// A command that places a reference in the [`room`].
pub fn made(base: FormId, at: [f32; 3]) -> Command {
    let space = Space::Inside(id(0, ROOM));
    WorldCommand::from(place::Command { base, space, at }).into()
}

/// Commands of the lab.
pub mod lab {
    use super::{Command, CommandEnvelope, CommandSource, Simulation};

    pub use super::{made, moved};

    /// Sends a command for the next tick.
    pub fn send(game: &mut Simulation, seq: u64, command: Command) {
        let envelope = CommandEnvelope {
            source: CommandSource::Lab,
            seq,
            tick: game.sim().next_tick(),
            command,
        };
        game.sim_mut().queue(envelope).unwrap();
    }
}
