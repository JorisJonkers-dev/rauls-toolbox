// SPDX-License-Identifier: GPL-3.0-only

//! The far land around the landing: mountains, some towers for water, and a thin wood before them.
//!
//! In a game `nvengine-places` finds the files of the far land and chooses the blocks that belong in the picture. Here code
//! makes the blocks, and the same rule chooses them, so an option does in the preview what it does in a game.

use std::collections::BTreeMap;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::image::Image;
use bevy::math::{Quat, Rect, Vec2, Vec3};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use nvdata_lod::names::BlockId;
use nvengine_assets::{Look, Material, Part};
use nvengine_places::far::choose::{Blocks, Cells, FarKind, Reach, View};
use nvengine_places::far::settings;
use nvengine_render::place::{FarBlockState, FarId, Place, TreeState, TreesState};
use nvengine_settings::{SettingKey, Settings};
use nvengine_world::axes::to_bevy;

use super::paint::{Tone, between, chance, texture};
use super::shape::Shape;
use super::{CELL, CELLS, file, height, model, plants, shade, smooth};

/// The picture with the colours of all this land. It lies on it once.
pub const COLOURS: &str = "far";

/// The land goes on for so many cells from the middle, in each direction.
const AROUND: i32 = 32;
/// The squares along a side of a block. A coarse block has as many as a fine one, so its land has fewer places of their own.
const SQUARES: u16 = 16;
/// How many cells a block of trees and one of towers has along a side.
const WOOD: u32 = 8;
const TOWERS: u32 = 4;
/// So many trees and towers are tried in a block. Those that would stand on the near ground are left out.
const TREES_IN_A_BLOCK: i32 = 70;
const TOWERS_IN_A_BLOCK: i32 = 2;

/// The blocks, and what stands in them.
#[derive(Debug, Default)]
pub struct Far {
    blocks: Blocks,
    /// Every tree with its cell.
    trees: Vec<([i32; 2], TreeState)>,
    /// From where and how far it was shown.
    shown: Option<View>,
}

/// The south-west corner of a cell in metres: east and south.
fn corner([east, north]: [i32; 2]) -> Vec2 {
    #[allow(clippy::cast_precision_loss, reason = "there are few cells")]
    let [x, y] = [east, north].map(|cell| cell as f32 * CELL);
    let place = to_bevy([x, y, 0.0]);
    Vec2::new(place.x, place.z)
}

/// The south-west and the north-east corner of a block.
fn corners(id: BlockId) -> [Vec2; 2] {
    let side = i32::try_from(id.level).unwrap_or(1);
    [corner([id.x, id.y]), corner([id.x + side, id.y + side])]
}

/// All blocks of a level.
fn grid(level: u32) -> impl Iterator<Item = BlockId> {
    let step = usize::try_from(level).unwrap_or(1);
    let along = move || (-AROUND..AROUND).step_by(step);
    along().flat_map(move |x| along().map(move |y| BlockId { level, x, y }))
}

/// The name of the model of a block.
fn name(kind: &str, id: BlockId) -> String {
    format!("far-{kind}-{}-{}-{}", id.level, id.x, id.y)
}

/// How high the far land is. It is the near ground where there is some, and behind that come mountains with ridges, which a
/// coarse block rounds off. They are low in the west, where the sun goes down.
fn up(x: f32, z: f32) -> f32 {
    let far = x.abs().max(z.abs());
    if far < 490.0 {
        return height(x, z);
    }
    let west = smooth(-0.2, 0.6, -x / x.hypot(z));
    let slow = 0.6 + 0.4 * (x * 0.0052 + (z * 0.0037).sin() * 1.6).sin() * (z * 0.0061).cos();
    // The way to the next ridge, from 0 to 1 and back.
    let ridge = |along: f32, long: f32| ((along / long).fract().abs() * 2.0 - 1.0).abs();
    let ridges = ridge(x + z * 0.4 + 900.0, 190.0) * 0.6 + ridge(z - x * 0.7 + 1700.0, 130.0) * 0.4;
    let mountains = smooth(490.0, 1300.0, far) * (150.0 * slow + 75.0 * ridges);
    height(x, z) + mountains * (1.0 - 0.8 * west)
}

/// Where the land faces.
fn faces(x: f32, z: f32) -> Vec3 {
    let step = 3.0;
    let east = up(x + step, z) - up(x - step, z);
    let south = up(x, z + step) - up(x, z - step);
    Vec3::new(-east, 2.0 * step, -south).normalize()
}

/// The colours of the land from above, with the north at the top: sand, and rock where it is steep.
pub fn picture() -> Image {
    const SAND: Tone = [0.70, 0.58, 0.43];
    const ROCK: Tone = [0.60, 0.44, 0.32];
    let [low, high] = [corner([-AROUND; 2]), corner([AROUND; 2])];
    texture(true, |[u, v]| {
        let (x, z) = (low.x + (high.x - low.x) * u, high.y + (low.y - high.y) * v);
        let steep = 1.0 - faces(x, z).y;
        let tone = between(SAND, ROCK, steep * 9.0);
        let shade = shade(x, z).map(|part| f32::from(part) / 255.0);
        let [r, g, b] = std::array::from_fn(|part| tone[part] * shade[part]);
        [r, g, b, 1.0]
    })
}

/// The land of a block.
fn land(id: BlockId) -> Mesh {
    let [from, to] = corners(id);
    let [low, high] = [corner([-AROUND; 2]), corner([AROUND; 2])];
    let along = 0..=SQUARES;
    let places = along.clone().flat_map(|y| {
        along
            .clone()
            .map(move |x| Vec2::new(f32::from(x), f32::from(y)))
    });
    let places: Vec<Vec2> = places
        .map(|at| from + (to - from) * at / f32::from(SQUARES))
        .collect();
    let on = |at: &Vec2| Vec3::new(at.x, up(at.x, at.y), at.y).to_array();
    let uv = |at: &Vec2| {
        [
            (at.x - low.x) / (high.x - low.x),
            (at.y - high.y) / (low.y - high.y),
        ]
    };
    let row = u32::from(SQUARES) + 1;
    let squares = (0..row - 1).flat_map(|y| (0..row - 1).map(move |x| y * row + x));
    // The rows go to the north, so this is against the clock as seen from above.
    let triangles =
        squares.flat_map(|one| [one, one + 1, one + row, one + 1, one + row + 1, one + row]);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        places.iter().map(on).collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        places
            .iter()
            .map(|at| faces(at.x, at.y).to_array())
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        places.iter().map(uv).collect::<Vec<_>>(),
    )
    .with_inserted_indices(Indices::U32(triangles.collect()))
}

/// So many places in a block, but none on the near ground.
fn scattered(id: BlockId, count: i32, seed: u32) -> impl Iterator<Item = Vec2> {
    let [from, to] = corners(id);
    let edge = corner([CELLS, 0]).x;
    let place = move |number: i32| {
        let part = |seed: u32| chance(id.x * 256 + number, id.y, seed);
        from + (to - from) * Vec2::new(part(seed), part(seed + 1))
    };
    let places = (0..count).map(place);
    places.filter(move |at| at.abs().max_element() > edge + 10.0)
}

/// The towers of a block. They are seen from very far.
fn towers(id: BlockId) -> Option<Shape> {
    let mut shape = Shape::default();
    let mut count = 0;
    for at in scattered(id, TOWERS_IN_A_BLOCK, 401) {
        count += 1;
        let foot = Vec3::new(at.x, up(at.x, at.y) - 3.0, at.y);
        let tank = Vec3::new(17.0, 13.0, 17.0);
        shape.post(foot, 38.0, [3.6, 2.8]);
        shape.block(foot + Vec3::Y * 42.0, tank, Quat::IDENTITY, 0.2);
    }
    (count > 0).then_some(shape)
}

impl Far {
    /// Makes it, and gives `put` the parts of each model with its name.
    pub fn make(
        meshes: &mut Assets<Mesh>,
        known: &BTreeMap<&str, Handle<Image>>,
        mut put: impl FnMut(&str, Part),
    ) -> Self {
        let mut part = |mesh: Mesh, texture: &str| Part {
            mesh: meshes.add(mesh),
            colour: known.get(texture).cloned(),
            look: Look::default(),
            material: Material::default(),
        };
        let mut far = Self::default();
        far.blocks.corner = [-AROUND; 2];
        let files = &mut far.blocks.files;
        for id in [4, 8, 16, 32].into_iter().flat_map(grid) {
            put(&name("land", id), part(land(id), COLOURS));
            files.land.insert(id);
        }
        for (id, shape) in grid(TOWERS).filter_map(|id| Some((id, towers(id)?))) {
            put(&name("things", id), part(shape.mesh(), "wall"));
            files.things.insert(id);
        }
        for id in grid(WOOD) {
            files.trees.insert(id);
            far.trees
                .extend(scattered(id, TREES_IN_A_BLOCK, 411).map(|at| {
                    #[allow(clippy::cast_possible_truncation, reason = "there are few cells")]
                    let cell = |along: f32| (along / corner([1, 0]).x).floor() as i32;
                    let tree = TreeState {
                        place: Vec3::new(at.x, up(at.x, at.y) - 0.3, at.y),
                        size: Vec2::new(12.0, 14.0),
                        part: Rect::new(0.0, 0.0, 1.0, 1.0),
                    };
                    ([cell(at.x), cell(-at.y)], tree)
                }));
        }
        far
    }

    /// Shows what the player chose around these near cells, of which the first and the last one are given.
    pub fn show(&mut self, settings: &Settings, middle: [i32; 2], around: u32, place: &mut Place) {
        let cells = |key: SettingKey<i64>| u32::try_from(settings.get(key)).unwrap_or(0);
        let around = i32::try_from(around).unwrap_or(CELLS);
        let near = Cells {
            // Behind the last cell of the near ground there is none, however many cells the player wants.
            first: middle.map(|cell| (cell - around).max(-CELLS)),
            last: middle.map(|cell| (cell + around).min(CELLS - 1)),
        };
        let end = near.last.map(|cell| cell + 1);
        // Whoever frames the near cells of a game has just said that there are none.
        place.near = Some(Rect::from_corners(corner(near.first), corner(end)));
        let view = View {
            middle,
            near: Some(near),
            reach: Reach {
                land: cells(settings::LAND),
                things: cells(settings::THINGS),
                trees: cells(settings::TREES),
            },
        };
        if self.shown == Some(view) {
            return;
        }
        self.hide(place);
        for chosen in view.choose(&self.blocks) {
            let id = FarId {
                side: u8::try_from(chosen.id.level).unwrap_or(u8::MAX),
                grid: [chosen.id.x, chosen.id.y],
            };
            let block = |kind: &str| FarBlockState {
                model: model(&name(kind, chosen.id)),
                place: Vec3::ZERO,
                pictures: None,
            };
            match chosen.kind {
                FarKind::Land => {
                    place.far_land.insert(id, block("land"));
                }
                FarKind::Things | FarKind::HighThings => {
                    place.far_things.insert(id, block("things"));
                }
                FarKind::Trees => {
                    place.far_trees.insert(id, self.wood(chosen.id));
                }
            }
        }
        self.shown = Some(view);
    }

    /// The trees of a block. None of them stands on the near ground.
    fn wood(&self, id: BlockId) -> TreesState {
        let cells = Cells::of(id);
        let trees = self.trees.iter().filter(|(cell, _)| cells.contains(*cell));
        let trees: Vec<TreeState> = trees.map(|(_, tree)| *tree).collect();
        TreesState {
            picture: file(plants::LEAVES).into(),
            bright: 1.0,
            trees: trees.into(),
        }
    }

    /// Takes away what [`Far::show`] put there, and nothing else: a game that just began has blocks of its own.
    pub fn hide(&mut self, place: &mut Place) {
        let Some(shown) = self.shown.take() else {
            return;
        };
        for chosen in shown.choose(&self.blocks) {
            let own = |kind: &str| model(&name(kind, chosen.id));
            let [land, things, leaves] = [own("land"), own("things"), file(plants::LEAVES).into()];
            place.far_land.retain(|_, block| block.model != land);
            place.far_things.retain(|_, block| block.model != things);
            place.far_trees.retain(|_, trees| trees.picture != leaves);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_far_land_goes_on_where_the_near_ground_ends() {
        let edge = corner([CELLS, 0]).x;
        for along in [-300.0, 0.0, 420.0] {
            for [x, z] in [[edge, along], [-edge, along], [along, edge], [along, -edge]] {
                assert_eq!(up(x, z).to_bits(), height(x, z).to_bits(), "{x} {z}");
            }
        }
        assert!(up(1500.0, -200.0) > 60.0, "there are mountains in the east");
        assert!(up(-1500.0, 40.0) < 60.0, "the sun goes down over low ones");
    }

    #[test]
    fn nothing_far_stands_on_the_near_ground() {
        let ids = grid(WOOD).chain(grid(TOWERS));
        let places: Vec<Vec2> = ids.flat_map(|id| scattered(id, 40, 1)).collect();
        assert!(places.len() > 300, "{}", places.len());
        let edge = corner([CELLS, 0]).x;
        assert!(places.iter().all(|at| at.abs().max_element() > edge));
    }

    #[test]
    fn the_land_of_a_block_faces_up_and_ends_at_its_sides() {
        let id = BlockId {
            level: 8,
            x: -16,
            y: 8,
        };
        let mesh = land(id);
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let places = places.as_float3().unwrap();
        let [from, to] = corners(id);
        let ends = [places[0], places[places.len() - 1]];
        assert_eq!(
            ends.map(|at| [at[0], at[2]]),
            [from, to].map(|at| at.to_array())
        );
        let Some(Indices::U32(corners)) = mesh.indices() else {
            panic!("it has corners");
        };
        for one in corners.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|at| Vec3::from_array(places[one[at] as usize]));
            assert!((b - a).cross(c - a).y > 0.0);
        }
    }
}
