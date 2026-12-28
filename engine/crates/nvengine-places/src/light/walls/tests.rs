// SPDX-License-Identifier: GPL-3.0-only

//! The lamps of a made-up hall with one wall, in an app without a window.

use std::sync::{Arc, Mutex};

use bevy::app::App;
use bevy::time::TimeUpdateStrategy;
use nvdata_nif::solid::{Filter, Form, Material, SolidBody, SolidModel, SolidShape};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_settings::{SettingDef, SettingKey, declare};
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells, object, schema};
use nvsim_world::WorldCommand;
use nvsim_world::commands::enable;

use super::super::tests::{HALL, app, delta, hangs, inside, lamps, shown};
use super::*;

const WALL_MODEL: u32 = 0x400;
/// The reference of the wall. It goes from the west to the east, 190 units to the north of the middle.
const WALL: u32 = 0x401;
const FLOOR: u32 = 0x402;
/// A floor on both sides of the wall.
const WHOLE: Option<[f32; 2]> = Some([-1000.0, 1000.0]);

/// A box with these halves of its sides, on the layer of what never moves.
fn wall(half: [f32; 3]) -> Vec<u8> {
    let shape = SolidShape {
        place: nvdata_nif::model::Transform::default(),
        material: Material::default(),
        filter: None,
        form: Form::Box { half, shell: 0.0 },
    };
    let body = SolidBody {
        node: "made".to_owned(),
        filter: Filter {
            layer: 1,
            ..Filter::default()
        },
        motion: 7,
        quality: 1,
        shapes: vec![shape],
        ..SolidBody::default()
    };
    let solid = SolidModel {
        bodies: vec![body],
        left_out: Vec::new(),
    };
    solid.to_file().unwrap().write().unwrap()
}

/// The floor of the hall from this far to that far to the north, a hundred units below the lamps.
fn floor([south, north]: [f32; 2]) -> RecordSpec {
    let corners = [
        [-1000.0, south],
        [1000.0, south],
        [1000.0, north],
        [-1000.0, north],
    ];
    let corners = corners.map(|[x, y]| [x, y, -100.0].map(f32::to_le_bytes).concat());
    // The corners, no neighbours but each other, and no marks.
    let triangles = [[0, 1, 2, -1, -1, 1, 0, 0], [0, 2, 3, 0, -1, -1, 0, 0]];
    let triangles = triangles.map(|one: [i16; 8]| one.map(i16::to_le_bytes).concat());
    RecordSpec::new(b"NAVM", FLOOR)
        .sub(
            b"DATA",
            &[HALL, 4, 2, 0, 0, 0].map(u32::to_le_bytes).concat(),
        )
        .sub(b"NVVX", &corners.concat())
        .sub(b"NVTR", &triangles.concat())
}

fn game(floors: Option<[f32; 2]>) -> RunningGame {
    read_with(floors, || ())
}

/// The game with this floor, which calls `reads` whenever somebody opens a file.
fn read_with(floors: Option<[f32; 2]>, reads: impl Fn() + Send + Sync + 'static) -> RunningGame {
    let place = [0.0, 200.0, 0.0, 0.0, 0.0, 0.0].map(f32::to_le_bytes);
    let stands = RecordSpec::new(b"REFR", WALL)
        .sub(b"NAME", &WALL_MODEL.to_le_bytes())
        .sub(b"DATA", &place.concat());
    let held = [Some(stands), floors.map(floor)];
    let hall = CellSpec::new(cell(HALL, None), held.into_iter().flatten().collect());
    let model = object(WALL_MODEL).sub(b"MODL", b"made\\wall.nif\0");
    let models = GroupSpec::top(b"STAT").record(model);
    let file = PluginFile::new().group(models);
    let file = file.group(inner_cells(vec![hall]));
    let plugins = Plugins::from_files(&[("Base.esm", file)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let game = started.expect("the plugin is sound").0;
    RunningGame::new(game.with_models(move |_| {
        reads();
        Ok(wall([2000.0, 10.0, 2000.0]))
    }))
}

/// The hall in which the light of lamps ends on walls.
fn hall() -> App {
    let mut app = app();
    app.insert_resource(game(WHOLE));
    let key = SettingKey::new(LAMP_SHADOWS);
    declare(
        &mut app,
        [SettingDef::switch(key, "Made up", "Made up.", false)],
    );
    switch(&mut app, true);
    app
}

fn switch(app: &mut App, on: bool) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let set = settings.set(LAMP_SHADOWS, SettingValue::Bool(on));
    set.unwrap();
}

fn walls(app: &App) -> Vec<Option<WallsState>> {
    shown(app).into_iter().map(|(_, lamp)| lamp.walls).collect()
}

/// Lets frames go by in which no time does, until the first lamp has shadows or has none any more.
fn wait(app: &mut App, there: bool) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    for _ in 0..5000 {
        app.update();
        if walls(app)[0].is_some() == there {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("nobody looked from the lamp");
}

fn after(app: &mut App, milliseconds: u64) -> Vec<Option<WallsState>> {
    let time = Duration::from_millis(milliseconds);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(time));
    app.update();
    walls(app)
}

/// How far something is in the direction that is nearest to this one, as a part of the radius. All of the number is that thing.
fn far(walls: &WallsState, way: Vec3) -> f32 {
    let number = WallsState::number(way);
    let nearest = WallsState::ways().nth(number).unwrap();
    assert!(nearest.dot(way) > 0.99);
    let [column, row] = [number % 62, number / 62].map(|one| one + 1);
    let [near, _, share] =
        WallsState::parts(walls.far[row * usize::from(WallsState::SIDE) + column]);
    assert_eq!(share, 1.0);
    near
}

#[test]
fn the_shadows_of_a_lamp_come_in_softly_and_go_with_the_wall() {
    let mut app = hall();
    // The second one is in the wall, and nothing is near the third one.
    let places = [[0.0; 3], [50.0, 200.0, 0.0], [0.0, -200.0, 0.0]];
    let hang = (1..).zip(places.map(hangs)).collect();
    let first = lamps(&mut app, vec![delta(hang, vec![], &[])]);
    assert!(first.iter().all(|(_, lamp)| lamp.walls.is_none()));
    wait(&mut app, true);
    let seen = walls(&app);
    assert!(seen[1].is_none() && seen[2].is_none());
    let seen = seen[0].clone().unwrap();
    assert_eq!(seen.share, 0.0);
    // The wall begins 190 units away and is 20 thick. Light goes into it as far as its other side. The lamp reaches 280.
    let north = far(&seen, Vec3::NEG_Z);
    assert!((north - 210.0 / 280.0).abs() < 0.001, "{north}");
    assert_eq!([Vec3::Z, Vec3::Y].map(|way| far(&seen, way)), [1.0; 2]);

    let shares = [125, 125, 200, 125, 125].map(|time| after(&mut app, time)[0].clone().unwrap());
    let is = shares.each_ref().map(|walls| walls.share);
    assert_eq!(is, [0.25, 0.5, 0.9, 1.0, 1.0]);
    assert!(shares.iter().all(|walls| walls.far == seen.far));

    // Somebody takes the wall away, and later puts it there again.
    let puts = |app: &mut App, on: bool| {
        let reference = id(0, WALL);
        let command = enable::Command { reference, on };
        let mut game = app.world_mut().resource_mut::<RunningGame>();
        let sent = game.send(CommandSource::Lab, WorldCommand::from(command));
        sent.unwrap();
        after(app, 50);
    };
    puts(&mut app, false);
    wait(&mut app, false);
    puts(&mut app, true);
    wait(&mut app, true);
    assert_eq!(after(&mut app, 250)[0].as_ref().unwrap().share, 0.5);

    // Without the option there are none, from the next frame on.
    switch(&mut app, false);
    assert_eq!(after(&mut app, 0), [None, None, None]);
    switch(&mut app, true);
    assert_eq!(after(&mut app, 0), [None, None, None]);
    wait(&mut app, true);
}

#[test]
fn a_lamp_that_moves_shines_through_everything_until_it_rests() {
    let mut app = hall();
    let at = |step: u8| hangs([f32::from(step), 0.0, 0.0]);
    lamps(&mut app, vec![delta(vec![(1, at(0))], vec![], &[])]);
    wait(&mut app, true);
    let mut moves = |step| lamps(&mut app, vec![delta(vec![], vec![(1, at(step))], &[])]);
    // A frame shows it on its way from the last place, so after one step it is still there.
    moves(1);
    for step in 2..60 {
        let now = moves(step);
        assert!(now[0].1.walls.is_none(), "step {step}");
        std::thread::sleep(Duration::from_millis(1));
    }
    wait(&mut app, true);
    // One that is gone is forgotten.
    let gone = lamps(&mut app, vec![delta(vec![], vec![], &[1])]);
    assert_eq!(gone, []);
    let again = lamps(&mut app, vec![delta(vec![(1, at(59))], vec![], &[])]);
    assert!(again[0].1.walls.is_none());
}

/// A lamp so many units to the north of the middle.
fn asked(floors: Option<[f32; 2]>, north: f32) -> Asked {
    let at = [0.0, north, 0.0];
    let game = game(floors);
    game.walls_around(inside(HALL), at).unwrap_err().read();
    Asked {
        place: to_bevy(at),
        radius: 4.0,
        exponent: 1.5,
        walls: game.walls_around(inside(HALL), at).unwrap(),
    }
}

#[test]
fn a_lamp_that_lights_no_floor_on_its_side_shines_through_the_wall() {
    // The wall is at 200, and each lamp reaches 280 units.
    let has_shadows =
        |floors, north| look(id(0, 1), &asked(floors, north), Duration::MAX).is_some();
    let south = Some([-1000.0, 190.0]);
    assert!(has_shadows(south, 0.0));
    assert!(!has_shadows(south, 300.0));
    // The floor of the other side comes round to it a little, and then enough.
    assert!(has_shadows(WHOLE, 300.0));
    assert!(!has_shadows(Some([-1000.0, 205.0]), 300.0));
    // Nobody walks here, or not as far as its light goes.
    assert!(!has_shadows(None, 0.0));
    assert!(!has_shadows(Some([-1000.0, -900.0]), 0.0));
}

#[test]
fn a_lamp_that_takes_too_long_goes_on_shining_through_everything() {
    let asked = asked(WHOLE, 0.0);
    assert!(look(id(0, 1), &asked, Duration::ZERO).is_none());
    assert!(look(id(0, 1), &asked, Duration::MAX).is_some());
}

/// A file that is opened in a frame makes the frame late.
#[test]
fn another_thread_opens_the_files_that_nobody_has_read_yet() {
    let readers = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&readers);
    let game = read_with(WHOLE, move || {
        kept.lock().unwrap().push(std::thread::current().id());
    });
    let state = LampState {
        place: Vec3::ZERO,
        colour: Vec3::ONE,
        radius: 4.0,
        exponent: 1.5,
        shadow: false,
        spot: None,
        walls: None,
    };
    let lamp = id(0, 1);
    let mut place = Place::default();
    place.lamps.insert(source(lamp), state.clone());
    let mut shadows = Shadows::default();
    let has_some = (0..5000).any(|_| {
        shadows.take(Duration::ZERO);
        let shown = shadows.of(lamp, &state, true, Duration::ZERO);
        shadows.go_on(&game, inside(HALL), Vec3::ZERO, &place);
        std::thread::sleep(Duration::from_millis(1));
        shown.is_some()
    });
    assert!(has_some, "nobody looked from the lamp");
    let readers = readers.lock().unwrap();
    assert_eq!(readers.len(), 1);
    assert_ne!(readers[0], std::thread::current().id());
}
