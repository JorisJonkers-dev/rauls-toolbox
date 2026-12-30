// SPDX-License-Identifier: GPL-3.0-only

//! A key that lets the person in front of the player fall down, to look at it. No game has it: a program that wants it adds
//! [`LetFallPlugin`] after its game.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::Arc;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res};
use bevy::ecs::world::World;
use bevy::math::Vec3;
use nvengine_actors::WishSystems;
use nvengine_input::{
    Act, ActionChange, ActionDef, ActionId, Acts, InputContext, declare_actions, grant_here, send,
};
use nvengine_loop::{RunningGame, Stage};
use nvengine_ui::screens::in_front::Using;
use nvengine_ui_bevy::Menus;
use nvengine_world::axes::to_plugin;
use nvsim_physics::PhysicsCommand;
use nvsim_physics::commands::fall;
use nvsim_physics::limp::Hit;

use super::front::{Around, use_it};
use crate::Play;

/// The name of the action.
const LET_FALL: &str = "demo.let-fall";
/// How far away somebody can be, in units: 40 metres.
const FAR: f32 = 2800.0;
/// How hard they are pushed away from the player, in kilograms times metres a second. Somebody of 80 kilograms is 1.5 metres a
/// second faster then.
const PUSH: f32 = 120.0;
/// How high above the feet they are pushed, in metres.
const HIGH: f32 = 1.2;

/// Declares the key K. Whoever is in the middle of the picture falls down then, with a push the way the player looks. In a game
/// that begins from now on, the player at this machine may do that.
#[derive(Debug, Clone, Copy, Default)]
pub struct LetFallPlugin;

impl Plugin for LetFallPlugin {
    fn build(&self, app: &mut App) {
        let about = "Lets the person in the middle of the picture fall down. No game has this.";
        let name = ActionId::new(LET_FALL);
        let keys = "key:KeyK";
        let action = ActionDef::button(name, InputContext::Play, "Let fall", about, keys);
        declare_actions(app, [action.told()]);
        if let Some(mut play) = app.world_mut().get_resource_mut::<Play>() {
            let starts = Arc::clone(&play.starts);
            play.starts = Arc::new(move |grants| {
                starts(grant_here(grants, |grants, player| {
                    grants.with(player.clone(), nvsim_physics::WRITE)
                }))
            });
        }
        // Whoever moves or uses something changes the game before.
        // What the player wants to do to the one in front comes after his own wishes, and the demo key is one of them.
        app.add_systems(
            Update,
            let_fall
                .after(Stage::Input)
                .after(WishSystems)
                .after(use_it)
                .before(Stage::Step),
        );
    }
}

fn let_fall(
    acts: Res<'_, Acts>,
    menus: Res<'_, Menus>,
    around: Around<'_>,
    mut commands: Commands<'_, '_>,
) {
    let is_it = |act: &Act| match act {
        Act::Change(action, ActionChange::Pressed) => *action == ActionId::new(LET_FALL),
        _ => false,
    };
    if menus.0.is_open() || !acts.0.iter().any(is_it) {
        return;
    }
    let Some((body, row, Using::Talk, _)) = around.looked_at(FAR) else {
        return;
    };
    let (_, ahead) = around.look();
    let ahead = Vec3::new(ahead.x, 0.0, ahead.z).normalize_or_zero();
    let mut place = row.position.xyz();
    place[2] += to_plugin(Vec3::Y * HIGH)[2];
    let hit = Hit {
        push: to_plugin(ahead * PUSH),
        place: Some(place),
    };
    // The game cannot be changed while it is looked at.
    commands.queue(move |world: &mut World| {
        if let Some(mut game) = world.get_resource_mut::<RunningGame>() {
            let next = game.next_tick();
            let command = PhysicsCommand::from(fall::Command { body, hit });
            send(&mut game, next, command.into());
        }
    });
}
