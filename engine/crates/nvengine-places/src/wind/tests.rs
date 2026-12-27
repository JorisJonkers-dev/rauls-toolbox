// SPDX-License-Identifier: GPL-3.0-only

//! The wind in an app without a window. The weathers are made-up records, and the rows are handed in where the simulation would
//! give them.

use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::RenderPlugins;
use nvengine_world::WorldPlugins;
use nvsim_core::{EventSeq, Grants, Tick};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{Plugins, id, schema};

use super::*;

/// A weather without wind, and one with the strongest.
const STILL: u32 = 0x10;
const STORM: u32 = 0x11;
const WORLD: u32 = 0x90;
const ELSEWHERE: u32 = 0x91;
const ROOM: u32 = 0x92;
/// The bodies of two players.
const ANNA: u32 = 0x20;
const BERT: u32 = 0x21;

fn weather(local: u32, wind: u8) -> RecordSpec {
    let mut data = [0; 15];
    data[0] = wind;
    RecordSpec::new(b"WTHR", local)
        .sub(b"NAM0", &[0; 10 * 6 * 4])
        .sub(b"FNAM", &[0; 6 * 4])
        .sub(b"DATA", &data)
}

fn simulation() -> Simulation {
    let records = [weather(STILL, 0), weather(STORM, 255)];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let (simulation, problems) =
        Simulation::start(setup, |plugin| plugins.open(plugin)).expect("the plugin is sound");
    assert_eq!(problems, []);
    simulation
}

/// A storm in the worldspace that blows to the east.
fn storm() -> WeatherRow {
    WeatherRow {
        is_outside: true,
        space: id(0, WORLD),
        cell: None,
        climate: None,
        source: None,
        on: Some(id(0, STORM)),
        from: None,
        share: 1.0,
        wind: 90.0,
    }
}

/// The rows that the next frame gets in the place of those of the simulation.
#[derive(Resource, Default)]
// state: presentation
struct Next(Vec<ProjectionDelta<WeatherRow>>);

fn hand_in(mut next: ResMut<'_, Next>, mut rows: ResMut<'_, Deltas<WeatherRow>>) {
    (rows.start, rows.ticks) = (None, std::mem::take(&mut next.0));
}

struct Made(App);

impl Made {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins, RenderPlugins));
        register(&mut app);
        app.insert_resource(RunningGame::new(simulation()))
            .init_resource::<Next>()
            .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
        let mut made = Self(app);
        made.is_in(Space::World(id(0, WORLD)));
        made
    }

    fn is_in(&mut self, space: Space) {
        self.0.insert_resource(CameraSpace(Some(space)));
    }

    /// The wind after a frame in which these rows came.
    fn wind(&mut self, rows: &[(u32, WeatherRow)]) -> Option<WindState> {
        let changed = rows.iter().map(|(local, row)| (id(0, *local), *row));
        let delta = ProjectionDelta {
            tick: Tick(1),
            events: EventSeq(0),
            full: false,
            added: Vec::new(),
            changed: changed.collect(),
            removed: Vec::new(),
        };
        self.0.world_mut().resource_mut::<Next>().0.push(delta);
        self.0.update();
        self.0.world().resource::<Place>().wind
    }
}

fn is_near(one: Vec2, other: Vec2) {
    assert!(one.distance(other) < 1.0e-4, "{one} is not {other}");
}

#[test]
fn the_wind_of_the_weather_blows_in_the_worldspace_and_not_in_a_room() {
    let mut made = Made::new();
    assert_eq!(made.wind(&[]), None);
    let wind = made.wind(&[(ANNA, storm())]).unwrap();
    is_near(wind.direction, Vec2::X);
    assert!((wind.strength - 1.0).abs() < 1.0e-4);
    // Somebody else is under another sky, and nobody sees that wind here.
    let north = WeatherRow {
        wind: 0.0,
        ..storm()
    };
    let away = WeatherRow {
        space: id(0, ELSEWHERE),
        ..north
    };
    is_near(
        made.wind(&[(BERT, away)]).unwrap().direction,
        wind.direction,
    );
    made.is_in(Space::World(id(0, ELSEWHERE)));
    is_near(made.wind(&[]).unwrap().direction, Vec2::NEG_Y);
    // In a room the weather goes on for the last place under the sky.
    let within = WeatherRow {
        is_outside: false,
        ..storm()
    };
    made.is_in(Space::Inside(id(0, ROOM)));
    assert_eq!(made.wind(&[(ANNA, within)]), None);
}

#[test]
fn a_weather_without_wind_has_none_and_a_program_can_have_its_own() {
    let mut made = Made::new();
    let still = WeatherRow {
        on: Some(id(0, STILL)),
        ..storm()
    };
    assert_eq!(made.wind(&[(ANNA, still)]), None);
    let own = WindState {
        direction: Vec2::X,
        strength: 0.5,
    };
    made.0.world_mut().resource_mut::<Place>().wind = Some(own);
    assert_eq!(made.wind(&[]), Some(own));
    // Where a weather has wind, that one counts.
    let away = WeatherRow {
        space: id(0, ELSEWHERE),
        ..storm()
    };
    made.is_in(Space::World(id(0, ELSEWHERE)));
    let wind = made.wind(&[(ANNA, away)]).unwrap();
    assert!((wind.strength - 1.0).abs() < 1.0e-4);
}

#[test]
fn while_a_weather_comes_the_wind_is_between_both() {
    let strength = |weather| if weather == id(0, STORM) { 1.0 } else { 0.2 };
    let coming = |from, share| {
        let row = WeatherRow {
            from,
            share,
            wind: 180.0,
            ..storm()
        };
        blows(&row, strength)
    };
    let from = Some(id(0, STILL));
    is_near(coming(from, 0.0), Vec2::new(0.0, 0.2));
    is_near(coming(from, 0.5), Vec2::new(0.0, 0.6));
    is_near(coming(from, 1.0), Vec2::new(0.0, 1.0));
    is_near(coming(None, 0.25), Vec2::new(0.0, 0.25));
    is_near(coming(None, 1.0), Vec2::new(0.0, 1.0));
}

#[test]
fn the_wind_turns_step_by_step_and_blows_at_once_in_another_space() {
    let mut winds = Winds::default();
    let here = Space::World(id(0, WORLD));
    let at = Duration::from_millis;
    let push =
        |wind: Option<WindState>| wind.map_or(Vec2::ZERO, |wind| wind.direction * wind.strength);
    is_near(push(winds.turn(Some((here, Vec2::X)), at(5000))), Vec2::X);
    // While the time stands still the wind does not turn.
    is_near(push(winds.turn(Some((here, Vec2::Y)), at(5000))), Vec2::X);
    let mut before = Vec2::X;
    for frame in 1..=600 {
        let now = push(winds.turn(Some((here, Vec2::Y)), at(5000 + frame * 16)));
        assert!(
            now.distance(before) < 0.02,
            "it jumps from {before} to {now}"
        );
        assert!(now.distance(Vec2::Y) < before.distance(Vec2::Y));
        before = now;
    }
    assert!(before.distance(Vec2::Y) < 0.02);
    let there = Space::World(id(0, ELSEWHERE));
    is_near(
        push(winds.turn(Some((there, Vec2::X)), at(15_000))),
        Vec2::X,
    );
    assert_eq!(winds.turn(None, at(15_016)), None);
    is_near(
        push(winds.turn(Some((there, Vec2::Y)), at(15_032))),
        Vec2::Y,
    );
}
