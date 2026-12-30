// SPDX-License-Identifier: GPL-3.0-only

//! What the player does, on its way to the menu on top.

use bevy::ecs::system::{Local, Res, ResMut};
use bevy::ui::UiScale;
use nvengine_input::{
    Act, ActionChange, ActionId, Acts, Device, Hands, MenuStep, MenuSteps, Pointed, Typed,
};
use nvengine_loop::RunningGame;
use nvengine_settings::Settings;
use nvengine_ui::screens::settings;
use nvengine_ui::{Direction, Theme, UiHost};

use crate::engine_menus::{Playing, open_pause};
use crate::keys::{APPLY, PREVIEW, keys, put_back_id};
use crate::menus::Menus;

/// Tells the menu on top what the player did in this frame: the letters first, then the steps, then the
/// mouse. A step back with no menu open opens the pause, when there is a game to pause.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn hear(
    mut menus: ResMut<'_, Menus>,
    hands: Res<'_, Hands>,
    (steps, acts): (Res<'_, MenuSteps>, Res<'_, Acts>),
    scale: Res<'_, UiScale>,
    playing: Res<'_, Playing>,
    game: Option<Res<'_, RunningGame>>,
    mut at: Local<'_, [f32; 2]>,
) {
    let host = &mut menus.0;
    // A key that ends the keyboard on the screen is a step in this frame, and no letter as well.
    let writes = host.takes_letters();
    if hands.used.contains(&Device::Key) {
        host.use_device(nvengine_ui::Device::Keyboard);
    }
    for typed in &hands.typed {
        if writes && host.takes_letters() {
            write(host, typed);
        }
    }
    if hands.used.contains(&Device::Pad) {
        host.use_device(nvengine_ui::Device::Pad);
    }
    for step in &steps.0 {
        match step {
            MenuStep::Confirm => menus.0.activate(),
            MenuStep::Back if menus.0.is_open() => menus.0.back(),
            MenuStep::Back if game.is_some() => open_pause(&mut menus, &playing),
            // The game is still loading, or the first screen is not there yet.
            MenuStep::Back => {}
            MenuStep::Up => menus.0.navigate(Direction::Up),
            MenuStep::Down => menus.0.navigate(Direction::Down),
            MenuStep::Left => menus.0.navigate(Direction::Left),
            MenuStep::Right => menus.0.navigate(Direction::Right),
            MenuStep::Next => menus.0.turn(true),
            MenuStep::Previous => menus.0.turn(false),
        }
    }
    let host = &mut menus.0;
    let put_back = put_back_id();
    let is_put_back =
        |act: &&Act| matches!(act, Act::Change(id, ActionChange::Pressed) if *id == put_back);
    for _ in acts.0.iter().filter(is_put_back) {
        host.put_back();
    }
    for (action, button) in [(PREVIEW, settings::WHOLE), (APPLY, settings::APPLY)] {
        let action = ActionId::new(action);
        let is_it =
            |act: &&Act| matches!(act, Act::Change(id, ActionChange::Pressed) if *id == action);
        for _ in acts.0.iter().filter(is_it) {
            host.use_button(&button.into());
        }
    }
    if hands.used.contains(&Device::Mouse) {
        host.use_device(nvengine_ui::Device::Mouse);
    }
    for did in &hands.mouse {
        match did {
            Pointed::At(place) => {
                *at = place.map(|place| place / scale.0);
                host.point(*at);
            }
            Pointed::Press => host.press(*at),
            Pointed::Release => host.release(),
            Pointed::Lines(lines) => host.wheel(*at, lines * Theme::CALM.row),
            Pointed::Way(way) => host.wheel(*at, way / scale.0),
        }
    }
}

/// Tells the menus what is written on the keys, when the player chose others or took another device.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn name_the_keys(
    mut menus: ResMut<'_, Menus>,
    settings: Res<'_, Settings>,
    mut last: Local<'_, Option<(u64, nvengine_ui::Device)>>,
) {
    let now = (settings.revision(), menus.0.device());
    if last.replace(now) != Some(now) {
        menus.0.use_keys(keys(&settings, now.1));
    }
}

/// A key goes down while the player writes.
fn write(host: &mut UiHost, typed: &Typed) {
    match typed {
        Typed::Text(text) => host.write(text),
        Typed::Erase => host.erase(),
        Typed::Keep => host.activate(),
        Typed::Leave => host.back(),
    }
}
