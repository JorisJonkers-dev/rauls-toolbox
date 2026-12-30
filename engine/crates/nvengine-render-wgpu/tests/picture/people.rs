// SPDX-License-Identifier: GPL-3.0-only

//! The steps with made-up people, who hang high above the world with nothing but the sky around them.
//!
//! Their lower arms are red and nothing else of them is, so a test finds an arm by its colour.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use bevy::diagnostic::FrameCount;
use bevy::math::{DVec3, Quat, Vec2, Vec3};
use bevy::pbr::SkinUniforms;
use bevy::render::RenderApp;
use nvdata_face::Moves;
use nvdata_face::egm::Shapes;
use nvdata_face::egt::{Colours, Shade};
use nvdata_nif::figure::{Figure, FigurePart, Node};
use nvdata_nif::model::{Model, ModelPart};
use nvdata_resolve::FormId;
use nvengine_render::{
    CameraState, FaceNumbers, FigureState, Figures, InstanceId, ModelChanges, PartsOf, SkinModel,
};
use nvengine_render_wgpu::Picture;
use nvengine_testkit::person::{
    ARMS, Clothes, HEAD, Stance, body, body_with, bone, head, person, skeleton,
};
use nvengine_world::CameraSpace;
use nvengine_world::axes::to_plugin;
use nvsim_almanac::refracted;

use super::sky::civil;
use super::{Area, POST, Place, Shown, Yard, area, blue, green, is_block, magenta, red, seen};

const BODY: &str = "meshes\\made\\body.nif";
/// The same body, and its cloth is seen from the inside too. That needs another shader.
const LINED: &str = "meshes\\made\\lined.nif";
/// It has a file, and there is no model in it.
const DAMAGED: &str = "meshes\\made\\damaged.nif";
/// White hair that hangs from no bone, with the files of a face beside it.
const HAIR: &str = "meshes\\made\\hair.nif";
const SHAPES: &str = "meshes\\made\\hair.egm";
const COLOURS: &str = "meshes\\made\\hair.egt";
/// A green block without a bone, whose file says that it hangs from the left hand.
const LAMP: &str = "meshes\\made\\lamp.nif";
/// Where they hang. The ground is far below the picture.
pub const HIGH: Vec3 = Vec3::new(0.0, 500.0, 0.0);
/// How far the camera is from them.
const FAR: f32 = 20.0;

/// The files of the made-up person, for the archive of the world.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let clothes = Clothes {
        hair: [0.2; 3],
        skin: [0.8, 0.7, 0.6],
        shirt: [0.8; 3],
        sleeves: [0.9, 0.05, 0.05],
        trousers: [0.3, 0.3, 0.35],
        shoes: [0.2; 3],
    };
    let damaged = ("meshes/made/damaged.nif".to_owned(), b"no model".to_vec());
    let lined = body_with("lined", &clothes, |figure| {
        figure.parts[0].part.double_sided = true;
    });
    let [shapes, colours] = face();
    vec![
        skeleton(),
        body("body", &clothes),
        lined,
        damaged,
        ("meshes/made/hair.nif".to_owned(), hair()),
        ("meshes/made/lamp.nif".to_owned(), lamp()),
        ("meshes/made/hair.egm".to_owned(), shapes),
        ("meshes/made/hair.egt".to_owned(), colours),
    ]
}

/// The middle of the hair on a body that stands, and its sides.
const TOP: Vec3 = Vec3::new(0.0, 1.95, 0.0);
pub const SIDES: Vec3 = Vec3::new(0.4, 0.3, 0.4);

/// A white block on the head, as large as [`SIDES`]. Its file has no bone, and its places count from the head.
fn hair() -> Vec<u8> {
    let head = Vec3::from(Stance::default().places()[HEAD].translation);
    let model = Model {
        parts: vec![block(TOP - head)],
        left_out: Vec::new(),
    };
    model.to_file().and_then(|file| file.write()).unwrap()
}

/// See [`LAMP`]. It is as large as the hair, and its middle is in the hand.
fn lamp() -> Vec<u8> {
    let part = block(Vec3::ZERO);
    let corners = part.positions.len();
    let part = ModelPart {
        colours: Some(vec![[0.05, 0.7, 0.05, 1.0]; corners]),
        ..part
    };
    let figure = Figure {
        nodes: vec![Node::default()],
        parts: vec![FigurePart {
            node: Some(0),
            part,
            ..FigurePart::default()
        }],
        hangs_from: Some(bone(ARMS[0] + 2).to_owned()),
        left_out: Vec::new(),
    };
    figure.to_file().and_then(|file| file.write()).unwrap()
}

/// A block with this middle, as large as [`SIDES`].
fn block(middle: Vec3) -> ModelPart {
    let mut part = ModelPart {
        normals: Some(Vec::new()),
        uv: Some(Vec::new()),
        ..ModelPart::default()
    };
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for out in [axis, -axis] {
            let across = out.any_orthonormal_vector();
            let along = out.cross(across);
            let first = u16::try_from(part.positions.len()).unwrap();
            for corner in [
                -across - along,
                across - along,
                across + along,
                along - across,
            ] {
                let place = middle + (out + corner) * SIDES / 2.0;
                part.positions.push(to_plugin(place));
                let normal = to_plugin(out).map(|number| number / 70.0);
                part.normals.as_mut().unwrap().push(normal);
                part.uv.as_mut().unwrap().push([0.5; 2]);
            }
            let corners = [[0, 1, 2], [0, 2, 3]];
            let corners = corners.map(|all: [u16; 3]| all.map(|corner| first + corner));
            part.triangles.extend(corners);
        }
    }
    part
}

/// A face whose first number moves all of the hair by 35 centimetres to the right, and whose first colour takes red and green
/// away from it.
fn face() -> [Vec<u8>; 2] {
    let right = Moves {
        scale: 0.1,
        steps: vec![[245, 0, 0]; 24],
    };
    let shapes = Shapes {
        vertices: 24,
        symmetric: vec![right],
        ..Shapes::default()
    };
    let blue = Shade {
        scale: 2.0,
        red: vec![-60; 4],
        green: vec![-60; 4],
        blue: vec![0; 4],
    };
    let colours = Colours {
        rows: 2,
        columns: 2,
        symmetric: vec![blue],
        ..Colours::default()
    };
    [shapes.write().unwrap(), colours.write().unwrap()]
}

pub fn show(shown: &mut Shown, people: impl IntoIterator<Item = FigureState>) {
    let id = |number: u32| InstanceId(FormId::from_parts(0, 0x900 + number).unwrap());
    let people = (0..).zip(people).map(|(number, state)| (id(number), state));
    shown.app.insert_resource(Figures(people.collect()));
}

/// A camera south of them that sees so many metres from the lower edge of the picture to the upper one.
pub fn camera(middle: Vec3, high: f32) -> CameraState {
    CameraState {
        place: middle + Vec3::Z * FAR,
        rotation: Quat::IDENTITY,
        field_of_view: 2.0 * (high / 2.0 / FAR).atan(),
    }
}

/// The pixels that are not the sky, which is in the upper left corner.
fn somebody(picture: &Picture) -> Option<Area> {
    let [r, g, b, _] = picture.pixels().next()?.1;
    let sky = [r, g, b].map(f32::from);
    area(picture, |colour| {
        let off = |one: usize| (colour[one] - sky[one]).abs() > 3.0;
        (0..3).any(off)
    })
}

/// Whether an area is that of something long, from one end to the other, to 5 centimetres. Each end has its place and half of
/// its width. Skin is soft at a joint, so it is a little rounder there.
fn is_between(area: &Area, camera: &CameraState, ends: [(Vec3, f32); 2]) -> bool {
    let [(from, _), (to, _)] = ends;
    let room = 0.05 * seen(camera, from + Vec3::X).distance(seen(camera, from));
    let across = (to - from).cross(Vec3::Z).normalize();
    let corners =
        ends.map(|(end, wide)| [-wide, wide].map(|wide| seen(camera, end + across * wide)));
    let corners = corners.as_flattened().iter().copied();
    let from = corners.clone().reduce(Vec2::min).unwrap();
    let to = corners.reduce(Vec2::max).unwrap();
    area.from.distance(from) < room && area.to.distance(to) < room
}

/// Bent like this, the arm that is towards the camera, of somebody who looks to the right and hangs there.
pub fn bent(at: Vec3, angle: f32) -> (FigureState, [(Vec3, f32); 2]) {
    let arm = ARMS[1];
    let turn = Quat::from_rotation_x(angle);
    let stance = Stance::default().with(arm + 1, turn);
    let state = person(at, -FRAC_PI_2, &[BODY], &stance);
    let bones = stance.places();
    let place = |bone: usize| state.place + state.rotation * Vec3::from(bones[bone].translation);
    let ends = [(place(arm + 1), 0.045), (place(arm + 2), 0.035)];
    (state, ends)
}

/// The plain figure is as large as it is and where it is. When the files of a skin come, no frame is without anybody.
pub fn comes_in(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let there = camera(HIGH + Vec3::Y * 0.9, 2.4);
    shown.app.insert_resource(there);
    let (state, arm) = bent(HIGH, 0.5);
    let plain = FigureState {
        skin: None,
        ..state.clone()
    };
    show(shown, [plain]);
    let picture = shown.picture();
    let body = somebody(&picture).unwrap();
    // The nose of the head looks to the right and is not farther out than the body.
    let ends = [(HIGH, 0.25), (HIGH + Vec3::Y * 1.78, 0.25)];
    assert!(is_between(&body, &there, ends), "{body:?}");
    assert!(area(&picture, red).is_none());

    show(shown, [state]);
    let mut frames = 0;
    // The plain figure hides a part of the arm for as long as it is there.
    let done = loop {
        let picture = Picture::at_once(&mut shown.app);
        let body = somebody(&picture).expect("somebody is there in every frame");
        // Less than the body has, and that is slimmer than the plain figure. A quarter of the pixels at this size.
        assert!(body.pixels > 375, "{frames}: {body:?}");
        frames += 1;
        assert!(frames < 100_000, "the skin never comes");
        if area(&picture, red).is_some_and(|area| is_between(&area, &there, arm)) {
            break picture;
        }
        std::thread::yield_now();
    };
    assert_eq!(done, shown.picture());
    shown.app.insert_resource(before);
}

/// The first skin of its kind comes behind the camera. When the camera turns to it, it is there from the first frame on.
pub fn out_of_sight(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let there = camera(HIGH + Vec3::Y * 0.9, 2.4);
    shown.app.insert_resource(CameraState {
        rotation: Quat::from_rotation_y(PI),
        ..there
    });
    let (mut state, arm) = bent(HIGH, 0.5);
    state.skin.as_mut().unwrap().models = [LINED.into()].into();
    show(shown, [state]);
    assert!(somebody(&shown.picture()).is_none());
    shown.app.insert_resource(there);
    let picture = Picture::at_once(&mut shown.app);
    let sleeve = area(&picture, red).unwrap();
    assert!(is_between(&sleeve, &there, arm), "{sleeve:?}");
    assert_eq!(picture, shown.picture());
    shown.app.insert_resource(before);
}

/// An arm bends from one frame to the next, and is where the pose of that very frame has it.
pub fn bends(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let there = camera(HIGH + Vec3::Y * 1.1, 1.3);
    shown.app.insert_resource(there);
    let frames = |shown: &Shown| shown.app.world().resource::<FrameCount>().0;
    for (aside, angle) in [(0.0, 0.0), (0.0, 1.2), (0.3, 2.0), (-0.1, 0.4), (-0.1, 1.6)] {
        let (state, arm) = bent(HIGH + Vec3::X * aside, angle);
        show(shown, [state]);
        let before = frames(shown);
        let picture = Picture::at_once(&mut shown.app);
        assert_eq!(frames(shown), before + 1);
        let sleeve = area(&picture, red).unwrap();
        assert!(is_between(&sleeve, &there, arm), "{angle}: {sleeve:?}");
    }
    shown.app.insert_resource(before);
}

/// The numbers of a face for a file.
fn numbers(file: &str, both_sides: &[f32]) -> Arc<FaceNumbers> {
    Arc::new(FaceNumbers {
        file: file.into(),
        both_sides: both_sides.to_vec(),
        one_side: Vec::new(),
    })
}

/// Somebody with hair that has these changes.
fn haired(at: Vec3, changes: ModelChanges, stance: &Stance) -> FigureState {
    let mut state = person(at, 0.0, &[BODY], stance);
    let hair = SkinModel {
        path: HAIR.into(),
        changes: Some(Arc::new(ModelChanges {
            on_head: Some(head().into()),
            ..changes
        })),
    };
    state.skin.as_mut().unwrap().models = [BODY.into(), hair].into();
    state
}

/// Somebody whose hair has a shape, a shade and a colour of its own, and where the middle of the hair is.
pub fn with_own_looks(at: Vec3) -> (FigureState, Vec3) {
    let changes = ModelChanges {
        tint: Some([110, 110, 230]),
        shade: Some((PartsOf::All, numbers(COLOURS, &[1.0]))),
        shape: Some(numbers(SHAPES, &[1.0])),
        ..ModelChanges::default()
    };
    let state = haired(at, changes, &Stance::default());
    (state, at + TOP + Vec3::X * (24.5 / 70.0))
}

/// Hair has the colour of its record, skin is shaded and a head has its shape by the numbers of a face. What hangs from no bone
/// goes with the head.
pub fn own_looks(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let there = camera(HIGH + Vec3::Y * 1.6, 1.6);
    shown.app.insert_resource(there);
    let mut with = |state: FigureState| {
        show(shown, [state]);
        shown.picture()
    };

    let tinted = |tint| ModelChanges {
        tint: Some(tint),
        ..ModelChanges::default()
    };
    let upright = Stance::default();
    let picture = with(haired(HIGH, tinted([30, 170, 40]), &upright));
    let hair = area(&picture, green).unwrap();
    assert!(is_block(&hair, &there, HIGH + TOP, SIDES), "{hair:?}");
    // Another person has another colour in the same frame that shows it.
    let picture = with(haired(HIGH, tinted([200, 40, 30]), &upright));
    assert!(area(&picture, green).is_none());

    // On something this dark a shade that takes away half is not black, as it would be if it was taken off.
    let (shaded, there_now) = with_own_looks(HIGH);
    let picture = with(shaded);
    let dark_blue =
        |colour: [f32; 3]| blue(colour) && colour[0] > 10.0 && colour[0] < 0.4 * colour[2];
    let moved = area(&picture, dark_blue).unwrap();
    assert!(is_block(&moved, &there, there_now, SIDES), "{moved:?}");

    // A head that lies on its side takes the hair along.
    let aside = Stance::default().with(HEAD, Quat::from_rotation_z(FRAC_PI_2));
    let neck = Vec3::from(aside.places()[HEAD].translation);
    let hair = area(&with(haired(HIGH, tinted([30, 170, 40]), &aside)), green).unwrap();
    let middle = neck + Quat::from_rotation_z(FRAC_PI_2) * (TOP - neck);
    let sides = Vec3::new(SIDES.y, SIDES.x, SIDES.z);
    assert!(is_block(&hair, &there, HIGH + middle, sides), "{hair:?}");
    shown.app.insert_resource(before);
}

/// A creature of two parts, one with bones and one that hangs from the bone that its file names. Both are where the pose has
/// them, in the frame of that pose.
pub fn hangs(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let there = camera(HIGH + Vec3::Y * 1.1, 2.6);
    shown.app.insert_resource(there);
    let [elbow, hand] = [1, 2].map(|below| ARMS[0] + below);
    let lies = Vec3::new(SIDES.y, SIDES.x, SIDES.z);
    for (turns, sides) in [(0.0, SIDES), (FRAC_PI_2, lies), (PI, SIDES)] {
        // The whole arm to the side, and up.
        let turn = Quat::from_rotation_z(-turns);
        let stance = Stance::default().with(ARMS[0], turn);
        show(shown, [person(HIGH, PI, &[BODY, LAMP], &stance)]);
        let picture = shown.picture();
        let state = person(HIGH, PI, &[], &stance);
        let places = stance.places();
        let place =
            |bone: usize| state.place + state.rotation * Vec3::from(places[bone].translation);
        let lamp = area(&picture, green).unwrap();
        assert!(
            is_block(&lamp, &there, place(hand), sides),
            "{turns}: {lamp:?}"
        );
        // A sleeve of the body is between the elbow and the lamp.
        let sleeve = area(&picture, red).unwrap();
        let elbow = seen(&there, place(elbow));
        let room = Vec2::splat(6.0);
        assert!(sleeve.from.cmple(elbow + room).all() && sleeve.to.cmpge(elbow - room).all());
    }
    shown.app.insert_resource(before);
}

/// Without a skeleton a body stands as its file has it, and in the place of a body that is missing or damaged is the cube.
pub fn wrong_files(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let there = camera(HIGH + Vec3::Y * 0.9, 2.4);
    shown.app.insert_resource(there);
    let (state, _) = bent(HIGH, 1.5);
    let mut boneless = state.clone();
    boneless.skin.as_mut().unwrap().skeleton = "meshes\\made\\no bones.nif".into();
    show(shown, [boneless]);
    let picture = shown.picture();
    let hangs = bent(HIGH, 0.0).1;
    let sleeve = area(&picture, red).unwrap();
    assert!(is_between(&sleeve, &there, hangs), "{sleeve:?}");
    let there = camera(HIGH, 2.4);
    shown.app.insert_resource(there);
    for path in [DAMAGED, "meshes\\made\\nobody.nif"] {
        let mut other = state.clone();
        other.skin.as_mut().unwrap().models = [path.into()].into();
        show(shown, [other]);
        // It is on the first bone, which is between the feet.
        let cube = area(&shown.picture(), magenta).unwrap();
        assert!(is_block(&cube, &there, HIGH, Vec3::ONE), "{path}: {cube:?}");
    }
    shown.app.insert_resource(before);
}

/// The skins of which Bevy keeps bones on the graphics card.
fn uploaded(shown: &Shown) -> usize {
    let drawing = shown.app.sub_app(RenderApp).world();
    drawing.resource::<SkinUniforms>().all_skins().count()
}

/// Only who is in the picture has bones on the graphics card, and nobody who left.
pub fn forty(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let there = camera(HIGH + Vec3::Y * 0.9, 12.0);
    let square = |along: f32| {
        (0..40_u8).map(move |number| {
            let [east, south] = [number % 8, number / 8].map(|step| f32::from(step) * 1.2);
            let at = HIGH + Vec3::new(east - 4.2, 0.0, -south);
            person(at, f32::from(number), &[BODY], &Stance::walks(along))
        })
    };
    shown.app.insert_resource(there);
    show(shown, square(0.0));
    let ahead = shown.picture();
    assert_eq!(uploaded(shown), 40);
    show(shown, square(0.3));
    assert_ne!(shown.picture(), ahead);
    // Another way round everybody is behind the camera.
    shown.app.insert_resource(CameraState {
        rotation: Quat::from_rotation_y(PI),
        ..there
    });
    show(shown, square(0.6));
    assert!(somebody(&shown.picture()).is_none());
    assert_eq!(uploaded(shown), 0);
    shown.app.insert_resource(there);
    show(shown, square(0.0));
    assert_eq!(shown.picture(), ahead);
    show(shown, square(0.0).skip(1));
    assert_ne!(shown.picture(), ahead);
    assert_eq!(uploaded(shown), 39);
    show(shown, []);
    assert!(somebody(&shown.picture()).is_none());
    assert_eq!(uploaded(shown), 0);
    shown.app.insert_resource(before);
}

/// The shadow of a plain figure and of a skin lies on the ground away from the sun, and the plain sky throws none.
pub fn shadows(shown: &mut Shown) {
    let world = shown.app.world();
    let before = (
        *world.resource::<CameraState>(),
        *world.resource::<CameraSpace>(),
    );
    shown.app.insert_resource(CameraSpace(Some(Yard.space())));
    // South of the post, where nothing else is.
    let feet = Vec3::new(POST.middle.x, 0.0, POST.middle.z + 3.0);
    let camera = CameraState {
        place: feet.with_y(20.0),
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.4,
    };
    shown.app.insert_resource(camera);
    let skin = person(feet, 0.0, &[BODY], &Stance::default());
    let plain = FigureState {
        skin: None,
        ..skin.clone()
    };
    // Whether the ground there is darker than without anybody.
    let is_dark = |empty: &Picture, picture: &Picture, place: Vec3| {
        let at = seen(&camera, place).as_uvec2().to_array();
        let bright = |picture: &Picture| {
            let mut pixels = picture.pixels();
            let (_, colour) = pixels.find(|(pixel, _)| *pixel == at).unwrap();
            f32::from(colour[1])
        };
        bright(picture) < 0.7 * bright(empty)
    };
    for hour in [9.0, 15.0] {
        let sky = shown.sky_at(0, civil(2281, 10, 19, hour));
        let sun = DVec3::from_array(refracted(sky.sun.direction)).as_vec3();
        // So far from the feet is the shadow of the chest.
        let chest = 1.3 * sun.with_y(0.0) / sun.y;
        show(shown, []);
        let empty = shown.picture();
        for somebody in [&plain, &skin] {
            show(shown, [somebody.clone()]);
            let picture = shown.picture();
            assert!(is_dark(&empty, &picture, feet - chest), "{hour}");
            assert!(!is_dark(&empty, &picture, feet + chest), "{hour}");
        }
        shown.real_sky(false);
        show(shown, []);
        let empty = shown.picture();
        for somebody in [&plain, &skin] {
            show(shown, [somebody.clone()]);
            let picture = shown.picture();
            let sides = [feet - chest, feet + chest];
            assert!(!sides.iter().any(|side| is_dark(&empty, &picture, *side)));
        }
    }
    show(shown, []);
    shown.app.insert_resource(before.0);
    shown.app.insert_resource(before.1);
}
