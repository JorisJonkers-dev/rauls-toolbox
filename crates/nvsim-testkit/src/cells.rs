// SPDX-License-Identifier: GPL-3.0-only

//! Cells with what is in them, in the groups in which a plugin has them.
//!
//! The groups are those of `specs/esm/group-hierarchy.md` (claims C4 and C8) and `specs/esm/container.md` (claim C8). The
//! numbers of blocks and sub-blocks are left at 0, because nothing reads them.

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};

/// The types of the groups that are made here.
const WORLD_CHILDREN: i32 = 1;
const INNER_BLOCK: i32 = 2;
const INNER_SUB_BLOCK: i32 = 3;
const OUTER_BLOCK: i32 = 4;
const OUTER_SUB_BLOCK: i32 = 5;
const CELL_CHILDREN: i32 = 6;
const PERSISTENT: i32 = 8;
const TEMPORARY: i32 = 9;

/// A cell with what is in it.
#[derive(Debug, Clone)]
pub struct CellSpec {
    /// The record of the cell.
    pub record: RecordSpec,
    /// Its persistent references.
    pub persistent: Vec<RecordSpec>,
    /// Everything else in it: its land and its other references.
    pub temporary: Vec<RecordSpec>,
}

impl CellSpec {
    /// A cell of this record with these temporary children.
    #[must_use]
    pub fn new(record: RecordSpec, temporary: Vec<RecordSpec>) -> Self {
        Self {
            record,
            persistent: Vec::new(),
            temporary,
        }
    }

    /// Adds the record and the group of the children after it.
    fn add_to(self, group: GroupSpec) -> GroupSpec {
        let id = self.record.form_id;
        let held = [(PERSISTENT, self.persistent), (TEMPORARY, self.temporary)];
        let held = held.into_iter().filter(|(_, records)| !records.is_empty());
        let children = held.fold(children_of(CELL_CHILDREN, id), |all, (kind, records)| {
            all.group(
                records
                    .into_iter()
                    .fold(children_of(kind, id), GroupSpec::record),
            )
        });
        group.record(self.record).group(children)
    }
}

/// The record of a cell. One on a grid states its place there, to the east and to the north; one without is an inner cell.
#[must_use]
pub fn cell(form_id: u32, grid: Option<[i32; 2]>) -> RecordSpec {
    let record = RecordSpec::new(b"CELL", form_id).sub(b"DATA", &[u8::from(grid.is_none())]);
    match grid {
        Some(place) => record.sub(b"XCLC", &place.map(i32::to_le_bytes).concat()),
        None => record,
    }
}

/// The records of a land texture with the colours of this file, whose path counts from the folder of the textures: the
/// texture, and after it the set of textures that it names, whose id is higher by 0x1000.
#[must_use]
pub fn land_texture(form_id: u32, file: &str) -> [RecordSpec; 2] {
    let set = form_id + 0x1000;
    let path = format!("{file}\0");
    [
        RecordSpec::new(b"LTEX", form_id).sub(b"TNAM", &set.to_le_bytes()),
        RecordSpec::new(b"TXST", set).sub(b"TX00", path.as_bytes()),
    ]
}

fn children_of(kind: i32, id: u32) -> GroupSpec {
    GroupSpec::new(kind, id.to_le_bytes())
}

fn in_block(block: i32, sub_block: i32, cells: Vec<CellSpec>) -> GroupSpec {
    let cells = cells
        .into_iter()
        .fold(GroupSpec::new(sub_block, [0; 4]), |group, cell| {
            cell.add_to(group)
        });
    GroupSpec::new(block, [0; 4]).group(cells)
}

/// The top group of the cells that lie in no worldspace.
#[must_use]
pub fn inner_cells(cells: Vec<CellSpec>) -> GroupSpec {
    GroupSpec::top(b"CELL").group(in_block(INNER_BLOCK, INNER_SUB_BLOCK, cells))
}

/// The file of a plugin with these records, and with one room that holds these references. A player who comes into the room is
/// near all of them.
#[must_use]
pub fn one_room(
    records: impl IntoIterator<Item = RecordSpec>,
    room: u32,
    held: Vec<RecordSpec>,
) -> PluginFile {
    let records = records.into_iter();
    let others = records.fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let room = CellSpec::new(cell(room, None), held);
    PluginFile::new()
        .group(others)
        .group(inner_cells(vec![room]))
}

/// The top group with one worldspace: its record, the cell that stands for all of it and holds its persistent references,
/// and the cells of its grid.
#[must_use]
pub fn worldspace(world: RecordSpec, stand_in: CellSpec, cells: Vec<CellSpec>) -> GroupSpec {
    let children = stand_in.add_to(children_of(WORLD_CHILDREN, world.form_id));
    let children = children.group(in_block(OUTER_BLOCK, OUTER_SUB_BLOCK, cells));
    GroupSpec::top(b"WRLD").record(world).group(children)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Plugins, id, placed};

    #[test]
    fn what_is_in_a_cell_is_its_child_and_that_of_its_worldspace() {
        let with = |record, held| CellSpec::new(record, vec![placed(held, 7, [0.0; 3])]);
        let outer = |id, held| with(cell(id, Some([1, 2])), held);
        let inner = |id, held| with(cell(id, None), held);
        let mut stand_in = outer(2, 0x10);
        stand_in.persistent = std::mem::take(&mut stand_in.temporary);
        let world = worldspace(
            RecordSpec::new(b"WRLD", 1),
            stand_in,
            vec![outer(3, 0x11), outer(4, 0x12)],
        );
        let inner = inner_cells(vec![inner(5, 0x13), inner(6, 0x14)]);
        let file = PluginFile::new().group(inner).group(world);
        let plugins = Plugins::from_files(&[("Base.esm", file)]);
        let records = plugins.records();
        assert_eq!(records.problems, []);
        let of = |local| {
            let version = records.table.winner(id(0, local)).unwrap();
            [records.cell_of(version), records.world_of(version)]
        };
        let base = |local| Some(id(0, local));
        assert_eq!(
            [of(0x10), of(0x11)],
            [[base(2), base(1)], [base(3), base(1)]]
        );
        assert_eq!([of(0x12), of(3)], [[base(4), base(1)], [None, base(1)]]);
        assert_eq!([of(0x13), of(0x14)], [[base(5), None], [base(6), None]]);
        assert_eq!([of(5), of(1)], [[None; 2]; 2]);
    }
}
