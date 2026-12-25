// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share.

use crate::{SettingDef, SettingKey, Settings, TakesEffect};

/// Counts at once.
pub const LAMPS: SettingKey<bool> = SettingKey::new("test.lamps");
/// Counts from the next load.
pub const PACE: SettingKey<i64> = SettingKey::new("test.pace");
/// Counts from the next start.
pub const MIST: SettingKey<String> = SettingKey::new("test.mist");
/// Belongs to the game.
pub const RATE: SettingKey<i64> = SettingKey::new("test.rate");

pub fn pace() -> SettingDef {
    SettingDef::number(PACE, "Pace", "How fast it goes.", 1..=9, 4)
        .takes_effect(TakesEffect::NextLoad)
}

pub fn mist(default: &str) -> SettingDef {
    let options = ["off", "thin", "thick"];
    SettingDef::choice(MIST, "Mist", "Mist over water.", &options, default)
        .takes_effect(TakesEffect::NextStart)
        .graphics_addition()
}

pub fn defs() -> [SettingDef; 4] {
    let lamps = SettingDef::switch(LAMPS, "Lamps", "Whether lamps burn.", false);
    let rate = SettingDef::number(RATE, "Rate", "Steps in a second.", 10..=100, 60);
    let rate = rate.takes_effect(TakesEffect::NextLoad).of_the_game();
    [lamps, pace(), mist("off"), rate]
}

/// The four settings with their defaults.
pub fn settings() -> Settings {
    let mut settings = Settings::default();
    for def in defs() {
        settings.declare(def).unwrap();
    }
    settings
}
