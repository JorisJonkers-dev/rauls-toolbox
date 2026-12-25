// SPDX-License-Identifier: GPL-3.0-only
//! The static geometry of a model as plain data: its parts with their place, their triangles and the paths of their
//! textures.
//!
//! The README of this crate has the claims behind it (M1 to M8). What this reader does not know is never guessed: it is
//! left out, and [`Model::left_out`] names it.

mod property;
mod write;

use std::borrow::Cow;
use std::collections::HashSet;
use std::fmt;

use crate::block::{Body, GeometryData, NiNode, NiTriShape, read_node, read_tri_shape};
use crate::error::NifError;
use crate::file::NifFile;
use crate::io::Reader;
use property::Look;

/// The most vertices of one model. A block of vertices has 65,535 at most, but many shapes may name one block, so a
/// small file could ask for any number. This many take some 100 MiB. The number is a choice of this reader:
/// `[hypothesis]` no model of the game or of a mod comes near it.
pub const MAX_VERTICES: usize = 1 << 21;

/// The most triangles of one model, for the same reason.
pub const MAX_TRIANGLES: usize = 1 << 22;

/// The most parts of one model, because each has its own copy of the paths of its textures.
pub const MAX_PARTS: usize = 1 << 13;

/// The most properties of one shape. There is one of each type, and the game has some ten types.
const MAX_PROPERTIES: usize = 64;

/// The longest name of a block type that [`LeftOut::kind`] repeats, in bytes.
const MAX_KIND: usize = 64;

/// The newest stream that is read: the second user version of Fallout: New Vegas. A later one belongs to a later game,
/// whose shapes name their textures in another way.
const NEWEST_STREAM: u32 = 34;

/// Blocks that begin like a `NiNode` and only group what is below them (claim M2).
const NODES: [&[u8]; 4] = [
    b"BSFadeNode",
    b"BSMultiBoundNode",
    b"BSOrderedNode",
    b"BSValueNode",
];

/// A block that begins like a `NiTriShape` (claim M3).
const SEGMENTED_SHAPE: &[u8] = b"BSSegmentedTriShape";

/// What can be drawn of a model without knowing how it moves.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Model {
    /// The parts, in the order of the tree.
    pub parts: Vec<ModelPart>,
    /// What the file has besides them, each block once, in the order in which it was come upon.
    pub left_out: Vec<LeftOut>,
}

/// One shape of a model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelPart {
    /// From the space of the part to that of the model.
    pub transform: Transform,
    /// The places of the vertices, in units of the game.
    pub positions: Vec<[f32; 3]>,
    /// One direction for each vertex, when the file has them. A direction can have any length.
    pub normals: Option<Vec<[f32; 3]>>,
    /// One place in the texture for each vertex, when the file has them.
    pub uv: Option<Vec<[f32; 2]>>,
    /// Red, green, blue and alpha for each vertex, when the file has them and its shader block asks for them (claim M6).
    pub colours: Option<Vec<[f32; 4]>>,
    /// Every number is that of a vertex. The front is where the corners go round counter-clockwise (claim M7).
    pub triangles: Vec<[u16; 3]>,
    /// The paths of the textures as they are written, by their slot (claim M5). An empty one means no texture.
    pub textures: Vec<String>,
    /// Whether light falls on it. Without that the texture is seen as it is.
    pub unlit: bool,
    /// Whether it is seen from behind too (claim M7).
    pub double_sided: bool,
    /// What its alpha does.
    pub alpha: Alpha,
}

/// The slot of the colours in [`ModelPart::textures`].
pub const COLOUR_SLOT: usize = 0;
/// The slot of the directions of the surface in [`ModelPart::textures`].
pub const NORMAL_SLOT: usize = 1;

impl ModelPart {
    /// The path of the texture in a slot, when there is one.
    #[must_use]
    pub fn texture(&self, slot: usize) -> Option<&str> {
        let path = self.textures.get(slot)?.as_str();
        (!path.is_empty()).then_some(path)
    }
}

/// What the alpha of a part does (claim M8). The numbers are those of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Alpha {
    /// It is mixed with what is behind it.
    pub blend: bool,
    /// Where the test fails nothing is drawn.
    pub test: Option<AlphaTest>,
}

/// A comparison of the alpha with a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlphaTest {
    /// Which comparison, from 0 to 7 (claim M8).
    pub function: u8,
    /// What it is compared with. 255 stands for 1.
    pub threshold: u8,
}

/// A turn, then a scale, then a move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// Each coordinate of the result is one row times the vector (claim M4).
    pub rotation: [[f32; 3]; 3],
    /// The same in all directions.
    pub scale: f32,
    /// The place of the origin.
    pub translation: [f32; 3],
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale: 1.0,
            translation: [0.0; 3],
        }
    }
}

impl Transform {
    /// Turns a direction. Its length stays.
    #[must_use]
    pub fn direction(&self, v: [f32; 3]) -> [f32; 3] {
        self.rotation
            .map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
    }

    /// Where a point is after it.
    #[must_use]
    pub fn point(&self, v: [f32; 3]) -> [f32; 3] {
        let turned = self.direction(v);
        std::array::from_fn(|axis| turned[axis] * self.scale + self.translation[axis])
    }

    /// First `inner`, then this one.
    #[must_use]
    pub fn after(&self, inner: &Self) -> Self {
        let column = |k: usize| self.direction(inner.rotation.map(|row| row[k]));
        let columns = [column(0), column(1), column(2)];
        Self {
            rotation: std::array::from_fn(|row| columns.map(|column| column[row])),
            scale: self.scale * inner.scale,
            translation: self.point(inner.translation),
        }
    }

    fn of(av: &crate::block::AvObject) -> Self {
        let r = &av.rotation;
        Self {
            rotation: [[r[0], r[1], r[2]], [r[3], r[4], r[5]], [r[6], r[7], r[8]]],
            scale: av.scale,
            translation: av.translation,
        }
    }

    fn is_finite(&self) -> bool {
        self.rotation.as_flattened().iter().all(|n| n.is_finite())
            && self.scale.is_finite()
            && self.translation.iter().all(|n| n.is_finite())
    }
}

/// Something of the file that is not in the parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    /// The number of its block.
    pub block: usize,
    /// The name of the type of that block. It is a text of the file, cut to 64 bytes.
    pub kind: String,
    /// Why.
    pub why: Why,
}

/// Why something is not in the parts of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Why {
    /// This reader does not know the type. What is below it is left out with it.
    Unknown,
    /// A shape that a skeleton moves.
    Skin,
    /// A shape or a node that the file says not to show, with what is below it (claim M1).
    Hidden,
    /// A shape without a triangle.
    Empty,
    /// What makes a part move. The part is there, and rests.
    Movement,
    /// The body for the physics of the game.
    Physics,
    /// A property that this reader does not know, or one of a node. The parts are there without it.
    Property,
}

/// Why nothing is read of a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// The file does not read.
    File(NifError),
    /// A file of a later game, whose second user version this is. Its container reads, and its models do not.
    LaterGame(u32),
    /// A block does not say what it needs to.
    Block {
        /// Block index.
        block: usize,
        /// What is wrong with it.
        what: &'static str,
    },
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::LaterGame(version) => write!(
                f,
                "the second user version is {version}, a file of a later game than Fallout: New Vegas (34)"
            ),
            Self::Block { block, what } => write!(f, "block {block} {what}"),
        }
    }
}

impl std::error::Error for ModelError {}

impl From<NifError> for ModelError {
    fn from(error: NifError) -> Self {
        Self::File(error)
    }
}

type Result<T> = std::result::Result<T, ModelError>;

impl Model {
    /// Reads the model of a file. Bytes behind the footer are ignored, as [`NifFile::read_ignoring_trailing_bytes`]
    /// does it.
    ///
    /// A file without a part that can be drawn is no error: a model may have nothing but an effect.
    ///
    /// # Errors
    /// See [`Model::of`], and those of the container.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(&NifFile::read_ignoring_trailing_bytes(bytes)?)
    }

    /// The model of a file that was read.
    ///
    /// # Errors
    /// [`ModelError::LaterGame`] for a file of a later game. [`ModelError::Block`] when a block is in the tree twice,
    /// which could be a circle, names one that is not there or is of another type, is too short, has a number that is
    /// not finite, or a triangle without its vertices, and when the model has more than [`MAX_PARTS`], [`MAX_VERTICES`] or [`MAX_TRIANGLES`].
    pub fn of(file: &NifFile) -> Result<Self> {
        let stream = file.header.profile().user_version2;
        if stream > NEWEST_STREAM {
            return Err(ModelError::LaterGame(stream));
        }
        let mut walk = Walk {
            file,
            model: Self::default(),
            seen: HashSet::new(),
            told: HashSet::new(),
            vertices: 0,
            triangles: 0,
        };
        // The next one is at the end.
        let mut waiting = Vec::new();
        for root in file.roots.iter().rev() {
            if let Some(block) = walk.link(0, *root)? {
                waiting.push((block, Transform::default()));
            }
        }
        while let Some((block, outer)) = waiting.pop() {
            walk.visit(block, &outer, &mut waiting)?;
        }
        Ok(walk.model)
    }
}

/// The way through the tree of a file.
struct Walk<'a> {
    file: &'a NifFile,
    model: Model,
    /// The nodes and the shapes.
    seen: HashSet<usize>,
    /// The blocks that are in [`Model::left_out`].
    told: HashSet<usize>,
    vertices: usize,
    triangles: usize,
}

const fn wrong(block: usize, what: &'static str) -> ModelError {
    ModelError::Block { block, what }
}

impl<'a> Walk<'a> {
    /// The block that another one names.
    fn link(&self, from: usize, link: i32) -> Result<Option<usize>> {
        if link == -1 {
            return Ok(None);
        }
        let block = usize::try_from(link).ok();
        let there = block.filter(|block| *block < self.file.blocks.len());
        there
            .map(Some)
            .ok_or(wrong(from, "names a block that is not there"))
    }

    fn body(&self, block: usize) -> &'a Body {
        &self.file.blocks[block].body
    }

    /// The name of the type of a block. A file that was made in code may have a number without one.
    fn kind(&self, block: usize) -> &'a [u8] {
        let index = usize::from(self.file.blocks[block].type_index);
        let types = &self.file.header.block_types;
        types.get(index).map_or(b"", Vec::as_slice)
    }

    fn leave_out(&mut self, block: usize, why: Why) {
        if !self.told.insert(block) {
            return;
        }
        let kind = self.kind(block);
        let kind = String::from_utf8_lossy(&kind[..kind.len().min(MAX_KIND)]).into_owned();
        self.model.left_out.push(LeftOut { block, kind, why });
    }

    /// Names the block of a link, when there is one.
    fn leave_out_link(&mut self, from: usize, link: i32, why: Why) -> Result<()> {
        if let Some(block) = self.link(from, link)? {
            self.leave_out(block, why);
        }
        Ok(())
    }

    /// The fields that a block of this type begins with, when it is a node that only groups.
    fn node(&self, block: usize) -> Result<Option<Cow<'a, NiNode>>> {
        let profile = self.file.header.profile();
        Ok(match self.body(block) {
            Body::Node(node) => Some(Cow::Borrowed(node)),
            Body::Opaque(bytes) if NODES.contains(&self.kind(block)) => {
                let node = read_node(&mut Reader::new(bytes), profile);
                Some(Cow::Owned(node.map_err(|_| misfit(block))?))
            }
            _ => None,
        })
    }

    /// The same for a shape.
    fn shape(&self, block: usize) -> Result<Option<Cow<'a, NiTriShape>>> {
        let profile = self.file.header.profile();
        Ok(match self.body(block) {
            Body::TriShape(shape) | Body::TriStrips(shape) => Some(Cow::Borrowed(shape)),
            Body::Opaque(bytes) if self.kind(block) == SEGMENTED_SHAPE => {
                let shape = read_tri_shape(&mut Reader::new(bytes), profile);
                Some(Cow::Owned(shape.map_err(|_| misfit(block))?))
            }
            _ => None,
        })
    }

    fn visit(
        &mut self,
        block: usize,
        outer: &Transform,
        waiting: &mut Vec<(usize, Transform)>,
    ) -> Result<()> {
        if !self.seen.insert(block) {
            return Err(wrong(block, "is in the tree twice"));
        }
        if let Some(node) = self.node(block)? {
            let Some(transform) = self.place(block, &node.av, outer)? else {
                return Ok(());
            };
            for property in &node.av.properties {
                self.leave_out_link(block, *property, Why::Property)?;
            }
            for child in node.children.iter().rev() {
                if let Some(child) = self.link(block, *child)? {
                    waiting.push((child, transform));
                }
            }
        } else if let Some(shape) = self.shape(block)? {
            if let Some(transform) = self.place(block, &shape.av, outer)? {
                self.part(block, &shape, transform)?;
            }
        } else {
            self.leave_out(block, Why::Unknown);
        }
        Ok(())
    }

    /// Where a node or a shape is in the model, or nothing when it is hidden.
    fn place(
        &mut self,
        block: usize,
        av: &crate::block::AvObject,
        outer: &Transform,
    ) -> Result<Option<Transform>> {
        // Claim M1.
        const HIDDEN: u32 = 1;
        if av.flags & HIDDEN != 0 {
            self.leave_out(block, Why::Hidden);
            return Ok(None);
        }
        self.leave_out_link(block, av.net.controller, Why::Movement)?;
        self.leave_out_link(block, av.collision_object, Why::Physics)?;
        let transform = outer.after(&Transform::of(av));
        if transform.is_finite() {
            Ok(Some(transform))
        } else {
            Err(wrong(block, "has a place that is no number"))
        }
    }

    fn part(&mut self, block: usize, shape: &NiTriShape, transform: Transform) -> Result<()> {
        if self.link(block, shape.skin_instance)?.is_some() {
            self.leave_out(block, Why::Skin);
            return Ok(());
        }
        let Some(data) = self.link(block, shape.data)? else {
            self.leave_out(block, Why::Empty);
            return Ok(());
        };
        let (geometry, triangles) = match self.body(data) {
            Body::TriShapeData(data) => {
                let triangles = data.triangles.as_deref().unwrap_or_default();
                (&data.geometry, Cow::Borrowed(triangles))
            }
            Body::TriStripsData(data) => (&data.geometry, Cow::Owned(data.to_triangles())),
            _ => return Err(wrong(block, "names no geometry as its data")),
        };
        let positions = geometry.vertices.as_deref().unwrap_or_default();
        if triangles.is_empty() {
            self.leave_out(block, Why::Empty);
            return Ok(());
        }
        if self.model.parts.len() == MAX_PARTS {
            return Err(wrong(block, "gives the model more parts than are read"));
        }
        self.vertices += positions.len();
        self.triangles += triangles.len();
        if self.vertices > MAX_VERTICES || self.triangles > MAX_TRIANGLES {
            return Err(wrong(block, "gives the model more geometry than is read"));
        }
        check(data, geometry, positions, &triangles)?;
        let look = self.look(block, shape)?;
        self.model.parts.push(ModelPart {
            transform,
            positions: positions.to_vec(),
            normals: geometry.normals.clone(),
            uv: geometry.uv_sets.first().cloned(),
            colours: geometry.vertex_colors.clone().filter(|_| look.coloured),
            triangles: triangles.into_owned(),
            textures: look.textures,
            unlit: look.unlit,
            double_sided: look.double_sided,
            alpha: look.alpha,
        });
        Ok(())
    }

    /// What the properties of a shape say.
    fn look(&mut self, block: usize, shape: &NiTriShape) -> Result<Look> {
        let mut look = Look::default();
        if shape.av.properties.len() > MAX_PROPERTIES {
            return Err(wrong(block, "has more properties than are read"));
        }
        for link in &shape.av.properties {
            let Some(property) = self.link(block, *link)? else {
                continue;
            };
            let set = look.read(self.kind(property), self.body(property));
            match set.map_err(|_| misfit(property))? {
                property::Read::Whole => {}
                property::Read::Unknown => self.leave_out(property, Why::Property),
                property::Read::TextureSet(link) => {
                    let Some(set) = self.link(property, link)? else {
                        continue;
                    };
                    look.textures = property::texture_set(self.kind(set), self.body(set))
                        .map_err(|what| wrong(set, what))?;
                }
            }
        }
        Ok(look)
    }
}

const fn misfit(block: usize) -> ModelError {
    wrong(block, "does not have the fields of its type")
}

/// Whether the geometry can be drawn as it is.
fn check(
    block: usize,
    geometry: &GeometryData,
    positions: &[[f32; 3]],
    triangles: &[[u16; 3]],
) -> Result<()> {
    let finite = |numbers: &[f32]| numbers.iter().all(|number| number.is_finite());
    let normals = geometry.normals.as_deref().unwrap_or_default();
    let uv = geometry.uv_sets.first().map_or(&[][..], Vec::as_slice);
    let colours = geometry.vertex_colors.as_deref().unwrap_or_default();
    let all = finite(positions.as_flattened())
        && finite(normals.as_flattened())
        && finite(uv.as_flattened())
        && finite(colours.as_flattened());
    if !all {
        return Err(wrong(
            block,
            "has a vertex with something that is no number",
        ));
    }
    let corners = triangles.as_flattened().iter();
    if corners.copied().max().map_or(0, usize::from) >= positions.len() {
        return Err(wrong(
            block,
            "has a triangle with a vertex that is not there",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
