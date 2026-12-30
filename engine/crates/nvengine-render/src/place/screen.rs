// SPDX-License-Identifier: GPL-3.0-only

//! What is done to the whole picture: the image space of a place, with the modifiers that are on.
//!
//! The numbers are those of the records after every modifier has changed them. What the original makes of each is a
//! `[hypothesis]`, and the backend holds it in one place.

use bevy::math::Vec3;

use crate::digest::{LIGHT, PLACE, digest};

/// The look of the screen at the moment of the frame.
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenState {
    /// How the eye gets used to the light.
    pub eye: EyeState,
    /// How bright spots shine over their edges.
    pub bloom: BloomState,
    /// How strong the colours are.
    pub saturation: f32,
    /// How far bright and dark are apart.
    pub contrast: f32,
    /// The brightness that the contrast leaves as it is.
    pub contrast_middle: f32,
    /// How bright everything is.
    pub brightness: f32,
    /// A colour that takes a share of the place of the colours of the picture, and leaves bright and dark as they are.
    pub tint: CoverState,
    /// A colour that lies on the picture.
    pub fade: CoverState,
    /// How much the whole picture is blurred.
    pub blur: f32,
    /// How far apart two pictures are for somebody who sees double.
    pub double: f32,
    /// A blur away from the middle.
    pub from_middle: Option<StreakState>,
    /// What is too near or too far is blurred.
    pub focus: Option<FocusState>,
}

/// How the eye gets used to the light. In most places of the games all three are about 1.
#[derive(Debug, Clone, PartialEq)]
pub struct EyeState {
    /// How fast it does.
    pub speed: f32,
    /// The brightness that it makes of a picture.
    pub goal: f32,
    /// The most to which it gets used.
    pub most: f32,
}

/// How bright spots shine over their edges.
#[derive(Debug, Clone, PartialEq)]
pub struct BloomState {
    /// How wide.
    pub radius: f32,
    /// From which brightness on.
    pub from: f32,
    /// How much.
    pub strength: f32,
}

/// A colour with its share.
#[derive(Debug, Clone, PartialEq)]
pub struct CoverState {
    /// Red, green and blue as the numbers of a screen, as the records have them, and not as light. 1 is the byte 255.
    pub colour: Vec3,
    /// From 0, which is nothing, to 1.
    pub share: f32,
}

/// A blur away from the middle of the picture. The places are parts of the way from the middle to the edge.
#[derive(Debug, Clone, PartialEq)]
pub struct StreakState {
    /// How much.
    pub strength: f32,
    /// Where it begins.
    pub start: f32,
    /// How fast it gets more from there on.
    pub ramp_up: f32,
    /// Where it begins to get less.
    pub down_start: f32,
    /// How fast it gets less from there on.
    pub ramp_down: f32,
}

/// What is sharp, and what is not.
#[derive(Debug, Clone, PartialEq)]
pub struct FocusState {
    /// How much the rest is blurred.
    pub strength: f32,
    /// How far away it is sharp, in metres.
    pub distance: f32,
    /// How far from there it stays sharp, in metres.
    pub range: f32,
}

digest!(ScreenState {
    eye,
    bloom,
    saturation in LIGHT,
    contrast in LIGHT,
    contrast_middle in LIGHT,
    brightness in LIGHT,
    tint,
    fade,
    blur in LIGHT,
    double in LIGHT,
    from_middle,
    focus,
});
digest!(EyeState { speed in LIGHT, goal in LIGHT, most in LIGHT });
digest!(BloomState { radius in LIGHT, from in LIGHT, strength in LIGHT });
digest!(CoverState { colour in LIGHT, share in LIGHT });
digest!(StreakState {
    strength in LIGHT,
    start in LIGHT,
    ramp_up in LIGHT,
    down_start in LIGHT,
    ramp_down in LIGHT,
});
digest!(FocusState { strength in LIGHT, distance in PLACE, range in PLACE });
