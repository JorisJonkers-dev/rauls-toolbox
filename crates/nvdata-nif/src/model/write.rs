// SPDX-License-Identifier: GPL-3.0-only
//! A file from a model that was made in code, for tests, examples and tools.

use std::collections::HashMap;

use super::{Alpha, HIDDEN, Model, ModelPart, Transform};
use crate::block::{
    AvObject, Body, GeometryData, NiAlphaProperty, NiNode, NiTriShape, NiTriShapeData, ObjectNet,
    Profile, names,
};
use crate::error::{NifError, Result};
use crate::file::{Block, NifFile};
use crate::io::{put_f32s, put_i32, put_sized_string, put_u16, put_u32};
use crate::terrain::file_header;

/// Flags of a node and of a shape that is shown. The common value by the documentation of `PyFFI` (claim M1).
const SHOWN: u32 = 0x0e;

fn net(name: i32) -> ObjectNet {
    ObjectNet {
        name,
        extra_data: Vec::new(),
        controller: -1,
    }
}

/// What nodes and shapes begin with.
pub(crate) fn av(name: i32, hidden: bool, transform: &Transform) -> AvObject {
    AvObject {
        net: net(name),
        flags: if hidden { SHOWN | HIDDEN } else { SHOWN },
        translation: transform.translation,
        rotation: std::array::from_fn(|at| transform.rotation[at / 3][at % 3]),
        scale: transform.scale,
        properties: Vec::new(),
        collision_object: -1,
    }
}

impl Model {
    /// A file with this model: a node with one shape for each part. [`Model::of`] gives the same model for it, when no
    /// path is empty at the end of a list. What is [left out](Model::left_out) is not in it.
    ///
    /// # Errors
    /// [`NifError::Inconsistent`] when the lists of a part do not fit together, a part has more than 65,535 vertices or
    /// triangles, or a part without light has more than one texture.
    pub fn to_file(&self) -> Result<NifFile> {
        let mut out = Blocks::default();
        out.add(b"BSFadeNode", Body::Opaque(Vec::new()))?;
        let mut children = Vec::new();
        for part in &self.parts {
            children.push(out.shape(part, av(-1, false, &part.transform), -1)?);
        }
        let node = NiNode {
            av: av(-1, false, &Transform::default()),
            children,
            effects: Vec::new(),
        };
        let root = Body::Node(node).write(Profile {
            user_version: 11,
            user_version2: 34,
        })?;
        out.list[0].body = Body::Opaque(root);
        Ok(out.file(vec![0]))
    }
}

/// The blocks of a file that is being made.
#[derive(Default)]
pub(crate) struct Blocks {
    types: Vec<&'static [u8]>,
    pub list: Vec<Block>,
    strings: Vec<Vec<u8>>,
    /// The places of the strings.
    known: HashMap<Vec<u8>, i32>,
}

impl Blocks {
    pub(crate) fn file(self, roots: Vec<i32>) -> NifFile {
        let mut header = file_header(&self.types);
        header.strings = self.strings;
        NifFile {
            header,
            blocks: self.list,
            roots,
        }
    }

    /// The place of a text in the string table, or -1 for an empty one.
    pub(crate) fn text(&mut self, text: &str) -> Result<i32> {
        if text.is_empty() {
            return Ok(-1);
        }
        if let Some(known) = self.known.get(text.as_bytes()) {
            return Ok(*known);
        }
        let at = i32::try_from(self.strings.len()).map_err(|_| NifError::Inconsistent("texts"))?;
        self.strings.push(text.as_bytes().to_vec());
        self.known.insert(text.as_bytes().to_vec(), at);
        Ok(at)
    }

    /// Adds a block and gives the link to it.
    pub(crate) fn add(&mut self, kind: &'static [u8], body: Body) -> Result<i32> {
        let known = self.types.iter().position(|one| *one == kind);
        let index = known.unwrap_or_else(|| {
            self.types.push(kind);
            self.types.len() - 1
        });
        let type_index = u16::try_from(index).map_err(|_| NifError::Inconsistent("types"))?;
        self.list.push(Block { type_index, body });
        i32::try_from(self.list.len() - 1).map_err(|_| NifError::Inconsistent("blocks"))
    }

    /// The blocks of a shape. `av` is without its properties.
    pub(crate) fn shape(&mut self, part: &ModelPart, av: AvObject, skin: i32) -> Result<i32> {
        let mut properties = vec![self.shader(part)?];
        if part.alpha != Alpha::default() {
            let property = NiAlphaProperty {
                net: net(-1),
                flags: alpha_flags(part.alpha),
                threshold: part.alpha.test.map_or(0, |test| test.threshold),
            };
            properties.push(self.add(names::ALPHA_PROPERTY, Body::AlphaProperty(property))?);
        }
        if part.double_sided {
            let mut stencil = shared();
            put_u16(&mut stencil, 3 << 10); // draw both sides
            put_u32(&mut stencil, 0);
            put_u32(&mut stencil, u32::MAX);
            properties.push(self.add(b"NiStencilProperty", Body::Opaque(stencil))?);
        }
        let data = self.add(names::TRI_SHAPE_DATA, Body::TriShapeData(data(part)?))?;
        let shape = NiTriShape {
            av: AvObject { properties, ..av },
            data,
            skin_instance: skin,
            material_names: Vec::new(),
            material_extra_data: Vec::new(),
            active_material: -1,
            material_needs_update: 0,
            shader_property: -1,
            alpha_property: -1,
        };
        self.add(names::TRI_SHAPE, Body::TriShape(shape))
    }

    // source: nif-no-lighting-property-layout, game-lod-object-block-nif, nif-texture-set
    fn shader(&mut self, part: &ModelPart) -> Result<i32> {
        let mut out = shared();
        put_u16(&mut out, 1);
        put_u32(&mut out, if part.unlit { 33 } else { 1 });
        put_u32(&mut out, 1 << 31); // hidden behind nearer things
        put_u32(&mut out, 1 | u32::from(part.colours.is_some()) << 5);
        put_f32s(&mut out, &[1.0]);
        put_u32(&mut out, 3); // a texture goes on at its edges
        if part.unlit {
            let [path] = &part.textures[..] else {
                return Err(NifError::Inconsistent(
                    "a part without light has one texture",
                ));
            };
            put_sized_string(&mut out, path.as_bytes(), "texture path")?;
            put_f32s(&mut out, &[-1.0; 4]);
            return self.add(b"BSShaderNoLightingProperty", Body::Opaque(out));
        }
        let set = if part.textures.is_empty() {
            -1
        } else {
            let mut set = Vec::new();
            let count = part.textures.len().max(6);
            put_u32(&mut set, u32::try_from(count).unwrap_or(u32::MAX));
            for slot in 0..count {
                let path = part.textures.get(slot).map_or("", String::as_str);
                put_sized_string(&mut set, path.as_bytes(), "texture path")?;
            }
            self.add(b"BSShaderTextureSet", Body::Opaque(set))?
        };
        put_i32(&mut out, set);
        put_f32s(&mut out, &[0.0, 0.0, 8.0, 1.0]);
        self.add(b"BSShaderPPLightingProperty", Body::Opaque(out))
    }
}

/// The fields that every property begins with, all empty.
fn shared() -> Vec<u8> {
    let mut out = Vec::new();
    put_i32(&mut out, -1);
    put_u32(&mut out, 0);
    put_i32(&mut out, -1);
    out
}

// source: nif-alpha-flags
fn alpha_flags(alpha: Alpha) -> u16 {
    // Mixed by its alpha (bit 0): the source by it (6 in bits 1 to 4), and what is behind by the rest (7 in bits 5 to 8).
    let blend = if alpha.blend { 0x00ed } else { 0 };
    // Cut off by its alpha (bit 9), with the function in bits 10 to 12. No two of these fields share a bit.
    let test = alpha
        .test
        .map_or(0, |test| 0x0200 + (u16::from(test.function & 7) << 10));
    blend + test
}

pub(crate) fn data(part: &ModelPart) -> Result<NiTriShapeData> {
    let short = |length| u16::try_from(length).map_err(|_| NifError::Inconsistent("a large part"));
    let triangles = short(part.triangles.len())?;
    let length = |v: &[f32; 3]| v.iter().map(|n| n * n).sum::<f32>().sqrt();
    Ok(NiTriShapeData {
        geometry: GeometryData {
            group_id: 0,
            num_vertices: short(part.positions.len())?,
            keep_flags: 0,
            compress_flags: 0,
            vertices: Some(part.positions.clone()),
            vector_flags: u16::from(part.uv.is_some()),
            material_crc: 0,
            normals: part.normals.clone(),
            tangents: None,
            center: [0.0; 3],
            radius: part.positions.iter().map(length).fold(0.0, f32::max),
            vertex_colors: part.colours.clone(),
            uv_sets: part.uv.iter().cloned().collect(),
            consistency: 0x4000,
            additional_data: -1,
        },
        num_triangles: triangles,
        num_triangle_points: u32::from(triangles) * 3,
        triangles: Some(part.triangles.clone()),
        match_groups: Vec::new(),
    })
}
