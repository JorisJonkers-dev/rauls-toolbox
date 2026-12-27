// SPDX-License-Identifier: GPL-3.0-only

//! The step for how far above a surface the shadow on it is looked up. With much of it a low thing loses its shadow, and with
//! little of it a surface throws stripes on itself. So the step holds the number from both sides, and shows for one that is too
//! large and for one that is too small that it would see it.
//!
//! A pole stands on a foot as low as that of somebody, on ground that is flat. A wall and a slope are lit from the side.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};

use bevy::ecs::query::With;
use bevy::light::{Cascades, DirectionalLight};
use bevy::math::{Quat, Vec3};
use nvdata_nif::model::{Model, ModelPart};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::{CameraState, Sky};
use nvengine_render_wgpu::Picture;
use nvengine_wgpu_seam::SceneSun;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

use super::light::{in_the_dark, place, sunny};
use super::world::thing;
use super::{HEIGHT, Shown, WIDTH, seen};

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 9;
const ROOM: u32 = 1;
const SHEET: u32 = 0x10;
const POLE: u32 = 0x11;

/// How high the pole and its foot are, how wide both are, and how long the foot is, in metres.
const HIGH: f32 = 0.6;
const FOOT: f32 = 0.1;
const WIDE: f32 = 0.1;
const LONG: f32 = 1.0;

/// How far a sheet goes to each side, in metres.
const HALF: f32 = 100.0;
/// The ground, a wall and a slope: where each is, and how far it leans to the south. No light goes from one to another.
const SHEETS: [(Vec3, f32); 3] = [
    (Vec3::ZERO, 0.0),
    (Vec3::new(0.0, 0.0, -1000.0), FRAC_PI_2),
    (Vec3::new(0.0, 0.0, 1000.0), FRAC_PI_6),
];

pub fn plugin() -> PluginFile {
    let base = [SHEET, POLE].map(|number| {
        let path = format!("made\\foot{number}.nif\0");
        object(number).sub(b"MODL", path.as_bytes())
    });
    let sheets = (0x100..).zip(SHEETS);
    let sheets = sheets.map(|(number, (at, tilt))| {
        // About the axis to the east, and a file has it the other way round.
        thing(number, SHEET, at, [-tilt.to_degrees(), 0.0, 0.0], 1.0)
    });
    let things = sheets.chain([thing(0x110, POLE, Vec3::ZERO, [0.0; 3], 1.0)]);
    let room = RecordSpec::new(b"CELL", ROOM).sub(b"DATA", &[1]);
    PluginFile::new()
        .group(
            base.into_iter()
                .fold(GroupSpec::top(b"STAT"), GroupSpec::record),
        )
        .group(inner_cells(vec![CellSpec::new(room, things.collect())]))
}

/// A flat piece that faces this way.
fn side(way: Vec3, middle: Vec3, right: Vec3, up: Vec3, colour: f32) -> ModelPart {
    let corners = [-right - up, right - up, right + up, -right + up];
    ModelPart {
        positions: corners.map(|corner| to_plugin(middle + corner)).into(),
        normals: Some(vec![[way.x, -way.z, way.y]; 4]),
        colours: Some(vec![[colour, colour, colour, 1.0]; 4]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        ..ModelPart::default()
    }
}

/// A block that stands on the ground.
fn block(sides: Vec3) -> Vec<ModelPart> {
    let middle = Vec3::Y * sides.y / 2.0;
    let ways = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ];
    let one = |way: Vec3| {
        let right = way.any_orthonormal_vector();
        let up = way.cross(right);
        let half = sides / 2.0;
        side(way, middle + way * half, right * half, up * half, 0.0)
    };
    ways.map(one).into()
}

pub fn files() -> Vec<(String, Vec<u8>)> {
    let sheet = side(Vec3::Y, Vec3::ZERO, Vec3::X * HALF, Vec3::NEG_Z * HALF, 1.0);
    let mut pole = block(Vec3::new(WIDE, HIGH, WIDE));
    pole.extend(block(Vec3::new(WIDE, FOOT, LONG)));
    let file = |(number, parts)| {
        let left_out = Vec::new();
        let file = Model { parts, left_out }.to_file();
        let bytes = file.and_then(|file| file.write()).expect("it is sound");
        (format!("meshes/made/foot{number}.nif"), bytes)
    };
    [(SHEET, vec![sheet]), (POLE, pole)].map(file).into()
}

/// The sun is so low and so high, in degrees.
const HEIGHTS: [f32; 2] = [12.0, 35.0];
/// So many dots of the map a thing may lose of its height in its shadow. The engine loses 1.9 at most, and Bevy at least 2.4.
const LOST: f32 = 2.1;
/// So far from the foot its shadow begins at most, in metres.
const BEGINS: f32 = 0.01;
/// Two neighbouring points of a flat surface may differ by so many of 255. In the engine it is 3.
const STEP: u8 = 5;
/// The number of Bevy, with which a low thing loses more, and one with which surfaces have stripes.
const LARGE: f32 = 1.8;
const SMALL: f32 = 0.6;

/// The sun shines from so many degrees above a sheet that leans so far, from the west of it or turned from there.
fn sun(tilt: f32, turn: f32, degrees: f32) -> Sky {
    let (up, along) = degrees.to_radians().sin_cos();
    let from = Quat::from_rotation_y(turn) * Vec3::new(-along, up, 0.0);
    sunny(Quat::from_rotation_x(tilt) * from, true)
}

/// A camera so far from a place of a sheet that leans so far, looking straight at it.
fn before(at: Vec3, tilt: f32, far: f32) -> CameraState {
    let leans = Quat::from_rotation_x(tilt);
    CameraState {
        place: at + leans * Vec3::Y * far,
        rotation: leans * Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.6,
    }
}

/// How far from the foot its shadow begins, in metres, and how much of its height is not in the shadow, in dots of the map.
fn of_the_foot(shown: &mut Shown, degrees: f32) -> [f32; 2] {
    shown.app.insert_resource(sun(0.0, 0.0, degrees));
    // The pole is north of the middle of the picture, and the shadow goes to the east.
    let camera = before(Vec3::new(0.3, 0.0, LONG / 4.0), 0.0, 1.5);
    shown.app.insert_resource(camera);
    let picture = shown.picture();
    let row = picture.pixels().filter(|([_, y], _)| *y == HEIGHT / 2);
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let row = row.map(|([x, _], colour)| (x as f32 + 0.5, f32::from(colour[1])));
    let foot = seen(&camera, Vec3::X * WIDE / 2.0).x;
    let metre = seen(&camera, Vec3::X).x - seen(&camera, Vec3::ZERO).x;
    let row: Vec<_> = row.filter(|(x, _)| *x > foot).collect();
    let light = row.iter().map(|(_, light)| *light);
    let half = light
        .clone()
        .fold(f32::MAX, f32::min)
        .midpoint(light.fold(0.0, f32::max));
    let begins = row.iter().find(|(_, light)| *light < half);
    // The edge is between two pixels.
    let mut pairs = row.windows(2).map(|two| (two[0], two[1]));
    let ends = pairs.find(|(dark, lit)| dark.1 < half && lit.1 >= half);
    let (Some((begins, _)), Some((dark, lit))) = (begins, ends) else {
        panic!("the foot has a shadow: {row:?}")
    };
    let ends = dark.0 + (half - dark.1) / (lit.1 - dark.1);
    let high = (ends - foot) / metre * degrees.to_radians().tan();
    [(begins - 0.5 - foot) / metre, (FOOT - high) / dot(shown)]
}

/// How large a dot of the nearest map is, in metres.
fn dot(shown: &mut Shown) -> f32 {
    let world = shown.app.world_mut();
    let mut suns = world.query_filtered::<&Cascades, With<SceneSun>>();
    let maps = suns.single(world).unwrap().cascades.values().flatten();
    maps.map(|map| map.texel_size).fold(f32::MAX, f32::min)
}

/// The largest difference of two pixels beside each other or one above the other, of 255.
fn largest_step(picture: &Picture) -> u8 {
    let all: Vec<u8> = picture.pixels().map(|(_, colour)| colour[1]).collect();
    let wide = WIDTH as usize;
    let aside = all.chunks(wide).flat_map(|row| row.windows(2));
    let aside = aside.map(|two| two[0].abs_diff(two[1]));
    let down = all
        .iter()
        .zip(&all[wide..])
        .map(|(one, other)| one.abs_diff(*other));
    aside.chain(down).max().unwrap()
}

/// The largest step on the ground, the wall and the slope, in the second and the third map. In the nearest one the dots are so
/// small that there is less of it.
fn stripes(shown: &mut Shown) -> u8 {
    let mut worst = 0;
    for (at, tilt) in SHEETS {
        for (turn, far) in [(0.0, 90.0), (1.6, 45.0)] {
            shown.app.insert_resource(sun(tilt, turn, 30.0));
            // The pole and its shadow are not in the picture.
            let camera = before(at + Vec3::X * 60.0, tilt, far);
            shown.app.insert_resource(camera);
            worst = worst.max(largest_step(&shown.picture()));
        }
    }
    worst
}

/// Looks up shadows so far above a surface, and says how far that was before.
fn above(shown: &mut Shown, dots: f32) -> f32 {
    let world = shown.app.world_mut();
    let mut suns = world.query_filtered::<&mut DirectionalLight, With<SceneSun>>();
    let mut sun = suns.single_mut(world).unwrap();
    std::mem::replace(&mut sun.shadow_normal_bias, dots)
}

/// The shadow of a pole begins at its foot and has nearly all of the foot, and what the sun shines on has no stripes.
pub fn shadow(shown: &mut Shown) {
    let there = Space::Inside(id(SLOT, ROOM));
    in_the_dark(shown, there, CameraState::default(), |shown| {
        // As a room without a light of its own, it has the light of the sky.
        place(shown).light = None;
        let feet = |shown: &mut Shown| HEIGHTS.map(|degrees| of_the_foot(shown, degrees));
        let (own, step) = (feet(shown), stripes(shown));
        println!("{own:?} at the foot, and steps of {step}");
        for [begins, lost] in own {
            assert!(begins < BEGINS && lost < LOST, "{own:?}");
        }
        assert!(step <= STEP, "{step} of 255 between two points");

        let before = above(shown, LARGE);
        let far = feet(shown);
        println!("{far:?} with {LARGE}");
        assert!(far.iter().all(|[_, lost]| *lost > LOST), "{far:?}");
        above(shown, SMALL);
        let step = stripes(shown);
        println!("steps of {step} with {SMALL}");
        assert!(step > STEP);
        above(shown, before);
        shown.app.insert_resource(Sky(None));
    });
}
