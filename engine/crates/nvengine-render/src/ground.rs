// SPDX-License-Identifier: GPL-3.0-only

//! The ground of a frame.

use bevy::ecs::resource::Resource;
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_world::axes::{direction_to_bevy, to_bevy};
pub use nvsim_world::forms::land_texture::{LandDirections, LandTexture};
use nvsim_world::rows::cell::LandRow;
use nvsim_world::{Ground, Quarter};

use crate::digest::{Digest, Digester};

/// The cell whose ground it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellId(pub FormId);

impl Digest for CellId {
    fn digest(&self, step: f32, to: &mut dyn Digester) {
        self.0.digest(step, to);
    }
}

/// The texture for ground of which no plugin says with what it is covered. It is that which the settings files of a game name:
/// `[hypothesis]`, claim C21 of `specs/records/cell-world-land.md`. Whoever starts a game puts it in before the first frame.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
// state: presentation
pub struct DefaultGround(pub Option<LandTexture>);

/// The ground of one cell: a grid of points, and what each quarter of it is covered with.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundState {
    /// Every point of the grid, row by row. The rows run from the south and the points of a row from
    /// the west. The places are those of the world and not of the cell, so two neighbours have the
    /// points on their border at the very same place, and there is no gap between them.
    pub points: Vec<GroundPoint>,
    /// The quarters: south-west, south-east, north-west and north-east.
    pub quarters: [QuarterState; 4],
}

/// One point of the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundPoint {
    /// Where it is, with the axes and the unit of `nvengine_world::axes`.
    pub place: Vec3,
    /// Where the ground faces there. Its length is 1.
    pub normal: Vec3,
    /// By what the textures are multiplied there: red, green and blue, stored like the colours of a
    /// texture. That they are stored so is a `[hypothesis]`.
    pub colour: [u8; 3],
}

/// What a quarter is covered with.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QuarterState {
    /// The texture that covers all of it. Without one, which is so when there is no [`DefaultGround`] either, the quarter
    /// has a plain colour that the backend chooses.
    pub base: Option<LandTexture>,
    /// The textures on it, each on top of those before it.
    pub layers: Vec<LayerState>,
}

/// A texture that covers a part of a quarter.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerState {
    /// The texture. Without one it is the plain colour here too.
    pub texture: Option<LandTexture>,
    /// How much it covers of what is below it at each point, from 0 to 255:
    /// [`GroundState::QUARTER_SIDE`] rows from the south, each from the west.
    pub opacity: Box<[u8]>,
}

impl GroundState {
    /// The points along one side.
    pub const SIDE: usize = Ground::SIDE;
    /// The points along one side of a quarter. Quarters that touch share theirs.
    pub const QUARTER_SIDE: usize = Ground::QUARTER_SIDE;

    /// The ground at this place on the grid of a worldspace. What names no texture, or one without a file, has the default
    /// one.
    #[must_use]
    pub fn new(grid: [i32; 2], land: &LandRow, default: &DefaultGround) -> Self {
        let ground = &land.ground;
        let points = (0..Self::SIDE).flat_map(|y| (0..Self::SIDE).map(move |x| (x, y)));
        let points = points.map(|(x, y)| GroundPoint {
            place: place(grid, ground, [x, y]),
            normal: ground
                .normal(x, y)
                .map_or_else(|| slope(ground, [x, y]), direction_to_bevy),
            colour: ground.colour(x, y),
        });
        let files = |texture: Option<FormId>| {
            let files = texture.and_then(|id| land.files(id));
            files.or(default.0.as_ref()).cloned()
        };
        let quarter = |quarter: &Quarter| QuarterState {
            base: files(quarter.base),
            layers: quarter
                .layers
                .iter()
                .map(|layer| LayerState {
                    texture: files(layer.texture),
                    opacity: layer.opacity.clone(),
                })
                .collect(),
        };
        Self {
            points: points.collect(),
            quarters: ground.quarters().each_ref().map(quarter),
        }
    }

    /// The points of a quarter, row by row like [`GroundState::points`], each with its place in the
    /// quarter, counted from the west and from the south.
    ///
    /// # Panics
    ///
    /// Panics when there is no such quarter.
    pub fn quarter(&self, quarter: usize) -> impl Iterator<Item = ([usize; 2], &GroundPoint)> {
        assert!(quarter < 4, "a cell has four quarters");
        let last = Self::QUARTER_SIDE - 1;
        let (west, south) = (quarter % 2 * last, quarter / 2 * last);
        let places =
            (0..Self::QUARTER_SIDE).flat_map(|y| (0..Self::QUARTER_SIDE).map(move |x| [x, y]));
        places.map(move |[x, y]| {
            let point = &self.points[(south + y) * Self::SIDE + west + x];
            ([x, y], point)
        })
    }

    /// The triangles of a quarter: three numbers of its points for each, against the clock when they
    /// are seen from above.
    ///
    /// Each square between four points is cut in two, and which way it is cut changes from one to the
    /// next, so that no slope has a direction of its own. The game cuts them in some way too; which one
    /// is open.
    #[must_use]
    pub fn triangles() -> Vec<[u16; 3]> {
        const SIDE: u16 = 17;
        const _: () = assert!(SIDE as usize == GroundState::QUARTER_SIDE);
        let squares = (0..SIDE - 1).flat_map(|y| (0..SIDE - 1).map(move |x| (x, y)));
        let cut = |(x, y): (u16, u16)| {
            let west = y * SIDE + x;
            let [south_west, south_east] = [west, west + 1];
            let [north_west, north_east] = [west + SIDE, west + SIDE + 1];
            if (x + y).is_multiple_of(2) {
                [
                    [south_west, south_east, north_east],
                    [south_west, north_east, north_west],
                ]
            } else {
                [
                    [south_west, south_east, north_west],
                    [south_east, north_east, north_west],
                ]
            }
        };
        squares.flat_map(cut).collect()
    }
}

/// Where a point is. It is counted from the zero of the world, in whole steps, so that the same point
/// of two cells is the same number.
fn place(grid: [i32; 2], ground: &Ground, point: [usize; 2]) -> Vec3 {
    const SQUARES: f64 = 32.0;
    let along = |axis: usize| {
        let point = u8::try_from(point[axis]).expect("a cell has 33 points along a side");
        let steps = f64::from(grid[axis]) * SQUARES + f64::from(point);
        #[allow(clippy::cast_possible_truncation, reason = "both cells round it alike")]
        let steps = steps as f32;
        steps * Ground::STEP
    };
    to_bevy([along(0), along(1), ground.height(point[0], point[1])])
}

/// Where the ground faces, from the heights around a point. That is for a land that states no normals.
/// At the border of a cell only one side is known, so there the light can have an edge.
fn slope(ground: &Ground, [x, y]: [usize; 2]) -> Vec3 {
    let last = Ground::SIDE - 1;
    let [west, east] = [x.saturating_sub(1), (x + 1).min(last)];
    let [south, north] = [y.saturating_sub(1), (y + 1).min(last)];
    let rise = |from: f32, to: f32, steps: usize| {
        let steps = if steps == 2 { 2.0 } else { 1.0 };
        (to - from) / (steps * Ground::STEP)
    };
    let to_east = rise(ground.height(west, y), ground.height(east, y), east - west);
    let to_north = rise(
        ground.height(x, south),
        ground.height(x, north),
        north - south,
    );
    direction_to_bevy([-to_east, -to_north, 1.0]).normalize()
}
