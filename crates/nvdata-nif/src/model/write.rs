// SPDX-License-Identifier: GPL-3.0-only
//! A file from a model that was made in code, for tests, examples and tools.

use std::collections::HashMap;

use super::{HIDDEN, Model, ModelPart, Transform};
use crate::block::{
    AvObject, Body, GeometryData, NiNode, NiTriShape, NiTriShapeData, ObjectNet, Profile, names,
};
use crate::error::{NifError, Result};
use crate::file::{Block, NifFile};
use crate::io::{put_u16, put_u32};
use crate::surface::{Billboard, BillboardKind};
use crate::terrain::file_header;

/// The numbers of a file of New Vegas.
pub(crate) const NEWEST: Profile = Profile {
    user_version: 11,
    user_version2: 34,
};

/// Flags of a node and of a shape that is shown. The common value by the documentation of `PyFFI` (claim M1).
const SHOWN: u32 = 0x0e;

pub(crate) fn net(name: i32) -> ObjectNet {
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
    /// A file with this model: a node with one shape for each part, or with a node that turns with the camera and has
    /// the shape. [`Model::of`] gives the same model for it, when no path is empty at the end of a list and no list of
    /// keys is, and a part without a [surface](ModelPart::surface) gets its [plain one](ModelPart::whole_surface). What
    /// is [left out](Model::left_out) is not in it.
    ///
    /// # Errors
    /// [`NifError::Inconsistent`] when the lists of a part do not fit together, a part has more than 65,535 vertices or
    /// triangles, the plain fields of a part say something else than its surface, a shader with one texture has none or
    /// more, one without textures has some, something changes that the surface does not have, a `BSValueNode` turns
    /// without its flag, and when a material has the colours that only files below stream 26 have.
    pub fn to_file(&self) -> Result<NifFile> {
        let mut out = Blocks::default();
        out.add(b"BSFadeNode", Body::Opaque(Vec::new()))?;
        let mut children = Vec::new();
        for part in &self.parts {
            children.push(match &part.billboard {
                None => out.shape(part, av(-1, false, &part.transform), -1)?,
                Some(billboard) => out.billboard(part, billboard)?,
            });
        }
        let node = NiNode {
            av: av(-1, false, &Transform::default()),
            children,
            effects: Vec::new(),
        };
        let root = Body::Node(node).write(NEWEST)?;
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

    /// Puts the content of a block to where it was added without.
    pub(crate) fn fill(&mut self, link: i32, body: Body) {
        let block = usize::try_from(link).ok();
        if let Some(block) = block.and_then(|block| self.list.get_mut(block)) {
            block.body = body;
        }
    }

    /// The blocks of a shape. `av` is without its properties.
    pub(crate) fn shape(&mut self, part: &ModelPart, av: AvObject, skin: i32) -> Result<i32> {
        let mut shape = self.shape_without_controller(part, av, skin)?;
        let link = self.add(names::TRI_SHAPE, Body::TriShape(shape.clone()))?;
        let motions = part.surface.as_ref().map_or(&[][..], |own| &own.motions);
        shape.av.net.controller = self.shown(motions, link)?;
        self.fill(link, Body::TriShape(shape));
        Ok(link)
    }

    /// Adds what a shape names, and gives the fields of the shape itself.
    pub(crate) fn shape_without_controller(
        &mut self,
        part: &ModelPart,
        av: AvObject,
        skin: i32,
    ) -> Result<NiTriShape> {
        let surface = part.whole_surface();
        let short = surface.short();
        if (short.unlit, short.double_sided, short.alpha)
            != (part.unlit, part.double_sided, part.alpha)
        {
            return Err(NifError::Inconsistent(
                "a part whose surface says something else than the part",
            ));
        }
        let properties = self.surface(&surface, &part.textures)?;
        let data = self.add(names::TRI_SHAPE_DATA, Body::TriShapeData(data(part)?))?;
        Ok(shape_of(AvObject { properties, ..av }, data, skin))
    }

    /// The same for a shape below a node that turns with the camera, and that node.
    fn billboard(&mut self, part: &ModelPart, billboard: &Billboard) -> Result<i32> {
        if billboard.place.after(&billboard.part) != part.transform {
            return Err(NifError::Inconsistent(
                "a part that is not at its place below a turning node",
            ));
        }
        let shape = self.shape(part, av(-1, false, &billboard.part), -1)?;
        let node = NiNode {
            av: av(-1, false, &billboard.place),
            children: vec![shape],
            effects: Vec::new(),
        };
        let kind = billboard.kind;
        self.add(kind.block().as_bytes(), turning(node, kind)?)
    }
}

/// The fields of a shape.
pub(crate) fn shape_of(av: AvObject, data: i32, skin: i32) -> NiTriShape {
    NiTriShape {
        av,
        data,
        skin_instance: skin,
        material_names: Vec::new(),
        material_extra_data: Vec::new(),
        active_material: -1,
        material_needs_update: 0,
        shader_property: -1,
        alpha_property: -1,
    }
}

/// The block of a node that turns with the camera.
pub(crate) fn turning(node: NiNode, kind: BillboardKind) -> Result<Body> {
    // The reader takes one without its flag for a node that rests (claim C45).
    if matches!(kind, BillboardKind::Value(flags) if flags & 1 == 0) {
        return Err(NifError::Inconsistent("a turning node without its flag"));
    }
    let mut out = Body::Node(node).write(NEWEST)?;
    match kind {
        BillboardKind::Node(mode) => put_u16(&mut out, mode),
        BillboardKind::Value(flags) => {
            put_u32(&mut out, 0);
            out.push(flags);
        }
    }
    Ok(Body::Opaque(out))
}

pub(crate) fn data(part: &ModelPart) -> Result<NiTriShapeData> {
    let short = |length| u16::try_from(length).map_err(|_| NifError::Inconsistent("a large part"));
    let triangles = short(part.triangles.len())?;
    let length = |v: &[f32; 3]| v.iter().map(|n| n * n).sum::<f32>().sqrt();
    if part.tangents.is_some() && part.normals.is_none() {
        return Err(NifError::Inconsistent("tangents without normals"));
    }
    let tangents = part.tangents.as_ref();
    // Claim C20 of the surfaces: the second number of a place comes first.
    let tangents = tangents.map(|both| (both.down.clone(), both.across.clone()));
    Ok(NiTriShapeData {
        geometry: GeometryData {
            group_id: 0,
            num_vertices: short(part.positions.len())?,
            keep_flags: 0,
            compress_flags: 0,
            vertices: Some(part.positions.clone()),
            // Bit 12 says that there are tangents (claim C19 of the surfaces).
            vector_flags: u16::from(part.uv.is_some()) | u16::from(tangents.is_some()) << 12,
            material_crc: 0,
            normals: part.normals.clone(),
            tangents,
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
