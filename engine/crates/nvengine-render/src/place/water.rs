// SPDX-License-Identifier: GPL-3.0-only

//! Water.

use std::sync::Arc;

use bevy::math::{Quat, Rect, Vec2, Vec3};
use nvdata_resolve::FormId;

use super::Shared;
use crate::digest::{DIRECTION, Digest, Digester, LIGHT, PLACE, digest};
use crate::frame::InstanceId;
use crate::ground::CellId;

/// Which water it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WaterId {
    /// That of a cell, or of several beside each other that have the same, by the first of them.
    Cell(CellId),
    /// Water that was placed as a thing.
    Placed(InstanceId),
    /// A piece of the water of a worldspace that is far away, by the first of its cells. It is never over a near cell.
    Far(FormId),
}

/// Water with its look.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterState {
    /// Where its surface is.
    pub surface: WaterSurface,
    /// What it looks like. All water of one kind shares it.
    pub look: Shared<WaterLook>,
}

/// The surface of a water.
#[derive(Debug, Clone, PartialEq)]
pub enum WaterSurface {
    /// It is level.
    Level {
        /// How high it is.
        height: f32,
        /// From where to where it goes: east and south, as x and z of a place.
        area: Rect,
    },
    /// It has the form of a model.
    Model {
        /// The file with the model, by its path in the game.
        model: Arc<str>,
        /// Where it stands.
        place: Vec3,
        /// How it is turned.
        rotation: Quat,
        /// How many times larger it is than in the file.
        size: f32,
    },
}

/// The look of a kind of water, as its record says it. The colours are linear, and 1 is the white of the screen.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterLook {
    /// Where it is shallow.
    pub shallow: Vec3,
    /// Where it is deep, and all around somebody who is in it.
    pub deep: Vec3,
    /// The colour that is mixed with the mirror image.
    pub mirror: Vec3,
    /// How much of that mix is the image, from 0 to 1.
    pub image: f32,
    /// How much it hides of what is below, from 0 to 1.
    pub opacity: f32,
    /// Whether it mirrors things and not only the sky.
    pub mirrors_things: bool,
    /// How strong the mirror image is.
    pub mirrored: f32,
    /// How much more it mirrors when it is seen from the side.
    pub mirrored_from_side: f32,
    /// How narrow the light of the sun on it is.
    pub sun: f32,
    /// The fog over it.
    pub fog_above: WaterFog,
    /// The fog for a camera that is in it.
    pub fog_below: WaterFog,
    /// The file with the picture of the noise that moves the surface, by its path in the game.
    pub noise: Option<Arc<str>>,
    /// The three layers in which the noise goes over the surface.
    pub waves: [WaveState; 3],
}

/// The fog of a water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterFog {
    /// Where it begins, in metres.
    pub near: f32,
    /// Where it is thickest.
    pub far: f32,
    /// How thick it is there, from 0 to 1.
    pub amount: f32,
}

/// One layer of noise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveState {
    /// Where it goes to: east and south, as x and z of a place. The length is 1.
    pub direction: Vec2,
    /// How fast it goes.
    pub speed: f32,
    /// How large its picture is.
    pub scale: f32,
    /// How much it lifts the surface.
    pub height: f32,
}

digest!(WaterState { surface, look });
digest!(WaterLook {
    shallow in LIGHT,
    deep in LIGHT,
    mirror in LIGHT,
    image in LIGHT,
    opacity in LIGHT,
    mirrors_things,
    mirrored in LIGHT,
    mirrored_from_side in LIGHT,
    sun in LIGHT,
    fog_above,
    fog_below,
    noise,
    waves,
});
digest!(WaterFog { near in PLACE, far in PLACE, amount in LIGHT });
digest!(WaveState { direction in DIRECTION, speed in LIGHT, scale in LIGHT, height in LIGHT });
impl Digest for WaterId {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        let (case, form) = match self {
            Self::Cell(CellId(form)) => (0, form),
            Self::Placed(InstanceId(form)) => (1, form),
            Self::Far(form) => (2, form),
        };
        to.whole(case);
        form.digest(step, to);
    }
}
impl Digest for WaterSurface {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        match self {
            Self::Level { height, area } => {
                to.whole(0);
                height.digest(PLACE, to);
                area.digest(PLACE, to);
            }
            Self::Model {
                model,
                place,
                rotation,
                size,
            } => {
                to.whole(1);
                model.digest(step, to);
                place.digest(PLACE, to);
                rotation.digest(step, to);
                size.digest(LIGHT, to);
            }
        }
    }
}
