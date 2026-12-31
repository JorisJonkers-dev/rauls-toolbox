// SPDX-License-Identifier: GPL-3.0-only

//! What is drawn in one frame.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use bevy::math::{Quat, Vec3};
use nvdata_resolve::FormId;

use crate::digest::{DIRECTION, Digest, Digester, PLACE, digest};
use crate::figure::FigureState;
use crate::ground::{CellId, GroundState};
use crate::place::{PlaceFrame, PlaceList};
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
    /// Everything else that the place consists of, such as its lamps, its fog and its water.
    pub place: PlaceFrame,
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
            place: self.place.all_new(),
        }
    }
}

/// One thing in the scene. It keeps its id for as long as it is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstanceId(pub FormId);

impl Digest for InstanceId {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        self.0.digest(step, to);
    }
}

/// How a mesh is drawn after one tick.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshState {
    /// The file with its model, by its path in the game. A backend reads it with the
    /// `AssetLoader` of `nvengine-assets`.
    pub model: Arc<str>,
    /// Where it stands, with the axes and the unit of `nvengine_world::axes`.
    pub place: Vec3,
    /// How it is turned about its place.
    pub rotation: Quat,
    /// How many times as large as its model it is, along all its axes alike and around its place.
    pub size: f32,
}

digest!(MeshState {
    model,
    place in PLACE,
    rotation,
    size in DIRECTION,
});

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

/// How many pixels the pictures are wide and high while one follows the other quickly, as in a window. A backend writes it. What is
/// small in them may then be worked out less often.
///
/// Nothing means that each picture is looked at by itself, as in a check. Then all of it has to be as it is in its frame.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
// state: presentation
pub struct RunningPictures(pub Option<[u32; 2]>);

/// The state of many things after the last two ticks, and which of them changed since the last
/// frame.
///
/// It exists so that a backend uploads only what is new. Everything comes in the order of the keys,
/// so it is the same on every machine.
#[derive(Debug, Clone)]
pub struct Tracked<K, V> {
    /// The state after the tick before the last one, and after the last one.
    states: BTreeMap<K, [V; 2]>,
    changed: BTreeSet<K>,
    /// The number of the list of a place that has the same in it. Nothing when it is not known that one has.
    list: Option<u64>,
}

/// Two are the same when they have the same states and the same is changed, wherever they come from.
impl<K: PartialEq, V: PartialEq> PartialEq for Tracked<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.states == other.states && self.changed == other.changed
    }
}

impl<K, V> Default for Tracked<K, V> {
    fn default() -> Self {
        Self {
            states: BTreeMap::new(),
            changed: BTreeSet::new(),
            list: None,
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
            self.list = None;
        }
    }

    /// Something is gone.
    pub fn remove(&mut self, key: K) {
        if self.states.remove(&key).is_some() {
            self.changed.insert(key);
            self.list = None;
        }
    }

    /// Whether nothing is there.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    /// Begins a frame with what is there now. Its state is that of the frame, so both of the states here become the same.
    pub fn follow(&mut self, now: &BTreeMap<K, V>)
    where
        V: Clone,
    {
        self.begin();
        let gone: Vec<_> = self.keys().filter(|key| !now.contains_key(key)).collect();
        for key in gone {
            self.remove(key);
        }
        for (key, state) in now {
            let there = self.states.get(key);
            if there.is_none_or(|[previous, current]| previous != state || current != state) {
                self.set(*key, state.clone(), state.clone());
            }
        }
    }

    /// The same for a list of a place. When nobody wrote in it since the last frame there is nothing to look at.
    pub(crate) fn follow_list(&mut self, now: &PlaceList<K, V>)
    where
        V: Clone,
    {
        if self.list == Some(now.written()) {
            self.begin();
            return;
        }
        self.follow(now);
        self.list = Some(now.written());
    }

    /// Takes in what `news` lists as changed and nothing else.
    pub fn take_in(&mut self, news: &Self)
    where
        V: Clone,
    {
        self.changed.clone_from(&news.changed);
        self.list = None;
        for key in &news.changed {
            match news.states.get(key) {
                Some(states) => self.states.insert(*key, states.clone()),
                None => self.states.remove(key),
            };
        }
    }

    /// The same, with everything as new and nothing as gone.
    pub(crate) fn all_new(&self) -> Self
    where
        V: Clone,
    {
        Self {
            states: self.states.clone(),
            changed: self.keys().collect(),
            list: None,
        }
    }
}

/// It counts the state after the last tick. What changed does not count.
impl<K: Digest, V: Digest> Digest for Tracked<K, V> {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        to.whole(self.states.len() as u64);
        for (key, [_, current]) in &self.states {
            key.digest(step, to);
            current.digest(step, to);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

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
    #[test]
    fn it_follows_what_is_there_and_lists_only_what_is_other() {
        let mut tracked = Tracked::default();
        tracked.follow(&[(1, 'a'), (2, 'a')].into());
        assert_eq!(changed(&tracked), [1, 2]);
        tracked.follow(&[(1, 'a'), (2, 'b')].into());
        assert_eq!(changed(&tracked), [2]);
        assert_eq!(tracked.previous(2), Some(&'b'));
        tracked.follow(&[(2, 'b'), (3, 'a')].into());
        assert_eq!(changed(&tracked), [1, 3]);
        assert_eq!(tracked.current(1), None);
        // A state that lay between two ticks is at rest now.
        tracked.set(2, 'a', 'b');
        tracked.follow(&[(2, 'b'), (3, 'a')].into());
        assert_eq!(changed(&tracked), [2]);
    }

    #[test]
    fn a_list_in_which_nobody_wrote_is_not_looked_at_again() {
        /// Counts how often one is compared.
        #[derive(Debug, Clone)]
        struct Counts(char, Arc<AtomicUsize>);
        impl PartialEq for Counts {
            fn eq(&self, other: &Self) -> bool {
                self.1.fetch_add(1, Ordering::Relaxed);
                self.0 == other.0
            }
        }
        let count = Arc::new(AtomicUsize::new(0));
        let state = |state| Counts(state, Arc::clone(&count));
        let mut list: PlaceList<_, _> = (0..1000).map(|key| (key, state('a'))).collect();
        let mut tracked = Tracked::default();
        let looks = |tracked: &mut Tracked<_, _>, list: &PlaceList<_, _>| {
            tracked.follow_list(list);
            (tracked.changed().len(), count.swap(0, Ordering::Relaxed))
        };
        assert_eq!(looks(&mut tracked, &list).0, 1000);
        for _ in 0..3 {
            assert_eq!(looks(&mut tracked, &list), (0, 0));
        }
        // Who writes in it, writes another one, or writes in what was made of it, is seen in the next frame.
        list.insert(7, state('b'));
        assert_eq!(looks(&mut tracked, &list).0, 1);
        tracked.remove(8);
        assert_eq!(looks(&mut tracked, &list).0, 1);
        list = [(1, state('a'))].into();
        assert_eq!(looks(&mut tracked, &list).0, 999);
        assert_eq!(looks(&mut tracked, &list.clone()), (0, 0));
        assert_eq!(looks(&mut tracked, &PlaceList::default()).0, 1);
        assert!(tracked.is_empty());
    }

    #[test]
    fn who_takes_in_only_what_is_listed_has_the_same() {
        let mut tracked = Tracked::default();
        let mut kept = Tracked::default();
        for now in [
            &[(1, 'a'), (2, 'a')][..],
            &[(2, 'b')],
            &[(2, 'b'), (3, 'a')],
        ] {
            tracked.follow(&now.iter().copied().collect());
            kept.take_in(&tracked);
            assert_eq!(kept, tracked);
        }
        // What nobody lists is not taken in.
        tracked.set(3, 'b', 'b');
        tracked.begin();
        kept.take_in(&tracked);
        assert_ne!(kept, tracked);
    }
}
