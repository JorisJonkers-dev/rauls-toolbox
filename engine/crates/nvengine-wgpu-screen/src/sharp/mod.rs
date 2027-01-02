// SPDX-License-Identifier: GPL-3.0-only

//! How sharp the picture is: textures that are seen at a slant, the edges of things, sharpening, and how many pixels the
//! world is drawn with.

mod anisotropic_filtering;
pub mod anti_aliasing;
mod cut_outs;
pub mod render_scale;
mod sharpening;

use bevy::app::App;

use crate::Effect;

/// Adds the settings, their lines for the two looks, and the systems.
pub fn register(app: &mut App) -> Vec<Effect> {
    let effects = vec![
        anisotropic_filtering::add(app),
        anti_aliasing::add(app),
        sharpening::add(app),
        render_scale::add(app),
    ];
    cut_outs::add(app);
    effects
}
