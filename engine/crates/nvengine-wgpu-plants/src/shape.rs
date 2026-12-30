// SPDX-License-Identifier: GPL-3.0-only

//! What stands at a place: the parts of a shape, and how many of it one mesh has.
//!
//! A shape is one plant with its foot in the middle of the ground. It knows nothing of where it stands and how it moves, so a
//! card from a file, two crossed pictures and later a solid blade are all the same to the rest of the crate.

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::image::Image;
use bevy::math::{Rect, Vec2, Vec3};
use bevy::mesh::{
    Indices, Mesh, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues, VertexFormat,
};
use nvengine_assets::{AlphaUse, Model};

/// Which plant of its patch a corner belongs to.
pub const NUMBER: MeshVertexAttribute =
    MeshVertexAttribute::new("Number", 0x5EED_0677, VertexFormat::Uint32);

/// Two crossed pictures have so many rows of squares, so that they bend and their leaves move.
const ROWS: u16 = 8;
/// And so many in a row.
const COLUMNS: u16 = 4;

/// One plant.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub parts: Vec<Part>,
    /// How far it reaches from its foot to the sides, and up.
    pub reach: Vec2,
}

/// A part of a shape: what is drawn with one picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub picture: Handle<Image>,
    /// Nothing is drawn where the alpha of the picture is below this.
    pub cut: f32,
    corners: Vec<Corner>,
    triangles: Vec<[u32; 3]>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Corner {
    place: Vec3,
    normal: Vec3,
    uv: Vec2,
    colour: [f32; 4],
}

impl Shape {
    /// The shape of a model from a file. A part without a mesh, without a picture or with other than triangles is left out.
    pub fn of(model: &Model, meshes: &Assets<Mesh>) -> Self {
        let parts = model.parts.iter().filter_map(|part| {
            let (corners, triangles) = corners(meshes.get(&part.mesh)?)?;
            Some(Part {
                picture: part.colour.clone()?,
                cut: match part.look.alpha {
                    AlphaUse::Cut(cut) => cut.clamp(0.05, 0.95),
                    // What mixes with what is behind it has to be sorted from the back, and a meadow is not.
                    AlphaUse::Blend | AlphaUse::Opaque => 0.5,
                },
                corners,
                triangles,
            })
        });
        Self::from_parts(parts.collect())
    }

    /// Two pictures that cross each other, one metre wide and high. They show this part of a picture.
    pub fn crossed(picture: Handle<Image>, part: Rect) -> Self {
        let mut corners = Vec::new();
        let mut triangles = Vec::new();
        for (along, normal) in [(Vec3::X, Vec3::Z), (Vec3::Z, Vec3::NEG_X)] {
            let first = u32::try_from(corners.len()).unwrap_or(u32::MAX);
            for row in 0..=ROWS {
                for column in 0..=COLUMNS {
                    let right = f32::from(column) / f32::from(COLUMNS);
                    let up = f32::from(row) / f32::from(ROWS);
                    corners.push(Corner {
                        place: along * (right - 0.5) + Vec3::Y * up,
                        normal,
                        uv: part.min + part.size() * Vec2::new(right, 1.0 - up),
                        colour: [1.0; 4],
                    });
                }
            }
            let line = u32::from(COLUMNS) + 1;
            for row in 0..u32::from(ROWS) {
                for column in 0..u32::from(COLUMNS) {
                    let low = first + row * line + column;
                    let high = low + line;
                    triangles.extend([[low, low + 1, high + 1], [low, high + 1, high]]);
                }
            }
        }
        Self::from_parts(vec![Part {
            picture,
            cut: 0.5,
            corners,
            triangles,
        }])
    }

    fn from_parts(parts: Vec<Part>) -> Self {
        let corners = parts.iter().flat_map(|part| &part.corners);
        let reach = corners.fold(Vec2::ZERO, |reach, corner| {
            let Vec3 { x, y, z } = corner.place;
            reach.max(Vec2::new(Vec2::new(x, z).length(), y))
        });
        Self { parts, reach }
    }
}

/// A picture that goes on beyond its edges has none.
const NO_EDGES: Rect = Rect {
    min: Vec2::splat(-1.0e6),
    max: Vec2::splat(1.0e6),
};

impl Part {
    /// The part of the picture that it shows. One that shows its picture several times side by side needs what is beyond the edges.
    ///
    /// The tips of some grass lie above the upper edge of their picture. A picture that repeats has its lower edge there, and with it
    /// the roots of a grass. So whatever is no higher than one picture ends with it.
    pub fn edges(&self) -> Rect {
        /// A file can be off by a little.
        const OFF: f32 = 0.01;
        let uvs = self.corners.iter().map(|corner| corner.uv);
        let ends = uvs.fold(None, |ends: Option<Rect>, uv| {
            Some(ends.map_or(Rect { min: uv, max: uv }, |ends| ends.union_point(uv)))
        });
        let mut edges = NO_EDGES;
        let Some(Rect { min, max }) = ends else {
            return edges;
        };
        if min.x >= -OFF && max.x <= 1.0 + OFF {
            (edges.min.x, edges.max.x) = (min.x, max.x);
        }
        if max.y - min.y <= 1.0 + 2.0 * OFF {
            let upper = f32::midpoint(min.y, max.y).floor();
            (edges.min.y, edges.max.y) = (min.y.max(upper), max.y.min(upper + 1.0));
        }
        edges
    }

    /// So many copies of the part in one mesh. Each has the number of its plant and is otherwise the same.
    pub fn copies(&self, copies: usize) -> Mesh {
        let numbers = 0..u32::try_from(copies).unwrap_or(u32::MAX);
        let list = |of: fn(&Corner) -> [f32; 3]| {
            self.corners
                .iter()
                .map(of)
                .collect::<Vec<_>>()
                .repeat(copies)
        };
        let uvs: Vec<[f32; 2]> = self.corners.iter().map(|one| one.uv.into()).collect();
        let colours: Vec<[f32; 4]> = self.corners.iter().map(|one| one.colour).collect();
        let count = u32::try_from(self.corners.len()).unwrap_or(u32::MAX);
        let own = numbers
            .clone()
            .flat_map(|number| self.corners.iter().map(move |_| number));
        let corners = numbers.flat_map(|number| {
            let first = number * count;
            self.triangles
                .as_flattened()
                .iter()
                .map(move |corner| first + corner)
        });
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, list(|one| one.place.into()))
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, list(|one| one.normal.into()))
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs.repeat(copies))
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours.repeat(copies))
        .with_inserted_attribute(NUMBER, VertexAttributeValues::Uint32(own.collect()))
        .with_inserted_indices(Indices::U32(corners.collect()))
    }
}

/// The corners and the triangles of a mesh.
fn corners(mesh: &Mesh) -> Option<(Vec<Corner>, Vec<[u32; 3]>)> {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return None;
    }
    let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL);
    let normals = normals.and_then(VertexAttributeValues::as_float3);
    let uvs = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(uvs)) => uvs.as_slice(),
        _ => &[],
    };
    let colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(colours)) => colours.as_slice(),
        _ => &[],
    };
    let corners: Vec<Corner> = places
        .iter()
        .enumerate()
        .map(|(n, place)| Corner {
            place: (*place).into(),
            normal: normals
                .and_then(|all| all.get(n))
                .map_or(Vec3::Y, |normal| (*normal).into()),
            uv: uvs.get(n).copied().unwrap_or_default().into(),
            colour: colours.get(n).copied().unwrap_or([1.0; 4]),
        })
        .collect();
    let numbers: Vec<u32> = match mesh.indices() {
        Some(Indices::U16(numbers)) => numbers.iter().copied().map(u32::from).collect(),
        Some(Indices::U32(numbers)) => numbers.clone(),
        None => (0..u32::try_from(corners.len()).ok()?).collect(),
    };
    let is_there = |corner: &u32| usize::try_from(*corner).is_ok_and(|at| at < corners.len());
    let triangles = numbers.as_chunks().0.iter();
    let triangles: Vec<[u32; 3]> = triangles
        .filter(|triangle: &&[u32; 3]| triangle.iter().all(is_there))
        .copied()
        .collect();
    (!triangles.is_empty()).then_some((corners, triangles))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_crossed_pictures_stand_on_the_ground_and_show_their_part() {
        let part = Rect::new(0.25, 0.5, 0.5, 1.0);
        let shape = Shape::crossed(Handle::default(), part);
        assert!(shape.reach.distance(Vec2::new(0.5, 1.0)) < 1e-6);
        let [picture] = &*shape.parts else {
            panic!("they have one picture");
        };
        for corner in &picture.corners {
            assert!((0.0..=1.0).contains(&corner.place.y));
            let up = (part.max.y - corner.uv.y) / part.height();
            assert!((corner.place.y - up).abs() < 1e-6, "the picture is upright");
            assert!(
                corner
                    .normal
                    .dot(corner.place - Vec3::Y * corner.place.y)
                    .abs()
                    < 1e-6
            );
        }
        // Each shows the whole width.
        for side in picture.corners.chunks(picture.corners.len() / 2) {
            let across = side.iter().map(|corner| corner.uv.x);
            let (least, most) = across.fold((1.0_f32, 0.0_f32), |(least, most), at| {
                (least.min(at), most.max(at))
            });
            assert_eq!((least, most), (part.min.x, part.max.x));
        }
    }

    #[test]
    fn every_copy_has_its_number_and_its_own_corners() {
        let shape = Shape::crossed(Handle::default(), Rect::new(0.0, 0.0, 1.0, 1.0));
        let part = &shape.parts[0];
        let mesh = part.copies(16);
        let count = part.corners.len();
        assert_eq!(mesh.count_vertices(), 16 * count);
        let Some(VertexAttributeValues::Uint32(numbers)) = mesh.attribute(NUMBER) else {
            panic!("the mesh has numbers");
        };
        let Some(Indices::U32(corners)) = mesh.indices() else {
            panic!("the mesh has triangles");
        };
        assert_eq!(corners.len(), 16 * 3 * part.triangles.len());
        for (n, triangle) in corners.chunks(3).enumerate() {
            let of = triangle
                .iter()
                .map(|corner| numbers[*corner as usize] as usize);
            assert!(
                of.into_iter()
                    .all(|number| number == n / part.triangles.len())
            );
        }
    }

    #[test]
    fn a_picture_that_is_there_once_has_edges_and_one_that_repeats_has_none() {
        let part = Rect::new(0.25, 0.5, 0.5, 1.0);
        let mut shape = Shape::crossed(Handle::default(), part);
        assert_eq!(shape.parts[0].edges(), part);
        shape.parts[0].corners[0].uv = Vec2::splat(2.0);
        assert_eq!(shape.parts[0].edges(), NO_EDGES);
    }

    #[test]
    fn tips_above_the_picture_do_not_show_its_lower_edge() {
        let tips = Rect::new(-0.05, -0.1, 0.3, 0.25);
        let shape = Shape::crossed(Handle::default(), tips);
        let edges = shape.parts[0].edges();
        assert_eq!([edges.min.y, edges.max.y], [0.0, 0.25]);
        // To the sides it goes on.
        assert_eq!([edges.min.x, edges.max.x], [NO_EDGES.min.x, NO_EDGES.max.x]);
        // It is the same picture when the file counts from another one.
        let lower = Rect::from_corners(tips.min + Vec2::Y, tips.max + Vec2::Y);
        let edges = Shape::crossed(Handle::default(), lower).parts[0].edges();
        assert_eq!([edges.min.y, edges.max.y], [1.0, 1.25]);
    }

    #[test]
    fn a_part_that_cannot_be_drawn_is_left_out() {
        let mut meshes = Assets::<Mesh>::default();
        let empty = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        let lines = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default());
        let triangle = empty
            .clone()
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_POSITION,
                vec![[0.0, 0.0, 0.0], [0.3, 0.0, 0.4], [0.0, 2.0, 0.0]],
            )
            .with_inserted_indices(Indices::U16(vec![0, 1, 2, 0, 1, 9]));
        let found = [empty, lines, triangle].map(|mesh| corners(&mesh));
        assert_eq!(found.each_ref().map(Option::is_some), [false, false, true]);
        let [.., Some((corners, triangles))] = found else {
            return;
        };
        // The second triangle has a corner that is not there.
        assert_eq!((corners.len(), &*triangles), (3, &[[0, 1, 2]][..]));
        let part = |mesh| Part {
            picture: Handle::default(),
            cut: 0.5,
            corners: mesh,
            triangles: triangles.clone(),
        };
        let shape = Shape::from_parts(vec![part(corners)]);
        assert!(shape.reach.distance(Vec2::new(0.5, 2.0)) < 1e-6);
        assert_eq!(Shape::of(&Model::default(), &meshes).parts, []);
        meshes.add(Mesh::new(
            PrimitiveTopology::LineList,
            RenderAssetUsages::default(),
        ));
    }
}
