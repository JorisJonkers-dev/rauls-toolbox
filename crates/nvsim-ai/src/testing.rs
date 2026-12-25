// SPDX-License-Identifier: GPL-3.0-only

//! What the unit tests of this crate share.

use std::sync::Arc;

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{FormKinds, FormTable};
use nvsim_testkit::{Plugins, id, schema};
use nvsim_world::Space;

use crate::ground::{Marks, Mesh, Parts, RawTriangle, joint};
use crate::made::Drawn;
use crate::{Doorway, Grounds, Piece, Spot};

/// The forms of this crate that a plugin with these records gives, and what is wrong with it.
pub fn table(records: &[RecordSpec]) -> (FormTable, Vec<String>) {
    let plugins = Plugins::new(&[("Base.esm", &[], records)]);
    let mut kinds = FormKinds::new();
    crate::forms::register(&mut kinds);
    let open = |plugin: &_| plugins.open(plugin);
    let (table, problems) =
        FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
    let problems = problems.iter().map(ToString::to_string).collect();
    (table, problems)
}

/// What is wrong with a plugin that has these records.
pub fn problems(records: &[RecordSpec]) -> Vec<String> {
    table(records).1
}

/// The mesh of a drawing, without a file.
pub fn mesh(drawn: &Drawn) -> Arc<Mesh> {
    let parts = Parts {
        corners: drawn.corners.clone(),
        triangles: drawn
            .triangles
            .iter()
            .map(|triangle| RawTriangle {
                corners: triangle.corners,
                edges: triangle.edges,
                marks: Marks(triangle.marks),
            })
            .collect(),
        links: drawn
            .links
            .iter()
            .map(|&(kind, mesh, triangle)| joint(kind, id(0, mesh), triangle))
            .collect(),
        doors: drawn
            .doors
            .iter()
            .map(|&(door, triangle)| (id(0, door), triangle))
            .collect(),
    };
    Arc::new(Mesh::new(parts).unwrap())
}

/// The room with this number.
pub fn room(local: u32) -> Space {
    Space::Inside(id(0, local))
}

/// A place in the room with this number.
pub fn spot(cell: u32, at: [f32; 3]) -> Spot {
    let space = room(cell);
    Spot { space, at }
}

/// Grounds of these drawings, each with its number and the room in which it lies.
pub fn grounds(drawings: &[(u32, u32, &Drawn)], doors: &[(u32, Doorway)]) -> Grounds {
    let pieces = drawings.iter().map(|&(number, cell, drawn)| Piece {
        id: id(0, number),
        cell: id(0, cell),
        space: room(cell),
        mesh: mesh(drawn),
    });
    let doors = doors.iter().map(|&(door, way)| (id(0, door), way));
    Grounds::new(pieces.collect(), &doors.collect())
}
