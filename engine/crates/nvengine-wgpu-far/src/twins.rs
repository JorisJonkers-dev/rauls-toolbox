// SPDX-License-Identifier: GPL-3.0-only

//! The cells whose far things have to go, because their near ones are drawn.
//!
//! The backend draws a near thing only when its model and the pictures of it are there. A cell that was just reached would have
//! nothing until then, and a house at its edge would blink. So the far things of a cell stay until nothing waits in it. In these
//! few frames a thing whose model was there at once is drawn twice, in the same place.
//!
//! A cell that is done stays so for as long as it is near: something that comes later brings no far house back.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bevy::asset::{Assets, Handle};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{ParamSet, Res, ResMut};
use bevy::image::Image;
use bevy::math::{Rect, Vec2, Vec3};
use nvengine_assets::{AssetLoader, Model};
use nvengine_render::{InstanceId, Scene};
use nvengine_world::axes::to_plugin;

use crate::blocks::{CELL, middle};

/// The near things of the scene, as far as the far ones have to know.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct NearThings {
    /// Those whose files are on their way, and the cell of each.
    waits: BTreeMap<InstanceId, ([i32; 2], Handle<Model>)>,
    /// The near cells in which nothing waits any more.
    drawn: BTreeSet<[i32; 2]>,
    near: Option<Rect>,
}

impl NearThings {
    /// How many near things are not drawn yet, for which the far ones of their cell stay.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.waits.len()
    }

    /// The cells that show no far things.
    pub(crate) const fn cells(&self) -> &BTreeSet<[i32; 2]> {
        &self.drawn
    }

    /// Nothing waits any more in the near cells without one of `waits`.
    fn settle(&mut self) {
        let Self { waits, drawn, near } = self;
        let Some(near) = near else {
            waits.clear();
            drawn.clear();
            return;
        };
        drawn.retain(|cell| near.contains(middle(*cell)));
        let still: BTreeSet<_> = waits.values().map(|(cell, _)| *cell).collect();
        drawn.extend(cells_of(*near).filter(|cell| !still.contains(cell)));
    }
}

/// Follows the things of the scene, and the files that they wait for.
pub fn follow(
    scene: Res<'_, Scene>,
    mut near: ResMut<'_, NearThings>,
    mut models: ParamSet<'_, '_, (AssetLoader<'_, Model>, Res<'_, Assets<Model>>)>,
    images: Res<'_, Assets<Image>>,
) {
    let frame = scene.frame();
    let is_other = near.near != frame.place.near;
    if frame.meshes.changed().len() == 0 && near.waits.is_empty() && !is_other {
        return;
    }
    let NearThings { waits, drawn, .. } = &mut *near;
    let mut loader = models.p0();
    // The things of a cell come together, and many of them have the same model.
    let mut known = HashMap::<&str, Handle<Model>>::new();
    for id in frame.meshes.changed() {
        waits.remove(&id);
        let Some(state) = frame.meshes.current(id) else {
            continue;
        };
        let cell = cell_of(state.place);
        if drawn.contains(&cell) {
            continue;
        }
        // The backend asks for the same one, so no file is read for this.
        let model = known.entry(&state.model);
        let model = model.or_insert_with(|| loader.load(&state.model, ()));
        waits.insert(id, (cell, model.clone()));
    }
    let models = models.p1();
    waits.retain(|_, (_, model)| {
        !models
            .get(&*model)
            .is_some_and(|model| has_pictures(model, &images))
    });
    near.near = frame.place.near;
    near.settle();
}

/// Whether all the pictures are there with which a model is drawn.
fn has_pictures(model: &Model, images: &Assets<Image>) -> bool {
    let textures = model.parts.iter().flat_map(|part| &part.material.textures);
    let mut pictures = textures.filter_map(|texture| texture.image.as_ref());
    pictures.all(|picture| images.contains(picture))
}

/// The cell of a place.
fn cell_of(place: Vec3) -> [i32; 2] {
    let [east, north, _] = to_plugin(place);
    [east, north].map(|at| number((at / CELL).floor()))
}

/// The cells of a square of whole cells.
fn cells_of(square: Rect) -> impl Iterator<Item = [i32; 2]> {
    let [one, other] = [square.min, square.max].map(|Vec2 { x, y }| {
        let [east, north, _] = to_plugin(Vec3::new(x, 0.0, y));
        // A corner of a cell can be off by a hair.
        [east, north].map(|at| number((at / CELL).round()))
    });
    let along = |axis: usize| one[axis].min(other[axis])..one[axis].max(other[axis]);
    let norths = along(1);
    along(0).flat_map(move |east| norths.clone().map(move |north| [east, north]))
}

#[allow(clippy::cast_possible_truncation, reason = "a cell has a small number")]
const fn number(cell: f32) -> i32 {
    cell as i32
}

#[cfg(test)]
mod tests {
    use nvdata_resolve::FormId;

    use super::*;
    use crate::blocks::corner;

    fn square(from: [f32; 2], to: [f32; 2]) -> Rect {
        Rect::from_corners(corner(from), corner(to))
    }

    #[test]
    fn a_square_has_its_cells_and_not_those_around_it() {
        let cells: Vec<_> = cells_of(square([-2.0, 7.0], [0.0, 9.0])).collect();
        assert_eq!(cells, [[-2, 7], [-2, 8], [-1, 7], [-1, 8]]);
    }

    #[test]
    fn a_cell_in_which_something_waits_is_not_done_and_one_that_was_done_stays_so() {
        let near = |things: &mut NearThings, square| {
            things.near = square;
            things.settle();
            things.cells().iter().copied().collect::<Vec<_>>()
        };
        let mut things = NearThings::default();
        let id = InstanceId(FormId::from_parts(0, 1).expect("it is a small number"));
        let waits = |things: &mut NearThings| things.waits.insert(id, ([1, 0], Handle::default()));

        waits(&mut things);
        let two = Some(square([0.0, 0.0], [2.0, 1.0]));
        assert_eq!(near(&mut things, two), [[0, 0]]);
        things.waits.clear();
        assert_eq!(near(&mut things, two), [[0, 0], [1, 0]]);
        waits(&mut things);
        assert_eq!(near(&mut things, two), [[0, 0], [1, 0]]);
        // Who leaves a cell and comes back finds it as if he had never been there.
        assert_eq!(
            near(&mut things, Some(square([0.0, 0.0], [1.0, 1.0]))),
            [[0, 0]]
        );
        assert_eq!(near(&mut things, two), [[0, 0]]);
        assert_eq!(near(&mut things, None).len() + things.waiting(), 0);
    }
}
