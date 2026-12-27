// SPDX-License-Identifier: GPL-3.0-only

//! The step in which another thread draws while the game goes on, as it does for a window.

use std::time::Duration;

use bevy::app::PreUpdate;
use bevy::camera::Camera;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::Single;
use bevy::math::Vec3;
use bevy::render::RenderApp;
use nvengine_render_wgpu::{draw_after_the_game, draw_beside_the_game};
use nvengine_testkit::places::yard::BOX;
use nvengine_testkit::places::{Place, Yard};
use nvengine_wgpu_seam::SceneCamera;

use super::Shown;

/// The camera draws in every frame while this is there.
#[derive(Resource)]
// state: presentation
struct EachFrame;

fn draw(mut eye: Single<'_, '_, &mut Camera, With<SceneCamera>>) {
    eye.is_active = true;
}

/// What the game does while its last frame is drawn is in the picture as if one came after the other. A picture takes the drawing
/// back into the app.
pub fn beside(shown: &mut Shown) {
    shown.go(Yard.space(), Yard.stands()[0].camera());
    let to = BOX.middle + Vec3::new(0.4, 0.3, 0.0);
    let frame = Duration::from_millis(100);
    let is_here = |shown: &Shown| shown.app.get_sub_app(RenderApp).is_some();
    let at_rest = shown.picture();
    shown.send(BOX.moved_to(to));
    shown.pass(frame);
    let moved = shown.picture();
    assert_ne!(moved, at_rest);
    shown.send(BOX.moved_to(BOX.middle));
    shown.pass(frame);
    assert_eq!(shown.picture(), at_rest);

    shown
        .app
        .insert_resource(EachFrame)
        .add_systems(PreUpdate, draw.run_if(resource_exists::<EachFrame>));
    for _ in 0..2 {
        draw_beside_the_game(&mut shown.app);
        draw_beside_the_game(&mut shown.app);
        assert!(!is_here(shown), "another thread has it");
        for _ in 0..8 {
            shown.app.update();
        }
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
    shown.app.world_mut().remove_resource::<EachFrame>();
}
