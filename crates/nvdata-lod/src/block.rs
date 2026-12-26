// SPDX-License-Identifier: GPL-3.0-only
//! A block of far land or of far things: what its model has, how much it is, and whether it is where its name says.
//!
//! The model is one like any other, and `nvdata-nif` reads it. This module says what each part of it is. A block has its place
//! in the worldspace in its file (rows `game-lod-terrain-block-nif` and `game-lod-object-block-nif`), so nobody moves it.

use std::fmt;

use nvdata_nif::model::{COLOUR_SLOT, LeftOut, Model, ModelError, ModelPart, NORMAL_SLOT};

use crate::names::{BlockId, is_of_far_lights};

/// The side of a cell in the unit of a plugin (row `cell-size-units`).
pub const CELL_UNITS: f32 = 4096.0;

/// How far the land of a block may reach over its square, in the unit of a plugin. The blocks of the game fill their square to
/// the unit (row `game-lod-terrain-block-nif`), so this is a choice of this reader for other tools: the distance between two
/// heights of a cell.
const OVER: f32 = 128.0;

/// What a part of a block is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PartKind {
    /// Land.
    Land,
    /// Water, or the empty shape before it: a part of a block of land that names no picture (rows `game-lod-water-shape` and
    /// `game-lod-water-placeholder`).
    Water,
    /// Things.
    Things,
    /// Points of light on far things, to be seen at night only. `lodwright` writes them. They are told by their picture,
    /// because a tool can make a house on which no light falls too, and that one is seen by day.
    Lights,
}

/// A part of a block. Its number among the others is that of the same part in [`Model::parts`].
#[derive(Debug, Clone, PartialEq)]
pub struct FarPart {
    /// What it is.
    pub kind: PartKind,
    /// How many corners it has.
    pub vertices: usize,
    /// How many triangles it has.
    pub triangles: usize,
    /// The lowest place of a corner along each axis, in the axes and the unit of a plugin.
    pub low: [f32; 3],
    /// The highest one.
    pub high: [f32; 3],
    /// The files with its colours and its directions, as they are written.
    pub pictures: [Option<String>; 2],
}

/// What the file of a block has.
#[derive(Debug, Clone, PartialEq)]
pub struct FarBlock {
    /// Its parts, in the order of the file.
    pub parts: Vec<FarPart>,
    /// What else it has, which nobody draws.
    pub left_out: Vec<LeftOut>,
}

/// Why a block is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockError {
    /// The file is no model that can be read.
    Model(ModelError),
    /// It has no part of the kind for which it is there.
    Nothing(PartKind),
    /// Its land is not where its name says, or reaches over its square.
    Elsewhere,
}

impl fmt::Display for BlockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model(error) => error.fmt(f),
            Self::Nothing(PartKind::Land) => f.write_str("the block has no land"),
            Self::Nothing(_) => f.write_str("the block has nothing in it"),
            Self::Elsewhere => f.write_str("the land of the block is not where its name says"),
        }
    }
}

impl std::error::Error for BlockError {}

impl From<ModelError> for BlockError {
    fn from(error: ModelError) -> Self {
        Self::Model(error)
    }
}

impl FarBlock {
    /// Reads the block of land `id`.
    ///
    /// # Errors
    /// See [`BlockError`].
    pub fn land(bytes: &[u8], id: BlockId) -> Result<Self, BlockError> {
        let block = Self::read(bytes, |part| match part.texture(COLOUR_SLOT) {
            Some(_) => PartKind::Land,
            None => PartKind::Water,
        })?;
        let mut land = block
            .parts
            .iter()
            .filter(|part| part.kind == PartKind::Land)
            .peekable();
        if land.peek().is_none() {
            return Err(BlockError::Nothing(PartKind::Land));
        }
        if !land.all(|part| part.is_in(id)) {
            return Err(BlockError::Elsewhere);
        }
        Ok(block)
    }

    /// Reads a block of far things. They may stand over the edge of its square (row `game-lod-object-block-nif`).
    ///
    /// # Errors
    /// See [`BlockError`].
    pub fn things(bytes: &[u8]) -> Result<Self, BlockError> {
        let block = Self::read(bytes, |part| {
            if part.unlit && part.texture(COLOUR_SLOT).is_some_and(is_of_far_lights) {
                PartKind::Lights
            } else {
                PartKind::Things
            }
        })?;
        if block.parts.is_empty() {
            return Err(BlockError::Nothing(PartKind::Things));
        }
        Ok(block)
    }

    fn read(bytes: &[u8], kind: impl Fn(&ModelPart) -> PartKind) -> Result<Self, BlockError> {
        let Model { parts, left_out } = Model::read(bytes)?;
        let parts = parts.iter().map(|part| FarPart::of(part, kind(part)));
        Ok(Self {
            parts: parts.collect(),
            left_out,
        })
    }

    /// How many bytes the parts of these kinds take on a graphics card, without their pictures: for each corner its place, a
    /// direction and a place in the picture, and for each triangle three numbers of 16 bits.
    #[must_use]
    pub fn bytes(&self, kinds: &[PartKind]) -> usize {
        const CORNER: usize = 32;
        const TRIANGLE: usize = 6;
        let parts = self.parts.iter().filter(|part| kinds.contains(&part.kind));
        parts
            .map(|part| part.vertices * CORNER + part.triangles * TRIANGLE)
            .sum()
    }
}

impl FarPart {
    fn of(part: &ModelPart, kind: PartKind) -> Self {
        let (mut low, mut high) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for corner in &part.positions {
            let place = part.transform.point(*corner);
            for axis in 0..3 {
                low[axis] = low[axis].min(place[axis]);
                high[axis] = high[axis].max(place[axis]);
            }
        }
        Self {
            kind,
            vertices: part.positions.len(),
            triangles: part.triangles.len(),
            low,
            high,
            pictures: [COLOUR_SLOT, NORMAL_SLOT].map(|slot| part.texture(slot).map(str::to_owned)),
        }
    }

    fn is_in(&self, id: BlockId) -> bool {
        #[allow(clippy::cast_precision_loss, reason = "a cell has a small number")]
        let units = |cells: i32| cells as f32 * CELL_UNITS;
        let side = i32::try_from(id.level).map_or(f32::INFINITY, units);
        [id.x, id.y].into_iter().enumerate().all(|(axis, from)| {
            let from = units(from);
            self.low[axis] >= from - OVER && self.high[axis] <= from + side + OVER
        })
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::{
        FarLightsShape, ObjectBlock, TerrainBlock, WaterShape, object_block_with_lights,
        terrain_block,
    };

    use super::*;
    use crate::names::far_lights_texture_paths;

    const ID: BlockId = BlockId {
        level: 4,
        x: -5,
        y: 3,
    };
    const PICTURES: [&str; 2] = ["Data\\Textures\\made\\c.dds", "Data\\Textures\\made\\n.dds"];
    const SIDE: f32 = 4.0 * CELL_UNITS;

    /// A block of land whose south-west corner is at `origin`, with water when `water` says so.
    fn land(origin: (f32, f32), water: bool) -> Vec<u8> {
        let vertices = [
            [0.0, 0.0, 10.0],
            [SIDE, 0.0, 20.0],
            [0.0, SIDE, 30.0],
            [SIDE, SIDE, 40.0],
        ];
        // The planes of the game reach a little over the square.
        let pond = [[-32.0, -32.0, 5.0], [100.0, 0.0, 5.0], [0.0, 100.0, 5.0]];
        let block = TerrainBlock {
            origin,
            size: SIDE,
            vertices: &vertices,
            indices: &[0, 1, 2, 1, 3, 2],
            textures: PICTURES,
            water: water.then_some(WaterShape {
                vertices: &pond,
                indices: &[0, 1, 2],
                segments: Some([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
                placeholder: true,
            }),
        };
        terrain_block(&block).unwrap().write().unwrap()
    }

    fn corner() -> (f32, f32) {
        (-5.0 * CELL_UNITS, 3.0 * CELL_UNITS)
    }

    #[test]
    fn a_block_of_land_is_where_its_name_says_and_its_water_is_no_land() {
        let block = FarBlock::land(&land(corner(), true), ID).unwrap();
        let [ground, water @ ..] = &block.parts[..] else {
            panic!("no part")
        };
        assert_eq!(
            (ground.kind, ground.vertices, ground.triangles),
            (PartKind::Land, 4, 2)
        );
        assert_eq!(ground.low, [corner().0, corner().1, 10.0]);
        assert_eq!(ground.high, [corner().0 + SIDE, corner().1 + SIDE, 40.0]);
        assert_eq!(
            ground.pictures.each_ref().map(Option::as_deref),
            PICTURES.map(Some)
        );
        assert!(!water.is_empty() && water.iter().all(|part| part.kind == PartKind::Water));
        assert_eq!(block.bytes(&[PartKind::Land]), 4 * 32 + 2 * 6);
        assert!(block.bytes(&[PartKind::Land, PartKind::Water]) > block.bytes(&[PartKind::Land]));
    }

    #[test]
    fn land_in_another_place_is_refused() {
        let there = land((0.0, 0.0), false);
        assert_eq!(FarBlock::land(&there, ID), Err(BlockError::Elsewhere));
        // The square of a coarser block begins at the same corner and is larger, and that of a finer one is smaller.
        let coarser = BlockId { level: 8, ..ID };
        assert!(FarBlock::land(&land(corner(), false), coarser).is_ok());
        let finer = BlockId { level: 2, ..ID };
        assert_eq!(
            FarBlock::land(&land(corner(), false), finer),
            Err(BlockError::Elsewhere)
        );
    }

    #[test]
    fn far_things_may_stand_over_the_edge_and_their_lights_are_told_apart() {
        let vertices = [
            [-500.0, 0.0, 0.0],
            [SIDE + 900.0, 0.0, 0.0],
            [0.0, 0.0, 700.0],
        ];
        let up = [[0.0, 0.0, 1.0]; 3];
        let mut segment_triangles = [0; nvdata_nif::SEGMENTS];
        segment_triangles[5] = 1;
        let things = ObjectBlock {
            origin: corner(),
            vertices: &vertices,
            normals: &up,
            tangents: &up,
            bitangents: &up,
            uv: &[[0.0; 2]; 3],
            indices: &[0, 1, 2],
            segment_triangles,
            textures: PICTURES,
            glow: None,
        };
        let lights = FarLightsShape {
            origin: corner(),
            vertices: &vertices,
            colors: &[[1.0; 4]; 3],
            uv: &[[0.0; 2]; 3],
            indices: &[0, 1, 2],
            texture: &far_lights_texture_paths("Mojave").unwrap()[1],
        };
        // No light falls on it either, but its picture is another one.
        let house = FarLightsShape {
            texture: "textures\\made\\house.dds",
            ..lights
        };
        let file = object_block_with_lights(&[things], &[lights, house])
            .unwrap()
            .write()
            .unwrap();
        let block = FarBlock::things(&file).unwrap();
        let kinds: Vec<_> = block.parts.iter().map(|part| part.kind).collect();
        assert_eq!(
            kinds,
            [PartKind::Things, PartKind::Lights, PartKind::Things]
        );
        assert_eq!(block.parts[0].low, [corner().0 - 500.0, corner().1, 0.0]);
        // The same file as land has a picture, and reaches far over the square.
        assert_eq!(FarBlock::land(&file, ID), Err(BlockError::Elsewhere));
    }

    #[test]
    fn a_damaged_block_and_an_empty_one_are_refused() {
        let file = land(corner(), true);
        assert!(matches!(
            FarBlock::land(&file[..file.len() / 2], ID),
            Err(BlockError::Model(_))
        ));
        let empty = Model::default().to_file().unwrap().write().unwrap();
        let nothing = FarBlock::land(&empty, ID).unwrap_err();
        assert_eq!(nothing, BlockError::Nothing(PartKind::Land));
        let nothing_there = FarBlock::things(&empty).unwrap_err();
        assert_eq!(nothing_there, BlockError::Nothing(PartKind::Things));
        for error in [nothing, nothing_there, BlockError::Elsewhere] {
            assert!(error.to_string().starts_with("the "));
        }
    }
}
