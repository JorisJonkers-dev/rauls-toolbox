// SPDX-License-Identifier: GPL-3.0-only

//! [`Mesh`]: the ground of one record, made of triangles.

use std::fmt;

use nvdata_resolve::FormId;

use crate::lines::Point;

/// How far from the origin a corner can be. It is far more than any world has, and up to here an `f32` still tells two
/// neighbours apart.
const FARTHEST: f32 = 4_194_304.0;

/// The ground of one record, checked: every number in it that counts something is the number of a thing that is there.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    corners: Vec<[f32; 3]>,
    triangles: Vec<Triangle>,
    doors: Vec<(FormId, u16)>,
}

/// One triangle of a [`Mesh`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    /// The numbers of its corners.
    pub corners: [u16; 3],
    /// What is behind its sides: from the first corner to the second, from there to the third, and back to the first.
    pub sides: [Side; 3],
    /// What a person has to know of it.
    pub marks: Marks,
}

/// What is behind a side of a triangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Nothing: the ground ends.
    End,
    /// The triangle of the same mesh with this number.
    Within(u16),
    /// A triangle of another mesh.
    Beyond(Joint),
}

/// A triangle of another mesh, by the id of the mesh. So a mesh whose neighbour is not there still stands, and its ground
/// ends at that side. Whether the neighbour has a triangle with this number is asked when somebody goes there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Joint {
    /// The other mesh.
    pub mesh: FormId,
    /// The number of the triangle in it.
    pub triangle: u16,
}

/// The marks of a triangle, as the record has them: claims C14 and C20 of `specs/world/ground-for-paths.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks(pub u16);

impl Marks {
    /// The layout calls such a triangle deleted. That nobody walks there is a `[hypothesis]`, and
    /// `actor-ground-link-kinds` asks it.
    pub const DELETED: Self = Self(0x8);
    /// People like to walk here: `[documented]`, claims C20 and C21.
    pub const PREFERRED: Self = Self(0x40);
    /// Under water: `[documented]`, claims C20 and C22.
    pub const WATER: Self = Self(0x200);

    /// Whether every bit of `other` is set.
    #[must_use]
    pub const fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether the neighbour behind this side is in another mesh. That there are three such marks is `[documented]`
    /// (claim C14). That the first of them belongs to the first side, and so on, is a `[hypothesis]`: the page does not
    /// say it, and the request is `actor-ground-triangle-links`.
    #[must_use]
    pub const fn leads_out(self, side: usize) -> bool {
        side < 3 && self.0 & (1 << side) != 0
    }
}

/// What a record says about its ground, before anything is checked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parts {
    /// The corners.
    pub corners: Vec<[f32; 3]>,
    /// The triangles.
    pub triangles: Vec<RawTriangle>,
    /// The connections to other meshes. One that no person takes on foot has no joint: see [`joint`].
    pub links: Vec<Option<Joint>>,
    /// The doors to other cells, each with the number of the triangle from which it is used.
    pub doors: Vec<(FormId, u16)>,
}

/// A triangle with the numbers of the record: claim C3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawTriangle {
    /// The numbers of the corners.
    pub corners: [u16; 3],
    /// The numbers of the three sides.
    pub edges: [i16; 3],
    /// The marks.
    pub marks: Marks,
}

/// Why a mesh is damaged. The whole mesh is left out then: ground that is wrong in one place hides the fault, and people
/// would walk through a wall there. That is a choice of this engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Damage {
    /// A corner is at no place.
    Corner {
        /// The number of the corner.
        corner: usize,
        /// What it says.
        at: [f32; 3],
    },
    /// There are more triangles than a side can name.
    TooMany(usize),
    /// A triangle names a corner, a triangle or a connection that is not there.
    Triangle {
        /// The number of the triangle.
        triangle: usize,
        /// What it names.
        names: &'static str,
        /// The number that it gives.
        number: i32,
    },
    /// A door names a triangle that is not there.
    Door {
        /// The door.
        door: FormId,
        /// The number that it gives.
        triangle: u16,
    },
}

impl fmt::Display for Damage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Corner { corner, at } => write!(f, "corner {corner} is at no place: {at:?}"),
            Self::TooMany(count) => write!(f, "{count} triangles are more than a side can name"),
            Self::Triangle {
                triangle,
                names,
                number,
            } => write!(
                f,
                "triangle {triangle} names the {names} {number}, which is not there"
            ),
            Self::Door { door, triangle } => {
                write!(
                    f,
                    "the door {door} is used from the triangle {triangle}, which is not there"
                )
            }
        }
    }
}

impl std::error::Error for Damage {}

impl Mesh {
    /// Checks every number of a record.
    ///
    /// # Errors
    ///
    /// Returns the first [`Damage`].
    pub fn new(parts: Parts) -> Result<Self, Damage> {
        let Parts {
            corners,
            triangles,
            links,
            doors,
        } = parts;
        let count = triangles.len();
        if count > usize::from(u16::MAX) {
            return Err(Damage::TooMany(count));
        }
        let corners = corners.into_iter().enumerate();
        let corners = corners.map(|(corner, at)| place(at).ok_or(Damage::Corner { corner, at }));
        let corners = corners.collect::<Result<Vec<_>, _>>()?;
        let checked = |(triangle, raw): (usize, RawTriangle)| {
            let wrong = |names, number| Damage::Triangle {
                triangle,
                names,
                number,
            };
            for corner in raw.corners {
                if usize::from(corner) >= corners.len() {
                    return Err(wrong("corner", corner.into()));
                }
            }
            let mut sides = [Side::End; 3];
            for (number, side) in sides.iter_mut().enumerate() {
                let edge = raw.edges[number];
                let leads_out = raw.marks.leads_out(number);
                *side = behind(edge, leads_out, count, &links).ok_or_else(|| {
                    let names = if leads_out { "connection" } else { "triangle" };
                    wrong(names, edge.into())
                })?;
            }
            Ok(Triangle {
                corners: raw.corners,
                sides,
                marks: raw.marks,
            })
        };
        let triangles = triangles.into_iter().enumerate().map(checked);
        let triangles = triangles.collect::<Result<Vec<_>, _>>()?;
        for &(door, triangle) in &doors {
            if usize::from(triangle) >= count {
                return Err(Damage::Door { door, triangle });
            }
        }
        Ok(Self {
            corners,
            triangles,
            doors,
        })
    }

    /// Its triangles, in the order of their numbers.
    #[must_use]
    pub fn triangles(&self) -> &[Triangle] {
        &self.triangles
    }

    /// Its doors to other cells, each with the number of the triangle from which it is used.
    #[must_use]
    pub fn doors(&self) -> &[(FormId, u16)] {
        &self.doors
    }

    /// Where the corners of one of its triangles are.
    #[must_use]
    pub fn corners_of(&self, triangle: &Triangle) -> [Point; 3] {
        let at = |corner: u16| self.corners.get(usize::from(corner)).copied();
        triangle
            .corners
            .map(|corner| at(corner).unwrap_or_default().map(f64::from))
    }
}

/// Where a corner is: its three numbers are a place of the worldspace or of the room, with the axes and the unit of a
/// placed reference, and not a place in the cell. Nothing for three numbers that are no place.
///
/// That is a `[hypothesis]`, claim C5 of `specs/world/ground-for-paths.md`, and the request is
/// `actor-ground-triangle-links`. The claim also says that the corners go round against the clock as seen from above.
/// Nothing here hangs on that: which way round they go is counted.
fn place(corner: [f32; 3]) -> Option<[f32; 3]> {
    let is_near = |number: &f32| number.abs() <= FARTHEST;
    corner.iter().all(is_near).then_some(corner)
}

/// What is behind a side with this edge number, or nothing when the number is that of no triangle and no connection.
/// `leads_out` is [`Marks::leads_out`] for the side, and `count` the number of triangles.
///
/// That the number is that of the neighbour, -1 where the ground ends, and the place in the list of the connections for a
/// side that leads out, is a `[hypothesis]`: claim C4 of `specs/world/ground-for-paths.md`, with the request
/// `actor-ground-triangle-links`.
fn behind(edge: i16, leads_out: bool, count: usize, links: &[Option<Joint>]) -> Option<Side> {
    if edge == -1 {
        return Some(Side::End);
    }
    let number = u16::try_from(edge).ok()?;
    if leads_out {
        let joint = links.get(usize::from(number))?;
        return Some(joint.map_or(Side::End, Side::Beyond));
    }
    (usize::from(number) < count).then_some(Side::Within(number))
}

/// The joint of a connection of this kind, when a person can go there on foot: over a border (0), and over one to a mesh
/// that can be switched off (3). The two kinds of a ledge (1 and 2) are left out, because nobody climbs or jumps yet, and
/// so is a kind that no page names.
///
/// What the kinds are is a `[hypothesis]`: claim C15 of `specs/world/ground-for-paths.md`, with the request
/// `actor-ground-link-kinds`.
#[must_use]
pub fn joint(kind: u32, mesh: FormId, triangle: u16) -> Option<Joint> {
    matches!(kind, 0 | 3).then_some(Joint { mesh, triangle })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvsim_testkit::id;

    fn triangle(corners: [u16; 3], edges: [i16; 3], marks: u16) -> RawTriangle {
        RawTriangle {
            corners,
            edges,
            marks: Marks(marks),
        }
    }

    /// Two triangles that share a side. The second has a side to another mesh, and one over a ledge.
    fn two() -> Parts {
        let corners = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        Parts {
            corners: corners.map(|[x, y]| [x, y, 1.0]).to_vec(),
            triangles: vec![
                triangle([0, 1, 2], [-1, -1, 1], 0),
                triangle([0, 2, 3], [0, 1, 0], 0x46),
            ],
            links: vec![joint(1, id(0, 8), 5), joint(0, id(0, 9), 7)],
            doors: vec![(id(0, 3), 1)],
        }
    }

    #[test]
    fn a_side_leads_to_a_triangle_to_another_mesh_or_to_nothing() {
        let mesh = Mesh::new(two()).unwrap();
        let [first, second] = mesh.triangles() else {
            panic!("two triangles")
        };
        assert_eq!(first.sides, [Side::End, Side::End, Side::Within(1)]);
        let beyond = Joint {
            mesh: id(0, 9),
            triangle: 7,
        };
        // The third side leads over a ledge, and nobody goes there.
        assert_eq!(
            second.sides,
            [Side::Within(0), Side::Beyond(beyond), Side::End]
        );
        assert!(second.marks.has(Marks::PREFERRED) && !second.marks.has(Marks::WATER));
        assert_eq!(mesh.doors(), [(id(0, 3), 1)]);
        let corners = mesh.corners_of(second);
        assert_eq!(
            corners,
            [[0.0, 0.0, 1.0], [10.0, 10.0, 1.0], [0.0, 10.0, 1.0]]
        );
    }

    #[test]
    fn a_connection_is_walked_when_it_is_a_border() {
        let of_kind = |kind| joint(kind, id(0, 9), 7).is_some();
        assert_eq!(
            [0, 1, 2, 3, 4, u32::MAX].map(of_kind),
            [true, false, false, true, false, false]
        );
    }

    #[test]
    fn only_the_three_lowest_marks_lead_out() {
        let marks = Marks(0b1101);
        assert_eq!(
            [0, 1, 2, 3].map(|side| marks.leads_out(side)),
            [true, false, true, false]
        );
    }

    #[test]
    fn a_number_that_is_that_of_nothing_damages_the_mesh() {
        type Spoil = fn(&mut Parts);
        let cases: [(Spoil, &str); 9] = [
            (
                |parts| parts.triangles[1].corners[2] = 4,
                "triangle 1 names the corner 4, which",
            ),
            (
                |parts| parts.triangles[0].edges[0] = 2,
                "triangle 0 names the triangle 2, which",
            ),
            (
                |parts| parts.triangles[0].edges[0] = -2,
                "triangle 0 names the triangle -2, which",
            ),
            (
                |parts| parts.triangles[1].edges[1] = 2,
                "triangle 1 names the connection 2, which",
            ),
            (
                |parts| parts.triangles[1].edges[1] = -7,
                "triangle 1 names the connection -7, which",
            ),
            (
                |parts| parts.doors[0].1 = 2,
                "is used from the triangle 2, which",
            ),
            (
                |parts| parts.corners[3][2] = f32::NAN,
                "corner 3 is at no place",
            ),
            (|parts| parts.corners[0][0] = 1e9, "corner 0 is at no place"),
            (
                |parts| parts.triangles = vec![parts.triangles[0]; 65_536],
                "65536 triangles are more",
            ),
        ];
        for (spoil, told) in cases {
            let mut parts = two();
            spoil(&mut parts);
            let damage = Mesh::new(parts).unwrap_err().to_string();
            assert!(damage.contains(told), "{damage}");
        }
    }

    #[test]
    fn a_mesh_without_anything_is_one() {
        let mesh = Mesh::new(Parts::default()).unwrap();
        assert!(mesh.triangles().is_empty() && mesh.doors().is_empty());
    }
}
