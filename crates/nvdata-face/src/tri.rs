// SPDX-License-Identifier: GPL-3.0-only
//! The mesh of a head or of a part of it, with its expressions (`.tri`).
//!
//! An expression comes in one of two forms. [`Expression`] says how far every vertex moves, [`Target`] says where some of
//! them go. The shapes of a mouth that speaks are expressions like the others, told apart by their names (C9).

use crate::io::{Moves, Reader, put_count, put_f32s, put_name, put_u32, put_wide_name, read_back};
use crate::{FaceError, MAX_VERTICES, Result};

const MAGIC: &str = "FRTRI003";
const RESERVED: usize = 16;
const MOVED: &str = "vertices that expressions go to";
/// The bit that says that there are texture coordinates.
const HAS_TEXTURE: u32 = 1;
/// The bit that says that the names of places on the surface have letters of two bytes.
const WIDE_NAMES: u32 = 2;

/// A mesh with its expressions.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FaceMesh {
    /// Where the vertices are.
    pub vertices: Vec<[f32; 3]>,
    /// The three vertices of each triangle.
    pub triangles: Vec<[u32; 3]>,
    /// The four vertices of each quad.
    pub quads: Vec<[u32; 4]>,
    /// Vertices with a name, such as the tip of a nose.
    pub named_vertices: Vec<NamedVertex>,
    /// Places on the surface with a name.
    pub named_places: Vec<NamedPlace>,
    /// Which point of the picture belongs to a vertex or a corner.
    pub texture: Texture,
    /// The expressions that say how far every vertex moves.
    pub expressions: Vec<Expression>,
    /// The expressions that say where some vertices go.
    pub targets: Vec<Target>,
    /// How many bytes follow what is described. None in a file as its maker describes it.
    pub trailing: usize,
}

/// Which point of the picture belongs to a vertex or a corner. (0, 0) is the lower left corner of the picture.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Texture {
    /// The file does not say.
    #[default]
    None,
    /// One point for each vertex.
    OfVertices(Vec<[f32; 2]>),
    /// Each corner of a triangle or a quad names a point.
    OfCorners {
        /// The points.
        points: Vec<[f32; 2]>,
        /// The three points of each triangle.
        triangles: Vec<[u32; 3]>,
        /// The four points of each quad.
        quads: Vec<[u32; 4]>,
    },
}

/// A vertex with a name. [`FaceMesh::place_of`] says where it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NamedVertex {
    /// As the file has it. What it counts is not described (C7), so nobody gets it without a check.
    vertex: u32,
    /// Its name.
    pub name: String,
}

impl NamedVertex {
    /// A name for the vertex with this number, for tests and made-up worlds.
    pub fn new(vertex: u32, name: impl Into<String>) -> Self {
        let name = name.into();
        Self { vertex, name }
    }
}

/// A place on the surface with a name. The description does not say what its numbers mean.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NamedPlace {
    /// The whole number in front of the others.
    pub number: u32,
    /// The three numbers behind it.
    pub numbers: [f32; 3],
    /// Its name.
    pub name: String,
}

/// An expression that says how far every vertex moves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Expression {
    /// Its name. The game and its animations ask for an expression by it.
    pub name: String,
    /// How far each vertex moves.
    pub moves: Moves,
}

/// An expression that says where some of the vertices go.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Target {
    /// Its name.
    pub name: String,
    /// Each vertex that moves, and where it goes. For a face that is not the plain one the place moves along with the
    /// shape ([`Shapes`](crate::egm::Shapes)): its number there is that of [`FaceMesh::vertices`], then all targets in order.
    pub vertices: Vec<(u32, [f32; 3])>,
}

impl FaceMesh {
    /// Reads a whole file.
    ///
    /// # Errors
    /// When the bytes are no such file, end too early, name a vertex that is not there, or have a number that is none.
    /// The error says where.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let reader = &mut Reader::of(bytes, MAGIC)?;
        let vertices = reader.limited("vertices", MAX_VERTICES)?;
        let [triangles, quads, named_vertices, named_places] = reader.u32s()?;
        let [points, flags, expressions, targets] = reader.u32s()?;
        let moved = reader.limited(MOVED, MAX_VERTICES)?;
        reader.take(RESERVED)?;

        let place = |reader: &mut Reader<'_>| reader.floats("a vertex");
        let vertices = reader.many("vertices", vertices, 12, place)?;
        let places = reader.many(MOVED, moved, 12, place)?;
        let of = vertices.len();
        let triangles = reader.room_for("triangles", triangles, 12)?;
        let triangles = reader.many("triangles", triangles, 12, |r| r.numbers("vertex", of))?;
        let quads = reader.room_for("quads", quads, 16)?;
        let quads = reader.many("quads", quads, 16, |r| r.numbers("vertex", of))?;

        let named_vertices = reader.named("named vertices", named_vertices, 8, |reader| {
            let vertex = reader.u32()?;
            let name = reader.name(false)?;
            Ok(NamedVertex { vertex, name })
        })?;
        let named_places = reader.named("named places", named_places, 20, |reader| {
            Ok(NamedPlace {
                number: reader.u32()?,
                numbers: reader.floats("a named place")?,
                name: reader.name(flags & WIDE_NAMES != 0)?,
            })
        })?;
        let texture = if flags & HAS_TEXTURE == 0 {
            Texture::None
        } else {
            Texture::read(reader, points, of, triangles.len(), quads.len())?
        };

        let expressions = reader.named("expressions", expressions, 8 + 6 * of, |reader| {
            Ok(Expression {
                name: reader.name(false)?,
                moves: Moves::read(reader, of)?,
            })
        })?;
        let targets = Target::read_all(reader, targets, of, &places)?;
        Ok(Self {
            vertices,
            triangles,
            quads,
            named_vertices,
            named_places,
            texture,
            expressions,
            targets,
            trailing: reader.left(),
        })
    }

    /// Where a vertex with a name is, when its number counts the vertices of the mesh from 0. None when there is no such
    /// vertex: then the file is damaged, or its numbers count something else.
    #[must_use]
    pub fn place_of(&self, named: &NamedVertex) -> Option<[f32; 3]> {
        let vertex = usize::try_from(named.vertex).ok()?;
        self.vertices.get(vertex).copied()
    }

    /// Writes a file, for tests and made-up worlds.
    ///
    /// # Errors
    /// When an expression has another number of vertices than the mesh, the points of the picture do not fit it, or
    /// there are bytes behind the end. What [`Self::read`] refuses is refused with the same error.
    pub fn write(&self) -> Result<Vec<u8>> {
        if self.trailing != 0 {
            return Err(FaceError::CannotWrite("what follows the end is not known"));
        }
        let mut out = MAGIC.as_bytes().to_vec();
        let points = match &self.texture {
            Texture::OfCorners { points, .. } => points.len(),
            _ => 0,
        };
        let moved = self.targets.iter().map(|target| target.vertices.len());
        for count in [
            self.vertices.len(),
            self.triangles.len(),
            self.quads.len(),
            self.named_vertices.len(),
            self.named_places.len(),
            points,
        ] {
            put_count(&mut out, count)?;
        }
        let has_texture = u32::from(self.texture != Texture::None) * HAS_TEXTURE;
        let wide = !self.named_places.iter().all(|one| one.name.is_ascii());
        put_u32(&mut out, has_texture | (u32::from(wide) * WIDE_NAMES));
        put_count(&mut out, self.expressions.len())?;
        put_count(&mut out, self.targets.len())?;
        put_count(&mut out, moved.sum())?;
        out.extend_from_slice(&[0; RESERVED]);

        put_f32s(&mut out, self.vertices.as_flattened());
        for (_, place) in self.targets.iter().flat_map(|target| &target.vertices) {
            put_f32s(&mut out, place);
        }
        let corners = [self.triangles.as_flattened(), self.quads.as_flattened()];
        for number in corners.into_iter().flatten() {
            put_u32(&mut out, *number);
        }
        for one in &self.named_vertices {
            put_u32(&mut out, one.vertex);
            put_name(&mut out, &one.name, false)?;
        }
        for one in &self.named_places {
            put_u32(&mut out, one.number);
            put_f32s(&mut out, &one.numbers);
            if wide {
                put_wide_name(&mut out, &one.name)?;
            } else {
                put_name(&mut out, &one.name, false)?;
            }
        }
        self.texture.write(&mut out, self)?;
        for one in &self.expressions {
            put_name(&mut out, &one.name, true)?;
            one.moves.write(&mut out, self.vertices.len())?;
        }
        for one in &self.targets {
            put_name(&mut out, &one.name, true)?;
            put_count(&mut out, one.vertices.len())?;
            for (vertex, _) in &one.vertices {
                put_u32(&mut out, *vertex);
            }
        }
        read_back(self, out, Self::read)
    }
}

impl Texture {
    /// `points` is 0 when each vertex has one point of its own.
    fn read(
        reader: &mut Reader<'_>,
        points: u32,
        vertices: usize,
        triangles: usize,
        quads: usize,
    ) -> Result<Self> {
        const WHAT: &str = "points of the picture";
        let point = |reader: &mut Reader<'_>| reader.floats("a point of the picture");
        if points == 0 {
            return Ok(Self::OfVertices(reader.many(WHAT, vertices, 8, point)?));
        }
        let of = reader.room_for(WHAT, points, 8)?;
        Ok(Self::OfCorners {
            points: reader.many(WHAT, of, 8, point)?,
            triangles: reader.many("triangles of the picture", triangles, 12, |reader| {
                reader.numbers("point", of)
            })?,
            quads: reader.many("quads of the picture", quads, 16, |reader| {
                reader.numbers("point", of)
            })?,
        })
    }

    fn write(&self, out: &mut Vec<u8>, mesh: &FaceMesh) -> Result<()> {
        let fits = match self {
            Self::None => true,
            Self::OfVertices(points) => {
                put_f32s(out, points.as_flattened());
                points.len() == mesh.vertices.len()
            }
            Self::OfCorners {
                points,
                triangles,
                quads,
            } => {
                put_f32s(out, points.as_flattened());
                let corners = [triangles.as_flattened(), quads.as_flattened()];
                for number in corners.into_iter().flatten() {
                    put_u32(out, *number);
                }
                let same =
                    (triangles.len(), quads.len()) == (mesh.triangles.len(), mesh.quads.len());
                same && !points.is_empty()
            }
        };
        if fits {
            Ok(())
        } else {
            Err(FaceError::CannotWrite(
                "the points of the picture do not fit the mesh",
            ))
        }
    }
}

impl Target {
    /// `places` are where the vertices of all of them go, one after the other.
    fn read_all(
        reader: &mut Reader<'_>,
        count: u32,
        of: usize,
        places: &[[f32; 3]],
    ) -> Result<Vec<Self>> {
        let mut left = places;
        let mut used = 0;
        let disagree = |other, at| FaceError::Disagree {
            what: MOVED,
            one: places.len(),
            other,
            at,
        };
        let targets = reader.named("expressions with a target", count, 8, |reader| {
            let name = reader.name(false)?;
            let count = reader.u32()?;
            let count = reader.room_for("moved vertices", count, 4)?;
            let numbers = reader.many("moved vertices", count, 4, |r| r.numbers("vertex", of))?;
            used += count;
            let (own, rest) = left
                .split_at_checked(count)
                .ok_or_else(|| disagree(used, reader.at()))?;
            left = rest;
            let numbers = numbers.into_iter().map(|[vertex]| vertex);
            let vertices = numbers.zip(own.iter().copied()).collect();
            Ok(Self { name, vertices })
        })?;
        if left.is_empty() {
            Ok(targets)
        } else {
            Err(disagree(used, reader.at()))
        }
    }
}
