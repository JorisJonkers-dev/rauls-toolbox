// SPDX-License-Identifier: GPL-3.0-only

//! The last two rows of every form that a mirror shows.

use std::collections::{BTreeMap, btree_map};
use std::fmt;

use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::world::World;
use nvdata_resolve::FormId;
use nvsim_core::ProjectionDelta;

use crate::{Mirror, MirrorIndices, MirrorWriter, Row};

/// So many entities of a game that is gone go in one frame, which takes about half a millisecond. The player may see the first
/// screen meanwhile.
const GO_IN_A_FRAME: usize = 2_000;
/// So many times more go while the rows of another game come. Then there is a loading screen, and as many come in a frame.
const BEHIND_IT: usize = 10;

/// The row of every form after the last tick and after the one before it, so that drawing can stand
/// between the two without asking the simulation.
#[derive(Resource)]
// state: mirror
pub struct RowHistory<M: Mirror> {
    rows: BTreeMap<FormId, Kept<Row<M>>>,
    /// The forms whose row the last tick changed. All others have two equal rows.
    moving: Vec<FormId>,
    /// The forms that were added or came to rest since they were last shown.
    fresh: Vec<FormId>,
    /// The last row of every form that went away since the last frame was shown.
    going: BTreeMap<FormId, Row<M>>,
    /// The same for the frame that is shown.
    gone: BTreeMap<FormId, Row<M>>,
    /// The forms that lost their entity since the last frame was shown.
    leaving: Vec<FormId>,
    /// The same for the frame that is shown.
    left: Vec<FormId>,
    /// The forms that are shown otherwise than in the last frame.
    shown: Vec<FormId>,
    /// What there was before a full delivery, of a mirror whose entities go [in parts](Mirror::IN_PARTS). A large game has a
    /// million of them. Their rows go with them, so their memory is given back in parts too.
    before: Vec<btree_map::IntoIter<FormId, Kept<Row<M>>>>,
    /// A full delivery came since the last frame was shown.
    begins: bool,
    /// The same for the frame that is shown.
    is_new: bool,
}

struct Kept<R> {
    entity: Entity,
    previous: R,
    current: R,
}

impl<M: Mirror> Default for RowHistory<M> {
    fn default() -> Self {
        Self {
            rows: BTreeMap::new(),
            moving: Vec::new(),
            fresh: Vec::new(),
            going: BTreeMap::new(),
            gone: BTreeMap::new(),
            leaving: Vec::new(),
            left: Vec::new(),
            shown: Vec::new(),
            before: Vec::new(),
            begins: false,
            is_new: false,
        }
    }
}

impl<M: Mirror> fmt::Debug for RowHistory<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RowHistory")
            .field("mirror", &M::ID)
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}

impl<M: Mirror> RowHistory<M> {
    /// The row after the tick before the last one. For a form that is new it is the present row.
    #[must_use]
    pub fn previous(&self, id: FormId) -> Option<&Row<M>> {
        self.rows.get(&id).map(|kept| &kept.previous)
    }

    /// The row after the last tick.
    #[must_use]
    pub fn current(&self, id: FormId) -> Option<&Row<M>> {
        self.rows.get(&id).map(|kept| &kept.current)
    }

    /// The last row of a form that a tick of this frame took away, for whoever hears after
    /// [`Stage::Mirror`](nvengine_loop::Stage::Mirror) of the same frame that something happened to
    /// it. The next frame does not have it any more. What a full delivery takes away is not here.
    #[must_use]
    pub fn gone(&self, id: FormId) -> Option<&Row<M>> {
        self.gone.get(&id)
    }

    /// Whether a full delivery came in this frame, such as after a load. Then nothing of what was there before is there any more,
    /// and whoever keeps something of it drops all of that first. [`left`](Self::left) does not name it.
    #[must_use]
    pub const fn is_new(&self) -> bool {
        self.is_new
    }

    /// The forms that lost their entity in this frame. One that came back in the same frame is
    /// in [`shown`](Self::shown) too, so what somebody keeps of it goes first and is made anew then.
    #[must_use]
    pub fn left(&self) -> &[FormId] {
        &self.left
    }

    /// The forms for which this frame has something to show that the last one did not: those that are new, that move, or
    /// that came to rest, in the order of their ids. What is at rest is not here, so whoever goes by this list and
    /// [`left`](Self::left) does not have to look at everything there is to find what changed.
    #[must_use]
    pub fn shown(&self) -> &[FormId] {
        &self.shown
    }

    /// Begins a tick: what the last one changed is at rest, unless this one changes it again.
    pub(crate) fn begin(&mut self) {
        for id in &self.moving {
            if let Some(kept) = self.rows.get_mut(id) {
                kept.previous = kept.current.clone();
            }
        }
        self.fresh.append(&mut self.moving);
    }

    /// Takes the entities away of the forms that are gone, and of all when the delivery is full.
    pub(crate) fn remove(
        &mut self,
        delta: &ProjectionDelta<Row<M>>,
        index: &mut MirrorIndices,
        world: &mut World,
    ) {
        if delta.full {
            // Whatever there was belongs to another game, or nobody knows what became of it.
            self.begins = true;
            self.going.clear();
            self.leaving.clear();
            self.moving.clear();
            self.fresh.clear();
            let rows = std::mem::take(&mut self.rows);
            if !rows.is_empty() {
                if M::IN_PARTS {
                    self.before.push(rows.into_iter());
                } else {
                    let mut out = MirrorWriter::new(world);
                    for kept in rows.values() {
                        M::remove(kept.entity, &mut out);
                    }
                }
                if M::IN_INDEX {
                    index.clear(M::ID);
                }
            }
        }
        for id in &delta.removed {
            if let Some(kept) = self.rows.remove(id) {
                M::remove(kept.entity, &mut MirrorWriter::new(world));
                self.leaving.push(*id);
                if M::IN_INDEX {
                    index.remove(*id, M::ID);
                }
                self.going.insert(*id, kept.current);
            }
        }
    }

    /// Takes away the next entities of what there was before a full delivery.
    fn clear_away(&mut self, others_come: bool, world: &mut World) {
        let mut out = MirrorWriter::new(world);
        // The frame in which the next game begins has enough to do.
        let mut left = if others_come && !self.is_new {
            GO_IN_A_FRAME * BEHIND_IT
        } else {
            GO_IN_A_FRAME
        };
        while let Some(rows) = self.before.first_mut() {
            for (_, kept) in rows.by_ref().take(left) {
                M::remove(kept.entity, &mut out);
                left -= 1;
            }
            if left == 0 {
                return;
            }
            self.before.remove(0);
        }
    }

    /// Makes the entities of the forms that are new.
    pub(crate) fn add(
        &mut self,
        delta: &ProjectionDelta<Row<M>>,
        index: &mut MirrorIndices,
        world: &mut World,
    ) {
        for (id, row) in &delta.added {
            let entity = M::spawn(*id, row, index, &mut MirrorWriter::new(world));
            if M::IN_INDEX {
                index.add(*id, entity, M::ID);
            }
            let kept = Kept {
                entity,
                previous: row.clone(),
                current: row.clone(),
            };
            self.rows.insert(*id, kept);
            self.fresh.push(*id);
        }
    }

    /// Changes the entities of the forms whose row changed.
    pub(crate) fn change(
        &mut self,
        delta: &ProjectionDelta<Row<M>>,
        index: &MirrorIndices,
        world: &mut World,
    ) {
        for (id, new) in &delta.changed {
            let kept = self.rows.get_mut(id);
            let kept = kept.expect("the simulation adds a row before it changes it");
            let mut out = MirrorWriter::new(world);
            M::update(kept.entity, &kept.current, new, index, &mut out);
            kept.current = new.clone();
            self.moving.push(*id);
        }
    }

    /// Shows the place between the last two ticks of every form that is not at rest, and of those
    /// that are new or came to rest. `others_come` says whether rows of a game that began are still to come.
    pub(crate) fn show(&mut self, fraction: f32, others_come: bool, world: &mut World) {
        self.gone = std::mem::take(&mut self.going);
        self.left = std::mem::take(&mut self.leaving);
        self.is_new = std::mem::take(&mut self.begins);
        self.clear_away(others_come, world);
        let mut due = std::mem::take(&mut self.fresh);
        due.extend(&self.moving);
        due.sort_unstable();
        due.dedup();
        // A form can be gone again within the frame.
        due.retain(|id| self.rows.contains_key(id));
        for id in &due {
            if let Some(kept) = self.rows.get(id) {
                let mut out = MirrorWriter::new(world);
                M::between(
                    kept.entity,
                    &kept.previous,
                    &kept.current,
                    fraction,
                    &mut out,
                );
            }
        }
        self.shown = due;
    }
}
