// SPDX-License-Identifier: GPL-3.0-only

//! Made-up lands, for the tests of what grows on them.

use std::collections::BTreeMap;

use nvdata_testkit::plugin_file::{Entry, GroupSpec, PluginFile, RecordSpec};
use nvsim_core::{FormKinds, FormProblem, FormTable, Start, Stores};
use nvsim_testkit::{CellSpec, Plugins, cell, id, schema, worldspace};
use nvsim_world::Ground;
use nvsim_world::rows::cell::cells;

use super::*;

/// A number for each point of a cell, counted from the west and from the south.
pub type Points<'a> = &'a dyn Fn(usize, usize) -> f32;

/// The land of a cell: its heights, the texture that covers each quarter, and those on it with their opacity at each point of
/// the cell.
pub struct LandSpec<'a> {
    pub height: Points<'a>,
    pub base: [u32; 4],
    pub layers: &'a [(u32, Points<'a>)],
}

impl LandSpec<'_> {
    fn record(&self, form_id: u32) -> RecordSpec {
        // The first number is the height of the south-west corner, and each other one the step from the point before it, in
        // steps of 8 units. A row begins with the step from the row before.
        #[expect(clippy::cast_possible_truncation, reason = "the numbers are small")]
        let step = |rise: f32| (rise / 8.0).round() as i8;
        let mut heights = ((self.height)(0, 0) / 8.0).to_le_bytes().to_vec();
        for y in 0..Ground::SIDE {
            for x in 0..Ground::SIDE {
                let before = match (x, y) {
                    (0, 0) => (0, 0),
                    (0, _) => (0, y - 1),
                    _ => (x - 1, y),
                };
                let rise = (self.height)(x, y) - (self.height)(before.0, before.1);
                heights.push(step(rise).cast_unsigned());
            }
        }
        heights.extend([0; 3]);
        let mut record = RecordSpec::new(b"LAND", form_id).sub(b"VHGT", &heights);
        let header = |texture: u32, quarter: u8, layer: u16| {
            let mut bytes = texture.to_le_bytes().to_vec();
            bytes.extend([quarter, 0]);
            bytes.extend(layer.to_le_bytes());
            bytes
        };
        for (quarter, base) in (0..).zip(self.base) {
            if base != 0 {
                record = record.sub(b"BTXT", &header(base, quarter, 0));
            }
            let corner = [quarter % 2, quarter / 2].map(|at| usize::from(at) * QUARTER);
            for (number, (texture, opacity)) in (0..).zip(self.layers) {
                let mut points = Vec::new();
                for point in 0..Ground::QUARTER_SIDE * Ground::QUARTER_SIDE {
                    let x = corner[0] + point % Ground::QUARTER_SIDE;
                    let y = corner[1] + point / Ground::QUARTER_SIDE;
                    points.extend(u16::try_from(point).unwrap().to_le_bytes());
                    points.extend([0; 2]);
                    points.extend(opacity(x, y).to_le_bytes());
                }
                record = record
                    .sub(b"ATXT", &header(*texture, quarter, number))
                    .sub(b"VTXT", &points);
            }
        }
        record
    }
}

/// A game with a worldspace.
pub struct Land {
    pub table: std::sync::Arc<FormTable>,
    pub problems: Vec<FormProblem>,
}

impl Land {
    pub fn of_groups(groups: Vec<GroupSpec>) -> Self {
        let file = groups
            .into_iter()
            .fold(PluginFile::new(), PluginFile::group);
        let plugins = Plugins::from_files(&[("Base.esm", file)]);
        let mut kinds = FormKinds::new();
        nvsim_world::forms::register(&mut kinds);
        crate::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        Self {
            table: table.into(),
            problems,
        }
    }

    /// The cells of one worldspace, each with its place on the grid, and these records.
    pub fn new(records: &[RecordSpec], lands: &[([i32; 2], LandSpec<'_>)]) -> Self {
        let mut groups: Vec<GroupSpec> = Vec::new();
        for record in records {
            let group = groups.iter_mut().find(|group| group.label == record.sig);
            match group {
                Some(group) => group.entries.push(Entry::Record(record.clone())),
                None => groups.push(GroupSpec::top(&record.sig).record(record.clone())),
            }
        }
        let cells = (0x100..).zip(lands).map(|(number, (grid, land))| {
            let land = land.record(number + 0x100);
            CellSpec::new(cell(number, Some(*grid)), vec![land])
        });
        let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 0x91), Vec::new());
        let world = RecordSpec::new(b"WRLD", 0x90);
        groups.push(worldspace(world, stand_in, cells.collect()));
        Self::of_groups(groups)
    }

    pub fn stores(&self) -> Stores {
        Start::new(&self.table).finish().unwrap()
    }

    /// The grass of the cell at this place of the grid.
    pub fn grass(
        &self,
        grid: [i32; 2],
        water: Option<f32>,
        density: f32,
    ) -> BTreeMap<u32, Vec<Tuft>> {
        assert_eq!(self.problems, []);
        let stores = self.stores();
        let rows = cells(stores.forms()).into_iter();
        let land = rows
            .filter(|(_, row)| row.grid == Some(grid))
            .find_map(|(_, row)| row.land);
        let land = land.expect("the cell has a land");
        let soil = Soil {
            ground: &land.ground,
            grid,
            water,
        };
        let grown = grow(&Grasses::of(stores.forms()), soil, density);
        let grown = grown.into_iter();
        grown
            .map(|(kind, tufts)| (kind.local().get(), tufts))
            .collect()
    }
}

/// A flat land with one texture.
pub fn flat(texture: u32) -> LandSpec<'static> {
    LandSpec {
        height: &|_, _| 0.0,
        base: [texture; 4],
        layers: &[],
    }
}

/// The id of a grass of these tests.
pub fn kind(local: u32) -> FormId {
    id(0, local)
}
