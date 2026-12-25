// SPDX-License-Identifier: GPL-3.0-only

//! People and creatures in the scene.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use bevy::math::{Quat, Vec3};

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
    /// What is seen of somebody without a skin.
    pub plain: Arc<[PlainPart]>,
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
