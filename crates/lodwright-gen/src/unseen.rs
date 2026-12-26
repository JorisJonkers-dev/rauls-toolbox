// SPDX-License-Identifier: GPL-3.0-only
//! Finds the land that nobody can see, before the blocks of a world are written.
//!
//! What one block may leave out depends on what every block draws, so the meshes of all blocks are made once for the
//! search, and each again when its block is written.

use lodwright_core::raster::{BlockGrid, HeightRaster};
use lodwright_core::terrain::TerrainSettings;
use lodwright_core::unseen::{Sight, Span, Tiles, Unseen, spans_of};
use lodwright_core::worldspace::Worldspace;

use crate::GenError;
use crate::par::par_map;
use crate::terrain::{Options, block_mesh, jobs_of, levels_of};

/// The tiles of `world`, the world that the blocks are made of, which nobody can see. `None` without land, and for a run
/// that is cancelled.
pub(crate) fn find(
    world: &Worldspace,
    settings: &TerrainSettings,
    options: &Options<'_>,
    sight: &Sight<'_>,
) -> Result<Option<Unseen>, GenError> {
    let stopped = || options.cancel.is_some_and(|cancel| cancel());
    let Some(mut tiles) = Tiles::new(world, sight) else {
        return Ok(None);
    };
    for level in levels_of(world, settings) {
        let grid = BlockGrid::anchored(level.level, world.grid_anchor())
            .map_err(|_| lodwright_core::Error::ZeroLevel)?;
        let Some(raster) = HeightRaster::build(world, grid)? else {
            continue;
        };
        let jobs = jobs_of(&raster, level);
        let spans: Vec<Option<Vec<Span>>> = par_map(&jobs, options.threads, |job| {
            if stopped() {
                return None;
            }
            let mesh = block_mesh(world, &raster, job, options).unwrap_or_default();
            Some(spans_of(&mesh, level.level))
        });
        for (job, spans) in jobs.iter().zip(spans) {
            let Some(spans) = spans else {
                return Ok(None);
            };
            tiles.add(job.cell, level.level, &spans);
        }
    }
    let all: Vec<usize> = (0..tiles.rows()).collect();
    let mut found = Vec::new();
    for level in tiles.levels() {
        let rows = par_map(&all, options.threads, |y| {
            (!stopped()).then(|| tiles.unseen_row(level, *y))
        });
        let rows: Option<Vec<Vec<bool>>> = rows.into_iter().collect();
        let Some(rows) = rows else {
            return Ok(None);
        };
        found.push((level, rows));
    }
    Ok(Some(Unseen::new(tiles, found)))
}
