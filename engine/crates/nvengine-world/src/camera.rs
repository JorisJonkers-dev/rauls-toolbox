// SPDX-License-Identifier: GPL-3.0-only

//! The order between whoever moves the camera and whoever asks where it is.

use bevy::ecs::schedule::SystemSet;

/// The systems that say where the camera is: its place and its [`CameraSpace`](crate::CameraSpace). They run between
/// [`Stage::Mirror`](nvengine_loop::Stage::Mirror) and [`Stage::Present`](nvengine_loop::Stage::Present).
///
/// Whoever asks for it between those two stages runs after this set. Without that a frame can have the light, the sky or the
/// far land of the place that the camera has just left. In [`Stage::Present`](nvengine_loop::Stage::Present) nobody has to say
/// it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CameraSystems;
