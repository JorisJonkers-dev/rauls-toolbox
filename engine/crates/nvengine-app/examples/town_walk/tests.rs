// SPDX-License-Identifier: GPL-3.0-only

//! A town of two pieces, made here: a red board and a blue one in the open, and the blue one in a room too. The tests that
//! draw check nothing where there is no graphics driver.

use std::path::Path;
use std::time::Duration;

use bevy::app::App;
use bevy::ecs::entity::Entity;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput, NativeKey};
use bevy::math::Vec3;
use nvdata_nif::model::ModelPart;
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::tempdir::write_file;
use nvengine_actors::FreeCamera;
use nvengine_app::Notes;
use nvengine_looks::{Look, Quality};
use nvengine_loop::RunningGame;
use nvengine_render::CameraState;
use nvengine_ui_bevy::LoadingScreen;
use nvsim_testkit::{CellSpec, cell, id, inner_cells, worldspace};
use nvsim_time::stores::clock::{CLOCK, HOME};
use nvsim_weather::stores::shown::SHOWN;
use nvsim_world::Space;

use crate::album::Pixels;
use crate::folder::Town;
use crate::pictures::{sights, stop};
use crate::places::{At, Finder, Why};
use crate::png::Image;
use crate::shown::parts;
use crate::shown::{FRAME, Shown, set};
use crate::stage::{Stage, file, find, put, side, with_model};
use crate::tour::Round;
use crate::views;

/// A small picture, so that a software driver does not need long for one: a quarter of the pixels of the size before.
const SIZE: [u32; 2] = [80, 45];

const SOMEBODY: u32 = 0x10;
const RED: u32 = 0x11;
const BLUE: u32 = 0x12;
const CLEAR: u32 = 0x20;
const HAZE: u32 = 0x21;
const WORLD: u32 = 0x30;
const ROOM: u32 = 0x40;

/// The views of the town, with the board that is in the middle of each.
const VIEWS: [(&str, u32, f32, u32); 3] = [
    ("red-board", RED, 12.0, CLEAR),
    ("blue-board", BLUE, 8.5, HAZE),
    ("room", BLUE, 22.0, CLEAR),
];

const FILE: &str = r#"{
    "version": 1, "name": "Two Boards", "weathers": {"clear": 32, "haze": 33},
    "begins": {"person": 16, "space": {"world": 48}, "at": [0, 0, 4], "looks_at": [0, 0, 0]},
    "views": [
        {"name": "red-board", "eye": [0, 1.5, 4], "looks_at": [0, 1, 0], "hour": 12, "weather": "clear", "space": {"world": 48}},
        {"name": "blue-board", "eye": [33, 9, 4], "looks_at": [30, 1, 0], "hour": 8.5, "weather": "haze", "space": {"world": 48}},
        {"name": "room", "eye": [0, 1.5, -4], "looks_at": [0, 1, 0], "hour": 22, "weather": "clear", "space": {"room": 64}}
    ]
}"#;

/// A board of two metres with this colour on both sides, which stands across the way to the north.
fn board(name: &str) -> Vec<u8> {
    let mut part = ModelPart {
        textures: vec![format!("textures\\town\\{name}.dds")],
        ..ModelPart::default()
    };
    let uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    for right in [1.0, -1.0] {
        let corner = |x: f32, y: f32| Vec3::new(x * right, y, 0.1 * right);
        let corners = [
            corner(-1.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 2.0),
            corner(-1.0, 2.0),
        ];
        side(&mut part, corners, uv);
    }
    file(part).unwrap()
}

/// Writes the plugin and its loose files, without the file of the views.
fn write_town(folder: &Path) {
    let group = |kind, records: Vec<RecordSpec>| {
        let group = GroupSpec::top(kind);
        records.into_iter().fold(group, GroupSpec::record)
    };
    // The colours of ten things at four times, the six numbers of the fog, and the rest. All colours are a middle grey, because
    // the light by day is that of the weather.
    let weather = |number| {
        let record = RecordSpec::new(b"WTHR", number).sub(b"NAM0", &[128; 160]);
        record.sub(b"FNAM", &[0; 24]).sub(b"DATA", &[0; 15])
    };
    let mut stand_in = CellSpec::new(cell(WORLD + 1, None), Vec::new());
    stand_in.persistent = vec![
        put(WORLD + 2, RED, Vec3::ZERO, 0.0),
        put(WORLD + 3, BLUE, Vec3::X * 30.0, 0.0),
    ];
    let mut room = CellSpec::new(cell(ROOM, None), Vec::new());
    room.persistent = vec![put(ROOM + 1, BLUE, Vec3::ZERO, 0.0)];
    let objects = vec![
        with_model(RED, "town\\kit\\board_1_kept.nif"),
        with_model(BLUE, "town\\kit\\board_1_worn.nif"),
    ];
    let plugin = PluginFile::new()
        .group(group(b"STAT", objects))
        .group(group(b"NPC_", vec![RecordSpec::new(b"NPC_", SOMEBODY)]))
        .group(group(b"WTHR", vec![weather(CLEAR), weather(HAZE)]))
        .group(inner_cells(vec![room]))
        .group(worldspace(
            RecordSpec::new(b"WRLD", WORLD),
            stand_in,
            Vec::new(),
        ));
    write_file(folder, "Two Boards.esm", &plugin.build());
    for (state, colour) in [("kept", 0x00d8_1010), ("worn", 0x0010_10d8)] {
        let texture = masked_file(4, 4, 1, &Layout::XRGB8888, |_, _, _| colour);
        write_file(folder, &format!("textures/town/{state}.dds"), &texture);
        write_file(
            folder,
            &format!("meshes/town/kit/board_1_{state}.nif"),
            &board(state),
        );
    }
    write_file(
        folder,
        "meshes/town/kit/board_1_kept_far.nif",
        &board("kept"),
    );
}

fn town(folder: &TempDir) -> Town {
    write_town(folder.path());
    write_file(folder.path(), views::FILE, FILE.as_bytes());
    Town::open(folder.path(), &folder.path().join("home")).unwrap()
}

/// Whether nothing can be drawn here, which is said.
fn is_blind() -> bool {
    let is_blind = nvengine_render_wgpu::adapter().is_none();
    if is_blind {
        println!("no graphics driver was found, so nothing was drawn and nothing was checked");
    }
    is_blind
}

fn shown(play: nvengine_app::Play) -> Shown {
    Shown::new(play, SIZE, Look::Original, Quality::Low).unwrap()
}

/// Which board is in the middle of a picture. The ray through the middle of a picture is the same at every size.
fn board_in(picture: &Image) -> Option<u32> {
    let [width, height] = picture.size;
    let middle = height / 2 * width + width / 2;
    let [red, _, blue] = picture.pixels[middle as usize].map(i32::from);
    match red - blue {
        20.. => Some(RED),
        ..=-20 => Some(BLUE),
        _ => None,
    }
}

#[test]
fn every_view_is_reached_with_its_board_in_front_of_the_camera_and_its_hour_and_weather() {
    if is_blind() {
        return;
    }
    let folder = TempDir::new("two-boards");
    let town = town(&folder);
    let mut shown = shown(town.play.clone());
    for (name, board, hour, weather) in VIEWS {
        shown.goes_to(stop(&town, name).unwrap()).unwrap();
        assert_eq!(board_in(&shown.picture()), Some(board), "{name}");
        let stores = shown.app.world().resource::<RunningGame>().world().stores();
        let clock = stores.get(CLOCK).get(HOME).unwrap();
        // Two seconds went by, in which the clock of the game goes on by a minute.
        let late = (clock.now().hour() - hour).rem_euclid(24.0);
        assert!(late < 0.1, "{name}: {late}");
        let on = stores.get(SHOWN).iter().next().unwrap().1.on;
        assert_eq!(on, Some(id(0, weather)), "{name}");
    }
}

/// Waits until the keys are those of the world. They are not while the loading screen of a place is there, which goes a moment after
/// everything is loaded.
fn waits_for_the_keys(shown: &mut Shown) {
    shown.waits_for_files();
    shown.passes(FRAME);
    let is_loading = |app: &App| app.world().resource::<LoadingScreen>().is_there();
    let mut frames = 0;
    while is_loading(&shown.app) {
        assert!(frames < 1_000, "the loading screen stays");
        frames += 1;
        shown.app.update();
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Holds a key for some frames.
fn holds(shown: &mut Shown, key_code: KeyCode, frames: usize) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        shown.app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        for _ in 0..frames {
            shown.app.update();
        }
    }
}

#[test]
fn the_keys_go_from_view_to_view_and_a_step_gives_the_picture_back_to_the_player() {
    if is_blind() {
        return;
    }
    let folder = TempDir::new("keys");
    let town = town(&folder);
    let mut shown = shown(town.play.clone());
    let round = Round::new(sights(&town).unwrap());
    shown.app.insert_resource(round);
    let (next, last) = (KeyCode::PageDown, KeyCode::PageUp);
    let seen = |app: &App| app.world().resource::<FreeCamera>().0;
    for (key, name) in [
        (next, "red-board"),
        (next, "blue-board"),
        (next, "room"),
        (next, "red-board"),
        (last, "room"),
        (last, "blue-board"),
    ] {
        waits_for_the_keys(&mut shown);
        holds(&mut shown, key, 12);
        let stop = stop(&town, name).unwrap();
        let (camera, space) = seen(&shown.app).unwrap();
        assert_eq!((camera.place, space), (stop.eye, stop.space), "{name}");
        let notes = shown.app.world().resource::<Notes>();
        assert!(notes.texts().last().unwrap().starts_with(name));
    }
    waits_for_the_keys(&mut shown);
    let before = *shown.app.world().resource::<CameraState>();
    holds(&mut shown, KeyCode::KeyW, 5);
    assert_eq!(seen(&shown.app), None);
    // He begins to walk where the camera was.
    let now = *shown.app.world().resource::<CameraState>();
    let way = now.place - before.place;
    assert!(way.with_y(0.0).length() < 1.0, "{way}");
    assert!(now.rotation.angle_between(before.rotation) < 0.01);
}

#[test]
fn the_flight_goes_through_the_day_and_ends_at_its_last_view() {
    if is_blind() {
        return;
    }
    let folder = TempDir::new("flight");
    let town = town(&folder);
    let mut shown = shown(town.play.clone());
    let round = Round::new(sights(&town).unwrap());
    shown.app.insert_resource(round);
    waits_for_the_keys(&mut shown);
    // A tenth of a second in each frame is as fast as the game goes.
    shown.passes(Duration::from_millis(100));
    holds(&mut shown, KeyCode::KeyT, 1);
    let (mut places, mut hours) = (Vec::new(), Vec::new());
    for _ in 0..930 {
        shown.app.update();
        let world = shown.app.world();
        places.push(world.resource::<CameraState>().place);
        let stores = world.resource::<RunningGame>().world().stores();
        hours.push(stores.get(CLOCK).get(HOME).unwrap().now().hour());
    }
    // From the blue board at half past eight over to the red one at noon, and then into the room in the evening.
    let near = |place: Vec3, name| place.distance(stop(&town, name).unwrap().eye) < 0.7;
    assert!(near(places[20], "blue-board"), "{}", places[20]);
    assert!(places.iter().any(|place| near(*place, "red-board")));
    assert!(near(places[929], "room"), "{}", places[929]);
    assert!(hours[20] < 8.7, "{}", hours[20]);
    assert!(hours.iter().any(|hour| (10.0..10.5).contains(hour)));
    assert!(hours[929] > 22.0, "{}", hours[929]);
    // Between them there is one cut, and otherwise it goes on slowly.
    let far = places
        .windows(2)
        .filter(|two| two[0].distance(two[1]) > 4.0);
    assert_eq!(far.count(), 1);
}

#[test]
fn the_picture_of_a_view_is_the_same_twice() {
    if is_blind() {
        return;
    }
    let folder = TempDir::new("same-boards");
    let town = town(&folder);
    let picture = || {
        let mut shown =
            Shown::new(town.play.clone(), SIZE, Look::Beautiful, Quality::Medium).unwrap();
        shown.goes_to(stop(&town, "blue-board").unwrap()).unwrap();
        shown.picture()
    };
    // The whole of two pictures would be a long message.
    let is_same = picture() == picture();
    assert!(is_same);
}

/// The eye of the enhanced look takes light away from a bright place and adds some to a dark one.
#[test]
fn the_eye_has_adapted_to_a_view_whatever_was_seen_before() {
    if is_blind() {
        return;
    }
    let folder = TempDir::new("eye");
    let world = parts::begin();
    let town = town(&folder);
    parts::end(parts::WORLD, world);
    // One game serves all four pictures: it begins without the eye, so the first view is seen
    // plainly, and then the eye comes on and is fresh, as in a game that began with it. The
    // dark room comes before the bright view is seen again, so the eye has to adapt back to it.
    let look = Look::Beautiful;
    let mut shown = Shown::new(town.play.clone(), SIZE, look, Quality::Medium).unwrap();
    set(shown.app.world_mut(), "graphics.auto-exposure", "false").unwrap();
    let bright = |shown: &mut Shown, name| {
        shown.goes_to(stop(&town, name).unwrap()).unwrap();
        Pixels::of(&shown.picture()).mean
    };
    let plain = bright(&mut shown, "red-board");
    set(shown.app.world_mut(), "graphics.auto-exposure", "true").unwrap();
    let alone = bright(&mut shown, "red-board");
    let _ = bright(&mut shown, "room");
    let after = bright(&mut shown, "red-board");
    assert!((alone - after).abs() < 1.0, "{alone} and {after}");
    // Without the eye the same view is another brightness.
    assert!((alone - plain).abs() > 3.0, "{alone} and {plain}");
    parts::said("tests::the_eye_has_adapted_to_a_view_whatever_was_seen_before");
}

#[test]
fn a_folder_without_views_plays_and_says_that_it_has_none() {
    let folder = TempDir::new("no-views");
    write_town(folder.path());
    let town = Town::open(folder.path(), folder.path()).unwrap();
    assert!(
        town.says()
            .starts_with("This folder has no file of views (views.json)")
    );
    assert!(stop(&town, "red-board").unwrap_err().contains("views.json"));
    assert_eq!(town.play.enters.base, id(0, SOMEBODY));
    (town.play.starts)(nvsim_core::Grants::new()).unwrap();
    if is_blind() {
        return;
    }
    let mut shown = shown(town.play);
    shown.waits_for_files();
    let game = shown.app.world().resource::<RunningGame>();
    assert_eq!(game.world().stores().get(CLOCK).iter().count(), 1);
}

#[test]
fn a_piece_is_found_by_its_name_and_seen_from_all_sides() {
    let folder = TempDir::new("one-board");
    let town = town(&folder);
    let files = nvengine_assets::AssetSource::mount(&town.play.files);
    let kept = "meshes/town/kit/board_1_kept.nif".to_owned();
    let worn = "meshes/town/kit/board_1_worn.nif".to_owned();
    assert_eq!(
        find(&files, "kit/board_1_kept"),
        std::slice::from_ref(&kept)
    );
    assert_eq!(find(&files, "kit\\board_1"), [kept.clone(), worn.clone()]);
    assert_eq!(find(&files, "oard"), [kept.clone(), worn]);
    assert_eq!(find(&files, "ard_1_worn_far"), Vec::<String>::new());
    assert_eq!(find(&files, "board_1_kept_far").len(), 1);

    let stage = Stage::of(&town.play, &kept, 10.0).unwrap();
    assert_eq!(stage.triangles, 4);
    let [low, high] = stage.corners;
    assert!((high - low).distance(Vec3::new(2.0, 2.0, 0.2)) < 0.01);
    if is_blind() {
        return;
    }
    let mut shown = shown(stage.play.clone());
    // The front, the right side and the near one.
    for (side, stop) in [&stage.stops[0], &stage.stops[2], &stage.stops[8]] {
        shown.goes_to(*stop).unwrap();
        // The board is thin, so from its edge one looks past it.
        let board = (*side != "right").then_some(RED);
        assert_eq!(board_in(&shown.picture()), board, "{side}");
    }
}

/// Nine cells of level land with three marks of the map and a row of boards to the north of the first one, and a room
/// behind a door. The second mark is too near to the first one, and where the third one is there is no land.
fn write_marks(folder: &Path) {
    const MARK: u32 = 0x10;
    const FLOOR: u32 = 0x13;
    const INSIDE: u32 = 0x200;
    let objects = vec![
        with_model(RED, "town\\board.nif"),
        with_model(FLOOR, "town\\floor.nif"),
        nvsim_testkit::object(MARK),
    ];
    let row = |first: u32, z: f32| {
        let places = [-9.0, -6.0, -3.0, 0.0, 3.0, 6.0, 9.0].map(|x| Vec3::new(x, 0.0, z));
        (first..).zip(places)
    };
    let boards = |first, z| row(first, z).map(|(number, place)| put(number, RED, place, 0.0));
    let mut stand_in = CellSpec::new(cell(WORLD + 1, None), Vec::new());
    stand_in.persistent = boards(0x100, -20.0).collect();
    let marks = (0x110..).zip([0.0, 60.0, 900.0]);
    let marks = marks.map(|(number, x)| put(number, MARK, Vec3::X * x, 0.0));
    stand_in.persistent.extend(marks);
    // Where one comes out is the middle of the room.
    let way = [&INSIDE.to_le_bytes()[..], &[0; 28]].concat();
    let door = put(0x120, RED, Vec3::Z * 40.0, 0.0).sub(b"XTEL", &way);
    stand_in.persistent.push(door);
    let grid = (-1..=1).flat_map(|x| (-1..=1).map(move |y| [x, y]));
    let cells = (0x300..).step_by(2).zip(grid).map(|(id, grid)| {
        let land = RecordSpec::new(b"LAND", id + 1).sub(b"VHGT", &[0; 1096]);
        CellSpec::new(cell(id, Some(grid)), vec![land])
    });
    let mut room = CellSpec::new(cell(ROOM, None), Vec::new());
    room.persistent = boards(INSIDE, 9.0).collect();
    room.persistent
        .push(put(INSIDE + 0x10, FLOOR, Vec3::ZERO, 0.0));
    let objects = objects
        .into_iter()
        .fold(GroupSpec::top(b"STAT"), GroupSpec::record);
    let plugin = PluginFile::new()
        .group(objects)
        .group(GroupSpec::top(b"NPC_").record(RecordSpec::new(b"NPC_", 0x18)))
        .group(inner_cells(vec![room]))
        .group(worldspace(
            RecordSpec::new(b"WRLD", WORLD),
            stand_in,
            cells.collect(),
        ));
    write_file(folder, "Marks.esm", &plugin.build());
    let mut floor = ModelPart::default();
    let corners = [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
    let corners = corners.map(|[x, z]| Vec3::new(x * 20.0, 0.0, z * 20.0));
    side(&mut floor, corners, [[0.0; 2]; 4]);
    write_file(folder, "meshes/town/floor.nif", &file(floor).unwrap());
    write_file(folder, "meshes/town/board.nif", &board("kept"));
}

#[test]
fn the_places_of_a_game_are_found_at_its_marks_and_in_its_rooms() {
    let folder = TempDir::new("marks");
    write_marks(folder.path());
    let play = Town::open(folder.path(), folder.path()).unwrap().play;
    let game = RunningGame::new((play.starts)(nvsim_core::Grants::new()).unwrap());
    let files = nvengine_assets::AssetSource::mount(&play.files);
    let mut finder = Finder::new(game.world().stores().forms(), &files);
    let found = finder.places(5, &[10.0, 15.0]);
    let whys: Vec<_> = found.iter().map(|place| place.why).collect();
    assert_eq!(whys, [Why::Mark(id(0, 0x110)), Why::Room]);
    for (place, hour, things, z) in [(&found[0], 10.0, 8, -20.0), (&found[1], 15.0, 8, 9.0)] {
        let stop = place.stop;
        assert_eq!(
            (stop.hour.to_bits(), place.things),
            (f32::to_bits(hour), things)
        );
        assert!((stop.eye.y - 1.7).abs() < 0.01, "{stop:?}");
        // The boards are in front of the camera, and none is close.
        let ahead = (stop.looks_at - stop.eye).normalize();
        let to_boards = Vec3::new(0.0, 1.0, z) - stop.eye;
        assert!(ahead.dot(to_boards.normalize()) > 0.6, "{stop:?}");
        assert!(to_boards.length() > 2.5, "{stop:?}");
    }

    let at = At::of("00000040", ["0", "0", "119"]).unwrap();
    let way = |look, finder: &mut Finder<'_>| {
        let stop = At { look, ..at }.stop(finder, 12.0).unwrap();
        (stop.looks_at - stop.eye).normalize()
    };
    assert!(way(Some(90.0), &mut finder).distance(Vec3::X) < 0.01);
    assert!(way(None, &mut finder).z > 0.6);
    let nowhere = At::of("00000041", ["0", "0", "0"]).unwrap();
    assert!(nowhere.stop(&mut finder, 12.0).is_err());
    let hits = finder.everything(Space::Inside(id(0, ROOM)), Vec3::Y, Vec3::Z);
    assert_eq!(hits[0].thing, Some(id(0, 0x203)));
    assert!((hits[0].far - 8.9).abs() < 0.01, "{}", hits[0].far);
}
