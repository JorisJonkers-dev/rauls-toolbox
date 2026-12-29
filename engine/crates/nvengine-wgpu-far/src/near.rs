// SPDX-License-Identifier: GPL-3.0-only

//! Where the near ground is drawn, as a map that the shader of the far land reads.
//!
//! A cell of the near ground is in the scene as soon as it is near, but the backend draws it only when its pictures are there.
//! Until then the far land stays in its place. So one of the two is seen everywhere, and never both.
//!
//! The map has a field for each quarter of a cell, because each quarter has pictures of its own.

use std::collections::BTreeMap;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{ParamSet, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::image::Image;
use bevy::math::{Vec2, Vec3Swizzles};
use bevy::render::storage::ShaderBuffer;
use nvengine_assets::{AssetLoader, TextureKind};
use nvengine_render::{CellId, GroundState, LandTexture, OnTheCard, QuarterState, Scene};

/// The fields of the map along one side, as in `look.wesl`. The largest `world.cells-around` needs 70.
const SIDE: usize = 96;
/// The words of 32 fields that one row has.
const WORDS: usize = SIDE / 32;
/// How many textures the backend puts on top of the first one of a quarter. It asks for no others, so nothing waits for them.
const LAYERS: usize = 8;

/// The near ground, and which of it is drawn.
#[derive(Resource, Debug)]
// state: presentation
pub struct NearGround {
    cells: BTreeMap<CellId, Cell>,
    /// Whether a quarter still waits for its pictures.
    waits: bool,
    map: Map,
    pub(crate) buffer: Handle<ShaderBuffer>,
}

#[derive(Debug)]
struct Cell {
    /// Its corners in the south-west and in the north-east.
    corners: [Vec2; 2],
    /// The pictures of its quarters that are not there yet.
    waits: [Vec<Handle<Image>>; 4],
}

/// The map as the shader has it: where its north-west corner is, how many fields a metre has, and a bit for each field.
#[derive(Debug, Clone, PartialEq)]
struct Map {
    corner: Vec2,
    fields: f32,
    rows: [[u32; WORDS]; SIDE],
}

impl FromWorld for NearGround {
    fn from_world(world: &mut World) -> Self {
        let map = Map::of(std::iter::empty());
        let buffer = map.buffer();
        Self {
            cells: BTreeMap::new(),
            waits: false,
            map,
            buffer: world.resource_mut::<Assets<ShaderBuffer>>().add(buffer),
        }
    }
}

impl NearGround {
    /// How many quarters in the scene are not drawn yet.
    #[must_use]
    pub fn waiting(&self) -> usize {
        let quarters = self.cells.values().flat_map(|cell| &cell.waits);
        quarters.filter(|waits| !waits.is_empty()).count()
    }
}

impl Cell {
    fn new(state: &GroundState, images: &mut AssetLoader<'_, Image>) -> Option<Self> {
        let corners = [state.points.first()?, state.points.last()?];
        Some(Self {
            corners: corners.map(|point| point.place.xz()),
            waits: state.quarters.each_ref().map(|quarter| {
                let textures = textures(quarter).flat_map(|texture| {
                    let directions = texture.directions.as_ref();
                    let directions = directions.map(|way| (&way.file, TextureKind::Values));
                    [Some((&texture.colours, TextureKind::Colour)), directions]
                });
                // The backend asks for the same ones, so no file is read for this.
                let textures = textures.flatten();
                textures
                    .map(|(path, kind)| images.load(path, kind))
                    .collect()
            }),
        })
    }

    /// The middles of the quarters that are drawn.
    fn drawn(&self) -> impl Iterator<Item = Vec2> {
        let [from, to] = self.corners;
        // South-west, south-east, north-west and north-east.
        let quarters = self.waits.iter().zip(0_u8..);
        let drawn = quarters.filter(|(waits, _)| waits.is_empty());
        drawn.map(move |(_, quarter)| {
            let share = |far: bool| if far { 0.75 } else { 0.25 };
            from + (to - from) * Vec2::new(share(quarter % 2 == 1), share(quarter >= 2))
        })
    }
}

fn textures(quarter: &QuarterState) -> impl Iterator<Item = &LandTexture> {
    let layers = quarter.layers.iter().take(LAYERS);
    let layers = layers.filter_map(|layer| layer.texture.as_ref());
    quarter.base.iter().chain(layers)
}

impl Map {
    fn of<'a>(cells: impl Iterator<Item = &'a Cell> + Clone) -> Self {
        let corners = cells.clone().flat_map(|cell| cell.corners);
        let corner = corners.reduce(Vec2::min).unwrap_or_default();
        let side = cells
            .clone()
            .map(|cell| (cell.corners[1] - cell.corners[0]).x);
        let mut map = Self {
            corner,
            fields: side.reduce(f32::max).map_or(0.0, |side| 2.0 / side),
            rows: [[0; WORDS]; SIDE],
        };
        for middle in cells.flat_map(Cell::drawn) {
            let field = (middle - map.corner) * map.fields;
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a field has a small number"
            )]
            #[allow(clippy::cast_sign_loss, reason = "no quarter is before the corner")]
            let [across, down] = [field.x as usize, field.y as usize];
            if let Some(word) = map
                .rows
                .get_mut(down)
                .and_then(|row| row.get_mut(across / 32))
            {
                *word |= 1 << (across % 32);
            }
        }
        map
    }

    fn buffer(&self) -> ShaderBuffer {
        let head = [self.corner.x, self.corner.y, self.fields, 0.0].map(f32::to_bits);
        let rows = self.rows.iter().flatten().copied();
        let words: Vec<u32> = head.into_iter().chain(rows).collect();
        ShaderBuffer::new(words, RenderAssetUsages::default())
    }
}

/// Follows the ground of the scene, and draws the map again when another quarter is drawn.
pub fn follow(
    scene: Res<'_, Scene>,
    mut near: ResMut<'_, NearGround>,
    mut images: ParamSet<'_, '_, (AssetLoader<'_, Image>, Res<'_, Assets<Image>>)>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut card: ResMut<'_, OnTheCard>,
) {
    let ground = &scene.frame().ground;
    let changed = ground.changed().len() > 0;
    if !changed && !near.waits {
        return;
    }
    for id in ground.changed() {
        near.cells.remove(&id);
        let cell = ground.current(id);
        if let Some(cell) = cell.and_then(|state| Cell::new(state, &mut images.p0())) {
            near.cells.insert(id, cell);
        }
    }
    let NearGround {
        cells,
        waits,
        map,
        buffer,
    } = &mut *near;
    *waits = false;
    let there = images.p1();
    for quarter in cells.values_mut().flat_map(|cell| &mut cell.waits) {
        // The card has to have a picture too: until then the backend draws nothing of the quarter, and the far land stays.
        quarter.retain(|picture| !there.contains(picture) && card.has(picture));
        *waits |= !quarter.is_empty();
    }
    let now = Map::of(cells.values());
    if now != *map {
        // It has the same size as before, so the buffer on the card stays the same one, as that of the seam does.
        let done = buffers.insert(&*buffer, now.buffer());
        done.expect("the buffer is there for as long as this");
        *map = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cell of 60 metres whose south-west corner is there: east and south, as so many cells.
    fn cell(east: f32, south: f32, waits: [bool; 4]) -> Cell {
        let from = Vec2::new(east, south) * 60.0;
        Cell {
            corners: [from, from + Vec2::new(60.0, -60.0)],
            waits: waits.map(|waits| vec![Handle::default(); usize::from(waits)]),
        }
    }

    fn drawn(map: &Map, place: [f32; 2]) -> bool {
        let field = (Vec2::from(place) - map.corner) * map.fields;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the places of these tests are on the map"
        )]
        let [across, down] = field.to_array().map(|field| field as usize);
        map.rows[down][across / 32] >> (across % 32) & 1 == 1
    }

    #[test]
    fn the_map_has_the_quarters_whose_pictures_are_there() {
        // The one in the north has no pictures in its south-east yet.
        let cells = [
            cell(-1.0, 0.0, [false; 4]),
            cell(-1.0, -1.0, [false, true, false, false]),
        ];
        let map = Map::of(cells.iter());
        assert_eq!(map.corner, Vec2::new(-60.0, -120.0));
        let bits = map.rows.iter().flatten().map(|word| word.count_ones());
        assert_eq!(bits.sum::<u32>(), 7);
        assert!(drawn(&map, [-59.0, -1.0]) && drawn(&map, [-1.0, -59.0]));
        assert!(drawn(&map, [-59.0, -61.0]) && drawn(&map, [-1.0, -119.0]));
        assert!(!drawn(&map, [-1.0, -61.0]));
    }

    #[test]
    fn the_largest_square_fits() {
        let along = |n: u8| f32::from(n);
        let cells: Vec<_> = (0..35)
            .flat_map(|x| (0..35).map(move |y| cell(along(x), along(y), [false; 4])))
            .collect();
        let map = Map::of(cells.iter());
        let bits = map.rows.iter().flatten().map(|word| word.count_ones());
        assert_eq!(bits.sum::<u32>(), 4 * 35 * 35);
    }

    #[test]
    fn without_ground_the_far_land_is_whole() {
        let map = Map::of(std::iter::empty());
        assert_eq!(map.rows, [[0; WORDS]; SIDE]);
    }
}
