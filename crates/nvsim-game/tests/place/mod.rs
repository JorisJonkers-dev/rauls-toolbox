// SPDX-License-Identifier: GPL-3.0-only

//! What the made-up places of these tests share: a game that is played with commands.

// Each file of tests is a program of its own and needs a part of this.
#![allow(dead_code)]

pub mod models;

use std::collections::BTreeMap;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_core::{
    Answer, CommandEnvelope, CommandSource, Grants, PeerId, Precision, SimSystem, Stores, Tick,
};
use nvsim_game::{Command, Event, NewGame, Setup, Simulation};
use nvsim_save::SaveFile;
use nvsim_script::FunctionTable;
use nvsim_testkit::records::players;
use nvsim_testkit::{Plugins, id, schema};
use nvsim_time::stores::clock::clock_in;
use nvsim_world::stores::positions::POSITIONS;

/// A game that is played with commands.
pub struct Played {
    pub game: Simulation,
    /// The number of the last command that was sent.
    pub seq: u64,
}

impl Played {
    /// The game of these plugins, which have no problem. The lab may do everything, and every player may play.
    pub fn start(plugins: &Plugins, functions: FunctionTable) -> Self {
        let game = simulation(plugins, functions, grants(), Vec::new());
        Self { game, seq: 0 }
    }

    /// A new game with the plugins of this one, for which none of them is read.
    pub fn again(&self) -> Self {
        let new = NewGame {
            plan_digest: [0; 32].into(),
            mods: Vec::new(),
            grants: grants(),
            systems: Vec::new(),
        };
        let game = Simulation::start_again(self.game.plugins(), new).unwrap();
        Self { game, seq: 0 }
    }

    /// Sends a command for the next tick.
    pub fn send(&mut self, source: CommandSource, command: impl Into<Command>) {
        self.seq += 1;
        let envelope = CommandEnvelope {
            source,
            seq: self.seq,
            tick: self.game.sim().next_tick(),
            command: command.into(),
        };
        self.game.sim_mut().queue(envelope).unwrap();
    }

    /// The lab sends a command, and a tick is made. Nothing is refused in it.
    pub fn lab(&mut self, command: impl Into<Command>) {
        self.send(CommandSource::Lab, command);
        assert_eq!(self.tick(), Vec::<String>::new());
    }

    /// Makes a tick, and says why commands were refused.
    pub fn tick(&mut self) -> Vec<String> {
        let mut refused = Vec::new();
        self.game.sim_mut().run(1, |step| {
            for said in &step.report.answers {
                if let Answer::Refused(refusal) = &said.answer {
                    refused.push(refusal.to_string());
                }
            }
        });
        refused
    }

    pub fn ticks(&mut self, count: u32) {
        for _ in 0..count {
            assert_eq!(self.tick(), Vec::<String>::new());
        }
    }

    pub fn now(&self) -> Tick {
        self.game.sim().world().tick()
    }

    pub fn stores(&self) -> &Stores {
        self.game.sim().world().stores()
    }

    /// The hour of the day.
    pub fn hour(&self) -> f32 {
        clock_in(self.stores()).now().hour()
    }

    /// The body of a player.
    pub fn body(&self, player: u16) -> Option<FormId> {
        body_of(self.stores().get(PLAYERS), PeerId(player))
    }

    /// Where the body of a player is.
    pub fn at(&self, player: u16) -> [f32; 3] {
        let position = self.stores().get(POSITIONS).get(self.body(player).unwrap());
        position.unwrap().xyz()
    }

    /// The game saved to bytes, loaded into a new one of the same plugins.
    pub fn loaded(&self, mut other: Self) -> Self {
        let bytes = self.game.save().unwrap().to_bytes().unwrap();
        other.game.load(SaveFile::read(&bytes).unwrap()).unwrap();
        other.seq = self.seq;
        other
    }

    /// The digest of every store by its name.
    pub fn digests(&self) -> BTreeMap<&'static str, Sha256> {
        let stores = self.stores();
        let of = |store| stores.digest_of(store, Precision::Exact).unwrap();
        let ids = stores.ids();
        ids.map(|store| (store.0, of(store))).collect()
    }
}

/// The lab may do everything, and every player may play.
fn grants() -> Grants {
    let players = players(1).into_iter().chain(players(4));
    let grants = Grants::new().with_everything(CommandSource::Lab);
    players.fold(grants, |grants, player| nvsim_game::plays(grants, &player))
}

/// The simulation of these plugins, which have no problem, with these systems beside those of the domains.
pub fn simulation(
    plugins: &Plugins,
    functions: FunctionTable,
    grants: Grants,
    systems: Vec<Box<dyn SimSystem<Event>>>,
) -> Simulation {
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [0; 32].into(),
        mods: Vec::new(),
        grants,
        systems,
    };
    let open = |plugin: &_| plugins.open(plugin);
    let (game, problems) = Simulation::start_with(functions, setup, open).unwrap();
    assert_eq!(problems, []);
    game
}

/// A form of the first plugin.
pub fn of(local: u32) -> FormId {
    id(0, local)
}
