// SPDX-License-Identifier: GPL-3.0-only

//! A game that a seed decides.

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvdata_testkit::rng::Rng;
use nvsim_core::{CommandEnvelope, CommandSource, ModId, PeerId, Precision, SimSystem, Tick};
use nvsim_game::{Command, Event, Setup, Simulation};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

use crate::{Plugins, id, placed, schema};

/// A game from a seed: its plugins, and every command that is sent to it.
///
/// The same seed gives the same game on every machine. All numbers in it are exact in a float.
#[derive(Debug)]
pub struct Replay {
    plugins: Plugins,
    mods: Vec<ModId>,
    /// The commands in the order in which they are sent, each with the last tick that was made before it.
    sent: Vec<(Tick, CommandEnvelope<Command>)>,
}

impl Replay {
    /// For how many ticks commands are sent.
    pub const TICKS: u32 = 40;

    /// The game of this seed.
    ///
    /// Two plugins place references, and the second one also moves some of the first. Players, mods and tools move
    /// them about. Some commands wait for a few ticks, and some ask for what cannot be done.
    #[must_use]
    pub fn from_seed(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let base = 1 + rng.below(12);
        let more = 1 + rng.below(6);
        let mut records = |ids: &mut dyn Iterator<Item = u32>| -> Vec<RecordSpec> {
            ids.map(|id| placed(id, 1 + rng.below(8), place(&mut rng)))
                .collect()
        };
        let first = records(&mut (0..base).map(|at| 0x10 + at));
        let again = (0..base).step_by(3).map(|at| 0x10 + at);
        let second = records(&mut again.chain((0..more).map(|at| 0x0100_0010 + at)));
        let plugins = Plugins::new(&[
            ("Base.esm", &[], &first),
            ("Mod.esp", &["Base.esm"], &second),
        ]);
        let references: Vec<FormId> = (0..base)
            .map(|at| id(0, 0x10 + at))
            .chain((0..more).map(|at| id(1, 0x10 + at)))
            .collect();

        let mods: Vec<ModId> = ["lamps", "doors"].map(mod_id).into();
        let sources = [
            CommandSource::Input,
            CommandSource::Peer(PeerId(1)),
            CommandSource::Peer(PeerId(2)),
            CommandSource::CodeMod(mod_id("doors")),
            CommandSource::DllHost(mod_id("lamps")),
            CommandSource::Console,
            CommandSource::Lab,
            CommandSource::Editor,
        ];
        let mut taken = [0_u64; 8];
        let mut sent = Vec::new();
        for now in 0..u64::from(Self::TICKS) {
            for _ in 0..rng.below(5) {
                let from = pick(&mut rng, sources.len());
                taken[from] += 1;
                let envelope = CommandEnvelope {
                    source: sources[from].clone(),
                    seq: taken[from],
                    tick: Tick(now + 1 + u64::from(rng.below(4))),
                    command: command(&mut rng, &references),
                };
                sent.push((Tick(now), envelope));
            }
        }
        Self {
            plugins,
            mods,
            sent,
        }
    }

    /// The same game, in which the commands of a moment arrive in another order. Those of one source stay in theirs.
    #[must_use]
    pub fn arriving_otherwise(mut self) -> Self {
        self.sent.sort_by(|(a_now, a), (b_now, b)| {
            (a_now, &b.source, a.seq).cmp(&(b_now, &a.source, b.seq))
        });
        self
    }

    /// The simulation of this game before its first tick, with these systems beside those of the domains.
    ///
    /// # Panics
    ///
    /// Panics when the simulation does not start.
    #[must_use]
    pub fn start(&self, systems: Vec<Box<dyn SimSystem<Event>>>) -> Simulation {
        let setup = Setup {
            order: self.plugins.order().clone(),
            records: self.plugins.records(),
            schema: schema(),
            plan_digest: [0; 32].into(),
            mods: self.mods.clone(),
            systems,
        };
        let started = Simulation::start(setup, |plugin| self.plugins.open(plugin));
        let (simulation, problems) = started.expect("the simulation starts");
        assert_eq!(problems, [], "every record gives a form");
        simulation
    }

    /// Goes on with this simulation of the game from the tick where it is: sends the commands of each moment, makes the
    /// tick, and gives the hash after it.
    ///
    /// # Panics
    ///
    /// Panics when a command is not taken, which is so when the simulation is not one of this game.
    pub fn run(&self, simulation: &mut Simulation, ticks: u32) -> Vec<Sha256> {
        let sim = simulation.sim_mut();
        let mut hashes = Vec::new();
        for _ in 0..ticks {
            let now = sim.world().tick();
            for (_, envelope) in self.sent.iter().filter(|(at, _)| *at == now) {
                let taken = sim.queue(envelope.clone());
                taken.expect("a command of this moment");
            }
            sim.run(1, |stepped| {
                hashes.push(stepped.world.hash(Precision::Exact));
            });
        }
        hashes
    }
}

fn mod_id(name: &str) -> ModId {
    name.parse().expect("the id of a mod")
}

fn pick(rng: &mut Rng, of: usize) -> usize {
    let of = u32::try_from(of).expect("a short list");
    rng.below(of) as usize
}

/// A place in steps of a 16th, which a float holds exactly.
fn place(rng: &mut Rng) -> [f32; 3] {
    [(); 3].map(|()| {
        let steps = u16::try_from(rng.below(1 << 16)).expect("16 bits");
        f32::from(steps) / 16.0 - 2048.0
    })
}

/// Moves a reference, or asks for what cannot be done: one that is not there, or a place that is none.
fn command(rng: &mut Rng, references: &[FormId]) -> Command {
    let mut to = place(rng);
    let mut reference = references[pick(rng, references.len())];
    match rng.below(12) {
        0 => reference = id(0, 0x99),
        1 => reference = id(7, 0x10),
        2 => to[1] = f32::INFINITY,
        _ => {}
    }
    WorldCommand::from(move_::Command { reference, to }).into()
}
