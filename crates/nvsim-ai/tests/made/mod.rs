// SPDX-License-Identifier: GPL-3.0-only

//! Ground that code makes: a drawing becomes a mesh of triangles, and that a record `NAVM`.
//!
//! The test kit has no writer for this record. Nothing here has a type of this crate, so its unit tests and its other
//! tests use the same file. The layout is that of `NAVM` in `nvdata-records`.

#![allow(dead_code, reason = "every test uses a part of it")]

pub mod cells;
pub mod game;
pub mod people;

use std::collections::BTreeMap;

use nvdata_testkit::plugin_file::RecordSpec;

/// A triangle with the numbers of the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facet {
    pub corners: [u16; 3],
    pub edges: [i16; 3],
    pub marks: u16,
}

/// A mesh that a test made. The ids are those of the plugin with the tests.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drawn {
    pub corners: Vec<[f32; 3]>,
    pub triangles: Vec<Facet>,
    /// The kind, the other mesh, and the number of the triangle there.
    pub links: Vec<(u32, u32, u16)>,
    /// The door, and the number of the triangle from which it is used.
    pub doors: Vec<(u32, u16)>,
    /// The number of the first triangle of every square, by its column and its row, both from 0. The second is one more.
    pub squares: BTreeMap<(usize, usize), u16>,
}

impl Drawn {
    /// Flat ground of squares with this side. The first line is the row to the north, `.` is ground, `*` is preferred
    /// ground, `~` is water and `#` is nothing. `at` is the corner to the south and west.
    ///
    /// The line that cuts a square goes from the south and west to the north and east. The first triangle is the one to the
    /// south and east.
    pub fn squares(picture: &[&str], side: f32, at: [f32; 3]) -> Self {
        Self::hills(picture, side, at, |_, _| 0.0)
    }

    /// The same over hills: the height of a corner by its column and its row.
    pub fn hills(
        picture: &[&str],
        side: f32,
        at: [f32; 3],
        height: impl Fn(usize, usize) -> f32,
    ) -> Self {
        let mut drawn = Self::default();
        let mut corners: BTreeMap<(usize, usize), u16> = BTreeMap::new();
        for (row, line) in picture.iter().rev().enumerate() {
            for (column, square) in line.chars().enumerate() {
                let marks = match square {
                    '#' => continue,
                    '*' => 0x40,
                    '~' => 0x200,
                    _ => 0,
                };
                let mut corner = |east: usize, north: usize| {
                    let place = (column + east, row + north);
                    *corners.entry(place).or_insert_with(|| {
                        let along = |count: usize| f32::from(u16::try_from(count).unwrap()) * side;
                        let z = at[2] + height(place.0, place.1);
                        let number = u16::try_from(drawn.corners.len()).unwrap();
                        drawn
                            .corners
                            .push([at[0] + along(place.0), at[1] + along(place.1), z]);
                        number
                    })
                };
                let [sw, se, ne, nw] = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                let first = u16::try_from(drawn.triangles.len()).unwrap();
                drawn.squares.insert((column, row), first);
                for corners in [[sw, se, ne], [sw, ne, nw]] {
                    let edges = [-1; 3];
                    drawn.triangles.push(Facet {
                        corners,
                        edges,
                        marks,
                    });
                }
            }
        }
        drawn.join_sides();
        drawn
    }

    /// Two triangles with a side of the same corners become neighbours.
    pub fn join_sides(&mut self) {
        let mut seen: BTreeMap<[u16; 2], (usize, usize)> = BTreeMap::new();
        for triangle in 0..self.triangles.len() {
            for side in 0..3 {
                let corners = self.triangles[triangle].corners;
                let mut ends = [corners[side], corners[(side + 1) % 3]];
                ends.sort_unstable();
                if let Some((other, its)) = seen.insert(ends, (triangle, side)) {
                    self.triangles[triangle].edges[side] = i16::try_from(other).unwrap();
                    self.triangles[other].edges[its] = i16::try_from(triangle).unwrap();
                }
            }
        }
    }

    /// The numbers of the two triangles of a square.
    pub fn at(&self, column: usize, row: usize) -> [u16; 2] {
        let first = self.squares[&(column, row)];
        [first, first + 1]
    }

    /// Joins the sides at which the ground of both ends and whose corners lie on each other, for a mesh and one more with
    /// their numbers.
    pub fn join(one: (&mut Self, u32), other: (&mut Self, u32)) {
        let ((one, its_number), (other, number)) = (one, other);
        let mut pairs = Vec::new();
        for (ours, theirs) in one
            .ends()
            .into_iter()
            .flat_map(|ours| other.ends().into_iter().map(move |theirs| (ours, theirs)))
        {
            let ([a, b], [c, d]) = (ours.2, theirs.2);
            if (a, b) == (d, c) || (a, b) == (c, d) {
                pairs.push((ours, theirs));
            }
        }
        assert!(!pairs.is_empty(), "nothing to join");
        for ((triangle, side, _), (theirs, its, _)) in pairs {
            one.leads_out(triangle, side, (0, number, u16::try_from(theirs).unwrap()));
            other.leads_out(
                theirs,
                its,
                (0, its_number, u16::try_from(triangle).unwrap()),
            );
        }
    }

    /// Every side at which the ground ends: its triangle, its number and where its two corners are.
    pub fn ends(&self) -> Vec<(usize, usize, [[f32; 3]; 2])> {
        let mut ends = Vec::new();
        for (number, triangle) in self.triangles.iter().enumerate() {
            for side in 0..3 {
                if triangle.edges[side] == -1 {
                    let corner =
                        |at: usize| self.corners[usize::from(triangle.corners[(side + at) % 3])];
                    ends.push((number, side, [corner(0), corner(1)]));
                }
            }
        }
        ends
    }

    /// This side of a triangle leads to another mesh from now on.
    pub fn leads_out(&mut self, triangle: usize, side: usize, link: (u32, u32, u16)) {
        let number = i16::try_from(self.links.len()).unwrap();
        self.links.push(link);
        let triangle = &mut self.triangles[triangle];
        triangle.edges[side] = number;
        triangle.marks |= 1 << side;
    }

    /// The record of the mesh, on the floor of this cell.
    pub fn record(&self, form_id: u32, cell: u32) -> RecordSpec {
        let count = |count: usize| u32::try_from(count).unwrap();
        let data = [
            cell,
            count(self.corners.len()),
            count(self.triangles.len()),
            count(self.links.len()),
            0,
            count(self.doors.len()),
        ];
        let corners = self.corners.iter().flatten().flat_map(|n| n.to_le_bytes());
        let triangles = self.triangles.iter().flat_map(|triangle| {
            let edges = triangle.edges.map(i16::cast_unsigned);
            let numbers = triangle.corners.into_iter().chain(edges);
            let numbers = numbers.chain([triangle.marks, 0]);
            numbers.flat_map(u16::to_le_bytes)
        });
        let links = self.links.iter().flat_map(|(kind, mesh, triangle)| {
            let ids = [*kind, *mesh].map(u32::to_le_bytes);
            [&ids.concat()[..], &triangle.to_le_bytes()].concat()
        });
        let doors = self.doors.iter().flat_map(|(door, triangle)| {
            [
                &door.to_le_bytes()[..],
                &triangle.to_le_bytes(),
                &[0xaa, 0xaa],
            ]
            .concat()
        });
        let mut record = RecordSpec::new(b"NAVM", form_id)
            .sub(b"NVER", &11_u32.to_le_bytes())
            .sub(b"DATA", &data.map(u32::to_le_bytes).concat())
            .sub(b"NVVX", &corners.collect::<Vec<_>>())
            .sub(b"NVTR", &triangles.collect::<Vec<_>>());
        if !self.doors.is_empty() {
            record = record.sub(b"NVDP", &doors.collect::<Vec<_>>());
        }
        if !self.links.is_empty() {
            record = record.sub(b"NVEX", &links.collect::<Vec<_>>());
        }
        record
    }
}

/// The placed reference as a door that leads to `other`, where somebody arrives at `to` and is turned by so many radians.
pub fn teleport(record: RecordSpec, other: u32, to: [f32; 3], turn: f32) -> RecordSpec {
    let [x, y, z] = to;
    let place = [x, y, z, 0.0, 0.0, turn].map(f32::to_le_bytes).concat();
    record.sub(
        b"XTEL",
        &[&other.to_le_bytes()[..], &place, &[0; 4]].concat(),
    )
}
