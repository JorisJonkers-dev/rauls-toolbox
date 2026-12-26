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
    /// The files with the body and the clothes. Without any there is no skin.
    pub models: Arc<[Arc<str>]>,
    /// The place of each bone of the skeleton in the figure, in the order of the file and in the pose of this frame. A bone
    /// that has none is at rest.
    pub bones: Arc<[Affine3A]>,
}

impl PartialEq for SkinState {
    /// Who has the same lists as before is not compared bone by bone.
    fn eq(&self, other: &Self) -> bool {
        fn same<T: PartialEq + ?Sized>(one: &Arc<T>, other: &Arc<T>) -> bool {
            Arc::ptr_eq(one, other) || one == other
        }
        same(&self.skeleton, &other.skeleton)
            && same(&self.models, &other.models)
            && same(&self.bones, &other.bones)
    }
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
