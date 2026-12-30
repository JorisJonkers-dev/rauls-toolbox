// SPDX-License-Identifier: GPL-3.0-only

//! The sky of the original game, from its files. It is there when the real sky is switched off.

use std::sync::Arc;

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::Vec3;

use crate::digest::{DIRECTION, LIGHT, WIDTH, digest};

/// The sky of the original, in the place of [`SceneFrame::sky`](crate::SceneFrame::sky). The clouds are not in it, because
/// they are the same under both.
///
/// The colours are linear, and 1 is the white of the screen. The dome mixes their numbers and not their light: claim C45 of
/// `specs/weather/weather-climate-and-day.md`.
#[derive(Debug, Clone, PartialEq)]
pub struct DomeState {
    /// The file with the model of the air, by its path in the game. Its corners say how much of each of the three colours is there:
    /// red of the one at the horizon, green of the low one and blue of the one above.
    pub model: Arc<str>,
    /// The colour of the sky above.
    pub above: Vec3,
    /// The colour between that and the horizon.
    pub low: Vec3,
    /// The colour at the horizon.
    pub horizon: Vec3,
    /// What is fixed on the dome, the farthest first: the moon, the sun, and its glare. A backend draws the first [`DISCS`].
    pub discs: Vec<DiscState>,
    /// The night sky.
    pub night: Option<NightState>,
    /// How much of the light of the sun comes through the clouds as it is, from 0 to 1. This and the next one are those of
    /// [`SkyState`](crate::SkyState).
    pub clear: f32,
    /// How much the clouds spread that light over the whole sky, from 0 to 1.
    pub spread: f32,
    /// The light of the place comes from the moon and not from the sun, also as long as the moon is not seen.
    pub by_moon: bool,
}

/// So many pictures can be on a dome.
pub const DISCS: usize = 4;

impl DomeState {
    /// Two colours for whoever does not draw the model, such as the water: high up, and just above the horizon. The shares lie
    /// between those of the models of the two games, and are a choice of this engine.
    #[must_use]
    pub fn plain(&self) -> [Vec3; 2] {
        let [above, low, horizon] = [self.above, self.low, self.horizon]
            .map(|colour| Srgba::from(LinearRgba::from_vec3(colour)).to_vec3());
        [low.lerp(above, 0.7), horizon.lerp(low, 0.4)]
            .map(|number| LinearRgba::from(Srgba::from_vec3(number)).to_vec3())
    }
}

/// A picture on the dome. It stands upright.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscState {
    /// The file with the picture, by its path in the game. A moon has one for each phase.
    pub picture: Arc<str>,
    /// Where its middle is. The length is 1.
    pub direction: Vec3,
    /// Half of the width of the picture, in radians.
    pub radius: f32,
    /// By what the picture is multiplied. It is linear.
    pub colour: Vec3,
    /// How much of it there is, from 0 to 1.
    pub share: f32,
    /// It is light that comes on top of the sky, as that of the sun. A moon hides what is behind it.
    pub adds: bool,
    /// This is what a bright body in the middle of the picture does to an eye, and half of the width of that body, in radians. The less
    /// is seen of the body, the less there is of the picture.
    pub glare_of: Option<f32>,
}

/// The model of the night sky.
#[derive(Debug, Clone, PartialEq)]
pub struct NightState {
    /// The file with the model, by its path in the game. It has the picture of the stars.
    pub model: Arc<str>,
    /// By what its stars are multiplied, so nothing by day. It is linear.
    pub colour: Vec3,
    /// The moon in front of the stars. A dark part of it hides them too.
    pub moon: Option<MaskState>,
}

/// A round part of the sky.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskState {
    /// Where its middle is. The length is 1.
    pub direction: Vec3,
    /// Half of its width, in radians.
    pub radius: f32,
}

digest!(DomeState { model, above in LIGHT, low in LIGHT, horizon in LIGHT, discs, night, clear in LIGHT, spread in LIGHT, by_moon });
digest!(DiscState { picture, direction in DIRECTION, radius in WIDTH, colour in LIGHT, share in LIGHT, adds, glare_of in WIDTH });
digest!(NightState { model, colour in LIGHT, moon });
digest!(MaskState { direction in DIRECTION, radius in WIDTH });
