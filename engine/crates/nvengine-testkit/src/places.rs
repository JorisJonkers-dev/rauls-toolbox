// SPDX-License-Identifier: GPL-3.0-only

//! The places of the made-up world. Each is one file of this folder and one line in [`ALL`].

pub mod hills;
pub mod room;
pub mod street;
pub mod village;
pub mod yard;

use bevy::math::{Quat, Vec3};
use nvdata_testkit::plugin_file::{GroupSpec, RecordSpec};
use nvengine_render::CameraState;
use nvsim_actors::Look;
use nvsim_testkit::CellSpec;
use nvsim_world::Space;

pub use hills::Hills;
pub use room::Room;
pub use street::Street;
pub use village::Village;
pub use yard::Yard;

use crate::things::Thing;

/// Every place of the world that the tests of the drawing share. The [`Village`] is not one of them: it has the houses of the
/// [`Street`] and stands where that is.
pub const ALL: &[&dyn Place] = &[&Yard, &Hills, &Street, &Room];

/// How high the eyes of somebody who stands are above the feet, in metres. A choice of these tests.
pub const EYES: f32 = 1.6;

/// A place of the made-up world: what it adds to the plugin and to the archive, and what a test can count on there.
///
/// All distances are in metres, with the axes of `nvengine_world::axes`: X to the east, Y up and Z to the south.
pub trait Place: Sync {
    /// What its positions count in. Whoever puts something there names it.
    fn space(&self) -> Space;

    /// Where somebody can stand, and what they see from there. The first one is where a picture of the place begins.
    fn stands(&self) -> Vec<Stand>;

    /// What it adds to the plugin.
    ///
    /// The ids are its own. Its file says from which number on it has them, and a world with one id twice cannot be made.
    fn records(&self, size: Size) -> Records;

    /// The files that it adds to the archive: the path of each, which has `/` between its folders, and the bytes.
    fn files(&self, size: Size) -> Vec<(String, Vec<u8>)>;
}

/// Somebody who stands somewhere in a place.
#[derive(Debug, Clone, PartialEq)]
pub struct Stand {
    /// Where the middle of the feet is.
    pub feet: Vec3,
    /// How the body is turned and where it looks.
    pub look: Look,
    /// What is in front of the eyes, and nothing is before it.
    pub sees: Vec<Thing>,
}

impl Stand {
    /// The camera at the eyes.
    #[must_use]
    pub fn camera(&self) -> CameraState {
        let around = Quat::from_rotation_y(-self.look.around_radians());
        CameraState {
            place: self.feet + Vec3::Y * EYES,
            rotation: around * Quat::from_rotation_x(self.look.up_radians()),
            ..CameraState::default()
        }
    }
}

/// What a place adds to the plugin of the world.
#[derive(Debug, Default)]
pub struct Records {
    /// What lies in the top group of its own type, such as an object or a texture of the land.
    pub top: Vec<RecordSpec>,
    /// Its worldspaces, each with the cells of its grid. The id after that of a worldspace is taken too: it is that of the
    /// cell which holds what is persistent.
    pub worldspaces: Vec<(u32, Vec<CellSpec>)>,
    /// What stands in a worldspace, which can be that of another place. The world is only made when somebody has it.
    pub outside: Vec<(u32, Vec<RecordSpec>)>,
    /// Its inner cells, each with what is in it.
    pub rooms: Vec<CellSpec>,
    /// Whole top groups with groups in them, such as the topics with their lines.
    pub groups: Vec<GroupSpec>,
}

/// How much of everything there is. A test takes little, because it has no time, and a picture for people takes more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    /// How many cells of land there are on each side of the middle one.
    pub cells_around: u16,
    /// How many pixels the textures of the land and of the room have along each side: a power of two.
    pub pixels: u32,
}
