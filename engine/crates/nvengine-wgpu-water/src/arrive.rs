// SPDX-License-Identifier: GPL-3.0-only

//! The second camera gets the things of a place a few at a time.
//!
//! What stands still belongs to every camera, and the graphics card finds out what of it is in the picture. So a new camera gets all
//! things of the place in its first frame, and Bevy looks for the shaders and the group of each. In a town of the game that takes as
//! long as ten or twenty frames, and somebody who walks to a lake would feel it. Here they come over a quarter of a second, or a
//! little longer when there are very many, so that no frame takes much longer than another. The image is drawn when all are there.

use std::any::TypeId;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use bevy::camera::visibility::RenderLayers;
use bevy::ecs::change_detection::{DetectChanges, DetectChangesMut, MAX_CHANGE_AGE, Tick};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Query, Res, ResMut, SystemChangeTick};
use bevy::mesh::Mesh3d;
use bevy::pbr::RenderGpuCulledEntities;
use bevy::render::sync_world::MainEntity;
use bevy::render::view::{RenderVisibleEntities, RenderVisibleEntitiesClass};

use crate::mirror::MirrorCamera;

/// So long it takes at least until a new camera has all things.
const ARRIVE: Duration = Duration::from_millis(250);
/// So many come in one frame at most. Without that a frame that took long would bring more things, and the next one would take long
/// because of them.
const MOST: usize = 600;

/// Whether the second camera has all things. The part that draws says so, and the engine beside it reads it.
#[derive(Resource, Clone, Default)]
// state: presentation
pub struct HasAll(Arc<AtomicBool>);

impl HasAll {
    pub fn get(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub fn set(&self, has_all: bool) {
        self.0.store(has_all, Ordering::Release);
    }
}

/// What the second camera does not have yet.
#[derive(Resource, Default)]
// state: presentation
pub struct Arrivals {
    /// How long the last frame took. A picture for a check has none before it, and everything at once.
    pub frame: Option<Duration>,
    waiting: Vec<MainEntity>,
    /// How many there were at first.
    count: usize,
    /// The first frame has enough to do with the camera itself, so nothing comes in it.
    is_first: bool,
}

impl Arrivals {
    /// How many come in this frame.
    fn next(&mut self) -> usize {
        let is_first = std::mem::take(&mut self.is_first);
        let part = |frame: Duration| (self.count * micros(frame)).div_ceil(micros(ARRIVE));
        match self.frame {
            None => self.count,
            Some(_) if is_first => 0,
            Some(frame) => part(frame).min(MOST),
        }
    }

    /// Writes down all things for a camera that is new and sees these layers.
    fn begins(&mut self, all: &RenderGpuCulledEntities, layers: &RenderLayers) {
        let all = all.entities.iter();
        let all = all.filter(|(_, of_thing)| layers.intersects(of_thing));
        self.waiting.clear();
        self.waiting.extend(all.map(|(thing, _)| *thing));
        self.count = self.waiting.len();
        self.is_first = true;
    }

    /// Gives it the next ones, but none that is gone meanwhile.
    fn go_on(&mut self, things: &mut RenderVisibleEntitiesClass, all: &RenderGpuCulledEntities) {
        let from = self.waiting.len().saturating_sub(self.next());
        // Room for all of them at once. To make more of it takes a long time in some of the frames.
        things.entities_gpu_culling.reserve(self.waiting.len());
        for thing in self.waiting.drain(from..) {
            let is_new = all.entities.contains_key(&thing)
                && things
                    .entities_gpu_culling
                    .insert(thing, Entity::PLACEHOLDER)
                    .is_none();
            if is_new {
                things.added_entities.push((Entity::PLACEHOLDER, thing));
            }
        }
        things.sort_added_entities();
    }
}

fn micros(time: Duration) -> usize {
    usize::try_from(time.as_micros())
        .unwrap_or(usize::MAX)
        .max(1)
}

/// Finds out what a new camera has to get, before Bevy gives it everything at once.
pub fn begin(
    mut seconds: Query<
        '_,
        '_,
        (Option<&RenderLayers>, &mut RenderVisibleEntities),
        With<MirrorCamera>,
    >,
    all: Option<Res<'_, RenderGpuCulledEntities>>,
    mut arrivals: ResMut<'_, Arrivals>,
    now: SystemChangeTick,
) {
    let (Some(all), Ok((layers, mut second))) = (all, seconds.single_mut()) else {
        return;
    };
    if second.is_added() {
        arrivals.begins(&all, layers.unwrap_or_default());
        // Bevy fills the list of a camera that is new. To put all things of a town into it takes longer than a frame may take, so it
        // is told that this one has been there for a long time. What is new in this frame it adds all the same.
        let long_ago = now.this_run().get().wrapping_sub(MAX_CHANGE_AGE);
        second.set_last_added(Tick::new(long_ago));
    }
}

/// Gives a new camera a part of its things in each frame.
pub fn arrive(
    mut seconds: Query<'_, '_, &mut RenderVisibleEntities, With<MirrorCamera>>,
    all: Option<Res<'_, RenderGpuCulledEntities>>,
    mut arrivals: ResMut<'_, Arrivals>,
    has_all: Res<'_, HasAll>,
) {
    let (Some(all), Ok(mut second)) = (all, seconds.single_mut()) else {
        return;
    };
    if !arrivals.waiting.is_empty() {
        let things = second.classes.entry(TypeId::of::<Mesh3d>()).or_default();
        arrivals.go_on(things, &all);
    }
    has_all.set(arrivals.waiting.is_empty());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thing(number: u32) -> MainEntity {
        MainEntity::from(Entity::from_raw_u32(number).unwrap())
    }

    #[test]
    fn a_new_camera_gets_all_things_after_some_frames_and_none_that_is_gone() {
        let count = 1000;
        let [person, elsewhere, gone, back] = [count, count + 1, 7, 8].map(thing);
        let mut all = RenderGpuCulledEntities::default();
        for number in 0..count {
            all.entities.insert(thing(number), RenderLayers::default());
        }
        all.entities.insert(elsewhere, RenderLayers::layer(1));
        // The processor finds out whether a person is seen, and there are few of them.
        let mut things = RenderVisibleEntitiesClass {
            entities_cpu_culling: vec![(Entity::PLACEHOLDER, person)],
            added_entities: vec![(Entity::PLACEHOLDER, person)],
            ..RenderVisibleEntitiesClass::default()
        };
        let mut arrivals = Arrivals {
            frame: Some(ARRIVE / 5),
            ..Arrivals::default()
        };
        arrivals.begins(&all, &RenderLayers::default());

        // One is taken away, and another one comes back by itself.
        all.entities.remove(&gone);
        things
            .entities_gpu_culling
            .insert(back, Entity::PLACEHOLDER);
        let (mut frames, mut added) = (0, 0);
        while !arrivals.waiting.is_empty() {
            arrivals.go_on(&mut things, &all);
            assert!(things.added_entities.len() <= 201);
            assert!(things.added_entities.is_sorted_by_key(|(_, thing)| *thing));
            added += things.added_entities.len();
            frames += 1;
            things.prepare_for_new_frame();
        }
        // Nothing comes in the first one.
        assert_eq!(frames, 6);
        // Nothing counts as new twice: the person does once, and the one that came back does not.
        assert_eq!(added, 999);
        assert_eq!(things.entities_gpu_culling.len(), 999);
        for never in [gone, elsewhere] {
            assert!(!things.entities_gpu_culling.contains_key(&never));
        }
    }

    #[test]
    fn a_frame_that_took_long_does_not_make_the_next_one_long() {
        let mut all = RenderGpuCulledEntities::default();
        for number in 0..5000 {
            all.entities.insert(thing(number), RenderLayers::default());
        }
        let mut arrivals = Arrivals {
            frame: Some(ARRIVE / 2),
            ..Arrivals::default()
        };
        arrivals.begins(&all, &RenderLayers::default());
        let mut things = RenderVisibleEntitiesClass::default();
        arrivals.go_on(&mut things, &all);
        assert_eq!(things.added_entities.len(), 0);
        arrivals.go_on(&mut things, &all);
        assert_eq!(things.added_entities.len(), MOST);

        // A picture for a check still has everything at once.
        arrivals.frame = None;
        arrivals.go_on(&mut things, &all);
        assert_eq!(things.entities_gpu_culling.len(), 5000);
    }
}
