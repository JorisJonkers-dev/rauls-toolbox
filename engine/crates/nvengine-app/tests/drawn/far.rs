// SPDX-License-Identifier: GPL-3.0-only

//! The village with land to the horizon: a mountain far in the north, and the edge at which the near ground ends.

use std::path::PathBuf;
use std::sync::Arc;

use bevy::app::App;
use bevy::math::{Quat, Rect, Vec2, Vec3};
use nvdata_lod::names::{BlockId, FarFile};
use nvdata_lod::settings::LodSettings;
use nvdata_nif::{TerrainBlock, terrain_block};
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_actors::FreeCamera;
use nvengine_app::Play;
use nvengine_places::far::FarLand;
use nvengine_render::CameraState;
use nvengine_render::place::{FarId, Place};
use nvengine_render_wgpu::{Picture, Target};
use nvengine_settings::Settings;
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Hills, Place as _, Size, Village};
use nvengine_ui_bevy::LoadingScreen;
use nvengine_wgpu_far::{Blocks, NearGround};
use nvplay_contract::describe::SettingValue;
use nvsim_world::Space;

use crate::hands::{Hands, shows_the_menus};
use crate::saltwell::{Saltwell, saltwell};
use crate::{SIZE, middle, walk};

/// The worldspace has no name, and the files of its far land are found by one.
const NAME: &str = "Saltwell";
/// The side of a cell in metres, and in the unit of a plugin.
const CELL: f32 = UNITS / 70.0;
const UNITS: f32 = 4096.0;
/// The far land lies so many metres below the middle of the village, so none of it is over the near ground.
const DEEP: f32 = -20.0;
/// How high the mountain is, in metres.
const HIGH: f32 = 900.0;
/// From so high one looks down on the walk, in metres.
const UP: f32 = 6000.0;
/// How many metres of the ground are in the picture then, from its lower to its upper side.
const SEEN: f32 = 290.0;

/// Land that is as high as this in its south and in its north, in metres, in the colours of a picture.
fn land(id: BlockId, [south, north]: [f32; 2], picture: &str) -> Vec<u8> {
    let side = f32::from(u8::try_from(id.level).expect("near")) * UNITS;
    let [south, north] = [south, north].map(|height| height * 70.0);
    let origin = [id.x, id.y].map(|cell| f32::from(i16::try_from(cell).expect("near")) * UNITS);
    let picture = format!("Data\\Textures\\Made\\{picture}.dds");
    let block = TerrainBlock {
        origin: origin.into(),
        size: side,
        vertices: &[
            [0.0, 0.0, south],
            [side, 0.0, south],
            [0.0, side, north],
            [side, side, north],
        ],
        indices: &[0, 1, 2, 1, 3, 2],
        textures: [&picture, "Data\\Textures\\Made\\Up.dds"],
        water: None,
    };
    let file = terrain_block(&block).and_then(|file| file.write());
    file.expect("the block is sound")
}

/// Sixteen flat blocks in a colour that nothing in the village has. Behind them in the north is a square with a green mountain,
/// which has a coarser block too, and that one is flat.
fn files(home: &TempDir) -> PathBuf {
    let path = |file: FarFile| file.path(NAME).expect("it is a name");
    let picture = |colour: u32| masked_file(4, 4, 1, &Layout::XRGB8888, move |_, _, _| colour);
    let settings = LodSettings::for_bounds((-8, -8), (7, 15), 4);
    let mut folder = ModFolder::new(home.path().join("Far"))
        .file(&path(FarFile::Settings), &settings.to_bytes())
        .file("textures/made/magenta.dds", &picture(0x00ff_00ff))
        .file("textures/made/green.dds", &picture(0x0000_ff00))
        .file("textures/made/up.dds", &picture(0x0080_80ff));
    let at = |level, x, y| BlockId { level, x, y };
    let around = (-2..2).flat_map(|x| (-2..2).map(move |y| at(4, 4 * x, 4 * y)));
    let beside = [at(4, 4, 8), at(4, 0, 12), at(4, 4, 12), at(8, 0, 8)];
    for id in around.chain(beside) {
        let flat = land(id, [DEEP; 2], "Magenta");
        folder = folder.file(&path(FarFile::Land(id)), &flat);
    }
    let mountain = at(4, 0, 8);
    let land = land(mountain, [DEEP, HIGH], "Green");
    folder = folder.file(&path(FarFile::Land(mountain)), &land);
    folder.write()
}

/// The game of the village, whose worldspace has a name and these files.
fn with_far_land(mut play: Play, size: Size, files: PathBuf) -> Play {
    let Space::World(world) = Village.space() else {
        panic!("the village is outside")
    };
    let record =
        RecordSpec::new(b"WRLD", world.local().get()).sub(b"EDID", format!("{NAME}\0").as_bytes());
    let named = PluginFile::new()
        .master(MadeUpWorld::PLUGIN)
        .group(GroupSpec::top(b"WRLD").record(record));
    let world = MadeUpWorld::of(&[&Hills, &Village])
        .size(size)
        .and("The Hour.esp", Village::hour(Village::MORNING))
        .and("The Name.esp", named);
    play.starts = Arc::new(move |grants| world.begin(grants));
    play.files.folders.push(("Far".to_owned(), files));
    // The display while playing stands before the land in the lower left corner, and none of its pixels is land.
    for (name, number) in [
        ("world.cells-around", 1),
        (LAND, 12),
        ("ui.display-solid", 0),
    ] {
        play.chosen
            .insert(name.to_owned(), SettingValue::Integer(number));
    }
    // Neither test looks at the sky, and under the plain sky the sun throws no shadows.
    play.chosen
        .insert("sky.real".to_owned(), SettingValue::Bool(false));
    play
}

const LAND: &str = "far.land";

/// Which blocks of far land the scene has.
fn blocks(app: &App) -> Vec<FarId> {
    let place = app.world().resource::<Place>();
    place.far_land.keys().copied().collect()
}

fn settles(hands: &mut Hands) {
    hands.waits_for_files();
    hands.waits_until("all land is there and nothing is before it", |app| {
        let world = app.world();
        !world.resource::<LoadingScreen>().is_there()
            && world.resource::<FarLand>().is_settled()
            && world.resource::<Blocks>().is_settled()
            && world.resource::<NearGround>().waiting() == 0
    });
}

/// The village with its far land, started and settled: what both tests of this file share. The folders stay while the game runs.
struct Started {
    /// The saves and the files of the far land.
    _home: TempDir,
    /// The village, whose archive the game reads.
    _village: Saltwell,
    hands: Hands,
}

fn started() -> Started {
    let home = TempDir::new("far-drawn");
    let size = Size {
        cells_around: 3,
        pixels: 16,
    };
    let village = saltwell(size, Village::MORNING, home.path());
    let play = with_far_land(village.play.clone(), size, files(&home));
    let [width, height] = SIZE;
    let target = Target::Memory { width, height };
    let mut hands = Hands::on(play, Some(target));
    shows_the_menus(&mut hands.app);
    walk::begins(&mut hands, "new-game");
    settles(&mut hands);
    Started {
        _home: home,
        _village: village,
        hands,
    }
}

/// A mountain stands behind the last near cell, unless the player wants coarser land there.
pub fn the_mountain_behind_the_last_near_cell() {
    let mut started = started();
    let hands = &mut started.hands;
    println!(
        "a mountain stands behind the last near cell, unless the player wants coarser land there"
    );
    hands.looks_at(Vec3::new(2.0 * CELL, HIGH / 2.0, -10.0 * CELL));
    let is_green = |hands: &mut Hands| {
        let seen = middle(hands);
        seen.y > 1.5 * seen.x.max(seen.z)
    };
    assert!(is_green(hands));
    let wants = |hands: &mut Hands, number| {
        let mut settings = hands.app.world_mut().resource_mut::<Settings>();
        settings
            .set(LAND, SettingValue::Integer(number))
            .expect("it is a setting");
        hands.waits(2);
        settles(hands);
    };
    wants(hands, 1);
    assert!(!is_green(hands));
    wants(hands, 12);
    assert!(is_green(hands));
}

/// Somebody goes over three cells and back, and in no frame is there a hole or land twice.
pub fn no_hole_or_land_twice_in_any_frame() {
    let mut started = started();
    let hands = &mut started.hands;
    println!(
        "somebody goes over three cells and back, and in no frame is there a hole or land twice"
    );
    from_above(hands, Vec2::new(60_000.0, 0.0));
    hands.waits(2);
    settles(hands);
    let nothing = Picture::of(&mut hands.app)
        .pixels()
        .next()
        .expect("a pixel")
        .1;
    let start = Vec2::new(-1.5 * CELL, -0.5 * CELL);
    from_above(hands, start);
    hands.waits(2);
    settles(hands);
    // A frame of the walk waits for nothing, so the shader of land that is cut has to be there.
    look(&Picture::of(&mut hands.app), start, None, nothing);
    let before = blocks(&hands.app);
    assert_eq!(before.len(), 20);
    let there = 0..=44_u8;
    for step in there.clone().chain(there.rev()) {
        let camera = start + Vec2::X * 3.0 * CELL * f32::from(step) / 44.0;
        from_above(hands, camera);
        let picture = Picture::at_once(&mut hands.app);
        let world = hands.app.world();
        let near = world
            .resource::<Place>()
            .near
            .expect("the camera is outside");
        let is_whole = world.resource::<NearGround>().waiting() == 0;
        look(&picture, camera, is_whole.then_some(near), nothing);
    }
    assert_eq!(blocks(&hands.app), before);
}

/// The scene is seen from high above this place.
fn from_above(hands: &mut Hands, camera: Vec2) {
    let camera = CameraState {
        place: Vec3::new(camera.x, UP, camera.y),
        rotation: Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        field_of_view: 2.0 * (SEEN / 2.0 / UP).atan(),
    };
    let space = Village.space();
    hands.app.world_mut().resource_mut::<FreeCamera>().0 = Some((camera, space));
}

/// No pixel shows nothing. When all of the near ground is there, the far land is everywhere around it and nowhere in it.
fn look(picture: &Picture, camera: Vec2, near: Option<Rect>, nothing: [u8; 4]) {
    let half = Vec2::from(SIZE.map(|side| f32::from(u16::try_from(side).expect("small")))) / 2.0;
    let holes = picture.pixels().filter(|(_, pixel)| *pixel == nothing);
    assert_eq!(holes.count(), 0, "{camera}");
    let Some(near) = near else { return };
    // The ground is not flat, so from here an edge of it is some metres beside its place.
    let (inside, outside) = (near.inflate(-6.0), near.inflate(6.0));
    for (at, [red, green, blue, _]) in picture.pixels() {
        let at = Vec2::from(at.map(|at| f32::from(u16::try_from(at).expect("small")))) + 0.5;
        let place = camera + (at - half) * SEEN / (2.0 * half.y);
        let is_far = f32::from(red.min(blue)) > 1.5 * f32::from(green);
        assert!(!is_far || !inside.contains(place), "{camera}: {place}");
        assert!(is_far || outside.contains(place), "{camera}: {place}");
    }
}
