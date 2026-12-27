// SPDX-License-Identifier: GPL-3.0-only
//! The static geometry of a model as plain data: its parts with their place, their triangles and the paths of their
//! textures.
//!
//! The README of this crate has the claims behind it (M1 to M10). What this reader does not know is never guessed: it is
//! left out, and [`Model::left_out`] names it.

pub(crate) mod write;

use std::borrow::Cow;
use std::collections::HashSet;
use std::fmt;

use crate::block::{Body, NiNode, NiTriShape, read_node, read_tri_shape};
use crate::error::NifError;
use crate::file::NifFile;
use crate::io::Reader;
use crate::links::{Links, Result, wrong};
use crate::motion::Movement;
use crate::surface::read::{Look, shown};
use crate::surface::{Billboard, BillboardKind, Surface, SurfaceMotion};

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

/// The flag of a node or a shape that is not shown (claim M1).
pub(crate) const HIDDEN: u32 = 1;

/// The bit of a `BSXFlags` block that says that the file has symbols for the editor, and what the name of each of them begins
/// with, in letters of any size (claim M9).
const HAS_SYMBOLS: u32 = 1 << 5;
const SYMBOL: &[u8] = b"EditorMarker";

/// Blocks that begin like a `NiNode` and only group what is below them (claim M2).
const NODES: [&[u8]; 5] = [
    b"NiBillboardNode",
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
    /// From the space of the part to that of the model, or to that of its node in a
    /// [`Figure`](crate::figure::Figure).
    pub transform: Transform,
    /// The places of the vertices, in units of the game.
    pub positions: Vec<[f32; 3]>,
    /// One direction for each vertex, when the file has them. A direction can have any length.
    pub normals: Option<Vec<[f32; 3]>>,
    /// One place in the texture for each vertex, when the file has them.
    pub uv: Option<Vec<[f32; 2]>>,
    /// Red, green, blue and alpha for each vertex, when the file has them. They count whatever the flag of its shader block says
    /// (claim C13 of `specs/nif/surfaces.md`).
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
    /// Two directions for each vertex, when the file has them.
    pub tangents: Option<Tangents>,
    /// All that its properties say. The three fields above are taken from it. A part that was made in code may have none: see [`ModelPart::whole_surface`].
    pub surface: Option<Surface>,
    /// The node above it that turns with the camera, when there is one. A [`Figure`](crate::figure::Figure) names
    /// such a node instead.
    pub billboard: Option<Billboard>,
    /// How many of its triangles each segment has, when its shape has a table of them. They are in that order. In a block of far
    /// things a segment is a cell, so what stands there can be left out: row `game-object-block-segments` of
    /// `notices/lodwright-rs/provenance/rows/`.
    pub segments: Vec<u32>,
}

/// The directions of a vertex that a normal map needs besides the normal (claims C19 and C20 of
/// `specs/nif/surfaces.md`). Each can have any length.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tangents {
    /// Where the first number of a place in the texture grows. It is the second list of the file. `[observed]`
    pub across: Vec<[f32; 3]>,
    /// Where the second one grows. It is the first list of the file. `[observed]`
    pub down: Vec<[f32; 3]>,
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

    pub(crate) fn of(av: &crate::block::AvObject) -> Self {
        let r = &av.rotation;
        Self {
            rotation: [[r[0], r[1], r[2]], [r[3], r[4], r[5]], [r[6], r[7], r[8]]],
            scale: av.scale,
            translation: av.translation,
        }
    }

    pub(crate) fn is_finite(&self) -> bool {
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

/// Why something is not in what was read of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Why {
    /// This reader does not know the type. What is below it is left out with it.
    Unknown,
    /// A shape that a skeleton moves.
    Skin,
    /// A shape or a node that the file says not to show, or a symbol for the editor, with what is below it (claims M1 and M9).
    Hidden,
    /// A shape without a triangle, or a solid one without anything in it.
    Empty,
    /// What makes a part move. The part is there, and rests.
    Movement,
    /// The body for the physics of the game, which [`SolidModel`](crate::solid::SolidModel) reads.
    Physics,
    /// A property that this reader does not know, or one of a node. The parts are there without it.
    Property,
    /// Something of a surface that has more or less than the fields of its type, or a number that is none. What reads
    /// of it is there, and the rest is as usual. A joint of two bodies is not there, or not all of it.
    Damaged,
    /// So many triangles, because of a corner of theirs a place, a direction or a place in the texture is no number. The
    /// others are there.
    Broken(u32),
    /// The body of a bone, with which a person or a creature falls down.
    Ragdoll,
    /// A body that nothing bumps into: it only notices what comes into it.
    Region,
    /// What holds two bodies together, when its type is not known or it belongs to a body that is not read. The bodies
    /// are there without it.
    Joint,
    /// Something solid that is mirrored, stretched, or scaled to nothing. A turn, one scale and a move are read.
    Place,
    /// A solid mesh whose points are packed in a way that no documentation settles.
    Packed,
    /// The scale of a search tree, which is not 1 and of which no documentation says what it does. The solid shapes of
    /// the tree are there without it.
    Scale,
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
    /// not finite where a node or a shape is, or a triangle without its vertices, and when the model has more than [`MAX_PARTS`], [`MAX_VERTICES`] or [`MAX_TRIANGLES`].
    pub fn of(file: &NifFile) -> Result<Self> {
        let mut walk = Walk::new(file)?;
        // The next one is at the end.
        let mut waiting = Vec::new();
        for root in file.roots.iter().rev() {
            if let Some(block) = walk.links.link(0, *root)? {
                waiting.push((block, Above::default()));
            }
        }
        while let Some((block, outer)) = waiting.pop() {
            walk.visit(block, &outer, &mut waiting)?;
        }
        Ok(Self {
            parts: walk.parts,
            left_out: walk.links.left_out,
        })
    }
}

/// What is above a block of the tree.
#[derive(Clone, Copy, Default)]
struct Above {
    /// The innermost node that turns with the camera, its place in the model, and its block.
    billboard: Option<(BillboardKind, Transform, usize)>,
    /// From the space of the block above to that of this node, or to that of the model without one.
    transform: Transform,
    /// What shows and hides it.
    shown: Shown,
}

/// What shows and hides a block and all that is above it: the number of the last one in [`Walk::shown`].
pub(crate) type Shown = Option<usize>;

impl Above {
    fn in_model(&self) -> Transform {
        let turning = self.billboard.as_ref();
        turning.map_or(self.transform, |(_, place, _)| place.after(&self.transform))
    }
}

/// The corners of a part that are broken. No triangle has one, and each is now the same as a sound one, so that nobody who
/// looks at all corners finds them anywhere else.
#[derive(Default)]
pub(crate) struct Broken {
    pub corners: Vec<u16>,
    pub same_as: u16,
}

/// The way through the tree of a file.
pub(crate) struct Walk<'a> {
    pub links: Links<'a>,
    parts: Vec<ModelPart>,
    /// The nodes and the shapes.
    seen: HashSet<usize>,
    shapes: usize,
    vertices: usize,
    triangles: usize,
    /// What shows and hides the nodes and the shapes, each with the one above it.
    shown: Vec<(SurfaceMotion, Shown)>,
    /// The texts of a file that has symbols for the editor.
    names: Option<&'a [Vec<u8>]>,
}

/// Whether a file says that it has symbols for the editor.
fn has_symbols(file: &NifFile) -> bool {
    file.blocks.iter().any(|block| {
        let kind = file.header.block_types.get(usize::from(block.type_index));
        let Body::Opaque(bytes) = &block.body else {
            return false;
        };
        // The number of its name comes first.
        let flags = bytes.get(4..).and_then(|rest| rest.first_chunk());
        kind.is_some_and(|kind| kind == b"BSXFlags")
            && flags.is_some_and(|flags| u32::from_le_bytes(*flags) & HAS_SYMBOLS != 0)
    })
}

impl<'a> Walk<'a> {
    pub(crate) fn new(file: &'a NifFile) -> Result<Self> {
        Ok(Self {
            links: Links::new(file)?,
            parts: Vec::new(),
            seen: HashSet::new(),
            shapes: 0,
            vertices: 0,
            triangles: 0,
            shown: Vec::new(),
            names: has_symbols(file).then_some(&file.header.strings),
        })
    }

    /// Whether nobody sees a node or a shape in the game: the file hides it, or it is a symbol for the editor.
    pub(crate) fn is_hidden(&self, av: &crate::block::AvObject) -> bool {
        let is_symbol = |names: &[Vec<u8>]| {
            let name = usize::try_from(av.net.name).ok();
            let name = name.and_then(|name| names.get(name)?.get(..SYMBOL.len()));
            name.is_some_and(|name| name.eq_ignore_ascii_case(SYMBOL))
        };
        av.flags & HIDDEN != 0 || self.names.is_some_and(is_symbol)
    }

    /// Notes that the way comes to a block, which may happen once.
    pub(crate) fn enter(&mut self, block: usize) -> Result<()> {
        if self.seen.insert(block) {
            Ok(())
        } else {
            Err(wrong(block, "is in the tree twice"))
        }
    }

    /// Whether the way came to a block.
    pub(crate) fn was_at(&self, block: usize) -> bool {
        self.seen.contains(&block)
    }

    /// The fields that a block of this type begins with, when it is a node that only groups.
    pub(crate) fn node(&self, block: usize) -> Result<Option<Cow<'a, NiNode>>> {
        let profile = self.links.profile();
        Ok(match self.links.body(block) {
            Body::Node(node) => Some(Cow::Borrowed(node)),
            Body::Opaque(bytes) if NODES.contains(&self.links.kind(block)) => {
                let node = read_node(&mut Reader::new(bytes), profile);
                Some(Cow::Owned(node.map_err(|_| misfit(block))?))
            }
            _ => None,
        })
    }

    /// The same for a shape.
    pub(crate) fn shape(&self, block: usize) -> Result<Option<Cow<'a, NiTriShape>>> {
        let profile = self.links.profile();
        Ok(match self.links.body(block) {
            Body::TriShape(shape) | Body::TriStrips(shape) => Some(Cow::Borrowed(shape)),
            Body::Opaque(bytes) if self.links.kind(block) == SEGMENTED_SHAPE => {
                let shape = read_tri_shape(&mut Reader::new(bytes), profile);
                Some(Cow::Owned(shape.map_err(|_| misfit(block))?))
            }
            _ => None,
        })
    }

    fn visit(
        &mut self,
        block: usize,
        outer: &Above,
        waiting: &mut Vec<(usize, Above)>,
    ) -> Result<()> {
        self.enter(block)?;
        if let Some(node) = self.node(block)? {
            let Some((transform, shown)) = self.place(block, &node.av, outer)? else {
                return Ok(());
            };
            let mut inner = Above {
                transform,
                shown,
                ..*outer
            };
            if let Some(kind) = self.billboard(block)? {
                if let Some((.., above)) = outer.billboard {
                    // Only the innermost one goes with a part.
                    self.links.leave_out(above, Why::Movement);
                }
                inner = Above {
                    billboard: Some((kind, finite(block, inner.in_model())?, block)),
                    transform: Transform::default(),
                    shown,
                };
            }
            for property in &node.av.properties {
                self.links.leave_out_link(block, *property, Why::Property)?;
            }
            for child in node.children.iter().rev() {
                if let Some(child) = self.links.link(block, *child)? {
                    waiting.push((child, inner));
                }
            }
        } else if let Some(shape) = self.shape(block)? {
            if let Some((transform, shown)) = self.place(block, &shape.av, outer)? {
                let own = Above {
                    transform,
                    shown,
                    ..*outer
                };
                if self.links.link(block, shape.skin_instance)?.is_some() {
                    self.links.leave_out(block, Why::Skin);
                } else if let Some((mut part, _)) =
                    self.part(block, &shape, finite(block, own.in_model())?)?
                {
                    part.billboard = own.billboard.map(|(kind, place, _)| Billboard {
                        kind,
                        place,
                        part: transform,
                    });
                    self.show(block, &mut part, own.shown)?;
                    self.parts.push(part);
                }
            }
        } else {
            self.links.leave_out(block, Why::Unknown);
        }
        Ok(())
    }

    /// Where a node or a shape is in the model and what shows it, or nothing when it is hidden.
    fn place(
        &mut self,
        block: usize,
        av: &crate::block::AvObject,
        outer: &Above,
    ) -> Result<Option<(Transform, Shown)>> {
        if self.is_hidden(av) {
            self.links.leave_out(block, Why::Hidden);
            return Ok(None);
        }
        self.whole(block, av, &outer.transform, outer.shown)
            .map(Some)
    }

    /// The same whether it is hidden or not.
    pub(crate) fn whole(
        &mut self,
        block: usize,
        av: &crate::block::AvObject,
        outer: &Transform,
        above: Shown,
    ) -> Result<(Transform, Shown)> {
        let mut last = above;
        for motion in shown(&mut self.links, block, av.net.controller)? {
            self.shown.push((motion, last));
            last = Some(self.shown.len() - 1);
        }
        self.links
            .leave_out_link(block, av.collision_object, Why::Physics)?;
        let place = finite(block, outer.after(&Transform::of(av)))?;
        Ok((place, last))
    }

    /// Gives a part all that shows and hides it, the outermost first. Many parts can be below one node.
    pub(crate) fn show(&mut self, block: usize, part: &mut ModelPart, last: Shown) -> Result<()> {
        let (mut next, mut all) = (last, Vec::new());
        while let Some(at) = next {
            let (motion, above) = &self.shown[at];
            let keys = match &motion.movement {
                Some(Movement::Switch(switch)) => switch.keys.len(),
                _ => 0,
            };
            let bytes = size_of::<SurfaceMotion>() + keys * size_of::<(f32, bool)>();
            self.links.spend(block, bytes)?;
            all.push(motion.clone());
            next = *above;
        }
        if let Some(surface) = &mut part.surface {
            surface.motions.extend(all.into_iter().rev());
        }
        Ok(())
    }

    /// How a node turns with the camera, when it does.
    pub(crate) fn billboard(&mut self, block: usize) -> Result<Option<BillboardKind>> {
        let Body::Opaque(bytes) = self.links.body(block) else {
            return Ok(None);
        };
        let kind = self.links.kind(block);
        let (billboard, value) = (kind == b"NiBillboardNode", kind == b"BSValueNode");
        if !billboard && !value {
            return Ok(None);
        }
        let mut r = Reader::new(bytes);
        read_node(&mut r, self.links.profile()).map_err(|_| misfit(block))?;
        let own = if billboard {
            r.u16().map(BillboardKind::Node)
        } else {
            r.u32().and_then(|_| r.u8()).map(BillboardKind::Value)
        };
        let known = own.as_ref().is_ok_and(|own| own.turns().is_some());
        if !known || r.remaining() > 0 {
            self.links.leave_out(block, Why::Damaged);
        }
        // Claim C45: the first flag of such a node makes it turn.
        Ok(own
            .ok()
            .filter(|own| !matches!(own, BillboardKind::Value(flags) if flags & 1 == 0)))
    }

    /// What can be drawn of a shape, whatever moves it, and which of its corners are broken. Nothing when it has no triangle,
    /// or none without such a corner.
    pub(crate) fn part(
        &mut self,
        block: usize,
        shape: &NiTriShape,
        transform: Transform,
    ) -> Result<Option<(ModelPart, Broken)>> {
        let Some(data) = self.links.link(block, shape.data)? else {
            self.links.leave_out(block, Why::Empty);
            return Ok(None);
        };
        let (geometry, triangles) = match self.links.body(data) {
            Body::TriShapeData(data) => {
                let triangles = data.triangles.as_deref().unwrap_or_default();
                (&data.geometry, Cow::Borrowed(triangles))
            }
            Body::TriStripsData(data) => (&data.geometry, Cow::Owned(data.to_triangles())),
            _ => return Err(wrong(block, "names no geometry as its data")),
        };
        let positions = geometry.vertices.as_deref().unwrap_or_default();
        if triangles.is_empty() {
            self.links.leave_out(block, Why::Empty);
            return Ok(None);
        }
        if self.shapes == MAX_PARTS {
            return Err(wrong(block, "gives the model more parts than are read"));
        }
        self.shapes += 1;
        self.vertices += positions.len();
        self.triangles += triangles.len();
        if self.vertices > MAX_VERTICES || self.triangles > MAX_TRIANGLES {
            return Err(wrong(block, "gives the model more geometry than is read"));
        }
        let corners = triangles.as_flattened().iter();
        if corners.copied().max().map_or(0, usize::from) >= positions.len() {
            return Err(wrong(
                data,
                "has a triangle with a vertex that is not there",
            ));
        }
        let segments = self.segments(block, triangles.len());
        let mut part = ModelPart {
            transform,
            positions: positions.to_vec(),
            normals: geometry.normals.clone(),
            uv: geometry.uv_sets.first().cloned(),
            colours: geometry.vertex_colors.clone(),
            triangles: triangles.into_owned(),
            // Claim C20 of `specs/nif/surfaces.md`: the file has the second number of a place first.
            tangents: geometry.tangents.as_ref().map(|(down, across)| Tangents {
                across: across.clone(),
                down: down.clone(),
            }),
            segments,
            ..ModelPart::default()
        };
        let Some(broken) = self.mend(data, &mut part) else {
            self.links.leave_out(block, Why::Empty);
            return Ok(None);
        };
        let look = self.look(block, shape)?;
        let short = look.surface.short();
        part.textures = look.textures;
        part.unlit = short.unlit;
        part.double_sided = short.double_sided;
        part.alpha = short.alpha;
        part.surface = Some(look.surface);
        Ok(Some((part, broken)))
    }

    /// Leaves out the triangles with a broken corner, and gives those corners. Nothing when no triangle is left. The data block
    /// is named when something of it is not there.
    ///
    /// A colour that is no number is no reason to leave a triangle out: it becomes 1, as if the corner had no colour. That is a
    /// choice, claim M10 in the README. Both games have such files, one of them with half of its corners.
    fn mend(&mut self, data: usize, part: &mut ModelPart) -> Option<Broken> {
        let mut marks = vec![false; part.positions.len()];
        mark(&mut marks, Some(&part.positions));
        mark(&mut marks, part.normals.as_ref());
        mark(&mut marks, part.uv.as_ref());
        let mut broken = Broken::default();
        if marks.contains(&true) {
            let before = part.triangles.len();
            let is_whole =
                |corners: &[u16; 3]| corners.iter().all(|corner| !marks[usize::from(*corner)]);
            // Each segment keeps the triangles that are left of it.
            let mut rest = part.triangles.iter();
            for count in &mut part.segments {
                let own = rest
                    .by_ref()
                    .take(usize::try_from(*count).unwrap_or(usize::MAX));
                *count =
                    u32::try_from(own.filter(|corners| is_whole(corners)).count()).unwrap_or(0);
            }
            part.triangles.retain(is_whole);
            let less = before - part.triangles.len();
            // A corner without a triangle is seen nowhere, so nothing is missing without it.
            if less > 0 {
                let less = u32::try_from(less).unwrap_or(u32::MAX);
                self.links.leave_out(data, Why::Broken(less));
            }
            broken.same_as = part.triangles.first()?[0];
            let numbers = (0..=u16::MAX).zip(&marks);
            broken.corners = numbers.filter(|(_, is)| **is).map(|(at, _)| at).collect();
            broken.put_right(part);
        }

        let mut is_damaged = false;
        for number in part.colours.iter_mut().flatten().flatten() {
            if !number.is_finite() {
                *number = 1.0;
                is_damaged = true;
            }
        }
        part.tangents = part.tangents.take().filter(|both| {
            let mut all = both.across.iter().chain(&both.down).flatten();
            let is_sound = all.all(|number| number.is_finite());
            is_damaged |= !is_sound;
            is_sound
        });
        if is_damaged {
            self.links.leave_out(data, Why::Damaged);
        }
        Some(broken)
    }

    /// How many triangles each segment of a shape has, when it has a table of them that covers them all.
    fn segments(&mut self, block: usize, triangles: usize) -> Vec<u32> {
        let Body::Opaque(bytes) = self.links.body(block) else {
            return Vec::new();
        };
        if self.links.kind(block) != SEGMENTED_SHAPE {
            return Vec::new();
        }
        let mut table = Reader::new(bytes);
        let read = read_tri_shape(&mut table, self.links.profile());
        let segments = read.and_then(|_| read_segments(&mut table));
        let segments = segments.unwrap_or_default();
        let covered: u64 = segments.iter().copied().map(u64::from).sum();
        if covered == triangles as u64 {
            segments
        } else {
            Vec::new()
        }
    }

    /// What the properties of a shape say.
    pub(crate) fn look(&mut self, block: usize, shape: &NiTriShape) -> Result<Look> {
        let mut look = Look::default();
        if shape.av.properties.len() > MAX_PROPERTIES {
            return Err(wrong(block, "has more properties than are read"));
        }
        // Of two of one kind the last one counts (claim C3), so that one is read first.
        for link in shape.av.properties.iter().rev() {
            let Some(property) = self.links.link(block, *link)? else {
                continue;
            };
            look.read(&mut self.links, property)?;
        }
        look.sort();
        Ok(look)
    }
}

pub(crate) fn finite(block: usize, transform: Transform) -> Result<Transform> {
    if transform.is_finite() {
        Ok(transform)
    } else {
        Err(wrong(block, "has a place that is no number"))
    }
}

pub(crate) const fn misfit(block: usize) -> ModelError {
    wrong(block, "does not have the fields of its type")
}

/// The table after a segmented shape: a flag, where the segment begins among the corners of the triangles, and how many triangles it
/// has. An empty one begins nowhere (row `game-object-block-segments`). Nothing when they are not one after the other.
fn read_segments(table: &mut Reader<'_>) -> crate::error::Result<Vec<u32>> {
    let count = table.count32("segments", 9)?;
    let mut segments = Vec::with_capacity(count);
    let mut before = 0_u32;
    for _ in 0..count {
        let (_, begins, triangles) = (table.u8()?, table.u32()?, table.u32()?);
        if triangles > 0 && Some(begins) != before.checked_mul(3) {
            return Ok(Vec::new());
        }
        before = before.saturating_add(triangles);
        segments.push(triangles);
    }
    Ok(segments)
}

/// Marks the corners of which something is no number.
fn mark<const N: usize>(marks: &mut [bool], corners: Option<&Vec<[f32; N]>>) {
    for (mark, corner) in marks.iter_mut().zip(corners.into_iter().flatten()) {
        *mark |= !corner.iter().all(|number| number.is_finite());
    }
}

impl Broken {
    /// Makes each of these corners the same as the sound one.
    fn put_right(&self, part: &mut ModelPart) {
        self.put(Some(&mut part.positions));
        self.put(part.normals.as_mut());
        self.put(part.uv.as_mut());
        self.put(part.colours.as_mut());
        let tangents = part.tangents.as_mut();
        if let Some(Tangents { across, down }) = tangents {
            self.put(Some(across));
            self.put(Some(down));
        }
    }

    fn put<T: Copy>(&self, corners: Option<&mut Vec<T>>) {
        let Some(corners) = corners else { return };
        let Some(sound) = corners.get(usize::from(self.same_as)).copied() else {
            return;
        };
        for corner in &self.corners {
            if let Some(corner) = corners.get_mut(usize::from(*corner)) {
                *corner = sound;
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
