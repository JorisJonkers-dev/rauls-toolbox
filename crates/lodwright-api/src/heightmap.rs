// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! The height raster of one world as a 16-bit PGM picture, north up, to look at the land without the game.

use std::path::PathBuf;

use lodwright_core::raster::{BlockGrid, HeightRaster};

use crate::Error;
use crate::generate::inside_git_tree;
use crate::load::{load_worlds, select_worlds, write_bytes};

/// Cells per edge of a block of the raster's grid, when a caller has no wish.
pub const DEFAULT_LEVEL: u32 = 32;

/// What [`heightmap`] is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeightmapRequest {
    /// The game's data folder.
    pub data: PathBuf,
    /// Plugin names in load order.
    pub plugins: Vec<String>,
    /// The editor id of the world. It may be left out when the plugins define one world only.
    pub world: Option<String>,
    /// Cells per edge of a block of the raster's grid.
    pub level: u32,
    /// The file to write.
    pub out: PathBuf,
    /// Write inside a git working tree too.
    pub allow_in_repo: bool,
}

/// What was written.
#[derive(Debug, Clone, PartialEq)]
pub struct Heightmap {
    /// Samples from west to east.
    pub width: usize,
    /// Samples from south to north.
    pub height: usize,
    /// The height that 0 stands for, in game units.
    pub low: f32,
    /// The height that 65535 stands for, in game units.
    pub high: f32,
    /// The cell of the south-west corner.
    pub origin_cell: (i32, i32),
}

impl Heightmap {
    /// The result in one line, without a line break.
    #[must_use]
    pub fn text(&self) -> String {
        format!(
            "wrote {}x{} samples; 0 is {} and 65535 is {} world units; origin cell {:?}",
            self.width, self.height, self.low, self.high, self.origin_cell
        )
    }
}

/// Normalise heights to 16 bits (north at the top) and encode a binary PGM.
fn encode_pgm(raster: &HeightRaster) -> (Vec<u8>, (f32, f32)) {
    let (low, high) = raster.height_range().unwrap_or((0.0, 0.0));
    let span = high - low;
    let mut bytes = format!("P5\n{} {}\n65535\n", raster.width(), raster.height()).into_bytes();
    for y in (0..raster.height()).rev() {
        for x in 0..raster.width() {
            let value = raster.sample(x, y).map_or(0.0, |h| {
                if span > 0.0 {
                    (h - low) / span * 65535.0
                } else {
                    32768.0
                }
            });
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let level = value.round().clamp(0.0, 65535.0) as u16;
            bytes.extend_from_slice(&level.to_be_bytes());
        }
    }
    (bytes, (low, high))
}

/// Write the height raster of one world.
///
/// # Errors
/// `output_in_repo`, the errors of [`load_worlds`] and [`select_worlds`], `world_required` when there are several worlds
/// and none is named, `level_invalid`, `raster_failed`, `no_terrain` or `output_failed`.
pub fn heightmap(request: &HeightmapRequest) -> Result<Heightmap, Error> {
    if !request.allow_in_repo && inside_git_tree(&request.out) {
        return Err(Error::new(
            "output_in_repo",
            "refusing to write inside a git working tree (heights derived from game data must not enter a repository)",
        ));
    }
    let worlds = load_worlds(&request.data, &request.plugins)?;
    let chosen = select_worlds(&worlds, request.world.as_deref())?;
    let [world] = chosen.as_slice() else {
        return Err(Error::new(
            "world_required",
            "choose one worldspace with --world",
        ));
    };
    let grid =
        BlockGrid::new(request.level).map_err(|e| Error::new("level_invalid", e.to_string()))?;
    let raster = HeightRaster::build(world, grid)
        .map_err(|e| Error::new("raster_failed", e.to_string()))?
        .ok_or_else(|| Error::new("no_terrain", "the worldspace has no cells with terrain"))?;
    let (bytes, (low, high)) = encode_pgm(&raster);
    write_bytes(&request.out, &bytes).map_err(|e| {
        Error::new(
            "output_failed",
            format!("cannot write the output file: {e}"),
        )
    })?;
    Ok(Heightmap {
        width: raster.width(),
        height: raster.height(),
        low,
        high,
        origin_cell: raster.origin_cell(),
    })
}
