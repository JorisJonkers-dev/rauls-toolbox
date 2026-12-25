// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of a whole tick: `cargo bench -p nvsim-game --bench tick`.
//!
//! Five cells of land lie side by side, with 400 things in each and a script on every twentieth. Everybody comes in as a
//! player and runs in a circle, because nobody else has a body that moves yet. The crates of the domains measure their own parts. Not run in CI
//! (docs/testing.md); the numbers in the README come from here.

use std::time::{Duration, Instant};

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::steer;
use nvsim_actors::{ActorCommand, Walk};
use nvsim_core::{Answer, CommandEnvelope, CommandSource, Grants, PeerId};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::records::{ground, healthy, joins, world};
use nvsim_testkit::script::{Script, a_global, global, num, op, scripted, set_global};
use nvsim_testkit::{Plugins, placed, schema};

const TICKS: usize = 1000;
const THINGS: u16 = 400;
const TURNS: u32 = 0x31;
const PERSON: u32 = 0x50;

fn plugins() -> Plugins {
    let one_more = set_global(TURNS, [global(TURNS), num("1"), op("+")]);
    let mut others = GroupSpec::top(b"MISC");
    for record in [
        a_global(0x30, b'f', 8.0).sub(b"EDID", b"GameHour\0"),
        a_global(TURNS, b'f', 0.0),
        Script::new().block(GAME_MODE, [one_more]).record(0x20),
        scripted(7, 0x20),
        RecordSpec::new(b"MISC", 8),
        healthy(RecordSpec::new(b"NPC_", PERSON), 100),
    ] {
        others = others.record(record);
    }
    let field = |cell: u16| {
        let thing = |number: u16| {
            let x = f32::from(cell) * 4096.0 + f32::from(number % 20) * 200.0 + 50.0;
            let y = f32::from(number / 20) * 200.0 + 50.0;
            let base = if number.is_multiple_of(20) { 7 } else { 8 };
            let local = 0x2000 + u32::from(cell) * 0x200 + u32::from(number);
            placed(local, base, [x, y, ground([x, y, 0.0])])
        };
        (0..THINGS).map(thing).collect()
    };
    let file = PluginFile::new()
        .group(others)
        .group(world((0..5).map(field)));
    Plugins::from_files(&[("Base.esm", file)])
}

struct Game {
    simulation: Simulation,
    sent: u64,
}

impl Game {
    fn start() -> Self {
        let plugins = plugins();
        let grants = Grants::new().with_everything(CommandSource::Lab);
        let players = (0..50).map(|player| CommandSource::Peer(PeerId(player)));
        let grants = players.fold(grants, |grants, player| nvsim_game::plays(grants, &player));
        let setup = Setup {
            order: plugins.order().clone(),
            records: plugins.records(),
            schema: schema(),
            plan_digest: [0; 32].into(),
            mods: Vec::new(),
            grants,
            systems: Vec::new(),
        };
        let started = Simulation::start(setup, |plugin| plugins.open(plugin));
        let (simulation, problems) = started.expect("the plugins are generated");
        assert_eq!(problems.len(), 0, "{problems:?}");
        let sent = 0;
        Self { simulation, sent }
    }

    fn send(&mut self, source: CommandSource, command: ActorCommand) {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source,
            seq: self.sent,
            tick: self.simulation.sim().next_tick(),
            command: Command::from(command),
        };
        let queued = self.simulation.sim_mut().queue(envelope);
        queued.expect("the number is a new one");
    }

    fn tick(&mut self) -> Duration {
        let start = Instant::now();
        self.simulation.sim_mut().run(1, |step| {
            for said in &step.report.answers {
                assert!(matches!(said.answer, Answer::Applied { .. }), "{said:?}");
            }
        });
        start.elapsed()
    }
}

/// Everybody comes in, and then runs in circles or stands there.
fn measure(what: &str, bodies: u16, runs: bool) {
    let mut game = Game::start();
    for player in 0..bodies {
        let (x, y) = (f32::from(player % 10), f32::from(player / 10));
        let at = [8192.0 + x * 300.0, 600.0 + y * 300.0, 0.0];
        let at = [at[0], at[1], ground(at)];
        game.send(CommandSource::Lab, joins(player, PERSON, at));
    }
    game.tick();
    let mut times: Vec<_> = (0..TICKS)
        .map(|tick| {
            // A wish holds for longer than ten ticks, so the players send it as often as a client does.
            for player in (0..bodies).filter(|_| runs && tick % 10 == 0) {
                let turn = u16::try_from(tick / 10 % 64).expect("below 64") << 10;
                let command = steer::Command {
                    walk: Walk {
                        direction: 0,
                        share: 255,
                    },
                    around: turn,
                    up: 0,
                    jump: tick % 100 == 0,
                };
                let source = CommandSource::Peer(PeerId(player));
                game.send(source, command.into());
            }
            game.tick()
        })
        .collect();
    times.sort();
    let millis = |place: usize| times[place].as_secs_f64() * 1e3;
    let (middle, most) = (millis(TICKS / 2), millis(TICKS * 99 / 100));
    println!("{what:<24} {middle:>7.3} ms in the middle, {most:>7.3} ms for 99 of 100");
}

fn main() {
    measure("nobody plays", 0, false);
    measure("1 body stands", 1, false);
    measure("50 bodies stand", 50, false);
    measure("1 body runs", 1, true);
    measure("4 bodies run", 4, true);
    measure("50 bodies run", 50, true);
}
