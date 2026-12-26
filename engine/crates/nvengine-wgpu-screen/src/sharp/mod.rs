// SPDX-License-Identifier: GPL-3.0-only

//! How sharp the picture is: textures that are seen at a slant.

mod anisotropic_filtering;

use bevy::app::App;

use crate::Effect;

/// Adds the settings, their lines for the two looks, and the systems.
pub fn register(app: &mut App) -> Vec<Effect> {
    vec![anisotropic_filtering::add(app)]
}
