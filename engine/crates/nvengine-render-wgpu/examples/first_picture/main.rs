// SPDX-License-Identifier: GPL-3.0-only

//! Opens a window on a made-up world. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-render-wgpu --example first_picture`.

mod fly;
mod world;

use std::process::ExitCode;

use bevy::a11y::AccessibilityPlugin;
use bevy::app::{App, AppExit, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, ResMut};
use bevy::math::Vec3;
use bevy::window::Window;
use bevy::winit::WinitPlugin;
use nvengine_loop::{RunningGame, Stage};
use nvengine_render_wgpu::{Target, adapter};
use nvsim_core::CommandSource;
use world::BOX;

fn main() -> ExitCode {
    let Some(adapter) = adapter() else {
        eprintln!(
            "There is nothing to draw with: no graphics driver for Vulkan, DirectX 12 or Metal was found."
        );
        return ExitCode::FAILURE;
    };
    println!("Drawing with {adapter}.");
    println!(
        "W, A, S, D, Q and E fly, Shift flies faster, the right mouse button turns, Escape closes."
    );
    let window = Window {
        title: "A made-up world".to_owned(),
        ..Window::default()
    };
    let mut app = App::new();
    app.add_plugins((AccessibilityPlugin, WinitPlugin::default()));
    let _folder = world::show(&mut app, Target::Window(Box::new(window)));
    app.add_systems(Update, (fly::fly, push).in_set(Stage::Input));
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// Moves the red box a little in every tick, up and down. The picture shows it between its last two
/// places, so it goes smoothly however many pictures there are in a second.
fn push(mut game: ResMut<'_, RunningGame>, mut last: Local<'_, u64>) {
    let tick = game.next_tick().0;
    if std::mem::replace(&mut *last, tick) == tick {
        return;
    }
    // There and back in 120 ticks, which are two seconds.
    let part = u8::try_from(tick % 120).expect("it is below 120");
    let angle = f32::from(part) / 120.0 * std::f32::consts::TAU;
    let up = Vec3::Y * (1.0 - angle.cos()) / 2.0;
    let command = BOX.moved_to(BOX.1 + up);
    game.send(CommandSource::Lab, command)
        .expect("there is a number left");
}
