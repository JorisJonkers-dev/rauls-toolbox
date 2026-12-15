// SPDX-License-Identifier: GPL-3.0-only
//! Bytes of the generated assets: meshes (boxes written with the NIF writer), textures (every compression kind the
//! DDS writer has), sound stubs and filler. Every byte comes from parameters and a seed; nothing is taken from a game
//! file or a mod.

use nvdata_dds::{EncodeOptions, Filter, Format, Image, Quality, encode};
use nvdata_nif::{
    AvObject, Block, Body, ExportInfo, GeometryData, Header, NiNode, NiTriShape, NiTriStripsData,
    NifFile, ObjectNet,
};
use nvdata_testkit::image::{gradient_rgba, noise_rgba};
use nvdata_testkit::rng::Rng;

use crate::model::{Asset, Shape};

fn av(properties: Vec<i32>) -> AvObject {
    AvObject {
        net: ObjectNet {
            name: -1,
            extra_data: vec![],
            controller: -1,
        },
        flags: 14,
        translation: [0.0; 3],
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        scale: 1.0,
        properties,
        collision_object: -1,
    }
}

/// The bytes of a box mesh: a node, a triangle-strip shape over the box's eight corners, a lighting property and a
/// texture set that names `texture`. The block layout is the one the object-LOD reader of this repository reads.
///
/// # Panics
/// Never for a box (the writer refuses only inconsistent files).
#[must_use]
pub fn mesh_bytes(shape: Shape, texture: &str) -> Vec<u8> {
    let (h, top) = (shape.half, shape.height);
    let vertices = vec![
        [-h, -h, 0.0],
        [-h, -h, top],
        [h, -h, 0.0],
        [h, -h, top],
        [h, h, 0.0],
        [h, h, top],
        [-h, h, 0.0],
        [-h, h, top],
    ];
    let uv: Vec<[f32; 2]> = (0..8u8)
        .map(|k| [f32::from(k % 2), f32::from((k / 2) % 2)])
        .collect();
    let strip: Vec<u16> = vec![0, 1, 2, 3, 4, 5, 6, 7, 0, 1];
    let node = NiNode {
        av: av(vec![]),
        children: vec![1],
        effects: vec![],
    };
    let tri_shape = NiTriShape {
        av: av(vec![3]),
        data: 2,
        skin_instance: -1,
        material_names: vec![],
        material_extra_data: vec![],
        active_material: 0,
        material_needs_update: 0,
        shader_property: -1,
        alpha_property: -1,
    };
    let data = NiTriStripsData {
        geometry: GeometryData {
            group_id: 0,
            num_vertices: 8,
            keep_flags: 0,
            compress_flags: 0,
            vertices: Some(vertices),
            vector_flags: 1,
            material_crc: 0,
            normals: None,
            tangents: None,
            center: [0.0; 3],
            radius: 0.0,
            vertex_colors: None,
            uv_sets: vec![uv],
            consistency: 0,
            additional_data: -1,
        },
        num_triangles: 8,
        strips: Some(vec![strip]),
    };
    let mut lighting = Vec::new();
    for v in [u32::MAX, 0, u32::MAX] {
        lighting.extend_from_slice(&v.to_le_bytes());
    }
    lighting.extend_from_slice(&[0; 42]);
    lighting[34..38].copy_from_slice(&4_u32.to_le_bytes());
    let mut set = 6_u32.to_le_bytes().to_vec();
    for p in [texture, ""] {
        set.extend_from_slice(&u32::try_from(p.len()).unwrap_or(0).to_le_bytes());
        set.extend_from_slice(p.as_bytes());
    }
    set.extend_from_slice(&[0; 16]);
    let types: Vec<Vec<u8>> = [
        &b"NiNode"[..],
        b"NiTriStrips",
        b"NiTriStripsData",
        b"BSShaderPPLightingProperty",
        b"BSShaderTextureSet",
    ]
    .iter()
    .map(|t| t.to_vec())
    .collect();
    NifFile {
        header: Header {
            user_version: 11,
            bethesda: Some((
                34,
                ExportInfo {
                    author: vec![0],
                    unknown_int: 0,
                    process_script: vec![0],
                    export_script: vec![0],
                    max_filepath: vec![],
                },
            )),
            block_types: types,
            strings: vec![],
            groups: vec![],
        },
        blocks: vec![
            Block {
                type_index: 0,
                body: Body::Node(node),
            },
            Block {
                type_index: 1,
                body: Body::TriStrips(tri_shape),
            },
            Block {
                type_index: 2,
                body: Body::TriStripsData(data),
            },
            Block {
                type_index: 3,
                body: Body::Opaque(lighting),
            },
            Block {
                type_index: 4,
                body: Body::Opaque(set),
            },
        ],
        roots: vec![0],
    }
    .write()
    .expect("a box mesh is a consistent file")
}

/// A texture of `size` by `size` pixels compressed as BC`bc` (1, 2, 3 or 5), with mip levels: a seeded tinted
/// gradient with some noise, so that no two textures are alike and every block of the image differs.
///
/// # Panics
/// For a `bc` that is none of the four, or a size the DDS writer refuses.
#[must_use]
pub fn texture_bytes(bc: u8, size: u32, seed: u64) -> Vec<u8> {
    let format = match bc {
        1 => Format::Bc1,
        2 => Format::Bc2,
        3 => Format::Bc3,
        5 => Format::Bc5,
        other => panic!("no such compression: BC{other}"),
    };
    let side = size as usize;
    let mut px = gradient_rgba(side, side);
    let noise = noise_rgba(side, side, seed);
    let mut rng = Rng::new(seed);
    let tint = [rng.below(128), rng.below(128), rng.below(128)];
    for (p, n) in px.chunks_exact_mut(4).zip(noise.chunks_exact(4)) {
        for c in 0..3 {
            let mixed = u32::from(p[c]) / 2 + tint[c] + u32::from(n[c]) / 16;
            p[c] = u8::try_from(mixed.min(255)).unwrap_or(255);
        }
        p[3] = if bc == 1 { 255 } else { n[3] | 0x80 };
    }
    encode(
        &Image::new(size, size, px).expect("a power-of-two image"),
        &EncodeOptions {
            format,
            mips: true,
            filter: Filter::Box,
            quality: Quality::Fast,
        },
    )
    .expect("the texture encodes")
}

/// A WAV file of `samples` silent 16-bit mono samples at 22 050 Hz.
#[must_use]
pub fn sound_bytes(samples: u32) -> Vec<u8> {
    let data_len = samples * 2;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&22_050_u32.to_le_bytes());
    out.extend_from_slice(&44_100_u32.to_le_bytes());
    out.extend_from_slice(&2_u16.to_le_bytes());
    out.extend_from_slice(&16_u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.resize(44 + data_len as usize, 0);
    out
}

/// `bytes` of seeded bytes.
#[must_use]
pub fn filler_bytes(bytes: usize, seed: u64) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::with_capacity(bytes + 8);
    while out.len() < bytes {
        out.extend_from_slice(&rng.next_u64().to_le_bytes());
    }
    out.truncate(bytes);
    out
}

impl Asset {
    /// The bytes of this asset.
    #[must_use]
    pub fn render(&self) -> Vec<u8> {
        match self {
            Asset::Mesh { shape, texture } => mesh_bytes(*shape, texture),
            Asset::Texture { bc, size, seed } => texture_bytes(*bc, *size, *seed),
            Asset::Sound { samples } => sound_bytes(*samples),
            Asset::Text(text) => text.as_bytes().to_vec(),
            Asset::Filler { bytes, seed } => filler_bytes(*bytes, *seed),
        }
    }
}

#[cfg(test)]
mod tests {
    use nvdata_dds::read_header;
    use nvdata_nif::NifFile;

    use super::{filler_bytes, mesh_bytes, sound_bytes, texture_bytes};
    use crate::model::Shape;

    #[test]
    fn a_mesh_reads_back_as_the_box_it_was_written_as() {
        let bytes = mesh_bytes(
            Shape {
                half: 50.0,
                height: 120.0,
            },
            "textures\\synth\\a.dds",
        );
        let file = NifFile::read(&bytes).expect("the writer's file reads");
        assert_eq!(file.blocks.len(), 5);
        assert_eq!(file.roots, vec![0]);
    }

    #[test]
    fn every_compression_kind_gives_a_header_the_reader_accepts_with_mips() {
        for (bc, size) in [(1, 64), (2, 32), (3, 128), (5, 16)] {
            let header = read_header(&texture_bytes(bc, size, 4)).expect("header");
            assert_eq!((header.width, header.height), (size, size));
            assert!(header.mip_count > 1, "BC{bc} has mips");
        }
    }

    #[test]
    fn textures_are_deterministic_per_seed_and_differ_between_seeds() {
        assert_eq!(texture_bytes(1, 32, 7), texture_bytes(1, 32, 7));
        assert_ne!(texture_bytes(1, 32, 7), texture_bytes(1, 32, 8));
    }

    #[test]
    fn a_sound_stub_is_a_wave_file_of_the_asked_length() {
        let wav = sound_bytes(100);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(wav.len(), 44 + 200);
    }

    #[test]
    fn filler_has_exactly_the_length_asked() {
        assert_eq!(filler_bytes(1001, 3).len(), 1001);
        assert_eq!(filler_bytes(1001, 3), filler_bytes(1001, 3));
    }
}
