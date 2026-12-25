// SPDX-License-Identifier: GPL-3.0-only

//! The rows that the engine follows, as the ticks of one frame changed them.

use std::fmt;

use bevy::app::App;
use bevy::ecs::resource::Resource;
use bevy::ecs::world::World;
use nvsim_core::{EventSeq, Projection, ProjectionDelta, Subscription, Tick};

use crate::GameWorld;

/// A kind of row that the engine can follow: every [`Projection`] whose rows may go from one thread
/// to another.
pub trait Followed: Projection<Row: Send + Sync> {}

impl<P: Projection<Row: Send + Sync>> Followed for P {}

/// What changed in the rows of one kind in this frame. [`follow`] asks for it. It is written in
/// [`Stage::Step`](crate::Stage::Step) and holds for the rest of the frame.
#[derive(Resource)]
// state: mirror
pub struct Deltas<P: Followed> {
    /// Everything there is before the first tick of this frame, when the reader has to start anew:
    /// in the first frame of a game, and after a load. When the game is gone, it is full and empty.
    pub start: Option<ProjectionDelta<P::Row>>,
    /// One delivery for every tick of this frame, the oldest first.
    pub ticks: Vec<ProjectionDelta<P::Row>>,
    place: Option<Subscription<P>>,
}

impl<P: Followed> Default for Deltas<P> {
    fn default() -> Self {
        Self {
            start: None,
            ticks: Vec::new(),
            place: None,
        }
    }
}

impl<P: Followed> fmt::Debug for Deltas<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Deltas")
            .field("start", &self.start.is_some())
            .field("ticks", &self.ticks.len())
            .finish_non_exhaustive()
    }
}

/// The moments of a frame at which the rows are read.
#[derive(Clone, Copy)]
pub enum Moment<'a> {
    /// Before the first tick, also when there is none in this frame. Nothing when no game runs.
    Start(Option<&'a GameWorld>),
    /// After a tick.
    Tick(&'a GameWorld),
}

impl<P: Followed> Deltas<P> {
    fn read(&mut self, moment: Moment<'_>) {
        match moment {
            Moment::Start(game) => {
                self.ticks.clear();
                self.start = match game {
                    // Nothing has changed since the last tick, unless this is another world.
                    Some(world) => Some(self.next(world)).filter(|delta| delta.full),
                    None => self.place.take().map(|_| nothing()),
                };
            }
            Moment::Tick(world) => {
                let delta = self.next(world);
                self.ticks.push(delta);
            }
        }
    }

    fn next(&mut self, world: &GameWorld) -> ProjectionDelta<P::Row> {
        if let Some(place) = &mut self.place {
            return world.project(place);
        }
        let (place, first) = world.subscribe();
        self.place = Some(place);
        first
    }
}

/// The delivery with which a reader drops all it has.
const fn nothing<R>() -> ProjectionDelta<R> {
    ProjectionDelta {
        tick: Tick(0),
        events: EventSeq(0),
        full: true,
        added: Vec::new(),
        changed: Vec::new(),
        removed: Vec::new(),
    }
}

/// How the rows of one kind are read, without the kind.
pub type Read = fn(&mut World, Moment<'_>);

/// Every kind of row that is followed.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Followers(pub Vec<Read>);

/// Asks for the rows of this kind. From then on [`Deltas`] of the kind is in the app. Asking twice
/// is the same as asking once.
pub fn follow<P: Followed>(app: &mut App) {
    if app.world().contains_resource::<Deltas<P>>() {
        return;
    }
    let read: Read = |world, moment| world.resource_mut::<Deltas<P>>().read(moment);
    app.init_resource::<Deltas<P>>()
        .init_resource::<Followers>();
    app.world_mut().resource_mut::<Followers>().0.push(read);
}
