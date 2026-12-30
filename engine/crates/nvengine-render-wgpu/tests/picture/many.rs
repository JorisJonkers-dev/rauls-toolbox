// SPDX-License-Identifier: GPL-3.0-only

//! The step with a place as full as those of the games: sixteen cells of land with 8,000 things of 100 models.
//!
//! It counts what a frame does and takes no time, because a time is another one on every machine. What it holds is that the work
//! of a frame follows how many kinds of surfaces there are, and not how many things.

use std::time::Duration;

use bevy::camera::visibility::{NoCpuCulling, ViewVisibility};
use bevy::ecs::change_detection::{DetectChanges, Tick};
use bevy::ecs::component::Component;
use bevy::ecs::query::With;
use bevy::ecs::world::Ref;
use bevy::math::{Quat, Vec3};
use bevy::mesh::Mesh3d;
use bevy::render::renderer::RenderDevice;
use bevy::render::settings::WgpuFeatures;
use bevy::time::TimeUpdateStrategy;
use bevy::transform::components::{GlobalTransform, Transform};
use nvdata_land::write::{Heights, encode_atxt, encode_btxt, encode_vhgt, encode_vtxt};
use nvdata_nif::model::{Alpha, AlphaTest, Model, ModelPart};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::{CameraState, Scene};
use nvengine_render_wgpu::{Picture, Work};
use nvengine_testkit::places::{Place, Yard};
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, cell, id, land_texture, object, worldspace};
use nvsim_world::Space;

use super::Shown;
use super::sky::civil;
use super::world::thing;

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 7;
const WORLD: u32 = 1;
const FIRST_CELL: u32 = 0x10;
const FIRST_LAND: u32 = 0x20;
const FIRST_TEXTURE: u32 = 0x30;
const FIRST_MODEL: u32 = 0x100;
const FIRST_THING: u32 = 0x1000;

/// How many things stand in a row and how many rows there are, and how far one is from the next in metres.
const ROW: u16 = 100;
const ROWS: u16 = 80;
const APART: f32 = 1.7;
const MODELS: u16 = 100;
/// The names of the textures with colours in the archive, which other steps have put there.
const TEXTURES: [&str; 3] = ["bright", "black", "red"];
/// The width of a cell in metres.
const CELL: f32 = 4096.0 / 70.0;

/// The most that a frame may tell the card to draw for one picture: that with the colours, that of the depth before it, and that of
/// the shadows at one distance. The five kinds of surfaces and the two of ground make seven at most. When each quarter of the
/// ground is drawn by itself there are up to 64 more.
const FOR_A_PICTURE: usize = 7;
/// The sun has a picture of the shadows for each of so many distances.
const DISTANCES: usize = 4;
/// So many places may be written in a frame in which nothing moves but the camera: its own.
const WRITTEN: usize = 8;
/// So many places Bevy may look through in each frame to find what moved: the camera, the sun, the sky and the ground. The
/// things that stand there are not among them, and nor are the references that they show.
const LOOKED_AT: usize = 80;

/// A box with one of five kinds of surfaces. Each is a little larger than the one before, so all are different meshes.
fn model(number: u16) -> ModelPart {
    let half = 0.3 + 0.002 * f32::from(number);
    let sides = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ];
    let mut part = ModelPart::default();
    let (mut normals, mut uv) = (Vec::new(), Vec::new());
    for (side, way) in (0..).zip(sides) {
        let right = way.any_orthonormal_vector();
        let up = way.cross(right);
        for [x, y] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            part.positions
                .push(to_plugin((way + right * x + up * y) * half));
            normals.push([way.x, -way.z, way.y]);
            uv.push([x.max(0.0), y.max(0.0)]);
        }
        let corner = side * 4;
        let triangles = [[0, 1, 2], [0, 2, 3]];
        part.triangles
            .extend(triangles.map(|three| three.map(|one| one + corner)));
    }
    let corners = part.positions.len();
    let path = |name: &str| format!("textures\\made\\{name}.dds");
    let colours = TEXTURES[usize::from(number) % TEXTURES.len()];
    part.textures = vec![path(colours)];
    part.normals = Some(normals);
    part.uv = Some(uv);
    match number % 5 {
        1 => part.double_sided = true,
        2 => {
            part.alpha = Alpha {
                blend: false,
                test: Some(AlphaTest {
                    function: 4,
                    threshold: 100,
                }),
            }
        }
        3 => part.textures.push(path("up")),
        4 => part.colours = Some(vec![[0.5, 1.0, 0.5, 1.0]; corners]),
        _ => (),
    }
    part
}

/// The files of the models, for the archive of the world.
pub fn files() -> impl Iterator<Item = (String, Vec<u8>)> {
    (0..MODELS).map(|number| {
        let (parts, left_out) = (vec![model(number)], Vec::new());
        let file = Model { parts, left_out }.to_file();
        let bytes = file.and_then(|file| file.write()).unwrap();
        (format!("meshes/made/many{number}.nif"), bytes)
    })
}

/// The land of a cell: another texture for each of its quarters, with another one on half of it.
fn land(number: u32) -> RecordSpec {
    let land = RecordSpec::new(b"LAND", FIRST_LAND + number)
        .sub(b"VHGT", &encode_vhgt(&Heights::flat(0.0)));
    let points: Vec<_> = (0..8 * 17).map(|point| (point, 1.0)).collect();
    (0..4_u8).fold(land, |land, quarter| {
        let texture = |more: u32| FIRST_TEXTURE + (number + u32::from(quarter) + more) % 4;
        land.sub(b"BTXT", &encode_btxt(texture(0), quarter, -1))
            .sub(b"ATXT", &encode_atxt(texture(1), quarter, 0))
            .sub(b"VTXT", &encode_vtxt(&points))
    })
}

/// Where a thing stands, and in which of the sixteen cells that is.
fn stands(column: u16, row: u16) -> (Vec3, [i32; 2]) {
    let from_middle = |at: u16, all: u16| (f32::from(at) - f32::from(all) / 2.0) * APART;
    let (east, north) = (from_middle(column, ROW), from_middle(row, ROWS));
    #[allow(clippy::cast_possible_truncation, reason = "it is -2, -1, 0 or 1")]
    let grid = [east, north].map(|at| (at / CELL).floor() as i32);
    (Vec3::new(east, 0.4, -north), grid)
}

/// The plugin with the land.
pub fn plugin() -> PluginFile {
    let ids = |first: u32, count: u16| (first..).take(count.into());
    let models = (0..MODELS).zip(ids(FIRST_MODEL, MODELS));
    let models = models.map(|(number, id)| {
        let path = format!("made\\many{number}.nif\0");
        object(id).sub(b"MODL", path.as_bytes())
    });
    let models = models.fold(GroupSpec::top(b"STAT"), GroupSpec::record);

    // Two of them have directions, so there are two kinds of ground.
    let textures = (0..4_u32).map(|number| {
        let name = TEXTURES[number as usize % TEXTURES.len()];
        let [texture, set] = land_texture(FIRST_TEXTURE + number, &format!("made\\{name}.dds"));
        let set = if number < 2 {
            set.sub(b"TX01", b"made\\up.dds\0")
        } else {
            set
        };
        [texture, set]
    });
    let textures: Vec<_> = textures.collect();
    let group = |kind, at: usize| {
        let records = textures.iter().map(|both| both[at].clone());
        records.fold(GroupSpec::top(kind), GroupSpec::record)
    };

    let places = (0..ROWS).flat_map(|row| (0..ROW).map(move |column| stands(column, row)));
    let things: Vec<_> = (FIRST_THING..)
        .zip(places)
        .map(|(number, (place, grid))| {
            let model = FIRST_MODEL + number % u32::from(MODELS);
            (grid, thing(number, model, place, [0.0; 3], 1.0))
        })
        .collect();
    let grids = (-2..2).flat_map(|y| (-2..2).map(move |x| [x, y]));
    let cells = (0..).zip(grids).map(|(number, grid)| {
        let here = things.iter().filter(|(at, _)| *at == grid);
        let here = here.map(|(_, thing)| thing.clone());
        let held = std::iter::once(land(number)).chain(here).collect();
        CellSpec::new(cell(FIRST_CELL + number, Some(grid)), held)
    });
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let world = RecordSpec::new(b"WRLD", WORLD);
    PluginFile::new()
        .group(group(b"TXST", 1))
        .group(group(b"LTEX", 0))
        .group(models)
        .group(worldspace(world, stand_in, cells.collect()))
}

/// How many of these were written since a frame.
fn written<C: Component>(shown: &mut Shown, since: Tick) -> usize {
    let world = shown.app.world_mut();
    let now = world.change_tick();
    let mut all = world.query::<Ref<'_, C>>();
    let all = all.iter(world);
    all.filter(|one| one.last_changed().is_newer_than(since, now))
        .count()
}

/// Whether many materials are in one draw. Without lists of buffers each is drawn by itself: on the systems of Apple (see `InPlace`),
/// and with Direct3D 12.
pub fn has_lists(shown: &Shown) -> bool {
    let card = shown.app.world().resource::<RenderDevice>().features();
    cfg!(not(target_vendor = "apple")) && card.contains(WgpuFeatures::BUFFER_BINDING_ARRAY)
}

/// From its cell nine of the sixteen are near, with 6,300 of the things.
fn before_them() -> CameraState {
    CameraState {
        place: Vec3::new(0.0, 12.0, 57.0),
        rotation: Quat::from_rotation_x(-0.15),
        field_of_view: 0.9,
    }
}

/// How many meshes there are, and how many of them are seen by a camera or throw a shadow. The reflections of the water take theirs
/// from the same ones.
fn meshes(shown: &mut Shown) -> [usize; 2] {
    let world = shown.app.world_mut();
    let mut all = world.query_filtered::<&ViewVisibility, With<Mesh3d>>();
    let all: Vec<bool> = all.iter(world).map(|one| one.get()).collect();
    [all.len(), all.iter().filter(|is_seen| **is_seen).count()]
}

/// Whether the card finds out what is seen. Then every mesh counts as seen for the processor. Otherwise, as with Direct3D 12, only what
/// is in the picture does.
pub fn card_looks(shown: &mut Shown) -> bool {
    let world = shown.app.world_mut();
    let mut left_to_it = world.query_filtered::<(), (With<Mesh3d>, With<NoCpuCulling>)>();
    left_to_it.iter(world).next().is_some()
}

/// Whoever leaves the place sees nothing of it in the next one from the first frame on, though it takes some frames until all of its
/// things are taken away.
pub fn left_behind(shown: &mut Shown) {
    shown.go(Space::World(id(SLOT, WORLD)), before_them());
    shown.picture();
    let [there, seen] = meshes(shown);
    let enough = if card_looks(shown) { 5_000 } else { 3_000 };
    assert!(there > 5_000 && seen > enough, "{seen} of {there}");
    shown.go(Yard.space(), Yard.stands()[0].camera());
    let _ = Picture::at_once(&mut shown.app);
    let [there, seen] = meshes(shown);
    println!("{seen} of {there} meshes are seen in the first frame");
    assert!(there > 5_000, "all of them went in one frame");
    assert!(seen < 200, "{seen}");
    for _ in 0..20 {
        shown.app.update();
    }
    let [there, _] = meshes(shown);
    assert!(there < 500, "{there} are left");
}

/// 8,000 things are a few draws, and while the game goes on and the camera moves nobody writes to one of them.
pub fn few_draws(shown: &mut Shown) {
    shown.sky_at(0, civil(2281, 10, 19, 10.0));
    let mut camera = before_them();
    shown.go(Space::World(id(SLOT, WORLD)), camera);
    shown.ask(true);
    shown.picture();

    camera.place.x += 1.0;
    shown.app.insert_resource(camera);
    let since = shown.app.world_mut().increment_change_tick();
    let time = |time| TimeUpdateStrategy::ManualDuration(time);
    shown.app.insert_resource(time(Duration::from_millis(20)));
    // Nothing is drawn but for a picture.
    let _ = Picture::at_once(&mut shown.app);
    shown.app.insert_resource(time(Duration::ZERO));
    let places = written::<Transform>(shown, since);
    let in_world = written::<GlobalTransform>(shown, since);
    let work = Work::of(&shown.app);
    println!("{work:?}, {places} and {in_world} places were written");

    let world = shown.app.world_mut();
    let things = world.resource::<Scene>().frame().meshes.keys().len();
    let there = world.query::<&GlobalTransform>().iter(world).count();
    let looked_at = world.query::<&Transform>().iter(world).count();
    println!(
        "{things} things are {there} places, and Bevy looks at {looked_at} of them for what moved"
    );
    assert!(things > 6_000 && there > things);
    assert!(looked_at <= LOOKED_AT);
    assert!(places <= WRITTEN && in_world <= WRITTEN);
    // Something is drawn at all.
    assert!(work.picture >= 5 && work.before >= 5 && work.shadows >= 5);
    if has_lists(shown) {
        assert!(work.picture <= FOR_A_PICTURE && work.before <= FOR_A_PICTURE);
        assert!(work.shadows <= FOR_A_PICTURE * DISTANCES);
    }
    shown.ask(false);
    shown.real_sky(false);
    shown.finish_tick();
}
