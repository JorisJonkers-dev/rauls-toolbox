// SPDX-License-Identifier: GPL-3.0-only

//! The steps with the pictures of the normals and of the movement, which are drawn before the scene.
//!
//! The tests of `nvengine-wgpu-seam` have what is true for every thing. Here is what this backend draws with materials of its own.

use std::collections::BTreeSet;
use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use bevy::core_pipeline::prepass::{MotionVectorPrepass, NormalPrepass};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::math::{Quat, Vec2, Vec3};
use bevy::time::TimeUpdateStrategy;
use nvengine_render::CameraState;
use nvengine_render_wgpu::Picture;
use nvengine_settings::SettingValue;
use nvengine_testkit::places::yard::BOX;
use nvengine_testkit::places::{Hills, Place, Room, Yard};
use nvengine_wgpu_seam::pane::Shows;
use nvengine_wgpu_seam::{CameraNeeds, SceneCamera};

use super::ground::pixel;
use super::people::{self, HIGH, bent};
use super::shapes::{self, lean, on_strip};
use super::surfaces;
use super::{HEIGHT, Shown, WIDTH, seen};

/// The movement that is as bright as it gets.
const MOST: f32 = 0.25;

impl Shown {
    /// Whether the camera has both pictures from now on.
    fn ask(&mut self, both: bool) {
        let world = self.app.world_mut();
        let mut needs = world.resource_mut::<CameraNeeds>();
        (needs.normals, needs.movement) = (both, both);
        if both {
            // Turning the prepasses on needs their shaders, which may not be there yet. Turning
            // them off goes back to the shaders that are already there.
            self.settings_dirty = true;
        } else {
            // A part that asked stays for as long as the program, so nothing else takes them away.
            let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
            let camera = cameras.single(world).unwrap();
            let mut camera = world.entity_mut(camera);
            camera.remove::<(NormalPrepass, MotionVectorPrepass)>();
        }
    }

    /// The pane with one of the two, when everything has been at rest for a while.
    fn pane(&mut self, shows: Shows) -> Picture {
        self.app.insert_resource(shows);
        // The pane asks for its picture through a system, which may need a shader that is not there yet.
        self.settings_dirty = true;
        self.picture()
    }

    /// The movement in the very next frame, which takes this long.
    fn moves(&mut self, milliseconds: u64) -> Picture {
        let time = Duration::from_millis(milliseconds);
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(time));
        let picture = Picture::at_once(&mut self.app);
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        picture
    }
}

/// Whether the pixel at a place shows that it was at the other one in the last picture, to a third of a pixel.
#[track_caller]
fn came(picture: &Picture, camera: &CameraState, now: Vec3, before: Vec3) {
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let size = Vec2::new(WIDTH as f32, HEIGHT as f32);
    let [now, before] = [now, before].map(|place| seen(camera, place));
    let is = Shows::movement(MOST, pixel(picture, now)) * size;
    assert!(is.distance(now - before) < 0.4, "{is} at {now}, {before}");
}

/// Whether nothing in the whole picture moves.
#[track_caller]
fn rests(picture: &Picture) {
    for (at, colour) in picture.pixels() {
        let movement = Shows::movement(MOST, colour);
        assert!(movement.length() < 0.002, "{movement} at {at:?}");
    }
}

fn above(place: Vec3) -> CameraState {
    CameraState {
        place,
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.9,
    }
}

/// The scene is the same to the last bit when somebody asks for both, whatever is in it.
pub fn change_nothing(shown: &mut Shown) {
    let flat = Vec3::new(8.0, 0.0, -8.0) * 1.8;
    let views = [
        (Yard.space(), Yard.stands()[0].camera()),
        (Hills.space(), Hills.stands()[0].camera()),
        (Room.space(), Room.stands()[0].camera()),
        // Here the ground has directions and shines.
        (shapes::space(), above(flat.with_y(40.0))),
        (Yard.space(), people::camera(HIGH + Vec3::Y * 0.9, 2.4)),
    ];
    let specular = |shown: &mut Shown, on| {
        shown.set("graphics.terrain-specular", SettingValue::Bool(on));
    };
    specular(shown, true);
    people::show(shown, [bent(HIGH, 0.5).0]);
    for (number, (space, camera)) in views.into_iter().enumerate() {
        shown.go(space, camera);
        looks_alike(shown, &format!("view {number}"));
    }
    people::show(shown, []);
    specular(shown, false);
}

/// Whether what the camera sees is the same with both pictures and without them.
#[track_caller]
fn looks_alike(shown: &mut Shown, what: &str) {
    let plain = shown.picture();
    shown.ask(true);
    let both = shown.picture();
    shown.ask(false);
    same_pixels(&plain, &both, what);
}

/// Whether two pictures are the same to the last bit, and something is in them.
#[track_caller]
fn same_pixels(plain: &Picture, both: &Picture, what: &str) {
    let differ = plain.pixels().zip(both.pixels());
    let differ = differ.filter(|(plain, both)| plain != both).count();
    assert_eq!(differ, 0, "pixels of {what}");
    let colours: BTreeSet<_> = plain.pixels().map(|one| one.1).collect();
    assert!(colours.len() > 20, "something is there in {what}");
}

/// A thing that the game moves, and the ground and the sky, which rest.
pub fn of_a_thing(shown: &mut Shown) {
    let camera = Yard.stands()[0].camera();
    shown.go(Yard.space(), camera);
    shown.send(BOX.moved_to(BOX.middle));
    shown.pass(Duration::from_millis(100));
    rests(&shown.pane(Shows::Movement(MOST)));
    let to = BOX.middle + Vec3::new(0.4, 0.3, 0.0);
    // The side towards the camera.
    let side = Vec3::Z * BOX.sides.z / 2.0;
    let half = BOX.middle.midpoint(to);
    shown.send(BOX.moved_to(to));
    for (now, before) in [(half, BOX.middle), (to, half)] {
        let picture = shown.moves(25);
        came(&picture, &camera, now + side, before + side);
        let ground = Vec3::new(BOX.middle.x, 0.0, BOX.middle.z + 1.5);
        came(&picture, &camera, ground, ground);
        // The corner of the sky.
        let corner = Shows::movement(MOST, pixel(&picture, Vec2::splat(2.0)));
        assert!(corner.length() < 0.002, "{corner}");
    }
    rests(&shown.moves(25));
    shown.send(BOX.moved_to(BOX.middle));
    shown.pass(Duration::from_millis(100));
}

/// An arm that bends, and somebody who comes into the picture while somebody else leaves it.
pub fn of_people(shown: &mut Shown) {
    let camera = people::camera(HIGH + Vec3::Y * 1.1, 1.3);
    shown.go(Yard.space(), camera);
    let [from, to] = [(0.0, 0.4), (0.05, 0.6)].map(|(x, angle)| bent(HIGH + Vec3::X * x, angle));
    people::show(shown, [from.0]);
    rests(&shown.pane(Shows::Movement(MOST)));
    people::show(shown, [to.0.clone()]);
    let picture = shown.moves(0);
    for along in [0.4, 0.5, 0.6] {
        let on = |[(from, _), (to, _)]: [(Vec3, f32); 2]| from.lerp(to, along);
        came(&picture, &camera, on(to.1), on(from.1));
    }
    rests(&shown.moves(0));

    // The first one leaves to the side, and the other one is in the place that its bones had on the graphics card.
    let aside = |x: f32, angle: f32| bent(HIGH + Vec3::X * x, angle).0;
    people::show(shown, [aside(0.0, 1.5), aside(500.0, 0.0)]);
    rests(&shown.pane(Shows::Movement(MOST)));
    people::show(shown, [aside(500.0, 1.5), aside(0.0, 0.0)]);
    rests(&shown.moves(0));
    people::show(shown, [aside(500.0, 1.5), aside(0.05, 0.0)]);
    let picture = shown.moves(0);
    let arm = |x: f32| {
        let [(from, _), (to, _)] = bent(HIGH + Vec3::X * x, 0.0).1;
        from.midpoint(to)
    };
    came(&picture, &camera, arm(0.05), arm(0.0));
    people::show(shown, []);
}

/// Hair with a shape, a shade and a colour of one person is the same with both pictures, faces the camera and goes with its head.
pub fn of_own_looks(shown: &mut Shown) {
    let camera = people::camera(HIGH + Vec3::Y * 1.6, 1.6);
    shown.go(Yard.space(), camera);
    let front = |middle: Vec3| middle + Vec3::Z * people::SIDES.z / 2.0;
    let [from, to] = [0.0, 0.05].map(|x| people::with_own_looks(HIGH + Vec3::X * x));
    people::show(shown, [from.0]);
    shown.app.insert_resource(Shows::Nothing);
    // The two pictures are asked for once, and stay on for the steps below.
    shown.ask(false);
    let plain = shown.picture();
    shown.ask(true);
    let both = shown.picture();
    same_pixels(&plain, &both, "hair of one person");
    let picture = shown.pane(Shows::Normals);
    let is = Shows::normal(pixel(&picture, seen(&camera, front(from.1))));
    assert!(is.distance(Vec3::Z) < 0.02, "{is}");
    rests(&shown.pane(Shows::Movement(MOST)));
    people::show(shown, [to.0]);
    let picture = shown.moves(0);
    came(&picture, &camera, front(to.1), front(from.1));
    people::show(shown, []);
}

/// The ground faces where its textures lean, and when it comes into the picture it has not moved.
pub fn of_the_ground(shown: &mut Shown) {
    let camera = above(Vec3::new(8.0, 0.0, -8.0) * 1.8 + Vec3::Y * 40.0);
    shown.go(Hills.space(), camera);
    let _ = shown.pane(Shows::Movement(MOST));
    // Another ground comes, and the camera is where it was.
    shown.go(shapes::space(), camera);
    // Three frames are enough: the first with the new ground, and two to see that it stays at rest.
    for _ in 0..3 {
        rests(&shown.moves(0));
    }
    let picture = shown.pane(Shows::Normals);
    let faces = |at: Vec3, way: Vec3| {
        let is = Shows::normal(pixel(&picture, seen(&camera, at)));
        assert!(is.distance(way) < 0.02, "{is} and not {way} at {at}");
    };
    for column in 0..8 {
        faces(on_strip(0, column, true), lean(column.into()));
        faces(on_strip(0, column, false), Vec3::Y);
    }
}

/// A thing faces where its texture leans, as in the light: also from behind, in a mirror, when it is turned, and when its file does
/// not say how a texture lies on it.
pub fn of_things(shown: &mut Shown) {
    let specular = |shown: &mut Shown, on| {
        shown.set("graphics.specular", SettingValue::Bool(on));
    };
    surfaces::on_sheets(shown, |shown, camera, tiles| {
        shown.app.insert_resource(Shows::Nothing);
        specular(shown, true);
        // The two pictures are asked for once and stay on for the normals below.
        shown.ask(false);
        let plain = shown.picture();
        shown.ask(true);
        let both = shown.picture();
        same_pixels(&plain, &both, "a sheet");
        specular(shown, false);
        let picture = shown.pane(Shows::Normals);
        for (at, way) in tiles {
            let is = Shows::normal(pixel(&picture, seen(camera, at)));
            assert!(is.distance(way) < 0.02, "{is} and not {way} at {at}");
        }
        shown.ask(false);
    });
}

/// Nothing of it is there in the steps after this one.
pub fn gone(shown: &mut Shown) {
    shown.app.insert_resource(Shows::Nothing);
    shown.ask(false);
}
