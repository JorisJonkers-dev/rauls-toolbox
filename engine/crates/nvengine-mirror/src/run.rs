// SPDX-License-Identifier: GPL-3.0-only

//! Every mirror of the app, and the one system that runs them.

use std::fmt;
use std::marker::PhantomData;

use bevy::ecs::resource::Resource;
use bevy::ecs::world::{Mut, World};
use nvengine_loop::{Deltas, Frame};
use nvsim_core::ProjectionDelta;

use crate::{Mirror, MirrorId, MirrorIndices, Row, RowHistory};

/// A delivery of a frame: that of its start, what an earlier start left out, or that of one of its ticks.
#[derive(Clone, Copy)]
enum Turn {
    Start,
    More,
    Tick(usize),
}

/// A [`Mirror`] without its type.
trait Run: Send + Sync {
    fn id(&self) -> MirrorId;
    fn parents(&self) -> &'static [MirrorId];
    /// How many ticks the frame has.
    fn ticks(&self, world: &World) -> usize;
    fn remove(&self, turn: Turn, index: &mut MirrorIndices, world: &mut World);
    fn add(&self, turn: Turn, index: &mut MirrorIndices, world: &mut World);
    fn change(&self, turn: Turn, index: &MirrorIndices, world: &mut World);
    fn show(&self, fraction: f32, world: &mut World);
}

struct Of<M>(PhantomData<M>);

impl<M: Mirror> Of<M> {
    /// Calls `work` with the history and the delivery of this turn, when there is one.
    fn with(
        turn: Turn,
        world: &mut World,
        work: impl FnOnce(&mut RowHistory<M>, &ProjectionDelta<Row<M>>, &mut World),
    ) {
        world.resource_scope(|world, deltas: Mut<'_, Deltas<M::Rows>>| {
            let delta = match turn {
                Turn::Start => deltas.start.as_ref(),
                Turn::More => deltas.more.as_ref(),
                Turn::Tick(at) => deltas.ticks.get(at),
            };
            if let Some(delta) = delta {
                world.resource_scope(|world, mut history: Mut<'_, RowHistory<M>>| {
                    work(&mut history, delta, world);
                });
            }
        });
    }
}

impl<M: Mirror> Run for Of<M> {
    fn id(&self) -> MirrorId {
        M::ID
    }

    fn parents(&self) -> &'static [MirrorId] {
        M::PARENTS
    }

    fn ticks(&self, world: &World) -> usize {
        world.resource::<Deltas<M::Rows>>().ticks.len()
    }

    fn remove(&self, turn: Turn, index: &mut MirrorIndices, world: &mut World) {
        Self::with(turn, world, |history, delta, world| {
            // This is the first thing that happens to a mirror in a tick.
            history.begin();
            history.remove(delta, index, world);
        });
    }

    fn add(&self, turn: Turn, index: &mut MirrorIndices, world: &mut World) {
        Self::with(turn, world, |history, delta, world| {
            history.add(delta, index, world);
        });
    }

    fn change(&self, turn: Turn, index: &MirrorIndices, world: &mut World) {
        Self::with(turn, world, |history, delta, world| {
            history.change(delta, index, world);
        });
    }

    fn show(&self, fraction: f32, world: &mut World) {
        let others_come = world.resource::<Deltas<M::Rows>>().left() > 0;
        world.resource_scope(|world, mut history: Mut<'_, RowHistory<M>>| {
            history.show(fraction, others_come, world);
        });
    }
}

/// Every mirror of the app.
#[derive(Resource, Default)]
// state: presentation
pub struct Mirrors {
    all: Vec<Box<dyn Run>>,
    /// Whether every mirror stands after its parents.
    in_order: bool,
}

impl fmt::Debug for Mirrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.all.iter().map(|mirror| mirror.id());
        f.debug_list().entries(names).finish()
    }
}

impl Mirrors {
    /// Adds a mirror.
    ///
    /// # Panics
    ///
    /// Panics when another one has its name.
    pub fn add<M: Mirror>(&mut self) {
        let id = M::ID;
        let taken = self.all.iter().any(|mirror| mirror.id() == id);
        assert!(!taken, "two mirrors are called `{id}`");
        self.all.push(Box::new(Of::<M>(PhantomData)));
        self.in_order = false;
    }

    /// Puts parents before children. Where that leaves a choice, the name decides.
    ///
    /// # Panics
    ///
    /// Panics when mirrors are parents of each other in a circle.
    fn sort(&mut self) {
        let mut waiting = std::mem::take(&mut self.all);
        waiting.sort_by_key(|mirror| mirror.id());
        while !waiting.is_empty() {
            let waits = |id: &MirrorId| waiting.iter().any(|mirror| mirror.id() == *id);
            let ready = waiting
                .iter()
                .position(|mirror| !mirror.parents().iter().any(waits));
            let Some(ready) = ready else {
                let names: Vec<_> = waiting.iter().map(|mirror| mirror.id().0).collect();
                panic!("mirrors are parents in a circle: {}", names.join(", "));
            };
            self.all.push(waiting.remove(ready));
        }
        self.in_order = true;
    }
}

/// Applies what this frame changed, one tick after the other: first every removal, children before
/// parents, then what is new, parents before children, then the changes. After the last tick it
/// shows the place between the last two.
///
/// # Panics
///
/// Panics when the mirrors do not fit together, which is a fault in the code: two of them show one
/// form, or they are parents of each other in a circle.
pub fn apply(world: &mut World) {
    let fraction = world.resource::<Frame>().fraction;
    world.resource_scope(|world, mut mirrors: Mut<'_, Mirrors>| {
        if !mirrors.in_order {
            mirrors.sort();
        }
        let all = &mirrors.all;
        world.resource_scope(|world, mut index: Mut<'_, MirrorIndices>| {
            let ticks = all.iter().map(|mirror| mirror.ticks(world)).max();
            let ticks = (0..ticks.unwrap_or(0)).map(Turn::Tick);
            for turn in [Turn::Start, Turn::More].into_iter().chain(ticks) {
                for mirror in all.iter().rev() {
                    mirror.remove(turn, &mut index, world);
                }
                for mirror in all {
                    mirror.add(turn, &mut index, world);
                }
                for mirror in all {
                    mirror.change(turn, &index, world);
                }
            }
        });
        for mirror in all {
            mirror.show(fraction, world);
        }
    });
}
