// SPDX-License-Identifier: GPL-3.0-only

//! What somebody sees who stands at a place, worked out from the models and the land and not from a picture: how far it is in
//! each direction, and to which thing.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::math::{Quat, Vec3};
use nvdata_nif::model::Model;
use nvdata_resolve::FormId;
use nvengine_assets::AssetSource;
use nvengine_world::axes::{to_bevy, to_plugin, turn_to_bevy};
use nvsim_core::{Forms, Projection};
use nvsim_world::forms::reference::all;
use nvsim_world::rows::cell::cells;
use nvsim_world::rows::reference::ReferenceRow;
use nvsim_world::{Ground, Space};

use crate::places::is_on;

/// The points of a land lie so far from each other, in the unit of a plugin, and a cell has 32 of these steps.
const STEP: f32 = 128.0;
const CELL: f32 = 4096.0;

/// A model in metres, once for all things that have it.
#[derive(Debug)]
pub struct Shape {
    pub path: String,
    corners: [Vec3; 2],
    parts: Vec<Part>,
}

#[derive(Debug)]
struct Part {
    triangles: Vec<[Vec3; 3]>,
    /// It gives light of its own, as fog, beams and signs do. One can mostly see through it.
    is_unlit: bool,
}

/// The models that were read so far. One that cannot be read has no parts.
#[derive(Default)]
pub struct Shapes(HashMap<Arc<str>, Arc<Shape>>);

impl Shapes {
    fn get(&mut self, files: &AssetSource, path: &Arc<str>) -> Arc<Shape> {
        let read = || {
            let bytes = files.open(path).ok();
            let model = bytes.and_then(|bytes| Model::read(&bytes).ok());
            Arc::new(Shape::of(path, model.as_ref()))
        };
        Arc::clone(self.0.entry(Arc::clone(path)).or_insert_with(read))
    }
}

impl Shape {
    fn of(path: &str, model: Option<&Model>) -> Self {
        let parts = model
            .into_iter()
            .flat_map(|model| &model.parts)
            .map(|part| {
                let corner = |number: u16| {
                    let place = part.positions.get(usize::from(number))?;
                    let place = to_bevy(part.transform.point(*place));
                    place.is_finite().then_some(place)
                };
                let triangles = part.triangles.iter();
                let triangles =
                    triangles.filter_map(|[a, b, c]| Some([corner(*a)?, corner(*b)?, corner(*c)?]));
                Part {
                    triangles: triangles.collect(),
                    is_unlit: part.unlit,
                }
            });
        let parts: Vec<_> = parts.collect();
        let all = || {
            parts
                .iter()
                .flat_map(|part| part.triangles.iter().flatten())
        };
        let low = all().copied().fold(Vec3::INFINITY, Vec3::min);
        let high = all().copied().fold(Vec3::NEG_INFINITY, Vec3::max);
        Self {
            path: path.to_owned(),
            corners: [low, high],
            parts,
        }
    }
}

/// A thing that stands there.
struct Solid {
    id: FormId,
    place: Vec3,
    turn: Quat,
    size: f32,
    shape: Arc<Shape>,
}

/// What a ray meets.
#[derive(Debug, Clone)]
pub struct Hit {
    /// In metres.
    pub far: f32,
    /// The thing, or nothing for the land.
    pub thing: Option<FormId>,
    /// Which part of its model, and whether that gives light of its own.
    pub part: usize,
    pub is_unlit: bool,
    pub shape: Option<Arc<Shape>>,
}

/// Everything around a place that a ray can meet.
pub struct Scenery<'a> {
    solids: Vec<Solid>,
    lands: &'a Lands,
    space: Space,
    reach: f32,
}

impl<'a> Scenery<'a> {
    pub fn around(
        forms: Forms<'_>,
        files: &AssetSource,
        shapes: &mut Shapes,
        lands: &'a Lands,
        space: Space,
        middle: Vec3,
        reach: f32,
    ) -> Self {
        let mut solids = Vec::new();
        for (id, one) in all(forms) {
            let place = to_bevy(one.position.xyz());
            // The pivot of something large can be far away from its nearest wall.
            let is_near = place.distance(middle) < reach * 1.5;
            if one.space != Some(space) || !is_near || !is_on(forms, one) {
                continue;
            }
            let row = ReferenceRow::row(id, &one.position, forms);
            let Some(model) = row.model else { continue };
            solids.push(Solid {
                id,
                place,
                turn: turn_to_bevy(row.turn.radians()),
                size: row.size.times().max(0.001),
                shape: shapes.get(files, &model),
            });
        }
        Self {
            solids,
            lands,
            space,
            reach,
        }
    }

    /// The first thing in this direction, or the land. What gives light of its own is not in the way.
    pub fn first(&self, eye: Vec3, way: Vec3) -> Option<Hit> {
        let hits = self.things(eye, way).filter(|hit| !hit.is_unlit);
        let hits = hits.chain(self.land(eye, way));
        hits.min_by(|one, other| one.far.total_cmp(&other.far))
    }

    /// Everything in this direction, the nearest first.
    pub fn everything(&self, eye: Vec3, way: Vec3) -> Vec<Hit> {
        let mut hits: Vec<_> = self.things(eye, way).chain(self.land(eye, way)).collect();
        hits.sort_by(|one, other| one.far.total_cmp(&other.far));
        hits
    }

    fn things(&self, eye: Vec3, way: Vec3) -> impl Iterator<Item = Hit> {
        self.solids.iter().flat_map(move |solid| {
            let back = solid.turn.inverse();
            let from = back * (eye - solid.place) / solid.size;
            let way = back * way;
            let reach = self.reach / solid.size;
            let is_met = meets(solid.shape.corners, from, way, reach);
            let parts = is_met.then(|| solid.shape.parts.iter().enumerate());
            let parts = parts.into_iter().flatten();
            parts.filter_map(move |(number, part)| {
                let hits = part.triangles.iter();
                let hits = hits.filter_map(|corners| hit(corners, from, way));
                let far = hits.fold(f32::INFINITY, f32::min) * solid.size;
                (far < self.reach).then(|| Hit {
                    far,
                    thing: Some(solid.id),
                    part: number,
                    is_unlit: part.is_unlit,
                    shape: Some(Arc::clone(&solid.shape)),
                })
            })
        })
    }

    /// Where the ray goes into the land. It is looked at each half metre, and between two of these the land is a plane.
    fn land(&self, eye: Vec3, way: Vec3) -> Option<Hit> {
        const APART: f32 = 0.5;
        // How far above the land the ray was at the last place.
        let mut last: Option<f32> = None;
        let mut far = 0.0;
        while far < self.reach {
            let place = eye + way * far;
            let [x, y, _] = to_plugin(place);
            let height = self.lands.height(self.space, [x, y]);
            let above = height.map(|height| place.y - to_bevy([x, y, height]).y);
            if let Some(above) = above.filter(|above| *above < 0.0) {
                let back = last.map_or(0.0, |last| APART * above / (above - last));
                return Some(Hit {
                    far: far - back,
                    thing: None,
                    part: 0,
                    is_unlit: false,
                    shape: None,
                });
            }
            last = above;
            far += APART;
        }
        None
    }
}

/// Whether a ray goes through a box before this distance.
fn meets([low, high]: [Vec3; 2], from: Vec3, way: Vec3, reach: f32) -> bool {
    if low.x > high.x {
        return false;
    }
    let (one, other) = ((low - from) / way, (high - from) / way);
    let (near, far) = (one.min(other).max_element(), one.max(other).min_element());
    // Along a side the numbers are none, and then the box counts as met.
    !(near > far || far < 0.0 || near > reach)
}

/// How far away a ray meets a triangle, from either side.
fn hit([a, b, c]: &[Vec3; 3], from: Vec3, way: Vec3) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let across = way.cross(ac);
    let whole = ab.dot(across);
    if whole.abs() < 1e-9 {
        return None;
    }
    let to = from - a;
    let first = to.dot(across) / whole;
    let up = to.cross(ab);
    let second = way.dot(up) / whole;
    let far = ac.dot(up) / whole;
    let is_in = first >= 0.0 && second >= 0.0 && first + second <= 1.0;
    (is_in && far > 1e-4).then_some(far)
}

/// The land of the whole game.
pub struct Lands(HashMap<(Space, [i32; 2]), Arc<Ground>>);

impl Lands {
    pub fn of(forms: Forms<'_>) -> Self {
        let rows = cells(forms).into_iter();
        let lands = rows.filter_map(|(_, row)| Some(((row.space, row.grid?), row.land?.ground)));
        Self(lands.collect())
    }

    /// The height at an X and a Y, all in the unit of a plugin.
    pub fn height(&self, space: Space, [x, y]: [f32; 2]) -> Option<f32> {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a worldspace has some hundred cells"
        )]
        let grid = [x, y].map(|way| (way / CELL).floor() as i32);
        let ground = self.0.get(&(space, grid))?;
        let steps = [x, y].map(|way| way.rem_euclid(CELL) / STEP);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 32"
        )]
        let [east, north] = steps.map(|steps| (steps as usize).min(31));
        let [part_x, part_y] = steps.map(f32::fract);
        let at = |x: usize, y: usize| ground.height(east + x, north + y);
        let south = at(0, 0) + (at(1, 0) - at(0, 0)) * part_x;
        let north = at(0, 1) + (at(1, 1) - at(0, 1)) * part_x;
        Some(south + (north - south) * part_y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_meets_a_box_and_a_triangle_where_they_are() {
        let corners = [Vec3::new(-1.0, 0.0, -6.0), Vec3::new(1.0, 2.0, -4.0)];
        let eye = Vec3::Y;
        assert!(meets(corners, eye, Vec3::NEG_Z, 10.0));
        assert!(!meets(corners, eye, Vec3::NEG_Z, 3.0));
        assert!(!meets(corners, eye, Vec3::Z, 10.0));
        assert!(!meets(corners, eye, Vec3::X, 10.0));
        let none = [Vec3::INFINITY, Vec3::NEG_INFINITY];
        assert!(!meets(none, eye, Vec3::NEG_Z, 10.0));

        let triangle = [
            Vec3::new(-1.0, 0.0, -5.0),
            Vec3::new(1.0, 0.0, -5.0),
            Vec3::new(0.0, 2.0, -5.0),
        ];
        assert_eq!(hit(&triangle, eye, Vec3::NEG_Z), Some(5.0));
        assert_eq!(hit(&triangle, eye, Vec3::Z), None);
        assert_eq!(hit(&triangle, eye + Vec3::Y * 1.5, Vec3::NEG_Z), None);
        assert_eq!(hit(&triangle, eye, Vec3::X), None);
    }
}
