// SPDX-License-Identifier: GPL-3.0-only

//! What a player can choose about the menus.

use nvengine_settings::{SettingDef, SettingKey, Settings};
use nvengine_ui::Theme;

/// How large every menu is, in percent.
pub const SIZE: SettingKey<i64> = SettingKey::new("ui.size");
/// Whether the menus have colours that are further apart.
pub const CLEAR_COLOURS: SettingKey<bool> = SettingKey::new("ui.clear-colours");

pub fn defs() -> [SettingDef; 2] {
    [
        SettingDef::number(
            SIZE,
            "Size of the menus",
            "How large the letters and the parts of every menu are, in percent.",
            50..=200,
            100,
        ),
        SettingDef::switch(
            CLEAR_COLOURS,
            "Clear colours",
            "Gives the menus colours that are easier to tell from each other.",
            false,
        ),
    ]
}

/// The theme that the player chose.
pub fn theme(settings: &Settings) -> Theme {
    let colours = if settings.get(CLEAR_COLOURS) {
        Theme::CLEAR
    } else {
        Theme::CALM
    };
    Theme {
        percent: u16::try_from(settings.get(SIZE)).unwrap_or(100),
        ..colours
    }
}
