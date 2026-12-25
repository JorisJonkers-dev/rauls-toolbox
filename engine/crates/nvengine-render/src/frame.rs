// SPDX-License-Identifier: GPL-3.0-only

//! What is drawn in one frame.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use bevy::math::{Quat, Vec3};
use nvdata_resolve::FormId;

use crate::figure::FigureState;
use crate::ground::{CellId, GroundState};
use crate::sky::SkyState;

/// Everything that is drawn in one frame.
///
/// It exists so that a graphics backend and a test read the same thing. It is made anew from the
/// last one in every frame, also in one without a tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SceneFrame {
    /// How far the frame is from the tick before the last to the last one, from 0 up to 1. What
    /// moves is drawn that far between its two states.
    pub fraction: f32,
    /// Where the scene is seen from.
    pub camera: CameraState,
    /// Every thing near the camera that has a model. One without a model is seen as nothing, so it is not
    /// here.
    pub meshes: Tracked<InstanceId, MeshState>,
    /// Everybody near the camera. Their state is that of this frame, so both of the states here are the
    /// same.
    pub figures: Tracked<InstanceId, FigureState>,
    /// The ground of every cell near the camera that has a land. It does not move, so both of its states
    /// are the same.
    pub ground: Tracked<CellId, Arc<GroundState>>,
    /// What is behind everything. Nothing is the plain sky. As long as it is the same `Arc`, nothing in
    /// it changed.
    pub sky: Option<Arc<SkyState>>,
}

impl SceneFrame {
    /// The same frame for a backend that has seen none before: everything in it is new.
    #[must_use]
    pub fn all_new(&self) -> Self {
        Self {
            fraction: self.fraction,
            camera: self.camera,
            meshes: self.meshes.all_new(),
            figures: self.figures.all_new(),
            ground: self.ground.all_new(),
            sky: self.sky.clone(),
        }
    }
}

/// One thing in the scene. It keeps its id for as long as it is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstanceId(pub FormId);

/// How a mesh is drawn after one tick.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshState {
    /// The file with its model, by its path in the game. A backend reads it with the
    /// `AssetLoader` of `nvengine-assets`.
    pub model: Arc<str>,
    /// Where it stands, with the axes and the unit of `nvengine_world::axes`.
    pub place: Vec3,
}

/// Where the scene is seen from in one frame, with the axes and the unit of `nvengine_world::axes`.
///
/// The camera is the one of the frame itself and does not lie between two ticks. As a resource it
/// is where the next frame is seen from. Nothing moves it yet.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
// state: presentation
pub struct CameraState {
    /// Where it stands.
    pub place: Vec3,
    /// How it is turned. Without a turn it looks along -Z, and up is Y.
    pub rotation: Quat,
    /// The angle between the lower and the upper edge of the picture, in radians.
    pub field_of_view: f32,
}

impl Default for CameraState {
    /// In the middle of the world, with an angle of 45 degrees. That is a choice of this engine and
    /// says nothing about a game.
    fn default() -> Self {
        Self {
            place: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            field_of_view: std::f32::consts::FRAC_PI_4,
        }
    }
}

/// The state of many things after the last two ticks, and which of them changed since the last
/// frame.
///
/// It exists so that a backend uploads only what is new. Everything comes in the order of the keys,
/// so it is the same on every machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Tracked<K, V> {
    /// The state after the tick before the last one, and after the last one.
    states: BTreeMap<K, [V; 2]>,
    changed: BTreeSet<K>,
}

impl<K, V> Default for Tracked<K, V> {
    fn default() -> Self {
        Self {
            states: BTreeMap::new(),
            changed: BTreeSet::new(),
        }
    }
}

impl<K: Ord + Copy, V: PartialEq> Tracked<K, V> {
    /// The state after the tick before the last one. For something new it is the present one.
    #[must_use]
    pub fn previous(&self, key: K) -> Option<&V> {
        self.states.get(&key).map(|[previous, _]| previous)
    }

    /// The state after the last tick.
    #[must_use]
    pub fn current(&self, key: K) -> Option<&V> {
        self.states.get(&key).map(|[_, current]| current)
    }

    /// What is new, what has another state than in the last frame, and what is gone. What is gone
    /// has no state.
    pub fn changed(&self) -> impl ExactSizeIterator<Item = K> {
        self.changed.iter().copied()
    }

    /// Everything that is there.
    pub fn keys(&self) -> impl ExactSizeIterator<Item = K> {
        self.states.keys().copied()
    }

    /// Begins a frame, in which nothing has changed yet.
    pub fn begin(&mut self) {
        self.changed.clear();
    }

    /// Something is there in this frame and had these states after the last two ticks. It counts as
    /// changed only when it is new or had others.
    pub fn set(&mut self, key: K, previous: V, current: V) {
        let states = [previous, current];
        if self.states.get(&key) != Some(&states) {
            self.states.insert(key, states);
            self.changed.insert(key);
        }
    }

    /// Something is gone.
    pub fn remove(&mut self, key: K) {
        if self.states.remove(&key).is_some() {
            self.changed.insert(key);
        }
    }

    /// The same, with everything as new and nothing as gone.
    fn all_new(&self) -> Self
    where
        V: Clone,
    {
        Self {
            states: self.states.clone(),
            changed: self.keys().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changed(tracked: &Tracked<u8, char>) -> Vec<u8> {
        tracked.changed().collect()
    }

    #[test]
    fn only_what_is_new_or_other_than_before_counts_as_changed() {
        let mut tracked = Tracked::default();
        tracked.set(2, 'a', 'a');
        tracked.set(1, 'a', 'b');
        assert_eq!(changed(&tracked), [1, 2]);
        assert_eq!(
            (tracked.previous(1), tracked.current(1)),
            (Some(&'a'), Some(&'b'))
        );

        tracked.begin();
        tracked.set(2, 'a', 'a');
        assert_eq!(changed(&tracked), [0; 0]);
        // It came to rest: only the state before the last tick is another one.
        tracked.set(1, 'b', 'b');
        assert_eq!(changed(&tracked), [1]);
        assert_eq!(tracked.previous(1), Some(&'b'));
    }

    #[test]
    fn what_is_gone_is_told_once_and_has_no_state() {
        let mut tracked = Tracked::default();
        tracked.set(1, 'a', 'a');
        tracked.set(2, 'a', 'a');
        tracked.begin();
        tracked.remove(1);
        tracked.remove(3);
        assert_eq!(changed(&tracked), [1]);
        assert_eq!((tracked.previous(1), tracked.current(1)), (None, None));
        assert_eq!(tracked.keys().collect::<Vec<_>>(), [2]);
        // Whoever begins with this frame never had it.
        assert_eq!(changed(&tracked.all_new()), [2]);
        tracked.begin();
        assert_eq!(changed(&tracked), [0; 0]);
    }
}
