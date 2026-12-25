// SPDX-License-Identifier: GPL-3.0-only
//! The reader of the shapes of an object LOD block on damaged and hostile blocks.

use nvdata_nif::{
    Body, MAX_TEXTURE_PATH, NifError, NifFile, ObjectBlock, SEGMENTS, object_block_shapes,
    read_object_shapes,
};
use nvdata_testkit::{covers, ids};

/// Where a shape keeps the reference to its lighting property and, with one property, to its vertices.
const VERTICES_REF: usize = 80;

/// One shape for each texture path, each with one triangle.
fn block(textures: &[&str]) -> NifFile {
    let vertices = [[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 50.0]];
    let uv = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let up = [[0.0, 0.0, 1.0]; 3];
    let mut segment_triangles = [0; SEGMENTS];
    segment_triangles[2] = 1;
    let shapes: Vec<_> = textures
        .iter()
        .map(|texture| ObjectBlock {
            origin: (4096.0, 0.0),
            vertices: &vertices,
            normals: &up,
            tangents: &up,
            bitangents: &up,
            uv: &uv,
            indices: &[0, 1, 2],
            segment_triangles,
            textures: [texture, "made_up_n.dds"],
            glow: None,
        })
        .collect();
    let written = object_block_shapes(&shapes).unwrap().write().unwrap();
    NifFile::read(&written).unwrap()
}

/// Changes a reference in a block that is kept as bytes; `at` may count from the end.
fn set_reference(file: &mut NifFile, block: usize, at: isize, to: i32) {
    let Body::Opaque(bytes) = &mut file.blocks[block].body else {
        panic!("block {block} is kept as bytes");
    };
    let at = usize::try_from(at).unwrap_or_else(|_| bytes.len() - at.unsigned_abs());
    bytes[at..at + 4].copy_from_slice(&to.to_le_bytes());
}

#[test]
fn an_object_block_names_each_shape_once() {
    covers(&[ids::formats::meshes_and_images::NIF_OBJECT_BLOCKS]);
    // The root is block 0. Each shape has four: itself, its lighting, its textures and its vertices.
    let sound = block(&["a.dds", "b.dds"]);
    assert_eq!(read_object_shapes(&sound).unwrap().len(), 2);

    // The root ends with its two children, the number of effects and one more reference.
    let mut same_shape = sound.clone();
    set_reference(&mut same_shape, 0, -12, 1);
    assert_eq!(
        read_object_shapes(&same_shape),
        Err(NifError::NamedTwice {
            what: "a shape",
            block: 1
        })
    );

    let mut same_vertices = sound.clone();
    set_reference(&mut same_vertices, 5, VERTICES_REF.cast_signed(), 4);
    assert_eq!(
        read_object_shapes(&same_vertices),
        Err(NifError::NamedTwice {
            what: "the vertices of a shape",
            block: 4
        })
    );
}

#[test]
fn shapes_may_share_their_textures_and_a_long_path_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_OBJECT_BLOCKS]);
    let mut file = block(&["a.dds", "b.dds"]);
    // The property list of a shape: its length, then the lighting property.
    set_reference(&mut file, 5, 72, 2);
    let shapes = read_object_shapes(&file).unwrap();
    assert_eq!([&shapes[0].texture, &shapes[1].texture], ["a.dds", "a.dds"]);

    let long = "x".repeat(MAX_TEXTURE_PATH);
    assert_eq!(
        read_object_shapes(&block(&[&long])).unwrap()[0].texture,
        long
    );
    let error = read_object_shapes(&block(&[&format!("{long}x")])).unwrap_err();
    assert!(
        error.to_string().contains(&MAX_TEXTURE_PATH.to_string()),
        "{error}"
    );
}

#[test]
fn one_changed_bit_of_an_object_block_gives_no_more_than_the_block_holds() {
    covers(&[ids::formats::meshes_and_images::NIF_HOSTILE_INPUT]);
    let bytes = block(&["a.dds", "b.dds"]).write().unwrap();
    let mut read = 0;
    for bit in 0..bytes.len() * 8 {
        let mut damaged = bytes.clone();
        damaged[bit / 8] ^= 1 << (bit % 8);
        let Ok(file) = NifFile::read(&damaged) else {
            continue;
        };
        let Ok(shapes) = read_object_shapes(&file) else {
            continue;
        };
        read += 1;
        assert!(shapes.iter().map(|s| s.vertices.len()).sum::<usize>() <= 6);
        assert!(shapes.iter().map(|s| s.triangles.len()).sum::<usize>() <= 2);
    }
    assert!(read > 0, "some bits do not matter to the reader");
}
