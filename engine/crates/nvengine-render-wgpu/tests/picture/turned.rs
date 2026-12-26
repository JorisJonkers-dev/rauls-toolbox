// SPDX-License-Identifier: GPL-3.0-only

//! The steps with things that are turned and have a size of their own. They hang in a worldspace without any land, so that
//! nothing but the sky is behind them.
//!
//! What is seen comes from the plugin through the simulation, the scene and the renderer. What is solid is made here from the
//! same angles, with the same function as in a game. So both agree only when each of them turns a thing the same way.

use std::sync::Arc;

use bevy::math::{Mat3, Quat, Vec2, Vec3};
use nvdata_nif::model::{Model, ModelPart, Transform};
use nvdata_nif::solid::{Filter, Form, Material, SolidBody, SolidModel, SolidShape};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::CameraState;
use nvengine_world::axes::{to_bevy, to_plugin};
use nvsim_physics::{
    Body, CellKey, Contents, Motion, Rules, Shapes, Solids, Thing, Wish, step_body,
};
use nvsim_testkit::{CellSpec, id, object, worldspace};
use nvsim_world::{Space, Turn};

use super::world::thing;
use super::{Area, HEIGHT, ROOM, Shown, WIDTH, area, blue, is_block, red, seen, yellow};

/// The slot of the plugin, and what is in it: the worldspace, the arrow and the crate.
const SLOT: u32 = 3;
const SPACE: u32 = 1;
const ARROW: u32 = 0x10;
const CRATE: u32 = 0x11;

/// The arrow has a mark at each of its ends, so that every way of turning it looks different: a red one ahead, a blue one to
/// its right and a yellow one above it, in units of a plugin file. In the picture a mark is a cube, and to a body it is a ball.
const MARKS: [(Seen, [f32; 3], [f32; 3]); 3] = [
    (red, [0.0, 84.0, 0.0], [0.8, 0.02, 0.02]),
    (blue, [49.0, 0.0, 0.0], [0.02, 0.1, 0.9]),
    (yellow, [0.0, 0.0, 63.0], [0.95, 0.85, 0.05]),
];
/// Half of the side of a cube, and the radius of a ball.
const HALF: f32 = 8.0;

type Seen = fn([f32; 3]) -> bool;

/// The arrows: metres to the east, degrees about each axis, and how many times as large as the model it is. No mark hides
/// another one, neither from the south nor from above.
const ARROWS: [(f32, [f32; 3], f32); 5] = [
    (-20.0, [0.0; 3], 1.0),
    (-10.0, [20.0, 0.0, 0.0], 1.0),
    (0.0, [0.0, 35.0, 0.0], 1.0),
    (10.0, [0.0, 0.0, -35.0], 1.0),
    (20.0, [40.0, 25.0, 70.0], 1.5),
];

/// The crates, a metre along each side: where the middle is, and how many times as large as the model it is.
const SMALL: (Vec3, f32) = (Vec3::new(0.0, 100.0, 0.0), 0.5);
const LARGE: (Vec3, f32) = (Vec3::new(20.0, 100.0, 0.0), 3.0);
/// A long and thin one that stands upright, because it is turned about the axis to the north.
const POST: (Vec3, f32) = (Vec3::new(40.0, 100.0, 0.0), 1.0);
/// How long it is, in metres.
const LONG: f32 = 8.0;

/// The plugin with all of them.
pub fn plugin() -> PluginFile {
    let base = [ARROW, CRATE, CRATE + 1].map(|number| object(number).sub(b"MODL", &path(number)));
    let arrows = ARROWS.map(|(east, degrees, size)| (ARROW, Vec3::X * east, degrees, size));
    let crates = [SMALL, LARGE].map(|(middle, size)| (CRATE, middle, [0.0; 3], size));
    let post = (CRATE + 1, POST.0, [0.0, 90.0, 0.0], POST.1);
    let things = arrows.into_iter().chain(crates).chain([post]);
    let things = (0x100..).zip(things);
    let things = things
        .map(|(number, (base, place, degrees, size))| thing(number, base, place, degrees, size));
    let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", SPACE + 1), Vec::new());
    stand_in.persistent = things.collect();
    let world = RecordSpec::new(b"WRLD", SPACE);
    PluginFile::new()
        .group(
            base.into_iter()
                .fold(GroupSpec::top(b"STAT"), GroupSpec::record),
        )
        .group(worldspace(world, stand_in, Vec::new()))
}

/// The path of a model below its folder, as a record has it.
fn path(number: u32) -> Vec<u8> {
    format!("made\\turned{number}.nif\0").into_bytes()
}

/// The models, for the archive of the world.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let arrow = MARKS.map(|(_, middle, colour)| block(middle, [HALF; 3], colour));
    let red = MARKS[0].2;
    let models = [
        (ARROW, arrow.to_vec()),
        (CRATE, vec![block([0.0; 3], [35.0; 3], red)]),
        (
            CRATE + 1,
            vec![block([0.0; 3], [35.0 * LONG, 7.0, 7.0], red)],
        ),
    ];
    let file = |(number, parts)| {
        let left_out = Vec::new();
        let file = Model { parts, left_out }.to_file();
        let bytes = file.and_then(|file| file.write());
        let bytes = bytes.expect("the model is sound");
        (format!("meshes/made/turned{number}.nif"), bytes)
    };
    models.map(file).into()
}

/// A block of one colour. All numbers are those of a plugin file.
fn block(middle: [f32; 3], half: [f32; 3], [r, g, b]: [f32; 3]) -> ModelPart {
    // The corners of each side: bit 0 of a number is for X, bit 1 for Y and bit 2 for Z.
    const SIDES: [[u16; 4]; 6] = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    let corner = |number: usize| {
        [0, 1, 2].map(|axis| {
            if number >> axis & 1 == 0 {
                -half[axis]
            } else {
                half[axis]
            }
        })
    };
    ModelPart {
        transform: Transform {
            translation: middle,
            ..Transform::default()
        },
        positions: (0..8).map(corner).collect(),
        // Each corner faces away from the middle, which is good enough to tell the colour.
        normals: Some((0..8).map(corner).collect()),
        colours: Some(vec![[r, g, b, 1.0]; 8]),
        triangles: SIDES
            .iter()
            .flat_map(|[a, b, c, d]| [[*a, *b, *c], [*a, *c, *d]])
            .collect(),
        ..ModelPart::default()
    }
}

fn space() -> Space {
    Space::World(id(SLOT, SPACE))
}

/// A camera so far from a place, which is in the middle of the picture. It looks to the north, or straight down.
fn from(place: Vec3, far: f32, down: bool) -> CameraState {
    let (away, turn) = if down {
        (Vec3::Y, -std::f32::consts::FRAC_PI_2)
    } else {
        (Vec3::Z, 0.0)
    };
    CameraState {
        place: place + away * far,
        rotation: Quat::from_rotation_x(turn),
        ..CameraState::default()
    }
}

/// The way in which a camera looks at a place of the picture.
#[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
fn through(camera: &CameraState, at: Vec2) -> Vec3 {
    let half = Vec2::new(WIDTH as f32, HEIGHT as f32) / 2.0;
    let aside = (at - half) * (camera.field_of_view / 2.0).tan() / half.y;
    camera.rotation * Vec3::new(aside.x, -aside.y, -1.0).normalize()
}

/// The place that two cameras see at these places of their pictures: the middle between the two ways where they are nearest.
fn both_see(views: [(&CameraState, Vec2); 2]) -> Vec3 {
    let [one, other] = views.map(|(camera, at)| (camera.place, through(camera, at)));
    let between = other.0 - one.0;
    let across = one.1.cross(other.1);
    let along = |way: Vec3| between.cross(way).dot(across) / across.length_squared();
    let places = [
        one.0 + one.1 * along(other.1),
        other.0 + other.1 * along(one.1),
    ];
    assert!(places[0].distance(places[1]) < 0.08, "{places:?}");
    places[0].midpoint(places[1])
}

/// What is solid when this is the only thing in the world.
fn solid(
    at: Vec3,
    turn: Turn,
    size: f32,
    half: f32,
    shapes: Option<Arc<Shapes>>,
) -> [Arc<Solids>; 1] {
    let at = to_plugin(at);
    let axes = turn.axes().map(Vec3::from_array);
    let [x, y, z] = axes;
    let turn = Quat::from_mat3(&Mat3::from_cols(x, y, z)).to_array();
    let (low, high) = ([-half; 3], [half; 3]);
    #[rustfmt::skip]
    let thing = Thing { id: id(SLOT, 0x100), at, turn, size, low, high, shapes };
    let cell = CellKey::at(id(SLOT, SPACE), false, at).unwrap();
    let things = [thing].into();
    [Arc::new(Solids::of(cell, Contents { land: None, things }))]
}

/// Where a body comes to rest that is let go here, or nothing when it falls past everything. All of it is in metres.
fn rests(rules: &Rules, at: Vec3, solids: &[Arc<Solids>]) -> Option<Vec3> {
    let mut body = Body {
        at: to_plugin(at),
        motion: Motion::default(),
    };
    for _ in 0..90 {
        body = step_body(body, Wish::default(), rules, 1.0 / 60.0, solids);
    }
    body.motion.on_ground.then(|| to_bevy(body.at))
}

/// The marks of the arrow for a body.
fn balls() -> Arc<Shapes> {
    let ball = |(_, middle, _): (Seen, [f32; 3], [f32; 3])| SolidShape {
        place: Transform {
            translation: middle,
            ..Transform::default()
        },
        material: Material::default(),
        filter: None,
        form: Form::Ball { radius: HALF },
    };
    let body = SolidBody {
        filter: Filter::default(),
        shapes: MARKS.map(ball).to_vec(),
        ..SolidBody::default()
    };
    Arc::new(Shapes::of(&SolidModel {
        bodies: vec![body],
        ..SolidModel::default()
    }))
}

pub fn arrows(shown: &mut Shown) {
    // Somebody very small, so that it stands on the top of a ball.
    let rules = Rules {
        height: 6.0,
        radius: 2.0,
        ..Rules::default()
    };
    let balls = balls();
    let mut other_way = 0;
    for (east, degrees, size) in ARROWS {
        let at = Vec3::X * east;
        let cameras = [false, true].map(|down| from(at, 5.0, down));
        let pictures = cameras.map(|camera| {
            shown.go(space(), camera);
            shown.picture()
        });
        let turn = |sign: f32| Turn::new(degrees.map(|angle| (sign * angle).to_radians())).unwrap();
        let there = solid(at, turn(1.0), size, 0.0, Some(Arc::clone(&balls)));
        let turned_back = solid(at, turn(-1.0), size, 0.0, Some(Arc::clone(&balls)));
        for (number, (colour, ..)) in MARKS.into_iter().enumerate() {
            let views = [0, 1].map(|view| {
                let mark = area(&pictures[view], colour).expect("the mark is seen");
                (&cameras[view], mark.middle())
            });
            let mark = both_see(views);
            // It is let go a little above the mark, and stands on it.
            let top = Vec3::Y * (HALF * size / 70.0);
            let start = mark + top + Vec3::Y * 0.1;
            let stands = rests(&rules, start, &there);
            let what = || format!("{degrees:?}, mark {number} at {mark}: {stands:?}");
            let stands = stands.unwrap_or_else(|| panic!("{}", what()));
            assert!(stands.distance(mark + top) < 0.05, "{}", what());
            let stands = rests(&rules, start, &turned_back);
            other_way += usize::from(stands.is_none_or(|at| at.distance(mark + top) >= 0.05));
        }
    }
    // Two marks of each arrow with one angle are elsewhere when it is turned the other way, and all three of the last one.
    assert_eq!(other_way, 9);
}

pub fn sizes(shown: &mut Shown) {
    let rules = Rules::default();
    let out = rules.radius / 70.0;
    for (middle, size) in [SMALL, LARGE] {
        let half = size / 2.0;
        // As high as its upper side, so that nothing of that side is seen.
        let camera = CameraState {
            place: middle + Vec3::new(0.0, half, half + 4.0 * size),
            ..CameraState::default()
        };
        shown.go(space(), camera);
        let drawn = area(&shown.picture(), red).unwrap();
        assert!(
            is_block(&drawn, &camera, middle, Vec3::splat(size)),
            "{drawn:?}"
        );
        // Who falls on it stands where its upper edge is seen.
        let solids = solid(middle, Turn::NONE, size, 35.0, None);
        let front = Vec3::Z * half;
        let stands = rests(&rules, middle + Vec3::Y * (half + 0.3), &solids).unwrap();
        let feet = seen(&camera, stands + front);
        assert!((feet.y - drawn.from.y).abs() < ROOM, "{feet} {drawn:?}");
        // Who goes against it from the west stops where its side is seen.
        let mut body = Body {
            at: to_plugin(middle + Vec3::new(-half - out - 0.5, -0.5, 0.0)),
            motion: Motion::default(),
        };
        let wish = Wish {
            walk: [1.0, 0.0],
            jump: false,
        };
        // Nothing is below him, so he falls a little on his way.
        let walks = Rules {
            pull: 0.1,
            steering: 7000.0,
            ..rules
        };
        for _ in 0..30 {
            body = step_body(body, wish, &walks, 1.0 / 60.0, &solids);
        }
        let side = seen(&camera, to_bevy(body.at) + front + Vec3::X * out);
        assert!((side.x - drawn.from.x).abs() < ROOM, "{side} {drawn:?}");
    }
}

/// What is out of the picture is not drawn. That is worked out from the box around a thing, and with the box of its model, not
/// turned and not grown, both of these would be left out.
pub fn at_the_edge(shown: &mut Shown) {
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let (wide, high) = (WIDTH as f32, HEIGHT as f32);
    let mut look = |at: Vec3| -> Area {
        shown.go(space(), from(at, 5.0, false));
        area(&shown.picture(), red).expect("a part of it is seen")
    };
    // The side of the crate is 2.2 metres to the right of the middle, and at its far end the picture is 3.6 metres wide on
    // that side. One that had not grown would begin at 3.2 metres, and the picture would end at 3.0.
    let large = look(LARGE.0 - Vec3::X * 3.7);
    assert!(
        large.from.x > 0.75 * wide && large.to.x >= wide,
        "{large:?}"
    );
    // The picture ends 2.1 metres above the middle. The lower end of the post is there, and its middle is not. Before it was
    // turned it was nowhere lower than 2.9 metres.
    let post = look(POST.0 - Vec3::Y * 3.0);
    assert!(post.from.y <= 0.0 && post.to.y > 0.7 * high, "{post:?}");
}
