// SPDX-License-Identifier: GPL-3.0-only

//! How sharp the picture is: textures that are seen at a slant, and the edges of things.

mod anisotropic_filtering;
mod anti_aliasing;
mod cut_outs;

use bevy::app::App;

use crate::Effect;

/// Adds the settings, their lines for the two looks, and the systems.
pub fn register(app: &mut App) -> Vec<Effect> {
    let effects = vec![anisotropic_filtering::add(app), anti_aliasing::add(app)];
    cut_outs::add(app);
    effects
}
