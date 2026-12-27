// SPDX-License-Identifier: GPL-3.0-only

//! People and creatures in the scene.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use bevy::math::{Affine3A, Quat, Vec3};

use crate::frame::InstanceId;

/// Everybody who is there, by the reference that is their body.
///
/// Who knows how they stand writes it before [`Stage::Present`](nvengine_loop::Stage::Present), as with
/// [`CameraState`](crate::CameraState). Whoever is not in it any more is gone. Who is too far away to be shown is left out
/// here and not by the writer.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct Figures(pub BTreeMap<InstanceId, FigureState>);

/// How somebody is drawn in one frame, with the axes and the unit of `nvengine_world::axes`.
///
/// It is the state of the frame itself and does not lie between two ticks.
#[derive(Debug, Clone, PartialEq)]
pub struct FigureState {
    /// The place of the figure: the middle of the feet.
    pub place: Vec3,
    /// How it is turned. Without a turn it looks along -Z.
    pub rotation: Quat,
    /// What is seen of somebody without a skin, and of somebody whose skin is not there yet. So whoever has a skin has
    /// this too.
    pub plain: Arc<[PlainPart]>,
    /// The skin, for who has files.
    pub skin: Option<SkinState>,
}

/// A skeleton in the pose of one frame, and the models that it moves.
///
/// Every path is one of the game. A backend reads the files with the `AssetLoader` of `nvengine-assets`, and finds the
/// bones of a model in the skeleton by their names. A file or a bone that is missing is no reason to show nobody.
#[derive(Debug, Clone)]
pub struct SkinState {
    /// The file with the bones.
    pub skeleton: Arc<str>,
    /// The body, the head and the clothes. Without any there is no skin.
    pub models: Arc<[SkinModel]>,
    /// The place of each bone of the skeleton in the figure, in the order of the file and in the pose of this frame. A bone
    /// that has none is at rest.
    pub bones: Arc<[Affine3A]>,
}

impl PartialEq for SkinState {
    /// Who has the same lists as before is not compared bone by bone.
    fn eq(&self, other: &Self) -> bool {
        same(&self.skeleton, &other.skeleton)
            && same(&self.models, &other.models)
            && same(&self.bones, &other.bones)
    }
}

/// Whether two are the same. What lies at one place in memory is not looked through.
fn same<T: PartialEq + ?Sized>(one: &Arc<T>, other: &Arc<T>) -> bool {
    Arc::ptr_eq(one, other) || one == other
}

/// A model that the bones of somebody move.
#[derive(Debug, Clone)]
pub struct SkinModel {
    /// The file.
    pub path: Arc<str>,
    /// What is different on this one from what the file says. A backend makes a model once for all who have the same
    /// changes in memory.
    pub changes: Option<Arc<ModelChanges>>,
}

impl PartialEq for SkinModel {
    fn eq(&self, other: &Self) -> bool {
        let changes = match (&self.changes, &other.changes) {
            (Some(one), Some(other)) => same(one, other),
            (None, None) => true,
            _ => false,
        };
        changes && same(&self.path, &other.path)
    }
}

impl<P: Into<Arc<str>>> From<P> for SkinModel {
    /// The model as its file says.
    fn from(path: P) -> Self {
        Self {
            path: path.into(),
            changes: None,
        }
    }
}

/// What makes the model of a body, a head or a hair that of one person.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelChanges {
    /// Textures with colours that some parts have instead of their own. For a part that is meant twice the last one counts.
    pub textures: Vec<(PartsOf, Arc<str>)>,
    /// Parts whose names begin like this are not shown, whatever the case of the letters. When no part would be left, all of
    /// them are.
    pub without: Option<Arc<str>>,
    /// Red, green and blue as a texture stores them, with which the colours are multiplied.
    pub tint: Option<[u8; 3]>,
    /// The shape of a face: a file with shapes (`.egm`) for the corners of the model.
    pub shape: Option<Arc<FaceNumbers>>,
    /// The colour of the skin on some parts: a file with colours (`.egt`) for the textures.
    pub shade: Option<(PartsOf, Arc<FaceNumbers>)>,
    /// The bone of the head, when it is worn there. A part without a skin hangs from it, or from the bone that its file
    /// names, and is turned as the figure is.
    pub on_head: Option<Arc<str>>,
}

/// Some parts of a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartsOf {
    /// All of them.
    All,
    /// Those with this name, whatever the case of the letters.
    Named(Arc<str>),
    /// Those that the file marks as skin.
    Skin,
}

/// How much somebody has of each change that a file of faces holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FaceNumbers {
    /// The file.
    pub file: Arc<str>,
    /// One number for each change that is the same on both sides of a face.
    pub both_sides: Vec<f32>,
    /// One for each change that is not.
    pub one_side: Vec<f32>,
}

/// A part of a plain figure. Parts with one [`Shape`] share it, and a backend uploads it once.
#[derive(Debug, Clone)]
pub struct PlainPart {
    /// What it looks like.
    pub shape: Arc<Shape>,
    /// Where it is in the figure.
    pub place: Vec3,
    /// How it is turned in the figure.
    pub rotation: Quat,
}

impl PartialEq for PlainPart {
    /// Two shapes are the same when they are one. Nobody compares them point by point in every frame.
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.shape, &other.shape)
            && (self.place, self.rotation) == (other.place, other.rotation)
    }
}

/// A surface that code makes. It says no colour: a backend gives all of them the same.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shape {
    /// The points.
    pub points: Vec<Vec3>,
    /// The direction in which the surface looks at each point, with the length 1.
    pub normals: Vec<Vec3>,
    /// The numbers of three of the points for each triangle, counterclockwise as seen from outside.
    pub triangles: Vec<[u16; 3]>,
}
