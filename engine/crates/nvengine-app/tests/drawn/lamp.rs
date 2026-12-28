// SPDX-License-Identifier: GPL-3.0-only

//! Two fires in a dark room. The light of one is over its foot, at the node that its model has for it, and lights the floor. The
//! model of the other one has no such node, so its light is level with the floor, and nobody sees it there.

use std::path::PathBuf;
use std::sync::Arc;

use bevy::math::{Quat, Vec3};
use nvdata_nif::figure::{Figure, Node};
use nvdata_nif::model::{Model, ModelPart, Transform};
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_actors::FreeCamera;
use nvengine_render::CameraState;
use nvengine_render::place::Place as Scenery;
use nvengine_render_wgpu::Target;
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Hills, Place, Records, Size, Stand, Village};
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, cell, id, object};
use nvsim_world::Space;

use crate::hands::{Hands, shows_the_menus};
use crate::saltwell::saltwell;
use crate::{SIZE, colour, walk};

/// The ids of the room are from this one on.
const ROOM: u32 = 0x9100;
const FLOOR: u32 = ROOM + 1;
/// The lamps, and what stands in the room.
const LAMPS: [(u32, &str, f32); 2] = [(ROOM + 2, "over", WEST), (ROOM + 3, "level", EAST)];
const PLACED: u32 = ROOM + 4;
/// Where the two fires stand, in metres. Neither lights the floor beside the other one.
const WEST: f32 = -4.0;
const EAST: f32 = 4.0;
/// So high over the foot is the light of the first one, in metres.
const HIGH: f32 = 1.5;
/// The unit of a plugin.
const UNITS: f32 = 70.0;

#[derive(Debug)]
struct Cellar;

impl Place for Cellar {
    fn space(&self) -> Space {
        Space::Inside(id(0, ROOM))
    }

    fn stands(&self) -> Vec<Stand> {
        Vec::new()
    }

    fn records(&self, _: Size) -> Records {
        let model = |record: RecordSpec, name: &str| {
            record.sub(b"MODL", format!("made\\{name}.nif\0").as_bytes())
        };
        let lamps = LAMPS.map(|(number, name, _)| {
            let numbers = [
                (-1_i32).to_le_bytes(),
                // How far its light reaches, its colour and its marks.
                400_u32.to_le_bytes(),
                [255, 160, 80, 0],
                0_u32.to_le_bytes(),
                // How its light gets less, and the angle of a spot.
                1.0_f32.to_le_bytes(),
                90.0_f32.to_le_bytes(),
                0_u32.to_le_bytes(),
                0.0_f32.to_le_bytes(),
            ];
            let record = RecordSpec::new(b"LIGH", number).sub(b"DATA", &numbers.concat());
            model(record, name).sub(b"FNAM", &1.0_f32.to_le_bytes())
        });
        let floor = model(object(FLOOR), "floor");
        let stands = LAMPS.map(|(number, _, east)| (number, east));
        let stands = [(FLOOR, 0.0)].into_iter().chain(stands);
        let held = (PLACED..).zip(stands).map(|(number, (base, east))| {
            let numbers = [to_plugin(Vec3::X * east), [0.0; 3]].concat();
            let numbers: Vec<u8> = numbers.into_iter().flat_map(f32::to_le_bytes).collect();
            RecordSpec::new(b"REFR", number)
                .sub(b"NAME", &base.to_le_bytes())
                .sub(b"DATA", &numbers)
        });
        // No light, and a fog that begins behind the walls.
        let mut light = vec![0; 12];
        for number in [10_000.0_f32, 20_000.0] {
            light.extend(number.to_le_bytes());
        }
        light.extend([0; 20]);
        let room = cell(ROOM, None).sub(b"XCLL", &light);
        Records {
            top: lamps.into_iter().chain([floor]).collect(),
            rooms: vec![CellSpec::new(room, held.collect())],
            ..Records::default()
        }
    }

    fn files(&self, _: Size) -> Vec<(String, Vec<u8>)> {
        let side = 10.0 * UNITS;
        let floor = ModelPart {
            positions: vec![
                [-side, -side, 0.0],
                [side, -side, 0.0],
                [side, side, 0.0],
                [-side, side, 0.0],
            ],
            normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
            uv: Some(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            textures: vec!["textures\\made\\pale.dds".to_owned()],
            ..ModelPart::default()
        };
        let floor = Model {
            parts: vec![floor],
            left_out: Vec::new(),
        };
        let floor = floor.to_file().and_then(|file| file.write());
        let fire = |name: &str| {
            let light = Node {
                name: name.to_owned(),
                transform: Transform {
                    translation: to_plugin(Vec3::Y * HIGH),
                    ..Transform::default()
                },
                ..Node::default()
            };
            let figure = Figure {
                nodes: vec![light],
                ..Figure::default()
            };
            let file = figure.to_file().and_then(|file| file.write());
            file.expect("the model is sound")
        };
        let pale = masked_file(4, 4, 1, &Layout::XRGB8888, |_, _, _| 0x00c0_c0c0);
        vec![
            ("textures/made/pale.dds".to_owned(), pale),
            (
                "meshes/made/floor.nif".to_owned(),
                floor.expect("the model is sound"),
            ),
            ("meshes/made/over.nif".to_owned(), fire("AttachLight")),
            ("meshes/made/level.nif".to_owned(), fire("Flame")),
        ]
    }
}

fn files(home: &TempDir, size: Size) -> PathBuf {
    let folder = ModFolder::new(home.path().join("Cellar"));
    let files = Cellar.files(size).into_iter();
    files
        .fold(folder, |folder, (path, bytes)| folder.file(&path, &bytes))
        .write()
}

pub fn over_its_foot() {
    let home = TempDir::new("lamp-drawn");
    let size = Size {
        cells_around: 1,
        pixels: 16,
    };
    let village = saltwell(size, Village::MORNING, home.path());
    let mut play = village.play.clone();
    let world = MadeUpWorld::of(&[&Hills, &Village, &Cellar]).size(size);
    play.starts = Arc::new(move |grants| world.begin(grants));
    play.files
        .folders
        .push(("Cellar".to_owned(), files(&home, size)));
    play.enters.space = Cellar.space();
    play.enters.at = to_plugin(Vec3::ZERO);
    let [width, height] = SIZE;
    let mut hands = Hands::on(play, Some(Target::Memory { width, height }));
    shows_the_menus(&mut hands.app);
    walk::begins(&mut hands, "new-game");

    println!("the light of a fire is where its model says, and the floor around it is bright");
    // From above, with 8 metres of the floor in the picture from its upper to its lower side.
    let (up, half) = (12.0_f32, 4.0_f32);
    let camera = CameraState {
        place: Vec3::Y * up,
        rotation: Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        field_of_view: 2.0 * (half / up).atan(),
    };
    let free = FreeCamera(Some((camera, Cellar.space())));
    hands.app.insert_resource(free);
    hands.waits_until("one of two lamps is over its foot", |app| {
        let lamps = &app.world().resource::<Scenery>().lamps;
        let is_high = |high: &f32| (high - HIGH).abs() < 1e-3;
        lamps.len() == 2 && lamps.values().any(|lamp| is_high(&lamp.place.y))
    });
    hands.waits_for_files();
    let mut floor_beside = |east: f32| {
        // A metre to the south of the fire.
        let wide = half * 16.0 / 9.0;
        let [x, y] = [east / wide, 1.0 / half].map(|part| 0.5 + part / 2.0);
        colour(&mut hands, [x - 0.02, y - 0.03], [x + 0.02, y + 0.03])
    };
    let [over, level] = [WEST, EAST].map(&mut floor_beside);
    assert!(over.x > over.z + 10.0, "{over}: the colour of the fire");
    assert!(over.x > 3.0 * level.x, "{over} {level}");
}
