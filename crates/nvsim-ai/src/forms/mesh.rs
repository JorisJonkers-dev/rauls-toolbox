// SPDX-License-Identifier: GPL-3.0-only

//! The ground that people can walk on, as a plugin has it.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::ground::{Marks, Mesh, Parts, RawTriangle, joint};
use crate::named::form;

const DATA: [u8; 4] = *b"DATA";
const CORNERS: [u8; 4] = *b"NVVX";
const TRIANGLES: [u8; 4] = *b"NVTR";
const LINKS: [u8; 4] = *b"NVEX";
const DOORS: [u8; 4] = *b"NVDP";

/// The bit of the header of a record that is switched off at the start of the game, by the layout.
const OFF: u32 = 1 << 11;

/// What a plugin says about one mesh. The claims are C1 to C5 of `specs/world/ground-for-paths.md`, and the fields those
/// of the layout of `NAVM` in `nvdata-records`.
///
/// The lists are read from their bytes and not value by value, because a game has very many triangles. The counts in
/// `DATA` say nothing that the lists do not, so they are not used.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshForm {
    /// The cell on whose floor it lies: `[documented]`, claim C1.
    pub cell: FormId,
    /// Whether it is switched off from the start: `[documented]`, claim C8. Nothing switches it on yet.
    pub is_off: bool,
    /// The triangles.
    pub mesh: Arc<Mesh>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<MeshForm>();
}

impl Form for MeshForm {
    const KIND: FormKind = FormKind::new(*b"NAVM");

    /// A mesh that is damaged in one place is left out as a whole, and the problem names it. See
    /// [`Damage`](crate::ground::Damage).
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let named = record.need(DATA)?;
        let cell = named.field("cell");
        let cell = cell.map(|cell| record.form_id(DATA, cell)).transpose()?;
        let cell = cell.flatten().or(record.cell());
        let cell = cell.ok_or_else(|| wrong(DATA, "names no cell".to_owned()))?;
        let mesh = parts(record).and_then(|parts| {
            Mesh::new(parts).map_err(|damage| wrong(TRIANGLES, format!("is damaged: {damage}")))
        })?;
        Ok(Self {
            cell,
            is_off: record.flags() & OFF != 0,
            mesh: mesh.into(),
        })
    }
}

fn wrong(subrecord: [u8; 4], reason: String) -> FormError {
    FormError::Value { subrecord, reason }
}

fn parts(record: &FormRecord<'_>) -> Result<Parts, FormError> {
    let corners = items(record, CORNERS, |[a, b, c, d, e, f, g, h, i, j, k, l]| {
        let bytes = [[a, b, c, d], [e, f, g, h], [i, j, k, l]];
        Ok(bytes.map(f32::from_le_bytes))
    })?;
    // The last two bytes are the marks of the cover, which nobody takes yet.
    let triangles = items(
        record,
        TRIANGLES,
        |[a, b, c, d, e, f, g, h, i, j, k, l, m, n, _, _]| {
            Ok(RawTriangle {
                corners: [[a, b], [c, d], [e, f]].map(u16::from_le_bytes),
                edges: [[g, h], [i, j], [k, l]].map(i16::from_le_bytes),
                marks: Marks(u16::from_le_bytes([m, n])),
            })
        },
    )?;
    let links = items(record, LINKS, |[a, b, c, d, e, f, g, h, i, j]| {
        let kind = u32::from_le_bytes([a, b, c, d]);
        let mesh = form(record, LINKS, [e, f, g, h])?;
        Ok(mesh.and_then(|mesh| joint(kind, mesh, u16::from_le_bytes([i, j]))))
    })?;
    let doors = items(record, DOORS, |[a, b, c, d, e, f, _, _]| {
        let door = form(record, DOORS, [a, b, c, d])?;
        Ok(door.map(|door| (door, u16::from_le_bytes([e, f]))))
    })?;
    Ok(Parts {
        corners,
        triangles,
        links,
        doors: doors.into_iter().flatten().collect(),
    })
}

/// The items of a list, which have `SIZE` bytes each. A record without the list has none.
fn items<T, const SIZE: usize>(
    record: &FormRecord<'_>,
    name: [u8; 4],
    read: impl Fn([u8; SIZE]) -> Result<T, FormError>,
) -> Result<Vec<T>, FormError> {
    let found = record.subrecords().iter().find(|sub| sub.sig == name);
    let bytes = found.map_or(&[][..], |sub| &sub.data);
    let (items, rest) = bytes.as_chunks::<SIZE>();
    if !rest.is_empty() {
        let reason = format!(
            "has {} bytes, which is no list of items of {SIZE}",
            bytes.len()
        );
        return Err(wrong(name, reason));
    }
    items.iter().copied().map(read).collect()
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::id;

    use super::*;
    use crate::ground::Side;
    use crate::made::Drawn;
    use crate::testing::{problems, table};

    const ROOM: u32 = 0x10;

    fn mesh(number: u32) -> RecordSpec {
        let mut drawn = Drawn::squares(&["..", ".#"], 64.0, [0.0; 3]);
        drawn.doors.push((0x30, 3));
        drawn.record(number, ROOM)
    }

    /// The record with a subrecord changed.
    fn with(mut record: RecordSpec, name: [u8; 4], change: impl Fn(&mut Vec<u8>)) -> RecordSpec {
        let mut subs = record.subs.iter_mut();
        let sub = subs.find(|sub| sub.sig == name).unwrap();
        change(&mut sub.data);
        record
    }

    #[test]
    fn a_record_becomes_the_triangles_that_it_says() {
        let (table, problems) = table(&[mesh(0x20)]);
        assert_eq!(problems, [""; 0]);
        let form = table.get::<MeshForm>(id(0, 0x20)).unwrap();
        assert_eq!((form.cell, form.is_off), (id(0, ROOM), false));
        assert_eq!(form.mesh.triangles().len(), 6);
        assert_eq!(form.mesh.doors(), [(id(0, 0x30), 3)]);
        let last = form.mesh.triangles().last().unwrap();
        let ends = last.sides.iter().filter(|side| **side == Side::End).count();
        assert_eq!(ends, 1, "{last:?}");
    }

    #[test]
    fn a_mesh_that_is_off_from_the_start_says_so() {
        let mut record = mesh(0x20);
        record.flags |= OFF;
        let (table, _) = table(&[record]);
        assert!(table.get::<MeshForm>(id(0, 0x20)).unwrap().is_off);
    }

    #[test]
    fn a_mesh_that_names_no_cell_and_is_in_none_lies_nowhere() {
        let record = with(mesh(0x20), DATA, |data| data[..4].fill(0));
        let said = problems(&[record]);
        assert!(said[0].contains("DATA names no cell"), "{said:?}");
    }

    #[test]
    fn a_damaged_mesh_is_left_out_by_name_and_the_others_stay() {
        type Spoil = fn(&mut Vec<u8>);
        let cut: Spoil = |data| {
            data.pop();
        };
        let cases: [([u8; 4], Spoil, &str); 7] = [
            (CORNERS, cut, "NVVX has 95 bytes"),
            (TRIANGLES, cut, "NVTR has 95 bytes"),
            (DOORS, cut, "NVDP has 7 bytes"),
            (TRIANGLES, |data| data[0] = 200, "names the corner 200"),
            (DOORS, |data| data[4] = 9, "from the triangle 9"),
            (DOORS, |data| data[3] = 7, "NVDP"),
            (DATA, |data| data.truncate(3), "DATA"),
        ];
        for (name, spoil, told) in cases {
            let (table, problems) = table(&[with(mesh(0x20), name, spoil), mesh(0x21), mesh(0x22)]);
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(
                problems[0].contains(told) && problems[0].contains("000020"),
                "{problems:?}"
            );
            assert_eq!(table.ids_of::<MeshForm>().count(), 2);
        }
    }

    #[test]
    fn a_connection_to_no_mesh_is_none() {
        // Its item has the kind 0, no mesh and the triangle 0.
        let record = mesh(0x20).sub(b"NVEX", &[0; 10]);
        let record = with(record, TRIANGLES, |data| {
            // The first side of the first triangle leads out, by the first connection.
            data[6..8].fill(0);
            data[12] |= 1;
        });
        let (table, problems) = table(&[record]);
        assert_eq!(problems, [""; 0]);
        let form = table.get::<MeshForm>(id(0, 0x20)).unwrap();
        assert_eq!(form.mesh.triangles()[0].sides[0], Side::End);
    }

    #[test]
    fn a_record_without_lists_is_an_empty_mesh() {
        let record = RecordSpec::new(b"NAVM", 0x20);
        let said = problems(std::slice::from_ref(&record));
        assert!(said[0].contains("it has no DATA"), "{said:?}");
        let data = [&ROOM.to_le_bytes()[..], &[0; 20]].concat();
        let (table, problems) = table(&[record.sub(b"DATA", &data)]);
        assert_eq!(problems, [""; 0]);
        let form = table.get::<MeshForm>(id(0, 0x20)).unwrap();
        assert_eq!(form.mesh.triangles().len(), 0);
    }
}
