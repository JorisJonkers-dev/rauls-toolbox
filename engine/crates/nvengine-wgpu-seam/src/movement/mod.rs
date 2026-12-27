// SPDX-License-Identifier: GPL-3.0-only

//! The picture of the movement: for each pixel how far that came since the last picture what it shows.
//!
//! It is there while [`CameraNeeds::movement`](crate::CameraNeeds) is asked for, and is drawn before the scene has a colour. The
//! first number is to the right and 1 is the whole width of the picture, and the second is down and 1 is its whole height. So the
//! numbers are the same for every size in which the scene is drawn, and what a pixel shows was `place - movement` in the last
//! picture. What one can see through is not in it: there it has the movement of the surface behind.
//!
//! Bevy draws it for all that has a mesh and a place. Two things are put right here: the [sky](self::sky) of a camera that turns, and
//! somebody with [bones](self::skins) who was not in the last picture. A material that moves its corners by itself has to say so,
//! with `nvengine_wgpu_seam::movement::corners`.

mod skins;
mod sky;

use bevy::app::App;
use bevy::shader::load_shader_library;

/// Adds the piece of shader and the two repairs.
pub(crate) fn add(app: &mut App) {
    load_shader_library!(app, "corners.wesl");
    skins::add(app);
    sky::add(app);
}
