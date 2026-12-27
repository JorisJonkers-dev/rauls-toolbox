// SPDX-License-Identifier: GPL-3.0-only

//! How far the far land is seen, and how much memory it takes. All of it works while playing. The defaults are choices of
//! this engine for a machine of the middle class; nothing here is a setting of the game.

use nvengine_settings::{SettingDef, SettingKey, Settings};

use super::choose::Reach;

/// So many cells away the finest far land is seen.
pub const LAND: SettingKey<i64> = SettingKey::new("far.land");
/// So many cells away far things are seen.
pub const THINGS: SettingKey<i64> = SettingKey::new("far.things");
/// So many cells away far trees are seen.
pub const TREES: SettingKey<i64> = SettingKey::new("far.trees");
/// The most memory of the graphics card that the far land takes, in megabytes.
pub const MEMORY: SettingKey<i64> = SettingKey::new("far.memory");

pub(super) fn defs() -> [SettingDef; 4] {
    [
        SettingDef::number(
            LAND,
            "Distant terrain detail",
            "How far the finest distant terrain goes, in cells of 59 metres. Beyond it the land gets coarser in \
             three steps, and it always goes to the end of the world.",
            1..=32,
            8,
        ),
        SettingDef::number(
            THINGS,
            "Distant objects",
            "How far you see buildings and other large things, in cells of 59 metres. The largest ones are \
             seen three times as far. With 0 there are none beyond the cells around you.",
            0..=128,
            20,
        ),
        SettingDef::number(
            TREES,
            "Distant trees",
            "How far you see trees, in cells of 59 metres. With 0 there are none beyond the cells around you.",
            0..=128,
            24,
        ),
        SettingDef::number(
            MEMORY,
            "Distant terrain memory limit",
            "The most memory of the graphics card for everything that is far away, in megabytes. When it does \
             not suffice, distant objects and trees go first and then the detail of the terrain.",
            32..=4096,
            350,
        ),
    ]
}

/// What the player chose.
pub(super) fn reach(settings: &Settings) -> Reach {
    let cells = |key| u32::try_from(settings.get::<i64>(key)).unwrap_or(0);
    Reach {
        land: cells(LAND),
        things: cells(THINGS),
        trees: cells(TREES),
    }
}

/// The limit of the memory in bytes.
pub(super) fn memory(settings: &Settings) -> u64 {
    u64::try_from(settings.get::<i64>(MEMORY)).unwrap_or(0) * 1_000_000
}
