// SPDX-License-Identifier: GPL-3.0-only

//! The marks of the lights of the scene. Each is an entity with a light of Bevy, and whoever makes it puts the mark on.
//!
//! A part does not need them to be lit: `light.wesl` finds every light by itself. They are for whoever changes what a light
//! does, such as how its shadow looks.

use bevy::ecs::component::Component;
use nvengine_render::place::SourceId;

/// The one light from one side: that of the sun, of the moon or of a room.
#[derive(Component, Debug, Clone, Copy, Default)]
// state: presentation
pub struct SceneSun;

/// A lamp of the scene.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
// state: presentation
pub struct SceneLamp(pub SourceId);
