// SPDX-License-Identifier: GPL-3.0-only

//! [`Ground`]: the surface of a cell.

use std::sync::Arc;

use nvdata_land::heights::{CellHeights, SIDE};
use nvdata_land::layers::{AlphaLayer, VertexGrid};
use nvdata_resolve::FormId;

/// The surface of one cell: a grid of [`Ground::SIDE`] by [`Ground::SIDE`] points and what they are covered with. Rows
/// run from the south, and the points of a row from the west.
///
/// The numbers are those of the plugin, in its axes and its unit. What each of them means is in
/// `specs/records/cell-world-land.md`; what that page says of Oblivion only is a `[hypothesis]` here (claim C27).
#[derive(Debug, Clone, PartialEq)]
pub struct Ground {
    heights: Arc<CellHeights>,
    normals: Option<VertexGrid>,
    colours: Option<VertexGrid>,
    quarters: [Quarter; 4],
}

/// What covers one quarter of a cell.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Quarter {
    /// The land texture that covers all of it. What is drawn without one is open (claim C21).
    pub base: Option<FormId>,
    /// The further textures, each on top of those before it.
    pub layers: Vec<Layer>,
}

/// A land texture that covers a part of a quarter.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    /// The land texture.
    pub texture: Option<FormId>,
    /// How much of what lies below it is covered at each point, from 0 to 255: [`Ground::QUARTER_SIDE`] rows from the
    /// south, each from the west. A plugin has more exact numbers. They are not kept, because the land of all cells is in
    /// memory and nobody sees the difference.
    pub opacity: Box<[u8]>,
}

// So many points are the ends of 32 steps, and the last one is the first of the neighbour.
const _: () = assert!(SIDE == 33);

impl Ground {
    /// The points along one side of a cell. Neighbours have the points on their border both.
    pub const SIDE: usize = SIDE;
    /// The points along one side of a quarter. Quarters that touch share theirs too.
    pub const QUARTER_SIDE: usize = nvdata_land::layers::QUADRANT_SIDE;
    /// The way between two points that are next to each other, in units of a plugin file: claim C2.
    pub const STEP: f32 = nvdata_land::cell::CELL_UNITS / 32.0;

    /// The surface that a record states. The ids of the textures are those in the layers and the quarters.
    pub(crate) fn new(
        heights: CellHeights,
        normals: Option<VertexGrid>,
        colours: Option<VertexGrid>,
        quarters: [Quarter; 4],
    ) -> Self {
        Self {
            heights: heights.into(),
            normals,
            colours,
            quarters,
        }
    }

    /// The heights of all points, for whoever needs them as a whole. They are shared and not copied.
    #[must_use]
    pub const fn heights(&self) -> &Arc<CellHeights> {
        &self.heights
    }

    /// The height of a point, counted from the west and from the south.
    ///
    /// # Panics
    ///
    /// Panics when there is no such point.
    #[must_use]
    pub fn height(&self, x: usize, y: usize) -> f32 {
        self.heights.get(x, y)
    }

    /// The direction in which the ground faces at a point, when the plugin states a usable one. Its length is 1.
    ///
    /// A byte is read as a signed part of 127. That is a `[hypothesis]`: claim C13 leaves open how a byte stands for a
    /// part of a direction. A direction that points down is not used, because no ground can face there.
    ///
    /// # Panics
    ///
    /// Panics like [`Ground::height`].
    #[must_use]
    pub fn normal(&self, x: usize, y: usize) -> Option<[f32; 3]> {
        let bytes = self.normals.as_ref()?.get(x, y);
        let [x, y, z] = bytes.map(|byte| f32::from(byte.cast_signed()));
        let length = (x * x + y * y + z * z).sqrt();
        (z > 0.0).then(|| [x, y, z].map(|part| part / length))
    }

    /// The colour of a point, red, green and blue. White when the plugin states none.
    ///
    /// # Panics
    ///
    /// Panics like [`Ground::height`].
    #[must_use]
    pub fn colour(&self, x: usize, y: usize) -> [u8; 3] {
        let colours = self.colours.as_ref();
        colours.map_or([255; 3], |colours| colours.get(x, y))
    }

    /// The four quarters: south-west, south-east, north-west and north-east (claims C16 and C10).
    #[must_use]
    pub const fn quarters(&self) -> &[Quarter; 4] {
        &self.quarters
    }

    /// The land textures that it needs, each once, in the order of their ids.
    #[must_use]
    pub fn textures(&self) -> Vec<FormId> {
        let quarters = self.quarters.iter();
        let mut all: Vec<_> = quarters
            .flat_map(|quarter| {
                let layers = quarter.layers.iter().map(|layer| layer.texture);
                layers.chain([quarter.base])
            })
            .flatten()
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    }
}

impl Layer {
    pub(crate) fn new(texture: Option<FormId>, layer: &AlphaLayer) -> Self {
        // An opacity runs from 0 to 1: claim C19. A plugin can state any number.
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is a number from 0 to 255"
        )]
        let byte = |opacity: &f32| (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
        let opacity = layer.opacity_grid().iter().map(byte).collect();
        Self { texture, opacity }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_needs_all_heights_gets_those_that_the_ground_has() {
        let ground = Ground::new(CellHeights::flat(7.0), None, None, Default::default());
        let heights = Arc::clone(ground.heights());
        assert_eq!(heights.get(32, 32), ground.height(32, 32));
        assert_eq!(Arc::strong_count(ground.heights()), 2, "nothing was copied");
    }
}
