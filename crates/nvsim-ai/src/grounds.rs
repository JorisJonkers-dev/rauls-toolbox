// SPDX-License-Identifier: GPL-3.0-only

//! [`Grounds`]: every mesh of a game, with the joints between them and the doors that lead from one to another.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::Forms;
use nvsim_world::Space;
use nvsim_world::forms::cell::CellForm;
use nvsim_world::forms::reference::ReferenceForm;

use crate::forms::mesh::MeshForm;
use crate::forms::placed::Thing;
use crate::ground::{Marks, Mesh, Side, Triangle};
use crate::lines::{Point, between, length, length_over, onto, point};
use crate::numbers::{KEPT_FROM_A_CORNER, OFF_THE_GROUND};

/// A place in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// What its numbers count in.
    pub space: Space,
    /// X, Y and Z.
    pub at: [f32; 3],
}

/// A place on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct On {
    /// The number of the mesh, in the order of their ids.
    pub mesh: u32,
    /// The number of the triangle in it.
    pub triangle: u16,
    /// Where on the triangle.
    pub at: Point,
}

/// A mesh, and where it lies.
#[derive(Debug, Clone)]
pub struct Piece {
    /// Its id.
    pub id: FormId,
    /// The cell on whose floor it lies.
    pub cell: FormId,
    /// What its corners count in.
    pub space: Space,
    /// Its triangles.
    pub mesh: Arc<Mesh>,
}

/// A door that a person can open, and what is behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Doorway {
    /// Where it stands.
    pub at: [f32; 3],
    /// Where somebody arrives.
    pub to: Spot,
    /// How he is turned then, in steps of which a whole turn has 65,536.
    pub turn: u16,
}

/// A way out of a triangle through a door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Exit {
    /// The door.
    pub door: FormId,
    /// Where a person stands to use it.
    pub before: Point,
    /// Where he arrives.
    pub to: Spot,
    /// How he is turned then.
    pub turn: u16,
    /// From where he goes on.
    pub lands: On,
}

/// Every mesh of a game.
///
/// It is made once, from the forms, and never changes: nothing cuts or switches a mesh yet. So it is no state, and every
/// machine of a session has the same one.
#[derive(Debug, Default)]
pub struct Grounds {
    /// In the order of the ids. Its place here is the number of a mesh.
    pieces: Vec<Piece>,
    /// From where to where each of them reaches along X and Y.
    boxes: Vec<[[f64; 2]; 2]>,
    /// The meshes of a space, in the order of their numbers.
    in_space: BTreeMap<Space, Vec<u32>>,
    /// Of every corner of every triangle, whether the ground ends there: one bit for each corner.
    edges: Vec<Vec<u8>>,
    exits: BTreeMap<(u32, u16), Vec<Exit>>,
    /// The triangles on which a door stands that nobody opens. No way goes over them, and whoever looks for one takes
    /// another way or gives up, as he does where the ground ends: a locked door is an obstacle for the search, also one
    /// that only closes a wall (`[hypothesis]`, claim C6 of `specs/world/doors-in-place.md` and claim C28 of
    /// `specs/world/ground-for-paths.md`, with the request `actor-path-door`; who has a key is not read yet).
    shut: BTreeSet<(u32, u16)>,
    /// Of every triangle, the number of its island.
    islands: Vec<Vec<u32>>,
    /// The places at which somebody arrives through a door, by their space.
    arrivals: BTreeMap<Space, Vec<Point>>,
}

impl Grounds {
    /// These meshes, and these doors by their ids. A mesh that comes twice counts once.
    ///
    /// A mesh names its doors by id, and a door names the place behind it. So a door that is not among them leads nowhere,
    /// and everything else stands.
    #[must_use]
    pub fn new(pieces: Vec<Piece>, doors: &BTreeMap<FormId, Doorway>) -> Self {
        Self::with_shut(pieces, doors, &BTreeSet::new())
    }

    /// These meshes, these doors, and the doors by their ids that nobody opens: their triangles are shut, no way goes
    /// over them. What the mesh says of its doors names them, and the caller says which of them nobody opens.
    #[must_use]
    pub fn with_shut(
        mut pieces: Vec<Piece>,
        doors: &BTreeMap<FormId, Doorway>,
        shut: &BTreeSet<FormId>,
    ) -> Self {
        pieces.sort_by_key(|piece| piece.id);
        pieces.dedup_by_key(|piece| piece.id);
        let mut grounds = Self {
            boxes: pieces.iter().map(|piece| reach(&piece.mesh)).collect(),
            pieces,
            shut: BTreeSet::new(),
            ..Self::default()
        };
        for (number, piece) in (0..).zip(&grounds.pieces) {
            for &(id, triangle) in piece.mesh.doors() {
                if shut.contains(&id) {
                    grounds.shut.insert((number, triangle));
                }
            }
        }
        for (number, piece) in (0..).zip(&grounds.pieces) {
            let same = grounds.in_space.entry(piece.space).or_default();
            same.push(number);
        }
        grounds.edges = grounds.find_edges();
        let mut exits: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (number, piece) in (0..).zip(&grounds.pieces) {
            for &(id, triangle) in piece.mesh.doors() {
                let way = doors.get(&id);
                if let Some(exit) = way.and_then(|way| grounds.exit(id, way, number, triangle)) {
                    exits.entry((number, triangle)).or_default().push(exit);
                }
            }
        }
        for exit in exits.values().flatten() {
            let arrivals = grounds.arrivals.entry(exit.to.space).or_default();
            arrivals.push(exit.lands.at);
        }
        grounds.exits = exits;
        grounds.islands = grounds.find_islands();
        grounds
    }

    /// Those of the plugins. Left out are a mesh that is switched off, one of a cell that no plugin has, and a door that is
    /// locked: who has a key is not known yet, and a person for whom a door is closed goes another way (a `[hypothesis]`,
    /// claim C28 of `specs/world/ground-for-paths.md`, with the request `actor-path-door`).
    ///
    /// A door that only closes a wall leads to no other mesh, so it is not one of these doors, and one without a lock is
    /// open ground: the game domain opens it when a person walks at it, by `specs/world/doors-in-place.md`. One with a
    /// lock is shut: the mesh says where it stands, and no way goes over its triangle.
    ///
    /// The kinds of the forms of this crate and of `nvsim-world` have to be there.
    #[must_use]
    pub fn of(forms: Forms<'_>) -> Self {
        let pieces = forms.ids_of::<MeshForm>().filter_map(|id| {
            let form = forms.get::<MeshForm>(id)?;
            let space = forms.get::<CellForm>(form.cell)?.space;
            (!form.is_off).then(|| Piece {
                id,
                cell: form.cell,
                space,
                mesh: Arc::clone(&form.mesh),
            })
        });
        let mut doors = BTreeMap::new();
        let mut shut = BTreeSet::new();
        for id in forms.ids_of::<Thing>() {
            let Some(thing) = forms.get::<Thing>(id) else {
                continue;
            };
            match (&thing.door, &thing.lock) {
                (Some(door), None) => {
                    let Some(space) = forms
                        .get::<ReferenceForm>(door.other)
                        .and_then(|it| it.space)
                    else {
                        continue;
                    };
                    doors.insert(
                        id,
                        Doorway {
                            at: door.at.xyz(),
                            to: Spot {
                                space,
                                at: door.to.xyz(),
                            },
                            turn: door.turn,
                        },
                    );
                }
                (None, Some(_)) => {
                    shut.insert(id);
                }
                _ => {}
            }
        }
        Self::with_shut(pieces.collect(), &doors, &shut)
    }

    /// The way out through a door that is used from this triangle, when there is ground behind it.
    ///
    /// That a person goes on from the nearest triangle at the place where he arrives is a `[hypothesis]`: claim C19 of
    /// `specs/world/ground-for-paths.md`, with the request `actor-path-door`. The triangle that the other side names for
    /// its own door does not count, so a door whose other side has none still works in this direction.
    fn exit(&self, door: FormId, way: &Doorway, mesh: u32, triangle: u16) -> Option<Exit> {
        let corners = self.corners(mesh, triangle)?;
        Some(Exit {
            door,
            before: before(corners, point(way.at)),
            to: way.to,
            turn: way.turn,
            lands: self.nearest(way.to)?,
        })
    }

    /// Finds the corners at which the ground ends. It ends there for every triangle that has the corner, also for one of
    /// another mesh behind a border, whose corner lies at the same place.
    fn find_edges(&self) -> Vec<Vec<u8>> {
        let place = |at: Point| at.map(f64::to_bits);
        let mut ends = BTreeSet::new();
        let every = || {
            let pieces = (0..).zip(&self.pieces);
            pieces.flat_map(|(mesh, piece)| {
                let triangles = (0..).zip(piece.mesh.triangles());
                triangles.map(move |(triangle, found)| (piece, mesh, triangle, found))
            })
        };
        for (piece, mesh, triangle, found) in every() {
            let corners = piece.mesh.corners_of(found);
            for side in (0..3).filter(|side| self.behind(mesh, triangle, *side).is_none()) {
                if is_ground(found) {
                    ends.extend(
                        [side, (side + 1) % 3].map(|corner| (piece.space, place(corners[corner]))),
                    );
                }
            }
        }
        let mut edges = vec![Vec::new(); self.pieces.len()];
        for (piece, mesh, _, found) in every() {
            let corners = piece.mesh.corners_of(found);
            let ends = |corner: usize| ends.contains(&(piece.space, place(corners[corner])));
            let bits = (0..3).map(|corner| u8::from(ends(corner)) << corner);
            edges[mesh as usize].push(bits.sum());
        }
        edges
    }

    /// Whether the ground ends at each of the corners of a triangle.
    #[must_use]
    pub fn edges(&self, mesh: u32, triangle: u16) -> Option<[bool; 3]> {
        let edges = self.edges.get(usize::try_from(mesh).ok()?)?;
        let bits = edges.get(usize::from(triangle))?;
        Some([0, 1, 2].map(|corner| bits & (1 << corner) != 0))
    }

    /// The meshes, in the order of their numbers.
    #[must_use]
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    /// The space of the mesh with this number.
    #[must_use]
    pub fn space(&self, mesh: u32) -> Option<Space> {
        Some(self.piece(mesh)?.space)
    }

    fn piece(&self, mesh: u32) -> Option<&Piece> {
        self.pieces.get(usize::try_from(mesh).ok()?)
    }

    /// The triangle with this number.
    #[must_use]
    pub fn triangle(&self, mesh: u32, triangle: u16) -> Option<&Triangle> {
        let triangles = self.piece(mesh)?.mesh.triangles();
        triangles.get(usize::from(triangle))
    }

    /// Where the corners of this triangle are.
    #[must_use]
    pub fn corners(&self, mesh: u32, triangle: u16) -> Option<[Point; 3]> {
        let found = self.triangle(mesh, triangle)?;
        Some(self.piece(mesh)?.mesh.corners_of(found))
    }

    /// The triangle behind a side, with the number of its mesh. Nothing where the ground ends, where the neighbour is a
    /// mesh that is not there, has no such triangle, lies in another space, or is shut: the triangle of a door that
    /// nobody opens holds like a wall.
    #[must_use]
    pub fn behind(&self, mesh: u32, triangle: u16, side: usize) -> Option<(u32, u16)> {
        let there = match self.triangle(mesh, triangle)?.sides.get(side)? {
            Side::End => None,
            Side::Within(other) => Some((mesh, *other)),
            Side::Beyond(joint) => {
                let found = self
                    .pieces
                    .binary_search_by_key(&joint.mesh, |piece| piece.id);
                let other = u32::try_from(found.ok()?).ok()?;
                (self.space(other) == self.space(mesh)).then_some((other, joint.triangle))
            }
        };
        there.filter(|(mesh, triangle)| {
            !self.shut.contains(&(*mesh, *triangle))
                && self.triangle(*mesh, *triangle).is_some_and(is_ground)
        })
    }

    /// The doors that are used from this triangle.
    #[must_use]
    pub fn exits(&self, mesh: u32, triangle: u16) -> &[Exit] {
        self.exits.get(&(mesh, triangle)).map_or(&[], Vec::as_slice)
    }

    /// The way through a door. When it is used from several triangles, that of the first.
    #[must_use]
    pub fn through(&self, door: FormId) -> Option<&Exit> {
        let mut exits = self.exits.values().flatten();
        exits.find(|exit| exit.door == door)
    }

    /// Whether somebody could get from one place to the other, if every door led both ways. So where this says no there is
    /// no way, and nobody has to look at all the ground to find that out.
    #[must_use]
    pub fn may_be_joined(&self, one: &On, other: &On) -> bool {
        let island = |on: &On| {
            let islands = self.islands.get(on.mesh as usize)?;
            islands.get(usize::from(on.triangle))
        };
        island(one) == island(other)
    }

    /// Gives every triangle the number of its island: what is joined, by sides or by doors, has the same number.
    fn find_islands(&self) -> Vec<Vec<u32>> {
        let sizes = self.pieces.iter().map(|piece| piece.mesh.triangles().len());
        // Where the triangles of a mesh begin in a row of them all.
        let mut firsts = vec![0];
        for size in sizes.clone() {
            firsts.push(firsts[firsts.len() - 1] + size);
        }
        let number = |mesh: u32, triangle: u16| firsts[mesh as usize] + usize::from(triangle);
        // Every triangle points to another one of its island, and the first of them to itself.
        let mut to: Vec<_> = (0..firsts[self.pieces.len()]).collect();
        let first = |to: &mut Vec<usize>, mut at: usize| {
            while to[at] != at {
                to[at] = to[to[at]];
                at = to[at];
            }
            at
        };
        let mut join = |one: usize, other: usize| {
            let (one, other) = (first(&mut to, one), first(&mut to, other));
            to[one.max(other)] = one.min(other);
        };
        for (mesh, piece) in (0..).zip(&self.pieces) {
            for (triangle, _) in (0..).zip(piece.mesh.triangles()) {
                let around = (0..3).filter_map(|side| self.behind(mesh, triangle, side));
                let doors = self.exits(mesh, triangle).iter();
                let doors = doors.map(|exit| (exit.lands.mesh, exit.lands.triangle));
                for (other, there) in around.chain(doors) {
                    join(number(mesh, triangle), number(other, there));
                }
            }
        }
        let island = |at| u32::try_from(first(&mut to, at)).unwrap_or(u32::MAX);
        let all: Vec<_> = (0..firsts[self.pieces.len()]).map(island).collect();
        let of = |(first, size): (&usize, usize)| all[*first..first + size].to_vec();
        firsts.iter().zip(sizes).map(of).collect()
    }

    /// The places of a space at which somebody arrives through a door.
    #[must_use]
    pub fn arrivals(&self, space: Space) -> &[Point] {
        self.arrivals.get(&space).map_or(&[], Vec::as_slice)
    }

    /// The meshes of a cell, by their numbers.
    pub fn in_cell(&self, cell: FormId) -> impl Iterator<Item = u32> {
        let pieces = (0..).zip(&self.pieces);
        pieces.filter_map(move |(number, piece)| (piece.cell == cell).then_some(number))
    }

    /// The corners of every triangle of the ground that comes this near to a place as seen from above, along X and along Y.
    pub fn around(&self, spot: Spot, reach: f64) -> impl Iterator<Item = [Point; 3]> {
        let from = point(spot.at);
        let here = self.in_space.get(&spot.space).into_iter().flatten();
        let meshes = here.filter_map(move |&mesh| {
            let reaches = self.boxes.get(usize::try_from(mesh).ok()?)?;
            comes_near(*reaches, from, reach).then(|| self.piece(mesh))?
        });
        meshes.flat_map(move |piece| {
            let mesh = &piece.mesh;
            let ground = mesh.triangles().iter().filter(|one| is_ground(one));
            let corners = ground.map(|triangle| mesh.corners_of(triangle));
            corners.filter(move |corners| comes_near(reach_of(*corners), from, reach))
        })
    }

    /// The place on the ground that is nearest to this one, when there is one within [`OFF_THE_GROUND`]. Of two that are
    /// equally near it is that of the lower number.
    #[must_use]
    pub fn nearest(&self, spot: Spot) -> Option<On> {
        let from = point(spot.at);
        let on = self.near(spot, |there| length(there, from), OFF_THE_GROUND);
        on.map(|(on, _)| on)
    }

    /// The ground straight below or above a place, when there is some no further away than `height`. Of several floors it
    /// is the nearest.
    #[must_use]
    pub fn floor(&self, spot: Spot, height: f64) -> Option<On> {
        let from = point(spot.at);
        let up = |there: Point| {
            let is_there = (0..2).all(|axis| there[axis].to_bits() == from[axis].to_bits());
            let up = (there[2] - from[2]).abs();
            if is_there { up } else { f64::INFINITY }
        };
        self.near(spot, up, height).map(|(on, _)| on)
    }

    /// The place on the ground for which `far` gives the least, which is `most` at most. It is asked for the place of every
    /// triangle that is nearest as seen from above.
    fn near(&self, spot: Spot, far: impl Fn(Point) -> f64, most: f64) -> Option<(On, f64)> {
        let from = point(spot.at);
        let mut best: Option<(On, f64)> = None;
        for &mesh in self.in_space.get(&spot.space)? {
            let (Some(piece), Some(reaches)) =
                (self.piece(mesh), self.boxes.get(mesh as usize).copied())
            else {
                continue;
            };
            if !comes_near(reaches, from, OFF_THE_GROUND) {
                continue;
            }
            for (triangle, found) in (0..).zip(piece.mesh.triangles()) {
                let corners = piece.mesh.corners_of(found);
                if !is_ground(found) || !comes_near(reach_of(corners), from, OFF_THE_GROUND) {
                    continue;
                }
                let at = onto(corners, from);
                let away = far(at);
                if away <= most && best.is_none_or(|(_, least)| away < least) {
                    let on = On { mesh, triangle, at };
                    best = Some((on, away));
                }
            }
        }
        best
    }
}

/// Whether somebody can walk on this triangle. Water is ground for everybody: who swims is not known yet, and its cost
/// keeps people out of it.
fn is_ground(triangle: &Triangle) -> bool {
    !triangle.marks.has(Marks::DELETED)
}

/// Whether something that reaches from here to there along X and Y comes this near to a place.
fn comes_near([low, high]: [[f64; 2]; 2], to: Point, by: f64) -> bool {
    (0..2).all(|axis| to[axis] >= low[axis] - by && to[axis] <= high[axis] + by)
}

/// From where to where a triangle reaches along X and Y.
fn reach_of(corners: [Point; 3]) -> [[f64; 2]; 2] {
    let [a, b, c] = corners;
    [f64::min, f64::max].map(|pick| [0, 1].map(|axis| pick(pick(a[axis], b[axis]), c[axis])))
}

/// From where to where a mesh reaches along X and Y. An empty one reaches nowhere.
fn reach(mesh: &Mesh) -> [[f64; 2]; 2] {
    let nowhere = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    let triangles = mesh.triangles().iter();
    triangles
        .map(|triangle| reach_of(mesh.corners_of(triangle)))
        .fold(nowhere, |[low, high], [least, most]| {
            [
                [0, 1].map(|axis| low[axis].min(least[axis])),
                [0, 1].map(|axis| high[axis].max(most[axis])),
            ]
        })
}

/// Where in this triangle a person stands to use a door that is at `door`: as near to it as the triangle goes, and
/// [`KEPT_FROM_A_CORNER`] back from there, because the door stands in a wall.
fn before(corners: [Point; 3], door: Point) -> Point {
    let nearest = onto(corners, door);
    let [a, b, c] = corners;
    let middle = [0, 1, 2].map(|axis| (a[axis] + b[axis] + c[axis]) / 3.0);
    let far = length_over(nearest, middle);
    if far <= KEPT_FROM_A_CORNER {
        middle
    } else {
        between(nearest, middle, KEPT_FROM_A_CORNER / far)
    }
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells, placed, schema, worldspace};

    use super::*;
    use crate::made::{Drawn, teleport};
    use crate::testing::{grounds, room, spot};
    use crate::way::{NoWay, Search};
    use nvdata_testkit::plugin_file::{PluginFile, RecordSpec};
    use nvsim_core::{FormKinds, FormTable};

    const SIDE: f32 = 128.0;

    /// Two meshes of one room whose borders touch.
    fn joined() -> [Drawn; 2] {
        let mut west = Drawn::squares(&["."], SIDE, [0.0; 3]);
        let mut east = Drawn::squares(&["."], SIDE, [SIDE, 0.0, 0.0]);
        Drawn::join((&mut west, 1), (&mut east, 2));
        [west, east]
    }

    #[test]
    fn a_joint_leads_to_the_other_mesh_and_a_missing_neighbour_ends_the_ground() {
        let [west, east] = joined();
        let both = grounds(&[(1, 9, &west), (2, 9, &east)], &[]);
        // The first triangle of the west has its second side to the east.
        assert_eq!(both.behind(0, 0, 1), Some((1, 1)));
        assert_eq!(both.behind(1, 1, 2), Some((0, 0)));
        assert_eq!(both.behind(0, 0, 0), None);
        let alone = grounds(&[(1, 9, &west)], &[]);
        assert_eq!(alone.behind(0, 0, 1), None);
        assert_eq!(alone.behind(0, 0, 2), Some((0, 1)));
        // A neighbour in another room is no neighbour, whatever its numbers say.
        let apart = grounds(&[(1, 9, &west), (2, 8, &east)], &[]);
        assert_eq!(apart.behind(0, 0, 1), None);
        // The neighbour is there and has fewer triangles than the joint says.
        let mut wrong = west.clone();
        wrong.links[0].2 = 2;
        let wrong = grounds(&[(1, 9, &wrong), (2, 9, &east)], &[]);
        assert_eq!(wrong.behind(0, 0, 1), None);
    }

    #[test]
    fn the_ground_ends_at_the_corners_of_a_wall_also_for_the_mesh_beside_it() {
        // Two rows of two squares, and a hole in the other mesh that touches the border in its middle.
        let mut west = Drawn::squares(&["..", ".."], SIDE, [0.0; 3]);
        let mut east = Drawn::squares(&["..", "#."], SIDE, [2.0 * SIDE, 0.0, 0.0]);
        Drawn::join((&mut west, 1), (&mut east, 2));
        let grounds = grounds(&[(1, 9, &west), (2, 9, &east)], &[]);
        let [first, second] = west.at(0, 0);
        // South and west, south and east, north and east: only the last is in the middle of the ground.
        assert_eq!(grounds.edges(0, first), Some([true, true, false]));
        assert_eq!(grounds.edges(0, second), Some([true, false, true]));
        let [first, _] = west.at(1, 1);
        assert_eq!(grounds.edges(0, first), Some([false, true, true]));
        assert_eq!(grounds.edges(0, 99), None);
        assert_eq!(grounds.edges(9, 0), None);
    }

    #[test]
    fn numbers_that_are_of_nothing_give_nothing() {
        let [west, east] = joined();
        let both = grounds(&[(1, 9, &west), (2, 9, &east)], &[]);
        assert_eq!(both.behind(0, 0, 3), None);
        assert_eq!(both.behind(0, 2, 0), None);
        assert_eq!(both.behind(2, 0, 0), None);
        assert_eq!(both.corners(2, 0), None);
        assert_eq!(both.space(2), None);
        assert_eq!(both.exits(0, 0), []);
        assert_eq!(both.arrivals(room(9)), [[0.0; 3]; 0]);
    }

    #[test]
    fn what_a_side_or_a_door_joins_is_one_island() {
        let two = Drawn::squares(&[".#."], 128.0, [0.0; 3]);
        let one = Drawn::squares(&["."], 128.0, [0.0; 3]);
        let mut with_a_door = one.clone();
        with_a_door.doors = vec![(0x30, 0)];
        let to = spot(8, [10.0; 3]);
        let door = Doorway {
            at: [9.0; 3],
            to,
            turn: 0,
        };
        let drawings = [(1, 9, &two), (2, 8, &one), (3, 7, &with_a_door)];
        let grounds = grounds(&drawings, &[(0x30, door)]);
        let on = |mesh, triangle| On {
            mesh,
            triangle,
            at: [0.0; 3],
        };
        let joined = |a: (u32, u16), b: (u32, u16)| {
            let both = [grounds.may_be_joined(&on(a.0, a.1), &on(b.0, b.1))];
            assert_eq!(both, [grounds.may_be_joined(&on(b.0, b.1), &on(a.0, a.1))]);
            both[0]
        };
        assert!(joined((0, 0), (0, 1)));
        assert!(!joined((0, 0), (0, 2)), "a hole is between them");
        assert!(joined((2, 1), (1, 1)), "a door counts both ways");
        assert!(!joined((0, 0), (1, 0)));
        assert_eq!(grounds.through(id(0, 0x30)).map(|exit| exit.to), Some(to));
        assert_eq!(grounds.through(id(0, 0x31)), None);
    }

    #[test]
    fn a_deleted_triangle_is_no_ground() {
        let mut drawn = Drawn::squares(&["."], SIDE, [0.0; 3]);
        drawn.triangles[1].marks = 0x8;
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        assert_eq!(grounds.behind(0, 0, 2), None);
        // Beside the line between the two, on the side of the deleted one.
        let on = grounds.nearest(spot(9, [30.0, 40.0, 0.0])).unwrap();
        assert_eq!((on.triangle, on.at), (0, [35.0, 35.0, 0.0]));
    }

    #[test]
    fn a_place_stands_on_the_nearest_floor_and_not_on_one_that_is_far() {
        let low = Drawn::squares(&[".."], SIDE, [0.0; 3]);
        let high = Drawn::squares(&["."], SIDE, [0.0, 0.0, 200.0]);
        let grounds = grounds(&[(1, 9, &low), (2, 9, &high)], &[]);
        let mesh = |at| grounds.nearest(spot(9, at)).map(|on| (on.mesh, on.at));
        assert_eq!(mesh([5.0, 9.0, 90.0]), Some((0, [5.0, 9.0, 0.0])));
        assert_eq!(mesh([5.0, 9.0, 110.0]), Some((1, [5.0, 9.0, 200.0])));
        assert_eq!(mesh([5.0, -9.0, 7.0]), Some((0, [5.0, 0.0, 0.0])));
        assert_eq!(mesh([5.0, 9.0, 329.0]), None);
        assert_eq!(mesh([5.0, -129.0, 0.0]), None);
        assert_eq!(grounds.nearest(spot(8, [5.0, 9.0, 0.0])), None);
        // Both floors are as far away, and the lower number wins.
        assert_eq!(mesh([5.0, 9.0, 100.0]), Some((0, [5.0, 9.0, 0.0])));

        let floor = |at, height| grounds.floor(spot(9, at), height).map(|on| on.at[2]);
        assert_eq!(floor([5.0, 9.0, 500.0], 400.0), Some(200.0));
        assert_eq!(floor([5.0, 9.0, 500.0], 200.0), None);
        assert_eq!(floor([5.0, -1.0, 0.0], 400.0), None);
    }

    #[test]
    fn the_ground_around_a_place_is_that_of_its_space_and_no_deleted_one() {
        let mut long = Drawn::squares(&["...."], SIDE, [0.0; 3]);
        long.triangles[1].marks = 0x8;
        let other = Drawn::squares(&["."], SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &long), (2, 8, &other)], &[]);
        let around = |cell, at, reach| grounds.around(spot(cell, at), reach).count();
        // Four squares of two triangles, without the deleted one.
        assert_eq!(around(9, [0.0, 0.0, 900.0], 1000.0), 7);
        assert_eq!(around(9, [500.0, 60.0, 0.0], 10.0), 2);
        assert_eq!(around(9, [500.0, 190.0, 0.0], 60.0), 0);
        assert_eq!(around(8, [0.0; 3], 1000.0), 2);
        assert_eq!(around(7, [0.0; 3], 1000.0), 0);
        assert_eq!(around(9, [f32::NAN; 3], 1000.0), 0);
        let found: Vec<_> = grounds.around(spot(8, [0.0; 3]), 1.0).collect();
        assert_eq!(found[0], grounds.corners(1, 0).unwrap());
    }

    #[test]
    fn a_door_is_used_from_in_front_of_it_and_leads_to_the_nearest_ground() {
        let mut here = Drawn::squares(&["."], SIDE, [0.0; 3]);
        here.doors = vec![(0x30, 0), (0x31, 1)];
        let there = Drawn::squares(&["."], SIDE, [0.0; 3]);
        let to = spot(8, [10.0, -20.0, 0.0]);
        let way = Doorway {
            at: [128.0, 64.0, 0.0],
            to,
            turn: 7,
        };
        let deep = Doorway {
            to: spot(8, [10.0, 20.0, -900.0]),
            ..way
        };
        // The door 0x31 leads to where no ground is.
        let grounds = grounds(
            &[(1, 9, &here), (2, 8, &there)],
            &[(0x30, way), (0x31, deep)],
        );
        let [exit] = grounds.exits(0, 0) else {
            panic!("one door")
        };
        assert_eq!((exit.door, exit.to, exit.turn), (id(0, 0x30), to, 7));
        assert_eq!((exit.lands.mesh, exit.lands.at), (1, [10.0, 0.0, 0.0]));
        let far = length_over(exit.before, [128.0, 64.0, 0.0]);
        assert!((far - KEPT_FROM_A_CORNER).abs() < 1e-9, "{:?}", exit.before);
        assert_eq!(grounds.exits(0, 1), []);
        assert_eq!(grounds.arrivals(room(8)), [[10.0, 0.0, 0.0]]);
    }

    #[test]
    fn in_a_small_triangle_a_door_is_used_from_the_middle() {
        let corners = [[0.0; 3], [30.0, 0.0, 0.0], [0.0, 30.0, 3.0]];
        assert_eq!(before(corners, [0.0; 3]), [10.0, 10.0, 1.0]);
    }

    /// A room whose door leads to a cell of a worldspace, and the records of both.
    fn plugin(off: bool, level: u8) -> FormTable {
        let mut inside = Drawn::squares(&["."], SIDE, [0.0; 3]);
        inside.doors.push((0x30, 0));
        let mut mesh = inside.record(0x20, 0x10);
        mesh.flags |= u32::from(off) << 11;
        let door = placed(0x30, 7, [128.0, 64.0, 0.0]);
        let door = teleport(door, 0x31, [4100.0, 50.0, 0.0], 0.0);
        let door = door.sub(b"XLOC", &[&[level][..], &[0; 11]].concat());
        let lost = Drawn::squares(&["."], SIDE, [0.0; 3]).record(0x22, 0x99);
        let room = CellSpec::new(cell(0x10, None), vec![mesh, door, lost]);
        // This one names no cell, so it lies in the one in whose group it is.
        let outside = Drawn::squares(&["."], SIDE, [4096.0, 0.0, 0.0]);
        let square = CellSpec::new(
            cell(0x11, Some([1, 0])),
            vec![
                outside.record(0x21, 0),
                placed(0x31, 7, [4100.0, 40.0, 0.0]),
            ],
        );
        let world = worldspace(
            RecordSpec::new(b"WRLD", 1),
            CellSpec::new(cell(2, None), Vec::new()),
            vec![square],
        );
        let file = PluginFile::new()
            .group(inner_cells(vec![room]))
            .group(world);
        let plugins = Plugins::from_files(&[("Base.esm", file)]);
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        nvsim_world::forms::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        assert_eq!(problems, []);
        table
    }

    #[test]
    fn the_records_of_a_plugin_give_the_meshes_and_the_doors_between_them() {
        let table = plugin(false, 0);
        let grounds = Grounds::of(Forms::new(&table));
        let world = Space::World(id(0, 1));
        // The mesh of a cell that no plugin has is not there.
        assert_eq!(grounds.pieces().len(), 2);
        assert_eq!(
            [0, 1].map(|mesh| grounds.space(mesh)),
            [Some(room(0x10)), Some(world)]
        );
        let exit = grounds.exits(0, 0)[0];
        assert_eq!((exit.to.space, exit.lands.mesh), (world, 1));
        let cells = [0x10, 0x11, 0x12].map(|cell| grounds.in_cell(id(0, cell)).next());
        assert_eq!(cells, [Some(0), Some(1), None]);
    }

    #[test]
    fn a_locked_door_and_a_mesh_that_is_off_are_left_out() {
        let table = plugin(false, 1);
        let locked = Grounds::of(Forms::new(&table));
        assert_eq!((locked.pieces().len(), locked.exits(0, 0)), (2, &[][..]));
        let table = plugin(true, 0);
        let off = Grounds::of(Forms::new(&table));
        assert_eq!(off.in_cell(id(0, 0x10)).count(), 0);
        assert_eq!(off.pieces().len(), 1);
    }

    /// A mesh of three squares in a row, whose middle one is a doorway: both its triangles are named with a door in
    /// place. When `locked` says so, the door has a lock.
    fn street(locked: bool) -> Grounds {
        let mut drawn = Drawn::squares(&["..."], SIDE, [0.0; 3]);
        let [one, two] = drawn.at(1, 0);
        drawn.doors = vec![(0x30, one), (0x30, two)];
        let mesh = drawn.record(0x20, 0x10);
        let mut door = placed(0x30, 7, [192.0, 64.0, 0.0]);
        if locked {
            door = door.sub(b"XLOC", &[[25, 0, 0, 0], [0; 4], [0; 4]].concat());
        }
        let records = vec![RecordSpec::new(b"DOOR", 7), door, mesh];
        let room = CellSpec::new(cell(0x10, None), records);
        let file = PluginFile::new().group(inner_cells(vec![room]));
        let plugins = Plugins::from_files(&[("Base.esm", file)]);
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        nvsim_world::forms::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        assert_eq!(problems, []);
        Grounds::of(Forms::new(&table))
    }

    #[test]
    fn a_locked_door_in_place_shuts_its_way_and_the_search_gives_up() {
        // Without a lock the doorway is open ground: whoever walks at it, the game domain opens it.
        let open = street(false);
        let west = open.nearest(spot(0x10, [64.0, 64.0, 0.0])).unwrap();
        let east = open.nearest(spot(0x10, [320.0, 64.0, 0.0])).unwrap();
        assert!(open.may_be_joined(&west, &east));
        // With a lock nobody opens, its triangles hold like a wall: no way goes over them.
        let shut = street(true);
        let west = shut.nearest(spot(0x10, [64.0, 64.0, 0.0])).unwrap();
        let east = shut.nearest(spot(0x10, [320.0, 64.0, 0.0])).unwrap();
        assert!(!shut.may_be_joined(&west, &east));
        // Whoever looks for a way gives up in the usual way.
        let from = spot(0x10, [64.0, 64.0, 0.0]);
        let to = spot(0x10, [320.0, 64.0, 0.0]);
        assert_eq!(Search::new(&shut, from, to).unwrap_err(), NoWay::NotJoined);
        assert!(Search::new(&open, from, to).is_ok());
    }
}
