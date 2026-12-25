// SPDX-License-Identifier: GPL-3.0-only

//! What the player can choose about looking.
//!
//! All defaults are choices of this engine. Two of them stand in for a number of the original game that nobody has
//! measured yet, and say so.

use nvengine_settings::{SettingDef, SettingKey};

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
pub fn defs() -> [SettingDef; 2] {
    [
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
            "Height of your eyes",
            "How high your eyes are above the ground, in centimetres. It changes what you see and nothing in the game.",
            100..=220,
            165,
        ),
    ]
}
