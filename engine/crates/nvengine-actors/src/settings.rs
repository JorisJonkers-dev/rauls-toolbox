// SPDX-License-Identifier: GPL-3.0-only

//! What the player can choose about looking.
//!
//! All defaults are choices of this engine. Two of them stand in for a number of the original game that nobody has
//! measured yet, and say so.

use nvengine_loop::TICKS_PER_SECOND;
use nvengine_settings::{SettingDef, SettingKey, Settings};

use crate::view::parts;

/// How far the view turns for one step that the mouse counts, in thousandths of a degree.
pub const MOUSE_SPEED: SettingKey<i64> = SettingKey::new("view.mouse-speed");

/// How far the view turns in a second when the stick is all the way out, in degrees.
pub const STICK_SPEED: SettingKey<i64> = SettingKey::new("view.stick-speed");

/// Whether the view goes down when the mouse goes away from the player and when the stick goes up.
pub const INVERTED: SettingKey<bool> = SettingKey::new("view.inverted");

/// The angle between the lower and the upper edge of the picture, in degrees.
///
/// That the original shows about as much is a `[hypothesis]`. It waits for an observation of how large a thing of known
/// size is in the picture.
pub const FIELD_OF_VIEW: SettingKey<i64> = SettingKey::new("view.field-of-view");

/// How high the eyes are above the ground, in centimetres.
///
/// That the eyes of a standing player are about as high in the original is a `[hypothesis]`. It waits for an observation
/// of how high a thing stands that is seen level with the horizon.
pub const HEIGHT_OF_EYES: SettingKey<i64> = SettingKey::new("view.height-of-eyes");

/// The settings of this crate.
pub fn defs() -> [SettingDef; 5] {
    [
        SettingDef::number(
            MOUSE_SPEED,
            "Mouse sensitivity",
            "How far you turn when you move the mouse. The number is in thousandths of a degree for each step that \
             the mouse counts, so a mouse that counts finer needs a lower one.",
            1..=1000,
            60,
        ),
        SettingDef::number(
            STICK_SPEED,
            "Stick sensitivity",
            "How fast you turn when the stick of the controller is all the way out, in degrees per second.",
            30..=720,
            180,
        ),
        SettingDef::switch(
            INVERTED,
            "Invert Y axis",
            "Whether you look down when you move the mouse away from you or push the stick up.",
            false,
        ),
        SettingDef::number(
            FIELD_OF_VIEW,
            "Field of view",
            "How much you see from the lower to the upper edge of the picture, in degrees. A wider picture shows more \
             to the sides.",
            40..=110,
            60,
        ),
        SettingDef::number(
            HEIGHT_OF_EYES,
            "Camera height",
            "How high your eyes are above the ground, in centimetres. It changes what you see and nothing in the game.",
            100..=220,
            165,
        ),
    ]
}

/// What the settings make of a way of the mouse and of a stick, in whole numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Speeds {
    /// How many parts of a [`View`](crate::view::View) one step of the mouse turns.
    pub mouse: i64,
    /// How many parts a stick that is all the way out turns in one tick.
    pub stick: i64,
    /// 1, or -1 when up is down.
    pub up: i64,
}

impl Speeds {
    /// The speeds that count now.
    pub fn of(settings: &Settings) -> Self {
        Self {
            mouse: parts(settings.get(MOUSE_SPEED)),
            stick: parts(settings.get(STICK_SPEED) * 1000) / settings.get(TICKS_PER_SECOND).max(1),
            up: if settings.get(INVERTED) { -1 } else { 1 },
        }
    }
}

/// The value of a setting. All of them are small.
pub fn number(setting: i64) -> f32 {
    f32::from(u16::try_from(setting).unwrap_or(u16::MAX))
}

/// How long a tick is.
pub fn seconds_of_a_tick(settings: &Settings) -> f32 {
    1.0 / number(settings.get(TICKS_PER_SECOND).max(1))
}
