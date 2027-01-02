// SPDX-License-Identifier: GPL-3.0-only

//! The trees of tree records in the near cells, as flat pictures. A room can have some too.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bevy::math::{Rect, Vec2};
use bevy::tasks::{IoTaskPool, Task, TaskPool, block_on};
use nvdata_resolve::FormId;
use nvengine_assets::{AssetSource, LOG_LIMIT};
use nvengine_loop::drop_beside;
use nvengine_render::place::{TreeState, TreesId, TreesState};
use nvengine_render::{CellId, Place};
use nvengine_world::axes::to_bevy;
use nvengine_world::{Near, Spot, Things};
use nvsim_core::{Forms, ProjectionDelta};
use nvsim_scenery::far::far_world;
use nvsim_scenery::plants::TreeForm;
use nvsim_world::Space;
use nvsim_world::forms::cell::CellForm;
use nvsim_world::rows::reference::ReferenceRow;

use super::bright::brightness;
use super::pictures::Pictures;

/// A placed tree.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Placed {
    base: FormId,
    place: [f32; 3],
    times: f32,
}

/// The pictures of the far trees of a worldspace.
#[derive(Debug)]
enum Looks {
    Coming(Task<Pictures>),
    There(Pictures),
}

/// The placed trees of a game.
#[derive(Debug, Default)]
pub struct Trees {
    placed: BTreeMap<FormId, Placed>,
    at: Things,
    /// The spots whose trees are in the scene, each with all of them that it has there.
    shown: BTreeMap<Spot, Vec<TreesId>>,
    /// The spots that have to be shown anew.
    due: BTreeSet<Spot>,
    /// The cell at each place of the grid that has one.
    cells: BTreeMap<Spot, CellId>,
    /// The pictures of the far trees, with the name that the files of their worldspace have.
    looks: Option<(Arc<str>, Looks)>,
    /// The picture that each kind has, as far as it was asked for.
    kinds: BTreeMap<FormId, Option<Kind>>,
    /// The kinds whose brightness is being worked out.
    brights: BTreeMap<FormId, Task<f32>>,
    without_picture: BTreeSet<FormId>,
}

/// The picture of a kind of tree.
#[derive(Debug, Clone, PartialEq)]
struct Kind {
    picture: Arc<str>,
    part: Rect,
    /// How wide and how high it is, in units of a plugin.
    size: [f32; 2],
    /// By what its colours are multiplied.
    bright: f32,
}

impl Trees {
    pub fn is_settled(&self) -> bool {
        !matches!(self.looks, Some((_, Looks::Coming(_)))) && self.brights.is_empty()
    }

    /// Somebody has read the pictures of the far trees. They can be taken in the frame that asked for them.
    #[cfg(test)]
    pub fn has_read(&self) -> bool {
        match &self.looks {
            Some((_, Looks::Coming(task))) => task.is_finished(),
            Some((_, Looks::There(_))) => true,
            None => false,
        }
    }

    pub const fn without_picture(&self) -> &BTreeSet<FormId> {
        &self.without_picture
    }

    pub fn clear(&mut self, place: &mut Place) {
        self.hide(place);
        drop_beside(std::mem::take(self));
    }

    /// No tree is in the scene any more.
    fn hide(&mut self, place: &mut Place) {
        for id in std::mem::take(&mut self.shown).into_values().flatten() {
            place.trees.remove(&id);
        }
    }

    /// Reads what a tick changed.
    pub fn take(&mut self, delta: &ProjectionDelta<ReferenceRow>, forms: Forms<'_>) {
        if delta.full {
            self.due.extend(self.shown.keys());
            self.placed.clear();
            self.at = Things::default();
        }
        for id in &delta.removed {
            self.put(*id, None);
        }
        for (id, row) in delta.added.iter().chain(&delta.changed) {
            let tree = forms.get::<TreeForm>(row.base);
            let tree = tree.filter(|tree| tree.is_grown() && !row.is_disabled);
            let spot = row
                .space
                .and_then(|space| Spot::of(space, row.position.xyz()));
            let placed = Placed {
                base: row.base,
                place: row.position.xyz(),
                times: row.size.times(),
            };
            self.put(*id, tree.and(spot).map(|spot| (spot, placed)));
        }
    }

    fn put(&mut self, id: FormId, tree: Option<(Spot, Placed)>) {
        // Most of what is placed is no tree.
        if tree.is_none() && !self.placed.contains_key(&id) {
            return;
        }
        self.due.extend(self.at.spot(id));
        self.at.put(id, tree.map(|(spot, _)| spot));
        match tree {
            Some((spot, placed)) => {
                self.due.insert(spot);
                self.placed.insert(id, placed);
            }
            None => {
                self.placed.remove(&id);
            }
        }
    }

    /// Asks for the pictures of this worldspace, or of the one whose far land it takes. Those of a room are those of before.
    pub fn find_pictures(
        &mut self,
        world: Option<FormId>,
        forms: Forms<'_>,
        source: Option<&Arc<AssetSource>>,
    ) {
        let world = world.and_then(|world| far_world(forms, world));
        if let Some((world, source)) = world.zip(source)
            && self
                .looks
                .as_ref()
                .is_none_or(|(known, _)| *known != world.name)
        {
            let (name, source) = (Arc::clone(&world.name), Arc::clone(source));
            // The pool is there when Bevy's own plugin made it, and made here otherwise.
            let pool = IoTaskPool::get_or_init(TaskPool::default);
            let task = pool.spawn(async move { Pictures::find(&source, &name) });
            self.looks = Some((world.name, Looks::Coming(task)));
            self.kinds.clear();
        }
        let Some((_, looks)) = &mut self.looks else {
            return;
        };
        if let Looks::Coming(task) = looks
            && task.is_finished()
        {
            let pictures = block_on(task);
            for problem in pictures.problems.iter().take(LOG_LIMIT) {
                let from = problem.from.as_ref().map(ToString::to_string);
                tracing::warn!(
                    path = problem.path,
                    from,
                    reason = %problem.reason,
                    "a file with far trees is left out"
                );
            }
            *looks = Looks::There(pictures);
            self.due.extend(self.shown.keys());
        }
    }

    /// Takes the brightness of each kind that is known now, and shows its trees anew.
    fn take_brights(&mut self) {
        for (base, task) in self.brights.extract_if(.., |_, task| task.is_finished()) {
            let bright = block_on(task);
            if let Some(Some(kind)) = self.kinds.get_mut(&base) {
                kind.bright = bright;
            }
            let spots = self.shown.iter();
            let with_it = spots.filter(|(_, ids)| ids.iter().any(|id| id.kind == base));
            self.due.extend(with_it.map(|(spot, _)| *spot));
        }
    }

    /// Shows the trees of the cells that are near, and takes away the others.
    pub fn show(
        &mut self,
        near: &Near,
        forms: Forms<'_>,
        source: Option<&Arc<AssetSource>>,
        place: &mut Place,
    ) {
        if self.cells.is_empty() {
            self.cells = cells(forms);
        }
        self.take_brights();
        let far = match &self.looks {
            Some((_, Looks::Coming(_))) => {
                self.hide(place);
                return;
            }
            Some((_, Looks::There(far))) => Some(far),
            None => None,
        };
        let shown = &mut self.shown;
        for (_, gone) in shown.extract_if(.., |spot, _| !near.shows(Some(*spot))) {
            for id in gone {
                place.trees.remove(&id);
            }
        }
        for spot in near.spots() {
            if shown.contains_key(&spot) && !self.due.contains(&spot) {
                continue;
            }
            let mut trees = BTreeMap::<FormId, Vec<TreeState>>::new();
            for tree in self.at.at(spot).filter_map(|id| self.placed.get(&id)) {
                let kind = self.kinds.entry(tree.base).or_insert_with(|| {
                    let files = source.map(Arc::as_ref);
                    let kind = kind(tree.base, &self.placed, forms, files, far);
                    let bright = kind.as_ref().zip(source);
                    let bright =
                        bright.and_then(|(kind, files)| find_bright(tree.base, kind, forms, files));
                    self.brights
                        .extend(bright.map(|bright| (tree.base, bright)));
                    if kind.is_none() && self.without_picture.insert(tree.base) {
                        let file = forms.get::<TreeForm>(tree.base);
                        let file = file.and_then(|form| form.file.as_deref());
                        tracing::warn!(
                            tree = %tree.base,
                            file,
                            "no file has a picture of this kind of tree, so it is left out"
                        );
                    }
                    kind
                });
                if let Some(kind) = kind {
                    trees.entry(tree.base).or_default().push(state(tree, kind));
                }
            }
            // A cell that lost its last tree of a kind has none in the scene.
            for id in shown.remove(&spot).into_iter().flatten() {
                place.trees.remove(&id);
            }
            let cell = match spot.space {
                Space::World(_) => self.cells.get(&spot).copied(),
                Space::Inside(room) => Some(CellId(room)),
            };
            let mut ids = Vec::new();
            for (base, trees) in trees {
                let (Some(cell), Some(Some(kind))) = (cell, self.kinds.get(&base)) else {
                    continue;
                };
                let id = TreesId { cell, kind: base };
                let state = TreesState {
                    picture: Arc::clone(&kind.picture),
                    bright: kind.bright,
                    trees: trees.into(),
                };
                place.trees.insert(id, state);
                ids.push(id);
            }
            shown.insert(spot, ids);
        }
        self.due.clear();
    }
}

/// The cells of every grid. Of two at one place the one with the higher id counts, as for the land.
fn cells(forms: Forms<'_>) -> BTreeMap<Spot, CellId> {
    let cells = forms.ids_of::<CellForm>().filter_map(|id| {
        let CellForm { space, grid } = *forms.get(id)?;
        Some((Spot { space, grid: grid? }, CellId(id)))
    });
    cells.collect()
}

/// The whole of a picture.
const WHOLE: Rect = Rect {
    min: Vec2::ZERO,
    max: Vec2::ONE,
};

/// What a kind of tree looks like. It has a picture of its own, or else the part of the picture of the far trees that shows any
/// tree of it. The size is that of its record, and without one that of the far tree.
fn kind(
    base: FormId,
    placed: &BTreeMap<FormId, Placed>,
    forms: Forms<'_>,
    source: Option<&AssetSource>,
    far: Option<&Pictures>,
) -> Option<Kind> {
    let form = forms.get::<TreeForm>(base)?;
    let own = form.picture();
    let own = own.filter(|path| source.is_some_and(|files| files.provider(path).is_some()));
    let of_far = || {
        let far = far?;
        let mut same = placed.iter().filter(|(_, tree)| tree.base == base);
        let (times, shown) =
            same.find_map(|(id, tree)| Some((tree.times, far.of(*id, tree.place)?)))?;
        let size = shown.size.map(|side| side / times.max(1e-3));
        Some((Arc::clone(far.file.as_ref()?), shown.part, size))
    };
    // Whoever has both needs nothing of the far tree.
    let is_whole = own.is_some() && form.flat_size.is_some();
    let far = if is_whole { None } else { of_far() };
    let size = form
        .flat_size
        .or_else(|| far.as_ref().map(|(.., size)| *size))?;
    let own = own.map(|own| (Arc::from(own), WHOLE));
    let (picture, part) = own.or_else(|| far.map(|(picture, part, _)| (picture, part)))?;
    Some(Kind {
        picture,
        part,
        size,
        bright: 1.0,
    })
}

/// Compares the picture of a kind with that of its leaves. The part of a far tree is left as it is, because the other parts of its
/// picture belong to other kinds.
fn find_bright(
    base: FormId,
    kind: &Kind,
    forms: Forms<'_>,
    source: &Arc<AssetSource>,
) -> Option<Task<f32>> {
    let leaves = forms.get::<TreeForm>(base)?.picture_of_leaves()?;
    if kind.part != WHOLE {
        return None;
    }
    let (source, picture) = (Arc::clone(source), Arc::clone(&kind.picture));
    let pool = IoTaskPool::get_or_init(TaskPool::default);
    Some(pool.spawn(async move { brightness(&source, &picture, &leaves) }))
}

fn state(tree: &Placed, kind: &Kind) -> TreeState {
    let [width, height] = kind.size.map(|side| side * tree.times);
    // Both are lengths, so the axes do not matter.
    let size = to_bevy([width, 0.0, height]);
    TreeState {
        place: to_bevy(tree.place),
        size: Vec2::new(size.x, size.y),
        part: kind.part,
    }
}
