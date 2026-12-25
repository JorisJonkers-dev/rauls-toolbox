// SPDX-License-Identifier: GPL-3.0-only

//! A plugin whose cells have what a test puts into them.

use nvdata_testkit::plugin_file::{PluginFile, RecordSpec};
use nvsim_core::{FormKinds, FormTable};
use nvsim_testkit::{CellSpec, Plugins, cell, inner_cells, schema, worldspace};

/// The worldspace, and the cell that stands for all of it.
pub const WORLD: u32 = 0x01;
const STAND_IN: u32 = 0x02;

/// A cell by its number and its place on the grid, with what is in it. A room has no place.
pub type Cell = (u32, Option<[i32; 2]>, Vec<RecordSpec>);

/// A plugin with these cells and these other records.
pub fn plugins(cells: Vec<Cell>, others: &[RecordSpec]) -> Plugins {
    let mut rooms = Vec::new();
    let mut squares = Vec::new();
    for (id, grid, held) in cells {
        let list = if grid.is_some() {
            &mut squares
        } else {
            &mut rooms
        };
        list.push(CellSpec::new(cell(id, grid), held));
    }
    let world = RecordSpec::new(b"WRLD", WORLD);
    let stand_in = CellSpec::new(cell(STAND_IN, None), Vec::new());
    let file = others
        .iter()
        .cloned()
        .fold(PluginFile::new(), PluginFile::record);
    let file = file.group(inner_cells(rooms));
    let file = file.group(worldspace(world, stand_in, squares));
    Plugins::from_files(&[("Base.esm", file)])
}

/// The forms of these plugins.
pub fn table(plugins: &Plugins, register: impl Fn(&mut FormKinds)) -> FormTable {
    let mut kinds = FormKinds::new();
    register(&mut kinds);
    nvsim_world::forms::register(&mut kinds);
    let open = |plugin: &_| plugins.open(plugin);
    let (table, problems) =
        FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
    let problems: Vec<_> = problems.iter().map(ToString::to_string).collect();
    assert_eq!(problems, [""; 0]);
    table
}
