// SPDX-License-Identifier: GPL-3.0-only

//! The world rests while a player who is alone is in a menu.
//!
//! The simulation knows what rest is and obeys it (P21 in `docs/design/README.md`), so nothing here stops a clock. This only
//! says to it that a menu is open, and to the sound of the world that it waits.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Plugin, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res, ResMut};
use nvengine_audio::{SoundSystems, Sounds};
use nvengine_input::send;
use nvengine_loop::{Frame, RunningGame, Stage};
use nvengine_render::SceneSystems;
use nvengine_ui::screens::conversation;
use nvengine_ui::screens::pause::Company;
use nvengine_ui::{MenuId, Owner};
use nvengine_ui_bevy::{MenuSystems, Menus, Playing};
use nvsim_time::TimeCommand;
use nvsim_time::commands::pause;
use nvsim_time::stores::pause::{PAUSE, is_paused as says_so};

/// Lets the world rest while a menu is open.
#[derive(Debug, Clone, Copy, Default)]
pub struct RestPlugin;

impl Plugin for RestPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            rest.after(MenuSystems::Settle)
                .before(SceneSystems)
                .before(SoundSystems)
                .in_set(Stage::Present),
        );
    }
}

/// Whether a menu lets this game rest.
pub fn is_paused(game: &RunningGame) -> bool {
    says_so(game.world().stores().get(PAUSE))
}

/// Whether whatever is on top is a menu that stops the time of whoever is alone. A conversation is none: the simulation
/// rests by itself then, and a pause that stays behind it would be one too many.
fn is_in_a_menu(menus: &Menus) -> bool {
    let talk: MenuId = conversation::id();
    let is_talk = |(owner, menu): (&Owner, &MenuId)| *owner == Owner::Engine && *menu == talk;
    menus.0.top().is_some_and(|top| !is_talk(top))
}

/// Says to the simulation what is so now, when it knows something else: also after a load, because a save that was made
/// in the pause has the pause in it.
pub(crate) fn rest(
    menus: Res<'_, Menus>,
    playing: Res<'_, Playing>,
    frame: Res<'_, Frame>,
    game: Option<ResMut<'_, RunningGame>>,
    mut sounds: ResMut<'_, Sounds>,
    mut is_on_its_way: Local<'_, bool>,
) {
    let on = playing.company == Company::Alone && is_in_a_menu(&menus);
    sounds.pause(on && game.is_some());
    // A frame can have no tick, and then what was said is still to be heard.
    *is_on_its_way &= frame.ticks == 0;
    let Some(mut game) = game else {
        return;
    };
    if is_paused(&game) == on || *is_on_its_way {
        return;
    }
    let next = game.next_tick();
    let command = TimeCommand::from(pause::Command { on });
    *is_on_its_way = send(&mut game, next, command.into()).is_some();
}
