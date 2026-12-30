// SPDX-License-Identifier: GPL-3.0-only

//! What stands where: each thing with its name, its place and the way it is made, so that the pieces of the kit are those that
//! the city has and no others.
//!
//! A house is built of pieces and handed over as one model, a block. The card draws a block with one order for each material,
//! and not one for each window and each piece of a wall.

use std::collections::{BTreeMap, BTreeSet};

use crate::kit::{
    Frame, Kind, MODULE, Map, Name, Part, Piece, Solid, Space, State, Town, With, turned,
};
use crate::map::city::AVENUE;
use crate::write::Turn;

/// How a piece is made.
type Make = Box<dyn Fn(Name) -> Piece>;

/// A thing of the city. Its height counts from the ground, or from the floor of its room.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Thing {
    pub(super) name: Name,
    pub(super) at: Frame,
    /// The room in which it stands, and none in the open.
    pub(super) room: Option<&'static str>,
    /// The block of which it is a part, and none when it is a thing of its own.
    pub(super) block: Option<&'static str>,
}

/// The city.
pub(super) struct Plan {
    /// Where the ground is.
    map: Map,
    pub(super) things: Vec<Thing>,
    makes: BTreeMap<Name, Make>,
    /// The room and the block that are filled at the moment.
    room: Option<&'static str>,
    block: Option<&'static str>,
    /// Doors that lead to each other, by their numbers in the list of things.
    doors: Vec<[usize; 2]>,
}

/// A place of the city in modules, with a height in metres above the ground there.
pub(super) const fn place([x, z]: [f32; 2], y: f32, yaw: f32) -> Frame {
    Frame::at(x * MODULE, y, AVENUE + z * MODULE).yaw(yaw)
}

impl Plan {
    /// Nothing yet.
    pub(super) fn new() -> Self {
        Self {
            map: Map::tamarisk(),
            things: Vec::new(),
            makes: BTreeMap::new(),
            room: None,
            block: None,
            doors: Vec::new(),
        }
    }

    /// The same place with a height that counts from 0 and not from the ground.
    pub(super) fn level(&self, at: Frame) -> Frame {
        let [x, y, z] = at.at;
        Frame {
            at: [x, y - self.map.height(x, z), z],
            ..at
        }
    }

    /// Puts a piece of the kit there. The same name is always the same piece.
    pub(super) fn add(
        &mut self,
        piece: &str,
        state: State,
        at: Frame,
        make: impl Fn(Name) -> Piece + 'static,
    ) {
        let name = Name::new("city", piece, state);
        self.makes
            .entry(name.clone())
            .or_insert_with(|| Box::new(make));
        self.things.push(Thing {
            name,
            at,
            room: self.room,
            block: self.block,
        });
    }

    /// Puts a piece of another kit there. `build` puts it into the town only when that kit is one of the town.
    pub(super) fn other(&mut self, kit: &'static str, piece: &str, state: State, at: Frame) {
        let name = Name::new(kit, piece, state);
        self.things.push(Thing {
            name,
            at,
            room: self.room,
            block: self.block,
        });
    }

    /// What is put meanwhile is one block. It may be called more than once for the same one.
    pub(super) fn block(&mut self, name: &'static str, fill: impl FnOnce(&mut Self)) {
        let before = self.block.replace(name);
        fill(self);
        self.block = before;
    }

    /// What is put meanwhile is a thing of its own: a lamp that burns, a door, a tree in the wind, what one can take.
    pub(super) fn apart(&mut self, fill: impl FnOnce(&mut Self)) {
        let before = self.block.take();
        fill(self);
        self.block = before;
    }

    /// Fills an inner room, whose places count from its own corner and floor. The last thing that was put in the open is the
    /// door to it, and the first one in the room is the door back.
    pub(super) fn room(&mut self, name: &'static str, fill: impl FnOnce(&mut Self)) {
        let outer = self.things.len() - 1;
        self.doors.push([outer, outer + 1]);
        self.room = Some(name);
        self.apart(fill);
        self.room = None;
    }

    /// The blocks with where each begins: the middle of its things, on the grid and on the height 0.
    fn blocks(&self) -> BTreeMap<&'static str, Frame> {
        let mut sums: BTreeMap<&'static str, [f32; 3]> = BTreeMap::new();
        for thing in &self.things {
            let Some(block) = thing.block else { continue };
            let [x, _, z] = thing.at.at;
            let sum = sums.entry(block).or_default();
            *sum = [sum[0] + x, sum[1] + 1.0, sum[2] + z];
        }
        let middle =
            |[x, number, z]: [f32; 3]| [x, z].map(|n| (n / number / MODULE).round() * MODULE);
        sums.into_iter()
            .map(|(block, sum)| {
                let [x, z] = middle(sum);
                (block, Frame::at(x, 0.0, z))
            })
            .collect()
    }

    /// The pieces that stand alone somewhere, and the blocks.
    pub(super) fn pieces(&self, with: &With) -> Vec<Piece> {
        let made: BTreeMap<Name, Piece> = self
            .makes
            .iter()
            .map(|(name, make)| (name.clone(), make(name.clone())))
            .collect();
        // A block also has the cars and the rubble of other kits.
        let parts: BTreeSet<&Name> = self
            .things
            .iter()
            .filter(|thing| thing.block.is_some())
            .map(|thing| &thing.name)
            .collect();
        let kits: BTreeSet<&str> = parts
            .iter()
            .map(|name| name.kit)
            .filter(|kit| *kit != "city")
            .collect();
        let others = crate::kits::all()
            .into_iter()
            .filter(|(name, _)| kits.contains(name));
        let others: BTreeMap<Name, Piece> = others
            .flat_map(|(_, kit)| kit.pieces(with))
            .filter(|piece| parts.contains(&piece.name))
            .map(|piece| (piece.name.clone(), piece))
            .collect();
        let mut all: BTreeMap<&'static str, Piece> = BTreeMap::new();
        for (block, at) in self.blocks() {
            let mut whole = Piece::new(block_name(block));
            for thing in self
                .things
                .iter()
                .filter(|thing| thing.block == Some(block))
            {
                let piece = made.get(&thing.name).or_else(|| others.get(&thing.name));
                let piece = piece.unwrap_or_else(|| panic!("nobody makes {:?}", thing.name));
                let [x, y, z] = thing.at.at;
                let inner = Frame {
                    at: [x - at.at[0], y + self.map.height(x, z), z - at.at[2]],
                    ..thing.at
                };
                join(&mut whole, piece, inner);
            }
            for part in &mut whole.near {
                without_tops(part);
            }
            all.insert(block, whole);
        }
        let alone: BTreeSet<&Name> = self
            .things
            .iter()
            .filter(|thing| thing.block.is_none())
            .map(|thing| &thing.name)
            .collect();
        let own = made
            .into_iter()
            .filter(|(name, _)| alone.contains(name))
            .map(|(_, piece)| piece);
        own.chain(all.into_values()).collect()
    }

    /// Puts everything into the town. A piece of another kit stands only when that kit is one of the town.
    pub(super) fn build(&self, town: &mut Town) {
        let mut rooms: BTreeMap<&str, Space> = BTreeMap::new();
        let mut placed = BTreeMap::new();
        for (block, at) in self.blocks() {
            town.put(&block_name(block), self.level(at), Space::Open);
        }
        for (number, thing) in self
            .things
            .iter()
            .enumerate()
            .filter(|(_, thing)| thing.block.is_none())
        {
            if thing.name.kit != "city" && !town.has_kit(thing.name.kit) {
                continue;
            }
            let space = thing.room.map_or(Space::Open, |name| {
                *rooms.entry(name).or_insert_with(|| town.room(name))
            });
            placed.insert(number, town.put(&thing.name, thing.at, space));
        }
        for [outer, inner] in &self.doors {
            town.leads(placed[outer], placed[inner]);
        }
    }
}

/// The name of a block.
fn block_name(block: &str) -> Name {
    Name::new("city", &format!("block_{block}"), State::Worn)
}

/// Higher than this, in metres, nobody sees from the street what lies on a sill, a ledge or a frame.
const ABOVE: f32 = 4.2;
/// So deep is the deepest of them. What is deeper is a floor or a roof, and stays.
const LEDGE: f32 = 0.3;

/// Takes away the upper sides of narrow things that are higher than anybody's eyes, and the points that nothing needs then.
fn without_tops(part: &mut Part) {
    let at = &part.at;
    let is_top = |three: &[u32; 3]| {
        let points = three.map(|n| at[n as usize]);
        let size = |axis: usize| {
            let all = points.map(|point| point[axis]);
            all.into_iter().fold(f32::MIN, f32::max) - all.into_iter().fold(f32::MAX, f32::min)
        };
        points.iter().all(|point| point[1] > ABOVE)
            && three.iter().all(|n| part.normals[*n as usize][1] > 0.95)
            && size(0).min(size(2)) < LEDGE
    };
    let stays: Vec<_> = part
        .triangles
        .iter()
        .filter(|three| !is_top(three))
        .copied()
        .collect();
    let mut less = Part::new(part.surface);
    let mut numbers = BTreeMap::new();
    for three in stays {
        let three = three.map(|old| {
            *numbers.entry(old).or_insert_with(|| {
                let from = old as usize;
                let new = u32::try_from(less.at.len()).expect("a block has few points");
                less.at.push(part.at[from]);
                less.normals.push(part.normals[from]);
                less.uv.push(part.uv[from]);
                less.tint.extend(part.tint.get(from));
                new
            })
        });
        less.triangles.push(three);
    }
    *part = less;
}

/// Adds a piece that stands there to a block.
fn join(block: &mut Piece, piece: &Piece, at: Frame) {
    let dead = matches!(&piece.kind, Kind::Lamp(lamp) if !lamp.burns);
    let still = dead || matches!(piece.kind, Kind::Static | Kind::Plant(_));
    assert!(
        still,
        "{:?} is a thing of its own and no part of a block",
        piece.name
    );
    let turn = Turn::new([0.0, at.yaw, 0.0]);
    for (all, own) in [(&mut block.near, &piece.near), (&mut block.far, &piece.far)] {
        for part in own {
            let mut part = part.clone();
            part.turn_from(0, at.at, &turn);
            let film = |part: &Part| part.tint.iter().any(|tint| tint[3] < u8::MAX);
            match all
                .iter_mut()
                .find(|other| other.surface == part.surface && film(other) == film(&part))
            {
                Some(other) => other.append(&part),
                None => all.push(part),
            }
        }
    }
    let there = |points: &[[f32; 3]]| {
        points
            .iter()
            .map(|point| {
                at.on(Frame {
                    at: *point,
                    yaw: 0.0,
                })
                .at
            })
            .collect()
    };
    block
        .solid
        .extend(piece.solid.iter().map(|solid| match solid {
            Solid::Box { centre, half, yaw } => {
                let [x, y, z] = turned(*centre, at.yaw);
                Solid::Box {
                    centre: [at.at[0] + x, at.at[1] + y, at.at[2] + z],
                    half: *half,
                    yaw: yaw + at.yaw,
                }
            }
            Solid::Hull(points) => Solid::Hull(there(points)),
            Solid::Mesh(points, triangles) => Solid::Mesh(there(points), triangles.clone()),
        }));
}
