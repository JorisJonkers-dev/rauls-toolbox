// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of the shapes of an object LOD block: a block of three shapes, built in code, with the
//! words that the input names changed. The reader never panics, and gives no more vertices than the file holds.
//!
//! The input is a list of changes of 6 bytes: the place as a little-endian `u16`, then the four bytes to put there.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::{Body, NifFile, ObjectBlock, SEGMENTS, object_block_shapes, read_object_shapes};

static BLOCK: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let vertices = [[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 50.0]];
    let up = [[0.0, 0.0, 1.0]; 3];
    let mut segment_triangles = [0; SEGMENTS];
    segment_triangles[2] = 1;
    let shape = |glow| ObjectBlock {
        origin: (4096.0, 0.0),
        vertices: &vertices,
        normals: &up,
        tangents: &up,
        bitangents: &up,
        uv: &[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        indices: &[0, 1, 2],
        segment_triangles,
        textures: ["made_up.dds", "made_up_n.dds"],
        glow,
    };
    object_block_shapes(&[shape(None), shape(None), shape(Some("made_up_g.dds"))])
        .and_then(|file| file.write())
        .expect("a sound block")
});

fuzz_target!(|data: &[u8]| {
    let mut bytes = BLOCK.clone();
    for change in data.chunks_exact(6) {
        let at = usize::from(u16::from_le_bytes([change[0], change[1]]));
        if let Some(word) = bytes.get_mut(at..at + 4) {
            word.copy_from_slice(&change[2..]);
        }
    }
    let Ok(file) = NifFile::read(&bytes) else {
        return;
    };
    let held: usize = file
        .blocks
        .iter()
        .map(|b| match &b.body {
            Body::TriShapeData(d) => d.geometry.vertices.as_ref().map_or(0, Vec::len),
            _ => 0,
        })
        .sum();
    if let Ok(shapes) = read_object_shapes(&file) {
        assert!(shapes.iter().map(|s| s.vertices.len()).sum::<usize>() <= held);
    }
});
