// SPDX-License-Identifier: GPL-3.0-only

//! A camera that flies. It belongs to this example only: in the game it is the player who looks.

use bevy::app::AppExit;
use bevy::ecs::message::MessageWriter;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::input::mouse::{AccumulatedMouseMotion, MouseButton};
use bevy::math::{EulerRot, Quat, Vec3};
use bevy::time::{Real, Time};
use nvengine_render::CameraState;
use nvengine_testkit::places::{Hills, Place, Room};
use nvengine_world::CameraSpace;
use nvsim_world::Space;

use crate::lit;

/// Metres in a second, and how much faster it is with the shift key.
const SPEED: f32 = 3.0;
const FAST: f32 = 12.0;
/// Radians for each step of the mouse.
const TURN: f32 = 0.003;
/// It never looks quite straight up or down, because there is no left and right there.
const STEEPEST: f32 = 1.55;

/// W, S, A and D fly ahead, back, left and right, E and Q up and down.
const KEYS: [(KeyCode, Vec3); 6] = [
    (KeyCode::KeyW, Vec3::NEG_Z),
    (KeyCode::KeyS, Vec3::Z),
    (KeyCode::KeyA, Vec3::NEG_X),
    (KeyCode::KeyD, Vec3::X),
    (KeyCode::KeyE, Vec3::Y),
    (KeyCode::KeyQ, Vec3::NEG_Y),
];

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn fly(
    keys: Res<'_, ButtonInput<KeyCode>>,
    buttons: Res<'_, ButtonInput<MouseButton>>,
    mouse: Res<'_, AccumulatedMouseMotion>,
    time: Res<'_, Time<Real>>,
    mut camera: ResMut<'_, CameraState>,
    mut exit: MessageWriter<'_, AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
    if buttons.pressed(MouseButton::Right) {
        let (side, up, _) = camera.rotation.to_euler(EulerRot::YXZ);
        let side = side - mouse.delta.x * TURN;
        let up = (up - mouse.delta.y * TURN).clamp(-STEEPEST, STEEPEST);
        camera.rotation = Quat::from_euler(EulerRot::YXZ, side, up, 0.0);
    }
    let pressed = KEYS.iter().filter(|(key, _)| keys.pressed(*key));
    let way: Vec3 = pressed.map(|(_, way)| *way).sum();
    let fast = keys.pressed(KeyCode::ShiftLeft);
    let speed = if fast { SPEED * FAST } else { SPEED };
    let step = camera.rotation * way.normalize_or_zero() * speed * time.delta_secs();
    camera.place += step;
}

/// The rooms, in the order in which the I key goes through them.
const ROOMS: [fn() -> Space; 3] = [|| Room.space(), lit::house, lit::cellar];

/// The I key goes into the first room, then into the next one, and at the end back to where the camera was outside and to
/// what it saw there.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn go_in(
    keys: Res<'_, ButtonInput<KeyCode>>,
    mut next: Local<'_, usize>,
    mut outside: Local<'_, CameraState>,
    mut camera: ResMut<'_, CameraState>,
    mut inside: ResMut<'_, CameraSpace>,
) {
    if !keys.just_pressed(KeyCode::KeyI) {
        return;
    }
    if *next == 0 {
        *outside = *camera;
    }
    let space = if let Some(room) = ROOMS.get(*next) {
        let comes_in = Room.stands()[0].camera();
        camera.place = comes_in.place;
        camera.rotation = comes_in.rotation * Quat::from_rotation_x(-0.1);
        *next += 1;
        room()
    } else {
        *camera = *outside;
        *next = 0;
        Hills.space()
    };
    *inside = CameraSpace(Some(space));
}
