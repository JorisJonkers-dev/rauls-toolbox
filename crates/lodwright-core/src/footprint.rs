// SPDX-License-Identifier: GPL-3.0-only
//! How many bytes of memory the plugins of a load order and its assembled worlds take, counted from what they hold.
//!
//! A run with a memory limit has to know what a copy will take before it makes one. The numbers are a count of the
//! contents with a little on top for each allocation; they are not read from the system.

use std::mem::size_of;

use crate::land::SIDE;
use crate::layers::{CellLayers, QUADRANT_POINTS};
use crate::plugin::{BaseObject, LandCell, Plugin};
use crate::worldspace::Worldspace;

/// What one entry of a map or one allocation costs beside its contents.
const ENTRY: usize = 64;
/// The heights of a cell.
const HEIGHTS: usize = SIDE * SIDE * size_of::<f32>() + ENTRY;

fn bytes(n: usize) -> u64 {
    n as u64
}

fn layers(of: &CellLayers) -> usize {
    let grids = of.normals.iter().chain(&of.colors);
    size_of::<CellLayers>()
        + grids
            .map(|g| size_of_val(g.as_slice()) + ENTRY)
            .sum::<usize>()
        + of.alpha.len() * (QUADRANT_POINTS * size_of::<f32>() + ENTRY)
}

/// A cell of flat land, as [`Worldspace::filled_over_extent`] adds them.
#[must_use]
pub fn flat_cell() -> u64 {
    bytes(HEIGHTS + ENTRY)
}

/// The land of every world of `plugin`: what assembling the worlds copies of it.
#[must_use]
pub fn land(plugin: &Plugin) -> u64 {
    let cell = |c: &LandCell| {
        size_of::<LandCell>() + HEIGHTS + ENTRY + c.layers.as_ref().map_or(0, |l| layers(l) + ENTRY)
    };
    let worlds = plugin.worlds.iter();
    bytes(worlds.flat_map(|w| &w.cells).map(cell).sum())
}

/// Everything `plugin` holds.
#[must_use]
pub fn plugin(plugin: &Plugin) -> u64 {
    let object = |o: &BaseObject| {
        let texts = o.editor_id.iter().chain(&o.model);
        size_of::<BaseObject>()
            + texts.map(|t| t.len() + ENTRY / 2).sum::<usize>()
            + o.parts
                .iter()
                .map(|(_, p)| ENTRY + size_of_val(p.as_slice()))
                .sum::<usize>()
    };
    let refs: usize = plugin
        .worlds
        .iter()
        .map(|w| {
            size_of_val(w.refs.as_slice())
                + size_of_val(w.cell_coords.as_slice())
                + size_of_val(w.land_coords.as_slice())
                + size_of_val(w.hidden_land.as_slice())
                + size_of_val(w.deleted_refs.as_slice())
        })
        .sum();
    let textures = plugin.land_textures.len() + plugin.texture_sets.len();
    land(plugin)
        + bytes(refs + plugin.objects.iter().map(object).sum::<usize>())
        + bytes(textures * 4 * ENTRY + size_of_val(plugin.lights.as_slice()))
}

/// An assembled world.
#[must_use]
pub fn world(world: &Worldspace) -> u64 {
    let cells = world.cells().map(|((x, y), _)| {
        HEIGHTS + 2 * ENTRY + world.layers(x, y).map_or(0, |l| layers(l) + ENTRY)
    });
    bytes(cells.sum())
}

#[cfg(test)]
mod tests {
    use super::{flat_cell, land, plugin, world};
    use crate::land::CellHeights;
    use crate::worldspace::Worldspace;
    use lodwright_testkit::land::Heights;
    use lodwright_testkit::world::{SyntheticWorld, world_plugin};

    #[test]
    fn a_count_grows_with_the_cells_and_never_falls_below_their_samples() {
        let of = |cells: i32| {
            let mut made = SyntheticWorld::new(0xA00, "W");
            for x in 0..cells {
                made = made.cell(x, 0, Heights::flat(8.0));
            }
            crate::plugin::read(&world_plugin(&[], &made, false)).unwrap()
        };
        let samples = 33 * 33 * 4;
        let (few, many) = (of(2), of(20));
        assert!(land(&few) >= 2 * samples && land(&many) >= 20 * samples);
        assert_eq!(land(&many), 10 * land(&few));
        assert!(plugin(&many) >= land(&many));
        let flat = (0..20).map(|x| ((x, 0), CellHeights::flat(8.0)));
        let assembled = world(&Worldspace::from_cells(1, "W", flat));
        assert!((20 * samples..=20 * flat_cell() * 2).contains(&assembled));
    }

    #[test]
    fn plugin_counts_the_cell_coordinate_lists_on_top_of_the_land() {
        let mut made = SyntheticWorld::new(0xA00, "W");
        made = made.cell(0, 0, Heights::flat(8.0));
        let p = crate::plugin::read(&world_plugin(&[], &made, false)).unwrap();
        // Besides the land itself, the plugin holds the coordinate lists of the
        // cell, so the whole is strictly more than the land alone.
        assert!(plugin(&p) > land(&p));
    }
}
