// SPDX-License-Identifier: GPL-3.0-only

//! The step in which another thread draws while the game goes on, as it does for a window.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use bevy::app::PreUpdate;
use bevy::camera::{Camera, RenderTarget};
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::Single;
use bevy::math::{Quat, Vec3};
use bevy::pbr::SkipGpuPreprocess;
use bevy::render::{Render, RenderApp};
use nvengine_render::RunningPictures;
use nvengine_render_wgpu::{Picture, RoomForCommands, draw_after_the_game, draw_beside_the_game};
use nvengine_testkit::places::yard::BOX;
use nvengine_testkit::places::{Place, Yard};
use nvengine_wgpu_seam::SceneCamera;

use super::sky::civil;
use super::{HEIGHT, Shown, WIDTH};

/// The camera draws in every frame while this is there.
#[derive(Resource)]
// state: presentation
pub(super) struct EachFrame;

fn draw(mut eye: Single<'_, '_, &mut Camera, With<SceneCamera>>) {
    eye.is_active = true;
}

/// From now on the camera draws in every frame, for as long as [`EachFrame`] is there, and whoever asks for it first brings the
/// step that does it.
pub(super) fn draw_each_frame(shown: &mut Shown) {
    shown
        .app
        .insert_resource(EachFrame)
        .add_systems(PreUpdate, draw.run_if(resource_exists::<EachFrame>));
}

/// The first frames made room for the commands of a frame, and the later ones do nothing for it.
pub fn room(shown: &mut Shown) {
    let room = shown.app.world().resource::<RoomForCommands>().clone();
    println!("{} frames made room", room.frames());
    assert!(room.is_there());
    let frames = room.frames();
    shown.app.update();
    assert_eq!(room.frames(), frames);
}

/// What the game does while its last frame is drawn is in the picture as if one came after the other. A picture takes the drawing
/// back into the app.
pub fn beside(shown: &mut Shown) {
    shown.go(Yard.space(), Yard.stands()[0].camera());
    let to = BOX.middle + Vec3::new(0.4, 0.3, 0.0);
    let frame = Duration::from_millis(100);
    let is_here = |shown: &Shown| shown.app.get_sub_app(RenderApp).is_some();
    let running = |shown: &Shown| shown.app.world().resource::<RunningPictures>().0;
    let at_rest = shown.picture();
    shown.send(BOX.moved_to(to));
    shown.pass(frame);
    let moved = shown.picture();
    assert_ne!(moved, at_rest);
    shown.send(BOX.moved_to(BOX.middle));
    shown.pass(frame);
    assert_eq!(shown.picture(), at_rest);

    draw_each_frame(shown);
    for _ in 0..2 {
        draw_beside_the_game(&mut shown.app);
        draw_beside_the_game(&mut shown.app);
        assert!(!is_here(shown), "another thread has it");
        for _ in 0..8 {
            shown.app.update();
        }
        assert_eq!(running(shown), Some([WIDTH, HEIGHT]));
        shown.send(BOX.moved_to(to));
        shown.pass(frame);
        assert_eq!(shown.picture(), moved);
        assert!(is_here(shown));
        shown.send(BOX.moved_to(BOX.middle));
        shown.pass(frame);
        assert_eq!(shown.picture(), at_rest);
    }
    draw_beside_the_game(&mut shown.app);
    draw_after_the_game(&mut shown.app);
    draw_after_the_game(&mut shown.app);
    assert!(is_here(shown), "also when nothing was drawn");
    assert_eq!(running(shown), None);
    shown.app.world_mut().remove_resource::<EachFrame>();
}

/// One thread does every step of the drawing. With many, steps that take a while and have nothing to do with each other are on
/// several.
pub fn one_thread(shown: &mut Shown) {
    /// The steps wait only while this is there.
    #[derive(Resource)]
    // state: presentation
    struct Noted;
    let threads = Arc::new(Mutex::new(HashSet::new()));
    let drawing = shown.app.sub_app_mut(RenderApp);
    drawing.insert_resource(Noted);
    for _ in 0..24 {
        let threads = threads.clone();
        let step = move || {
            threads.lock().unwrap().insert(thread::current().id());
            thread::sleep(Duration::from_millis(1));
        };
        drawing.add_systems(Render, step.run_if(resource_exists::<Noted>));
    }
    shown.picture();
    let drawing = shown.app.sub_app_mut(RenderApp);
    drawing.world_mut().remove_resource::<Noted>();
    let threads = threads.lock().unwrap().len();
    println!("{threads} threads draw");
    // There a window needs the main thread: see `draw_on_one_thread`.
    assert_eq!(threads == 1, cfg!(not(target_vendor = "apple")));
}

/// So many frames draw every map of the shadows once.
const ROUND: u8 = 4;
/// So many of a thousand pixels may differ by more than [`CLOSE`] of 255. The dots of a map that is kept lie elsewhere than those
/// of a new one, so the edge of a shadow is not the same to the last bit.
const EDGES: usize = 5;
const CLOSE: u8 = 12;

/// While frames are short the maps of the shadows take turns. The camera runs and turns and a thing moves away, and each time every
/// map had its turn, the picture is the one that has all of them drawn anew.
pub fn kept_shadows(shown: &mut Shown) {
    const FRAME: Duration = Duration::from_millis(2);
    let mut camera = Yard.stands()[0].camera();
    shown.go(Yard.space(), camera);
    let without = shown.picture();
    shown.sky_at(0, civil(2281, 10, 19, 10.0));
    assert_ne!(shown.picture(), without, "the light throws shadows");

    shown.app.insert_resource(EachFrame);
    let aside = BOX.middle + Vec3::new(1.5, 0.0, 0.8);
    let mut kept = 0;
    let mut number = 0_u8;
    let mut frame = |shown: &mut Shown| {
        // 3 cm and half a degree, which is a run and a quick turn. After some time it goes back.
        let side = if number % 32 < 16 { 1.0 } else { -1.0 };
        number = number.wrapping_add(1);
        camera.place.x += 0.03 * side;
        camera.rotation *= Quat::from_rotation_y(0.009 * side);
        shown.app.insert_resource(camera);
        shown.pass(FRAME);
    };
    for round in 0..8 {
        draw_beside_the_game(&mut shown.app);
        // Until it is known how short a frame is, each of them draws every map.
        for _ in 0..16 {
            frame(shown);
        }
        let to = if round % 2 == 0 { aside } else { BOX.middle };
        shown.send(BOX.moved_to(to));
        // The tick that moves it is in the first ones, and then it stands between two ticks for a while.
        for _ in 0..16 + ROUND + round % ROUND {
            frame(shown);
        }
        // Only between two frames can somebody look at what was drawn.
        draw_after_the_game(&mut shown.app);
        let world = shown.app.sub_app_mut(RenderApp).world_mut();
        kept += world.query::<&SkipGpuPreprocess>().iter(world).count();
        let copy = last(shown);
        let far = far_apart(&copy, &shown.picture());
        assert!(
            far <= EDGES,
            "{far} of a thousand pixels after round {round}"
        );
    }
    println!("{kept} maps were kept");
    assert!(kept >= 8, "each last frame kept one or two");
    shown.app.world_mut().remove_resource::<EachFrame>();
    shown.send(BOX.moved_to(BOX.middle));
    shown.pass(Duration::from_millis(100));
    shown.real_sky(false);
    shown.finish_tick();
}

/// The picture that the camera drew last.
pub(super) fn last(shown: &mut Shown) -> Picture {
    let world = shown.app.world_mut();
    let mut eyes = world.query_filtered::<&RenderTarget, With<SceneCamera>>();
    let RenderTarget::Image(paper) = eyes.single(world).unwrap() else {
        unreachable!("the check draws into memory")
    };
    let paper = paper.handle.clone();
    Picture::copy_of(&shown.app, &paper)
}

/// How many of a thousand pixels are not close to each other.
fn far_apart(one: &Picture, other: &Picture) -> usize {
    let pairs = one.pixels().zip(other.pixels());
    let all = one.pixels().count();
    let far = pairs.filter(|((_, a), (_, b))| {
        let off = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b));
        off.max().unwrap_or(0) > CLOSE
    });
    far.count() * 1000 / all
}
