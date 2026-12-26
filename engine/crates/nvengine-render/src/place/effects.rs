// SPDX-License-Identifier: GPL-3.0-only

//! What effects do to the surface of a person. Their particles are emitters, and their models are meshes.

use std::sync::Arc;

use bevy::math::{Vec2, Vec3};

use crate::digest::{LIGHT, digest};

/// What is seen of somebody, on top of their figure.
#[derive(Debug, Clone, PartialEq)]
pub struct EffectsState {
    /// How much of them is seen: 1 is somebody whom nothing hides, and 0 is nobody.
    pub seen: f32,
    /// The effect shaders that play on them, each on top of those before it.
    pub shaders: Vec<EffectState>,
}

/// An effect shader at the moment of the frame.
#[derive(Debug, Clone, PartialEq)]
pub struct EffectState {
    /// What covers the whole surface.
    pub fill: Option<FillState>,
    /// What is seen where the surface turns away from the camera.
    pub edge: Option<EdgeState>,
    /// Where nothing of the person is seen.
    pub holes: Option<HolesState>,
}

/// A picture over the whole surface.
#[derive(Debug, Clone, PartialEq)]
pub struct FillState {
    /// The file with the picture, by its path in the game. Without one it is the colour alone.
    pub picture: Option<Arc<str>>,
    /// How far the picture has moved, as a part of its width and of its height.
    pub moved: Vec2,
    /// Its colour. It is linear, and 1 is the white of the screen.
    pub colour: Vec3,
    /// How much of it there is, from 0 to 1.
    pub share: f32,
}

/// A colour at the edge.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeState {
    /// The colour. It is linear, and 1 is the white of the screen.
    pub colour: Vec3,
    /// How much of it there is, from 0 to 1.
    pub share: f32,
    /// How fast it gets less away from the edge.
    pub falloff: f32,
}

/// Holes that grow.
#[derive(Debug, Clone, PartialEq)]
pub struct HolesState {
    /// The file with the picture that says where they begin, by its path in the game.
    pub picture: Arc<str>,
    /// Where the picture is darker than this there is a hole. It goes from 0 to 1.
    pub threshold: f32,
}

digest!(EffectsState { seen in LIGHT, shaders });
digest!(EffectState { fill, edge, holes });
digest!(FillState { picture, moved in LIGHT, colour in LIGHT, share in LIGHT });
digest!(EdgeState { colour in LIGHT, share in LIGHT, falloff in LIGHT });
digest!(HolesState { picture, threshold in LIGHT });
