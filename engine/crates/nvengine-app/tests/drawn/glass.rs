// SPDX-License-Identifier: GPL-3.0-only

//! Two panes of glass lie flat in the air over still water, and each has one side. The first one shows its front to the sky, so it is
//! seen from above and the water has no image of it. The other one shows its front to the water, so it is seen there alone.

use std::path::PathBuf;
use std::sync::Arc;

use bevy::math::{Quat, Rect, Vec2, Vec3};
use nvdata_nif::model::{Alpha, Model, ModelPart};
use nvdata_testkit::TempDir;
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_actors::FreeCamera;
use nvengine_render::place::{
    Place as Scenery, Shared, WaterFog, WaterId, WaterLook, WaterState, WaterSurface, WaveState,
};
use nvengine_render::{CameraState, CellId};
use nvengine_render_wgpu::Target;
use nvengine_settings::{SettingValue, Settings};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Hills, Place, Records, Size, Stand, Village};
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, cell, id, object};
use nvsim_world::Space;

use crate::hands::{Hands, shows_the_menus};
use crate::saltwell::saltwell;
use crate::{SIZE, colour, walk};

/// The ids of the room are from this one on.
const ROOM: u32 = 0x9200;
const PANES: u32 = ROOM + 1;
const PLACED: u32 = ROOM + 2;
/// The middle of each pane over the water, in metres. The second one has its front below.
const PANE: [Vec3; 2] = [Vec3::new(-2.5, 1.0, 0.0), Vec3::new(2.5, 1.0, 0.0)];

#[derive(Debug)]
struct Pool;

impl Place for Pool {
    fn space(&self) -> Space {
        Space::Inside(id(0, ROOM))
    }

    fn stands(&self) -> Vec<Stand> {
        Vec::new()
    }

    fn records(&self, _: Size) -> Records {
        let panes = object(PANES).sub(b"MODL", b"made\\panes.nif\0");
        let held = RecordSpec::new(b"REFR", PLACED)
            .sub(b"NAME", &PANES.to_le_bytes())
            .sub(b"DATA", &[0; 24]);
        Records {
            top: vec![panes],
            rooms: vec![CellSpec::new(cell(ROOM, None), vec![held])],
            ..Records::default()
        }
    }

    fn files(&self, _: Size) -> Vec<(String, Vec<u8>)> {
        let corners = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]];
        let panes = PANE.into_iter().zip([[0, 1, 2, 3], [3, 2, 1, 0]]);
        let panes = panes.map(|(middle, [a, b, c, d])| ModelPart {
            positions: corners
                .map(|[x, z]| to_plugin(middle + Vec3::new(x, 0.0, z)))
                .into(),
            triangles: vec![[a, b, c], [a, c, d]],
            colours: Some(vec![[1.0, 0.0, 0.0, 1.0]; 4]),
            // Without light a part has one texture. This one has no name, so only the corners have colours.
            unlit: true,
            textures: vec![String::new()],
            uv: Some(vec![[0.0; 2]; 4]),
            alpha: Alpha {
                blend: true,
                ..Alpha::default()
            },
            ..ModelPart::default()
        });
        let panes = Model {
            parts: panes.collect(),
            left_out: Vec::new(),
        };
        let bytes = panes.to_file().and_then(|file| file.write());
        vec![(
            "meshes/made/panes.nif".to_owned(),
            bytes.expect("the model is sound"),
        )]
    }
}

fn files(home: &TempDir, size: Size) -> PathBuf {
    let folder = ModFolder::new(home.path().join("Pool"));
    let files = Pool.files(size).into_iter();
    files
        .fold(folder, |folder, (path, bytes)| folder.file(&path, &bytes))
        .write()
}

/// Black water that lies still and mirrors all light.
fn water() -> WaterState {
    let clear = WaterFog {
        near: 0.0,
        far: 0.1,
        amount: 1.0,
    };
    WaterState {
        surface: WaterSurface::Level {
            height: 0.0,
            area: Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(12.0)),
        },
        look: Shared(Arc::new(WaterLook {
            shallow: Vec3::ZERO,
            deep: Vec3::ZERO,
            mirror: Vec3::ONE,
            image: 1.0,
            opacity: 1.0,
            mirrors_things: true,
            mirrored: 1.0,
            mirrored_from_side: 1.0,
            sun: 100.0,
            fog_above: clear,
            fog_below: clear,
            noise: None,
            waves: [WaveState {
                direction: Vec2::X,
                speed: 0.0,
                scale: 1.0,
                height: 0.0,
            }; 3],
        })),
    }
}

pub fn over_water() {
    let home = TempDir::new("glass-drawn");
    let size = Size {
        cells_around: 1,
        pixels: 16,
    };
    let village = saltwell(size, Village::MORNING, home.path());
    let mut play = village.play.clone();
    let world = MadeUpWorld::of(&[&Hills, &Village, &Pool]).size(size);
    play.starts = Arc::new(move |grants| world.begin(grants));
    let folder = ("Pool".to_owned(), files(&home, size));
    play.files.folders.push(folder);
    play.enters.space = Pool.space();
    play.enters.at = to_plugin(Vec3::ZERO);
    let [width, height] = SIZE;
    let mut hands = Hands::on(play, Some(Target::Memory { width, height }));
    shows_the_menus(&mut hands.app);
    walk::begins(&mut hands, "new-game");

    println!("a pane is seen from its front alone, over the water and in it");
    let camera = CameraState {
        place: Vec3::new(0.0, 4.0, 8.0),
        rotation: Quat::from_rotation_x(-0.46),
        field_of_view: 0.8,
    };
    hands
        .app
        .insert_resource(FreeCamera(Some((camera, Pool.space()))));
    let mut settings = hands.app.world_mut().resource_mut::<Settings>();
    for (name, word) in [
        ("graphics.water-reflections", "land-and-buildings"),
        ("graphics.water-quality", "ultra"),
    ] {
        let chosen = SettingValue::Text(word.to_owned());
        settings.set(name, chosen).expect("the setting is there");
    }
    let pool = WaterId::Cell(CellId(id(0, ROOM)));
    let mut scenery = hands.app.world_mut().resource_mut::<Scenery>();
    scenery.waters.insert(pool, water());
    hands.waits_for_files();
    let mut is_red = |at: Vec3| {
        let seen = camera.rotation.inverse() * (at - camera.place);
        let half = (camera.field_of_view / 2.0).tan() * -seen.z;
        let [x, y] = [seen.x * 9.0 / 16.0 / half, -seen.y / half].map(|part| 0.5 + part / 2.0);
        let light = colour(&mut hands, [x - 0.01, y - 0.015], [x + 0.01, y + 0.015]);
        println!("{at}: {light}");
        light.x > 100.0 && light.y < 60.0
    };
    let images = PANE.map(|pane| pane.with_y(-pane.y));
    assert_eq!(PANE.map(&mut is_red), [true, false], "over the water");
    assert_eq!(images.map(&mut is_red), [false, true], "in the water");
}
