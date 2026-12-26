// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of a whole tick: `cargo bench -p nvsim-game --bench tick`.
//!
//! Five cells of land lie side by side, with 400 things in each, a script on every twentieth, and 49 posts that hold. The
//! players run in a circle. The people of the plugin wander about in one cell, over ground that leaves out the posts. The
//! crates of the domains measure their own parts. Not run in CI (docs/testing.md); the numbers in the README come from here.

#[path = "../../nvsim-ai/tests/made/mod.rs"]
mod made;
#[path = "../tests/place/models.rs"]
mod models;

use std::time::{Duration, Instant};

use made::Drawn;
use made::people::{TaskSpec, WANDER, person};
use models::{STATIC, blocks, file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::steer;
use nvsim_actors::{ActorCommand, Walk};
use nvsim_core::{Answer, CommandEnvelope, CommandSource, Grants, PeerId};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::records::{FIELDS, ground, healthy, joins, world};
use nvsim_testkit::script::{Script, a_global, global, num, op, scripted, set_global};
use nvsim_testkit::{Plugins, placed, schema};

const TICKS: usize = 1000;
const THINGS: u16 = 400;
const TURNS: u32 = 0x31;
const PERSON: u32 = 0x50;
/// The object of a post, which has a model.
const POST: u32 = 9;
/// The object of everybody who wanders, and the task.
const WANDERER: u32 = 0x51;
const TASK: u32 = 0x52;
/// The cell in which everybody is.
const HERE: u16 = 2;
/// Somebody in every cell is this far from the next one, and so is every thing.
const STEP: f32 = 200.0;

/// The ground of the cell in which everybody is, without the squares in which a post stands.
fn floor() -> RecordSpec {
    let is_free = |place: u16| if place.is_multiple_of(3) { '#' } else { '.' };
    let open = "....................".to_owned();
    let with_posts: String = (0..20).map(is_free).collect();
    // The first line is the row in the north, and the last one that in the south, which has posts.
    let rows = (0..20_u16).rev();
    let rows: Vec<_> = rows
        .map(|row| {
            if row.is_multiple_of(3) {
                &with_posts
            } else {
                &open
            }
        })
        .map(String::as_str)
        .collect();
    let west = f32::from(HERE) * 4096.0;
    let along = |place: usize| f32::from(u16::try_from(place).expect("at most 20")) * STEP;
    let height = |column: usize, row: usize| ground([west + along(column), along(row), 0.0]);
    let floor = Drawn::hills(&rows, STEP, [west, 0.0, 0.0], height);
    floor.record(0x9000, FIELDS + u32::from(HERE))
}

/// Somebody who wanders about.
fn wanderer(number: u16) -> RecordSpec {
    let x = f32::from(HERE) * 4096.0 + f32::from(number % 10) * 2.0 * STEP + 300.0;
    let y = f32::from(number / 10) * 3.0 * STEP + 300.0;
    let base = WANDERER;
    let mut person = placed(
        0x9100 + u32::from(number),
        base,
        [x, y, ground([x, y, 0.0])],
    );
    person.sig = *b"ACHR";
    person
}

/// The plugin, with so many people who wander.
fn plugins(people: u16) -> Plugins {
    let one_more = set_global(TURNS, [global(TURNS), num("1"), op("+")]);
    let mut others = GroupSpec::top(b"MISC");
    for record in [
        a_global(0x30, b'f', 8.0).sub(b"EDID", b"GameHour\0"),
        a_global(TURNS, b'f', 0.0),
        Script::new().block(GAME_MODE, [one_more]).record(0x20),
        scripted(7, 0x20),
        RecordSpec::new(b"MISC", 8),
        healthy(RecordSpec::new(b"NPC_", PERSON), 100),
        RecordSpec::new(b"STAT", POST).sub(b"MODL", b"post.nif\0"),
        TaskSpec::new(WANDER, (2, 0, 1500)).record(TASK),
        healthy(person(WANDERER, &[TASK]), 100),
    ] {
        others = others.record(record);
    }
    let field = |cell: u16| {
        let thing = |number: u16| {
            let (column, row) = (number % 20, number / 20);
            let x = f32::from(cell) * 4096.0 + f32::from(column) * STEP + 100.0;
            let y = f32::from(row) * STEP + 100.0;
            let base = match number {
                _ if number.is_multiple_of(20) => 7,
                _ if column.is_multiple_of(3) && row.is_multiple_of(3) => POST,
                _ => 8,
            };
            let local = 0x2000 + u32::from(cell) * 0x200 + u32::from(number);
            placed(local, base, [x, y, ground([x, y, 0.0])])
        };
        let things = (0..THINGS).map(thing);
        if cell == HERE {
            let people = (0..people).map(wanderer);
            things.chain([floor()]).chain(people).collect()
        } else {
            things.collect()
        }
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
    fn start(people: u16) -> Self {
        let plugins = plugins(people);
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
        let post = file(
            &blocks(&[([-10.0, -10.0, 0.0], [10.0, 10.0, 120.0])], STATIC),
            None,
        );
        Self {
            simulation: simulation.with_models(move |_| Ok(post.clone())),
            sent: 0,
        }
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

/// Everybody comes in, and then runs in circles or stands there. So many others wander about.
fn measure(what: &str, bodies: u16, runs: bool, people: u16) {
    let mut game = Game::start(people);
    for player in 0..bodies {
        let (x, y) = (f32::from(player % 10), f32::from(player / 10));
        let at = [8192.0 + x * 300.0, 600.0 + y * 300.0, 0.0];
        let at = [at[0], at[1], ground(at)];
        game.send(CommandSource::Lab, joins(player, PERSON, at));
    }
    let first = game.tick().as_secs_f64() * 1e3;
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
    println!(
        "{what:<24} {middle:>7.3} ms in the middle, {most:>7.3} ms for 99 of 100, {first:>7.3} ms for the first"
    );
}

fn main() {
    measure("nobody plays", 0, false, 0);
    measure("1 body stands", 1, false, 0);
    measure("50 bodies stand", 50, false, 0);
    measure("1 body runs", 1, true, 0);
    measure("4 bodies run", 4, true, 0);
    measure("50 bodies run", 50, true, 0);
    measure("50 people wander", 1, true, 50);
}
