// SPDX-License-Identifier: GPL-3.0-only

//! The pointer of the mouse stays in the window while somebody plays, and is free in every menu.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Plugin, Update};
use bevy::ecs::query::With;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Query, Res};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow, Window};
use nvengine_loop::{RunningGame, Stage};
use nvengine_ui_bevy::{MenuSystems, Menus};

/// Holds the pointer while the mouse turns the view, so that it cannot get to another window on the way.
#[derive(Debug, Clone, Copy, Default)]
pub struct PointerPlugin;

impl Plugin for PointerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            hold.after(MenuSystems::Follow).in_set(Stage::Present),
        );
    }
}

fn hold(
    game: Option<Res<'_, RunningGame>>,
    menus: Res<'_, Menus>,
    mut windows: Query<'_, '_, (&Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    for (window, mut pointer) in &mut windows {
        // Whoever goes to another window gets it back.
        let held = game.is_some() && !menus.0.is_open() && window.focused;
        let grab = if held {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
        if (pointer.visible, pointer.grab_mode) != (!held, grab) {
            pointer.visible = !held;
            pointer.grab_mode = grab;
        }
    }
}
