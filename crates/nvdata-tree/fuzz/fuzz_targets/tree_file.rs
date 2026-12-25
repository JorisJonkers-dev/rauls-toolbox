// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of the description of a tree.
//!
//! The input is a file. What reads is written again byte for byte, and what has no meaning is named with its place.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdata_tree::section;
use nvdata_tree::tree::Tree;

fuzz_target!(|bytes: &[u8]| {
    let Ok(sections) = section::read(bytes) else {
        assert!(Tree::read(bytes).is_err());
        return;
    };
    assert!(section::write(&sections).as_deref() == Ok(bytes));
    let Ok(tree) = Tree::of(sections) else {
        return;
    };
    for one in &tree.left_out {
        assert_eq!(bytes[one.at..one.at + 4], one.number.to_le_bytes());
    }
    let meshes = tree.parts.leaf_meshes.iter().flat_map(|all| &all.list);
    for mesh in meshes {
        let corners = mesh.triangles().unwrap_or_default();
        let corners = corners.as_flattened().iter();
        assert!(corners.copied().all(|corner| corner < mesh.vertices.len()));
    }
    let first = &tree.parts.growth.wood.levels.list;
    for level in first {
        let points = &level.length.points;
        assert!(points.iter().all(|point| point.weight.is_finite()));
    }
});
