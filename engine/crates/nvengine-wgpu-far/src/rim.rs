// SPDX-License-Identifier: GPL-3.0-only

//! The walls below the edges of the land.
//!
//! Two pieces of land that meet have other heights along the line between them when one of them is coarser. Where the one
//! behind is higher, one would look below it and see the sky. So a wall goes down from each edge, in the colours of the edge.
//! It is seen in such a gap only, because everywhere else the land before it hides it.

use bevy::asset::RenderAssetUsages;
use bevy::math::{Rect, Vec2, Vec3, Vec3Swizzles};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology, VertexAttributeValues};

/// How far a wall goes down, in metres. The most that two edges are apart in the main worldspaces of both games is 46.1
/// metres, between two blocks of the coarsest level, and 99 of 100 corners there are less than 19 apart `[observed]`.
const DEEP: f32 = 50.0;

/// A corner of the land: where it is, and where its picture is read.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Corner {
    place: Vec3,
    uv: Vec2,
    normal: Vec3,
}

impl Corner {
    /// What is so far on the way from this one to another one.
    fn towards(self, other: Self, share: f32) -> Self {
        Self {
            place: self.place.lerp(other.place, share),
            uv: self.uv.lerp(other.uv, share),
            normal: self.normal.lerp(other.normal, share),
        }
    }
}

/// The land of a block. It reads the mesh as it is asked, because only a few of many thousand triangles meet a line.
#[derive(Debug, Clone, Copy)]
pub struct Land<'a> {
    stands: Vec3,
    places: &'a [[f32; 3]],
    uv: &'a [[f32; 2]],
    normals: &'a [[f32; 3]],
    corners: &'a Indices,
}

/// A straight line over the ground from north to south or from west to east, and on which side of it the land is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Line {
    /// 0 when all of it is at one place from west to east, and 1 when it is at one from north to south.
    axis: usize,
    at: f32,
    /// Where it begins and ends along the other axis.
    from: f32,
    to: f32,
    /// 1 when the land is on the side of the larger numbers, and -1 otherwise.
    side: f32,
}

impl Line {
    /// The four sides of a square whose land is inside of it, or around it.
    fn around(Rect { min, max }: Rect, is_inside: bool) -> [Self; 4] {
        let side = if is_inside { 1.0 } else { -1.0 };
        let line = |axis: usize, at: f32, side: f32| Self {
            axis,
            at,
            from: min[1 - axis],
            to: max[1 - axis],
            side,
        };
        [
            line(0, min.x, side),
            line(0, max.x, -side),
            line(1, min.y, side),
            line(1, max.y, -side),
        ]
    }

    /// How far a corner is on the side of the land.
    fn above(self, corner: Corner) -> f32 {
        (corner.place.xz()[self.axis] - self.at) * self.side
    }

    /// Whether a place is on it.
    fn has(self, place: Vec2) -> bool {
        (place[self.axis] - self.at).abs() < 0.01
    }

    /// Whether these places are on both sides of it, or some of them on it and the others on the side of the land.
    fn meets(self, places: [Vec2; 3]) -> bool {
        let is_above = places.map(|place| (place[self.axis] - self.at) * self.side > 0.0);
        is_above.contains(&true) && is_above.contains(&false)
    }

    /// Where a triangle crosses the line, or where its side lies on it and the triangle is on the side of the land.
    fn cross(self, triangle: [Corner; 3]) -> Option<[Corner; 2]> {
        let above = triangle.map(|corner| self.above(corner));
        let mut found = [None; 2];
        let mut add = |corner: Corner| {
            if let Some(free) = found.iter_mut().find(|one| one.is_none()) {
                *free = Some(corner);
            }
        };
        for (one, next) in [(0, 1), (1, 2), (2, 0)] {
            if above[one] == 0.0 {
                add(triangle[one]);
            } else if above[one] * above[next] < 0.0 {
                let share = above[one] / (above[one] - above[next]);
                add(triangle[one].towards(triangle[next], share));
            }
        }
        let [Some(one), Some(other)] = found else {
            return None;
        };
        self.within([one, other])
    }

    /// What of a piece is between the ends of the line.
    fn within(self, [one, other]: [Corner; 2]) -> Option<[Corner; 2]> {
        let along = |corner: Corner| corner.place.xz()[1 - self.axis];
        let (from, length) = (along(one), along(other) - along(one));
        if length == 0.0 {
            return None;
        }
        let share = |at: f32| ((at - from) / length).clamp(0.0, 1.0);
        let mut ends = [share(self.from), share(self.to)];
        ends.sort_by(f32::total_cmp);
        let [begins, ends] = ends;
        (begins < ends).then(|| [one.towards(other, begins), one.towards(other, ends)])
    }
}

impl<'a> Land<'a> {
    /// The land of a mesh that stands there. One that has no places or no place in a picture has none.
    pub fn of(mesh: &'a Mesh, stands: Vec3) -> Option<Self> {
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
        let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            return None;
        };
        Some(Self {
            stands,
            places,
            uv,
            normals,
            corners: mesh.indices()?,
        })
    }

    fn corner(&self, index: usize) -> Option<Corner> {
        Some(Corner {
            place: self.stands + Vec3::from(*self.places.get(index)?),
            uv: Vec2::from(*self.uv.get(index)?),
            normal: Vec3::from(*self.normals.get(index)?),
        })
    }

    /// Each triangle: its corners in the mesh, and where they are on the ground.
    fn triangles(&self) -> impl Iterator<Item = ([usize; 3], [Vec2; 3])> {
        let mut corners = self.corners.iter();
        let next = move || Some([corners.next()?, corners.next()?, corners.next()?]);
        std::iter::from_fn(next).map_while(|corners| {
            let [a, b, c] = corners.map(|index| self.places.get(index));
            let places = [a?, b?, c?].map(|place| (self.stands + Vec3::from(*place)).xz());
            Some((corners, places))
        })
    }

    /// The walls below the sides of its block. There are none where the file has its own: each of the 2,720 blocks of land of the
    /// two large worldspaces has walls below all its sides that go down far below the lowest land `[observed]` (their files, read
    /// on 2026-12-27).
    pub fn walls_of(&self, block: Rect) -> Option<Mesh> {
        let sides = Line::around(block, true);
        let is_wall = |places: [Vec2; 3]| {
            let mut sides = sides.iter();
            sides.any(|side| places.iter().all(|place| side.has(*place)))
        };
        if self.triangles().any(|(_, places)| is_wall(places)) {
            return None;
        }
        self.walls(sides)
    }

    /// The walls below the edge that the near cells cut into it.
    pub fn walls_around(&self, near: Rect) -> Option<Mesh> {
        self.walls(Line::around(near, false))
    }

    /// There is no mesh where no land meets a line.
    fn walls(&self, lines: [Line; 4]) -> Option<Mesh> {
        let corners: Vec<Corner> = self.pieces(lines).flatten().collect();
        (!corners.is_empty()).then(|| mesh(&corners))
    }

    /// The pieces of wall below these lines.
    fn pieces(&self, lines: [Line; 4]) -> impl Iterator<Item = [Corner; 4]> {
        self.triangles().flat_map(move |(corners, places)| {
            lines.into_iter().filter_map(move |line| {
                if !line.meets(places) {
                    return None;
                }
                let [a, b, c] = corners.map(|index| self.corner(index));
                Some(wall(line.cross([a?, b?, c?])?, line))
            })
        })
    }
}

/// The two upper and the two lower corners of a piece of wall, in the order in which its front faces away from the land.
fn wall([one, other]: [Corner; 2], line: Line) -> [Corner; 4] {
    let mut away = Vec2::ZERO;
    away[line.axis] = -line.side;
    let away = Vec3::new(away.x, 0.0, away.y);
    let along = other.place - one.place;
    // Down and then along goes round the front when it is seen from where this points to.
    let faces = Vec3::NEG_Y.cross(along).dot(away) > 0.0;
    let [one, other] = if faces { [one, other] } else { [other, one] };
    let down = |corner: Corner| Corner {
        place: corner.place - Vec3::Y * DEEP,
        ..corner
    };
    [one, down(one), down(other), other]
}

fn mesh(corners: &[Corner]) -> Mesh {
    let places: Vec<_> = corners.iter().map(|corner| corner.place).collect();
    let normals: Vec<_> = corners.iter().map(|corner| corner.normal).collect();
    let uv: Vec<_> = corners.iter().map(|corner| corner.uv).collect();
    let count = u32::try_from(corners.len()).unwrap_or(u32::MAX);
    let four = (0..count).step_by(4);
    let indices = four.flat_map(|one| [0, 1, 2, 0, 2, 3].map(|next| one + next));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_indices(Indices::U32(indices.collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corner(x: f32, y: f32, z: f32) -> Corner {
        Corner {
            place: Vec3::new(x, y, z),
            uv: Vec2::new(x, z),
            normal: Vec3::Y,
        }
    }

    /// A square of 10 metres that rises to the east, of two triangles.
    fn slope() -> [[Corner; 3]; 2] {
        let [a, b, c, d] = [
            corner(0.0, 0.0, 0.0),
            corner(0.0, 0.0, 10.0),
            corner(10.0, 5.0, 10.0),
            corner(10.0, 5.0, 0.0),
        ];
        [[a, b, c], [a, c, d]]
    }

    fn land(triangles: &[[Corner; 3]]) -> Mesh {
        let corners = triangles.as_flattened();
        let count = u32::try_from(corners.len()).unwrap();
        let mut mesh = mesh(corners);
        mesh.insert_indices(Indices::U32((0..count).collect()));
        mesh
    }

    /// The highest corners of the walls, and which way each wall faces.
    fn walls(square: Rect, is_inside: bool) -> Vec<([Vec3; 2], Vec3)> {
        let mesh = land(&slope());
        let land = Land::of(&mesh, Vec3::ZERO).unwrap();
        let shape = |[one, low, _, other]: [Corner; 4]| {
            let front = (low.place - one.place).cross(other.place - one.place);
            ([one.place, other.place], front.normalize())
        };
        land.pieces(Line::around(square, is_inside))
            .map(shape)
            .collect()
    }

    #[test]
    fn a_block_has_a_wall_below_each_of_its_sides_that_faces_away() {
        let walls = walls(Rect::new(0.0, 0.0, 10.0, 10.0), true);
        assert_eq!(walls.len(), 4);
        for side in [Vec3::NEG_X, Vec3::X, Vec3::NEG_Z, Vec3::Z] {
            assert!(walls.iter().any(|wall| wall.1 == side), "{side}");
        }
        for ([one, other], _) in &walls {
            assert_eq!((*one - *other).xz().length(), 10.0);
            assert_eq!([one.y, other.y], [one.x / 2.0, other.x / 2.0]);
        }
    }

    #[test]
    fn around_the_near_cells_the_walls_face_inwards_and_end_with_them() {
        // The square reaches over the block to the west, so no land meets that side.
        let walls = walls(Rect::new(-5.0, 2.0, 4.0, 6.0), false);
        let mut lengths = [0.0; 4];
        for ([one, other], face) in &walls {
            let along = (*one - *other).xz();
            assert_eq!(one.y, one.x / 2.0, "the height of the land there");
            let side = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
            let side = side.iter().position(|one| one.abs_diff_eq(*face, 1e-5));
            lengths[side.unwrap()] += along.length();
        }
        let is_near = |(found, meant): (&f32, &f32)| (found - meant).abs() < 1e-4;
        assert!(
            lengths.iter().zip(&[0.0, 4.0, 4.0, 4.0]).all(is_near),
            "{lengths:?}"
        );
    }

    #[test]
    fn a_square_that_no_land_meets_has_no_walls() {
        let far = Rect::new(20.0, 20.0, 30.0, 30.0);
        let mesh = land(&slope());
        let land = Land::of(&mesh, Vec3::ZERO).unwrap();
        assert!(land.walls_around(far).is_none());
        assert!(land.walls_of(far).is_none());
        // The same land that stands there has them.
        let there = Land::of(&mesh, Vec3::new(20.0, 0.0, 20.0)).unwrap();
        assert!(there.walls_of(far).is_some());
    }

    #[test]
    fn a_block_whose_file_has_walls_gets_no_others() {
        let block = Rect::new(0.0, 0.0, 10.0, 10.0);
        let near = Rect::new(2.0, 2.0, 4.0, 6.0);
        let without = land(&slope());
        let without = Land::of(&without, Vec3::ZERO).unwrap();
        let count = without.walls_of(block).map(|mesh| mesh.count_vertices());
        assert_eq!(count, Some(16), "a wall on each side");
        let deep = corner(0.0, -200.0, 0.0);
        let own = [corner(0.0, 0.0, 0.0), deep, corner(10.0, 5.0, 0.0)];
        let with = land(&[slope().as_slice(), &[own]].concat());
        let with = Land::of(&with, Vec3::ZERO).unwrap();
        assert!(with.walls_of(block).is_none());
        // Below the edge of the near cells no file has any.
        assert!(with.walls_around(near).is_some());
    }
}
