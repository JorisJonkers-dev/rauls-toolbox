// SPDX-License-Identifier: GPL-3.0-only

//! Things whose glow comes from outside, such as a window by day.

use bevy::math::Vec3;

use crate::digest::{LIGHT, digest};

/// The glow of a placed thing whose model takes it from a lamp or from the weather of a region.
#[derive(Debug, Clone, PartialEq)]
pub struct GlowState {
    /// It takes the place of the colour with which the file lets those parts glow. It is linear, and 1 is the white of the
    /// screen.
    pub colour: Vec3,
}

digest!(GlowState { colour in LIGHT });
