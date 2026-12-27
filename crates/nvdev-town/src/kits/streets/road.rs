// SPDX-License-Identifier: GPL-3.0-only

//! The asphalt: a crown, ruts, patches of newer asphalt, holes, cracks with dirt and weeds in them, tar, and sand at the
//! edges.

mod dirt;

use super::net::{
    Dice, Flat, Look, Net, Point, apart, mix, parts, push, scatter, shade, steps, unit, wander,
    wave,
};
use super::section::{HALF, KERB, LANE, LONG, SHOULDER, STRIP, WALK, WIDE, county, street};
use super::side::slabs;
use crate::kit::{Frame, Material, Name, Part, Piece, Socket, Solid, State, Surface};
use crate::map::noise::smooth;

/// The tile of the asphalt lies aslant on a road, four to one. So it begins again only after three pieces, and no crack of
/// it lies beside its like.
const ROUND: f32 = 3.0 * LONG;
/// How many different pieces there are of a road in a state: two for each third of the way round.
pub(super) const VARIANTS: u8 = 6;

/// The asphalt in a state. A ruin is that of a broken road below its sand.
pub(super) const fn asphalt(state: State) -> Surface {
    let state = match state {
        State::Ruined => State::Broken,
        other => other,
    };
    Surface::new(Material::Asphalt, state)
}

/// Sand and dirt, in cracks, gutters and drifts. All pieces have the same one.
pub(super) const fn sand() -> Surface {
    Surface::new(Material::Sand, State::Worn)
}

/// The same as a thin film of dust: a small quiet part of the picture, so that no ripples lie on the asphalt.
pub(super) fn on_dust(at: Flat) -> [f32; 2] {
    [0.52 + 0.012 * at[0], 0.52 + 0.012 * at[1]]
}

/// The place in the picture of sand.
pub(super) fn on_sand(at: Flat) -> [f32; 2] {
    // Turned a little, so that the ripples go neither along the street nor across it.
    let [x, z] = [at[0] * 0.92 + at[1] * 0.39, at[1] * 0.92 - at[0] * 0.39];
    sand().uv(x, z)
}

pub(super) const SAND: [f32; 3] = [1.0, 0.97, 0.93];
pub(super) const DIRT: [f32; 3] = [0.30, 0.275, 0.26];
pub(super) const TAR: [f32; 3] = [0.20, 0.22, 0.27];

/// The kind of road that a piece is of. A place counts along it from the beginning of the piece and across it from its
/// middle; at a crossing both count from the middle.
#[derive(Clone, Copy)]
pub(super) struct Bed {
    /// Where it begins and ends along X.
    pub(super) long: [f32; 2],
    /// Half of its width.
    pub(super) half: f32,
    /// Where it was laid in one go. Between two of them is a joint.
    pub(super) bands: &'static [[f32; 2]],
    /// Its height.
    pub(super) section: fn(Flat) -> f32,
    /// How free the surface is to leave that height, from 0 to 1: not at the ends of a piece, where lines lie and at the
    /// gutter.
    pub(super) free: fn(Flat) -> f32,
    /// How far a place is from the ends of the piece: 0 at them, 1 in the middle.
    pub(super) inner: fn(Flat) -> f32,
    /// How far it is to the kerb or to the edge.
    pub(super) edge: fn(Flat) -> f32,
    /// Points on its round edges, where it has some.
    pub(super) arcs: fn() -> Vec<Flat>,
    /// Whether there is road at all.
    pub(super) within: fn(Flat) -> bool,
    /// How dark the oil of cars made it, from 0 to 1.
    pub(super) oil: fn(Flat) -> f32,
    /// How thick the sand at the edge is, how far it reaches, and how much of it is a film over everything.
    pub(super) drift: [f32; 3],
    /// On which sides, that of -Z and that of +Z, its edge ends in gravel and breaks off.
    pub(super) ragged: [bool; 2],
    /// Whether cars braked on it. They came along -X on the side of -Z.
    pub(super) skids: bool,
}

/// How far a place is within a piece of four modules.
fn along(at: Flat) -> f32 {
    inner(at[0], LONG)
}

/// Oil lies in the middle of a lane.
pub(super) fn oil(from_middle: f32, lane: f32) -> f32 {
    1.0 - smooth((from_middle.abs() - 0.5 * lane).abs(), 0.15, 0.55)
}

/// A street of the town.
pub(super) const TOWN: Bed = Bed {
    long: [0.0, LONG],
    half: HALF,
    bands: &[[-HALF, -LANE], [-LANE, 0.0], [0.0, LANE], [LANE, HALF]],
    section: |at| street(at[1]),
    free: |at| {
        let far = at[1].abs();
        along(at) * smooth(far, 0.25, 0.8) * (1.0 - smooth(far, HALF - 0.95, HALF - 0.35))
    },
    inner: along,
    edge: |at| HALF - at[1].abs(),
    arcs: Vec::new,
    within: |_| true,
    oil: |at| oil(at[1], LANE),
    drift: [0.034, 0.95, 0.07],
    ragged: [false; 2],
    skids: false,
};

/// A street of the town just behind a crossing: it is as flat where the stop line lies as at its end.
pub(super) const STOPS: Bed = Bed {
    free: |at| {
        let far = at[1].abs();
        let beside = smooth(far, 0.25, 0.8) * (1.0 - smooth(far, HALF - 0.95, HALF - 0.35));
        beside * smooth(at[0], 1.9, 2.6) * (1.0 - smooth(at[0], LONG - 0.8, LONG))
    },
    skids: true,
    ..TOWN
};

/// The county road.
pub(super) const COUNTY: Bed = Bed {
    long: [0.0, LONG],
    half: WIDE,
    bands: &[[-WIDE, 0.0], [0.0, WIDE]],
    section: |at| county(at[1]),
    free: |at| {
        let far = at[1].abs();
        along(at) * smooth(far, 0.25, 0.8) * (1.0 - smooth(far, WIDE - 0.6, WIDE - 0.3))
    },
    inner: along,
    edge: |at| WIDE - at[1].abs(),
    arcs: Vec::new,
    within: |_| true,
    oil: |at| oil(at[1], WIDE),
    drift: [0.009, 0.36, 0.06],
    ragged: [true; 2],
    skids: false,
};

impl Bed {
    /// Points along a round edge, where the bed has one.
    fn rim(&self, band: [f32; 2]) -> Vec<Flat> {
        let mut all = (self.arcs)();
        all.retain(|at| at[1] >= band[0] && at[1] <= band[1]);
        all
    }

    /// How thick the sand lies at a place, and how solid it is there.
    fn sand(&self, at: Flat) -> [f32; 2] {
        let [thick, reach, film] = self.drift;
        // No kerb holds it at the county road, and the line at the edge has to be seen.
        let much = if self.ragged[0] { 0.45 } else { 0.88 };
        let near = (self.edge)(at);
        [
            thick * (1.0 - smooth(near, 0.0, 0.55 * reach)),
            film + (much - film) * (1.0 - smooth(near, 0.08 * reach, 0.9 * reach)),
        ]
    }

    /// Where the road looks to at a place.
    fn facing(&self, at: Flat) -> Point {
        let slope = |x: f32, z: f32| {
            (self.section)([at[0] + x, at[1] + z]) - (self.section)([at[0] - x, at[1] - z])
        };
        unit([-slope(0.01, 0.0), 0.02, -slope(0.0, 0.01)])
    }
}

/// A hole in the road with a ragged edge.
#[derive(Clone, Copy)]
pub(super) struct Hole {
    pub(super) at: Flat,
    pub(super) size: Flat,
    pub(super) deep: f32,
    pub(super) seed: u32,
}

impl Hole {
    /// The place in this direction, 1 being the edge.
    pub(super) fn place(&self, way: Flat, far: f32) -> Flat {
        let edge = 1.0 + 0.30 * wave(way, 0.62, self.seed);
        [0, 1].map(|n| self.at[n] + self.size[n] * way[n] * edge * far)
    }

    /// How far a place is from the middle, 1 being the edge.
    pub(super) fn part(&self, at: Flat) -> f32 {
        let way = [0, 1].map(|n| (at[n] - self.at[n]) / self.size[n]);
        let far = apart(way, [0.0; 2]);
        if far < 1e-4 {
            return 0.0;
        }
        far / (1.0 + 0.30 * wave(way.map(|n| n / far), 0.62, self.seed))
    }

    pub(super) fn depth(&self, at: Flat) -> f32 {
        let part = self.part(at);
        if part >= 1.6 {
            0.0
        } else if part >= 0.995 {
            // Around it the road has sunk a little.
            -0.012 * (1.0 - smooth(part, 1.0, 1.6))
        } else {
            let floor = 0.72 + 0.28 * (1.0 - part) + 0.10 * wave(at, 0.12, self.seed + 5);
            -0.012 - self.deep * floor * (1.0 - smooth(part, 0.86, 1.0))
        }
    }

    /// Points where its shape needs them.
    fn points(&self) -> Vec<Flat> {
        let mut all = vec![self.at];
        for (far, count, turn) in [
            (1.45, 11_u8, 0.1),
            (1.0, 20, 0.0),
            (0.87, 20, 0.0),
            (0.5, 7, 0.3),
        ] {
            all.extend((0..count).map(|n| {
                let angle = (f32::from(n) + turn) / f32::from(count) * std::f32::consts::TAU;
                let [sine, cosine] = crate::kit::sine_and_cosine(angle);
                self.place([cosine, sine], far)
            }));
        }
        all
    }
}

/// A crack or a joint on its way across a piece.
struct Crack {
    way: Vec<Flat>,
    /// Half of its width.
    half: f32,
    /// Filled with tar, and not with dirt.
    sealed: bool,
    /// How much higher the road is on one side of it, on which side, and how far from it the road lies flat again.
    step: f32,
    side: f32,
    reach: f32,
    /// How many weeds grow in it, for each metre.
    weeds: f32,
}

/// The road of one piece as it is made.
struct Making<'a> {
    bed: &'a Bed,
    state: State,
    third: u8,
    dice: Dice,
    seed: u32,
    holes: Vec<Hole>,
    cracks: Vec<Crack>,
    begins: Begins,
}

/// How far a piece is free at a place along it: 0 at both ends, where the next one begins.
pub(super) fn inner(along: f32, long: f32) -> f32 {
    smooth(along, 0.0, 0.8) * (1.0 - smooth(along, long - 0.8, long))
}

impl Making<'_> {
    fn rut(&self) -> f32 {
        match self.state {
            State::Kept => 0.007,
            State::Worn => 0.015,
            State::Broken | State::Ruined => 0.028,
        }
    }

    /// The height that the road should have. What is drawn is a net over some of its points.
    fn height(&self, at: Flat) -> f32 {
        let free = (self.bed.free)(at);
        let mut up = self.rut() * (wave(at, 1.7, self.seed) + 0.4 * wave(at, 0.6, self.seed + 1));
        for crack in self.cracks.iter().filter(|crack| crack.step > 0.0) {
            up += crack.lifts(at);
        }
        let holes = self.holes.iter().map(|hole| hole.depth(at));
        (self.bed.section)(at) + free * up + holes.fold(0.0, f32::min)
    }

    /// Where a place is in the picture of the asphalt. Each band has its own part of the tile.
    fn on_tile(&self, band: usize, at: Flat) -> [f32; 2] {
        let x = at[0] + f32::from(self.third) * LONG;
        let flips = [[1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]][band % 4];
        let [x, z] = [x * flips[0], at[1] * flips[1]];
        let begins = [[0.0, 0.0], [0.37, 0.61], [0.71, 0.13], [0.19, 0.83]][band % 4];
        [
            (4.0 * x + z) / ROUND + begins[0],
            (4.0 * z - x) / ROUND + begins[1],
        ]
    }

    /// Dark where cars dropped oil, and a little darker here and there.
    fn colour(&self, at: Flat) -> [u8; 4] {
        let oil = 0.16 * (self.bed.oil)(at);
        let edge = 0.10 * (1.0 - smooth((self.bed.edge)(at), 0.0, 0.8));
        let free = (self.bed.inner)(at);
        let cloud = 0.10 * free * wave(at, 1.3, self.seed + 9);
        let holes = self.holes.iter().map(|hole| hole.part(at));
        let near = holes.fold(9.0, f32::min);
        let broken = if near < 0.999 {
            0.42
        } else {
            0.16 * (1.0 - smooth(near, 1.0, 1.5))
        };
        shade([1.0, 0.985, 0.965], 0.96 - oil - edge + cloud - broken, 1.0)
    }
}

/// How far a place is from a crack, positive on its left side, and how much of its step is there: all of it but near its
/// two ends.
fn beside_crack(way: &[Flat], at: Flat) -> [f32; 2] {
    let mut near = (f32::MAX, 0.0);
    let mut gone = 0.0;
    for two in way.windows(2) {
        let [from, to] = [two[0], two[1]];
        let run = [to[0] - from[0], to[1] - from[1]];
        let off = [at[0] - from[0], at[1] - from[1]];
        let long = apart(from, to).max(1e-6);
        let part = ((off[0] * run[0] + off[1] * run[1]) / (long * long)).clamp(0.0, 1.0);
        let far = apart([0, 1].map(|n| from[n] + run[n] * part), at);
        if far < near.0.abs() {
            let left = run[0] * off[1] - run[1] * off[0] > 0.0;
            near = (if left { far } else { -far }, gone + part * long);
        }
        gone += long;
    }
    let ends = near.1.min(gone - near.1);
    [near.0, smooth(ends, 0.0, 0.7)]
}

impl Crack {
    /// How much it lifts the road at a place: most of it just beside the crack, and less further on.
    fn lifts(&self, at: Flat) -> f32 {
        let [far, near] = beside_crack(&self.way, at);
        if far * self.side > 0.0 {
            self.step * near * (1.0 - smooth(far.abs(), 0.05, self.reach))
        } else {
            0.0
        }
    }

    /// How much sand the wind left at the foot of the edge that it lifted, from 0 to 1.
    fn below(&self, at: Flat) -> f32 {
        let [far, near] = beside_crack(&self.way, at);
        if self.step > 0.0 && far * self.side <= 0.0 {
            near * (1.0 - smooth(far.abs(), 0.03, 0.42))
        } else {
            0.0
        }
    }
}

/// One of the pieces of four modules of a road. It begins at X 0 and Z 0 and goes along +X, and the road is as wide as its
/// bed along +Z.
pub(super) fn road(name: Name, bed: &Bed, variant: u8, begins: Begins, seed: u32) -> Piece {
    let state = name.state;
    let (near, _) = surface(state, bed, variant, begins, seed);
    let mut piece = Piece::new(name);
    piece.near = near;
    piece.solid = vec![solid(bed)];
    piece.far = vec![far(bed, state)];
    piece.sockets = vec![Socket {
        name: "next",
        at: Frame::at(LONG, 0.0, 0.0),
    }];
    aside(&mut piece, [0.0, bed.half]);
    piece
}

/// The asphalt of a bed with everything on it, its film of sand last, and its ground, on which other things can lie.
pub(super) fn surface(
    state: State,
    bed: &Bed,
    variant: u8,
    begins: Begins,
    seed: u32,
) -> (Vec<Part>, Vec<Net>) {
    let mut making = Making {
        bed,
        state,
        third: variant % 3,
        dice: Dice::new(seed),
        seed,
        holes: Vec::new(),
        cracks: Vec::new(),
        begins,
    };
    making.break_up(variant);
    let nets = making.nets();
    let height = |at: Flat| {
        let band = bed.bands.iter().position(|band| at[1] <= band[1]);
        nets[band.unwrap_or(nets.len() - 1)].height(at)
    };
    let facing = |at: Point| {
        let at = [at[0], at[2]];
        ((bed.inner)(at) <= 0.0).then(|| bed.facing(at))
    };

    let mut top = Part::new(asphalt(state));
    // A film gets thin and is mixed with what is below it. Weeds and the floor of a hole are whole.
    let mut film = Part::new(sand());
    let mut whole = Part::new(sand());
    let in_hole = |at: Point| {
        let mut holes = making.holes.iter();
        holes.any(|hole| hole.part([at[0], at[2]]) < 0.88)
    };
    for (band, net) in nets.iter().enumerate() {
        let look = |at: Point| Look {
            uv: making.on_tile(band, [at[0], at[2]]),
            tint: making.colour([at[0], at[2]]),
        };
        net.draw(&mut top, look, |at| !in_hole(at), facing);
        let floor = |at: Point| Look {
            uv: on_sand([at[0], at[2]]),
            tint: shade(
                [0.80, 0.76, 0.72],
                0.78 + 0.2 * wave([at[0], at[2]], 0.3, seed),
                1.0,
            ),
        };
        net.draw(&mut whole, floor, in_hole, |_| None);
    }
    making.patches(&mut top, variant, &height);
    making.crumbled(&mut top);
    making.fill(&mut film, &mut whole, &height);
    // The sand lies over the cracks.
    making.sand(&mut film, &nets);
    if bed.skids {
        making.skids(&mut film, &height);
    }
    making.drips(&mut film, &height);
    making.stones(&mut top, &height);
    let mut parts = vec![top, whole, film];
    parts.retain(|part| !part.triangles.is_empty());
    (parts, nets)
}

/// Where a trench across a road was filled: newer asphalt over the seam between two pieces. Its middle is at X 0, and it
/// begins at Z 0 like a road.
pub(super) fn trench(name: Name, bed: &Bed, seed: u32) -> Piece {
    let state = name.state;
    let mut top = Part::new(asphalt(state));
    let mut dice = Dice::new(seed);
    let patch = Patch {
        at: [0.0, 0.0],
        half: [
            dice.between(0.34, 0.44),
            bed.half - if bed.ragged[0] { 0.02 } else { 0.33 },
        ],
        turn: 0.0,
        light: if state == State::Kept { 0.62 } else { 0.78 },
        seed,
    };
    patch.draw(&mut top, |at| (bed.section)(at) + 0.005);
    let mut piece = Piece::new(name);
    piece.near = vec![top];
    aside(&mut piece, [0.0, bed.half]);
    piece
}

/// Moves everything of a piece but its socket `next`: the next piece has its own corner there.
pub(super) fn aside(piece: &mut Piece, by: Flat) {
    let moved = |at: &mut Point| {
        at[0] += by[0];
        at[2] += by[1];
    };
    for part in piece.near.iter_mut().chain(&mut piece.far) {
        part.at.iter_mut().for_each(moved);
    }
    for solid in &mut piece.solid {
        match solid {
            Solid::Box { centre, .. } => moved(centre),
            Solid::Hull(points) | Solid::Mesh(points, _) => points.iter_mut().for_each(moved),
        }
    }
    let sockets = piece.sockets.iter_mut();
    for socket in sockets.filter(|socket| socket.name != "next") {
        moved(&mut socket.at.at);
    }
}

/// Tints of the picture of slabs that look like asphalt, like gravel, like the earth and like sand from afar.
const FAR_ROAD: [f32; 3] = [0.70, 0.68, 0.66];
const FAR_GRAVEL: [f32; 3] = [0.80, 0.70, 0.58];
const FAR_EARTH: [f32; 3] = [0.88, 0.70, 0.52];
const FAR_WALK: [f32; 3] = [0.84, 0.81, 0.76];
const FAR_SAND: [f32; 3] = [0.96, 0.80, 0.58];

/// The colour that the road has from afar.
pub(super) fn from_afar(state: State, long: f32) -> [f32; 3] {
    if state == State::Ruined {
        FAR_SAND
    } else {
        FAR_ROAD.map(|n| n * long)
    }
}

/// From afar: the road, and all that lies beside it, whose own pieces have nothing for afar. All of it has the picture of
/// slabs, so that it is one thing to draw.
fn far(bed: &Bed, state: State) -> Part {
    let road = from_afar(state, 1.0);
    let edge = (bed.section)([1.0, bed.half]);
    let mut rows: Vec<(f32, f32, [f32; 3])> = vec![(0.0, (bed.section)([1.0, 0.0]), road)];
    if bed.ragged[0] {
        rows.extend([
            (bed.half, edge, road),
            (bed.half, edge, FAR_GRAVEL),
            (SHOULDER, 0.02, FAR_GRAVEL),
        ]);
    } else {
        rows.extend([
            (bed.half, edge, road.map(|n| 0.85 * n)),
            (bed.half, edge, FAR_WALK.map(|n| 0.7 * n)),
            (bed.half + 0.03, 0.0, FAR_WALK),
            (bed.half + KERB, 0.0, FAR_WALK),
            (bed.half + KERB, 0.0, FAR_EARTH),
            (bed.half + STRIP, 0.01, FAR_EARTH),
            (bed.half + STRIP, 0.01, FAR_WALK),
            (bed.half + WALK, 0.04, FAR_WALK),
            (bed.half + WALK, 0.02, FAR_EARTH),
            (bed.half + WALK + 0.9, -0.05, FAR_EARTH),
        ]);
    }
    let mut part = Part::new(slabs(state));
    for side in [-1.0, 1.0] {
        let mut before: Option<[u32; 2]> = None;
        for (across, up, colour) in &rows {
            let two = [0.0, LONG].map(|x| {
                let look = Look {
                    uv: slabs(state).uv(x, side * across),
                    tint: shade(*colour, 1.0, 1.0),
                };
                push(&mut part, [x, *up, side * across], [0.0, 1.0, 0.0], look)
            });
            // Between two colours at one place there is nothing.
            let apart = |old: &[u32; 2]| {
                (0..3).any(|n| {
                    let [a, b] = [old[0], two[0]].map(|at| part.at[at as usize][n]);
                    (a - b).abs() > 1e-6
                })
            };
            if let Some(old) = before.filter(apart) {
                let four = [old[0], two[0], two[1], old[1]];
                let four = if side > 0.0 {
                    four
                } else {
                    [four[3], four[2], four[1], four[0]]
                };
                part.triangles
                    .extend([[four[0], four[1], four[2]], [four[0], four[2], four[3]]]);
            }
            before = Some(two);
        }
    }
    part
}

/// What a wheel rolls on: the section, without the holes.
fn solid(bed: &Bed) -> Solid {
    let mut points = Vec::new();
    let mut triangles = Vec::new();
    for (number, part) in (0_u32..).zip(parts(8)) {
        let across = mix(-bed.half, bed.half, part);
        points.extend([0.0, LONG].map(|x| [x, (bed.section)([x, across]), across]));
        if number > 0 {
            let a = 2 * number - 2;
            triangles.extend([[a, a + 2, a + 3], [a, a + 3, a + 1]]);
        }
    }
    Solid::Mesh(points, triangles)
}

impl Making<'_> {
    /// Decides where the road is broken.
    fn break_up(&mut self, variant: u8) {
        let half = self.bed.half;
        let dice = &mut self.dice;
        // The picture of the asphalt has most of the cracks. These are the wide ones, in which something grows.
        let (across, along, holes) = match self.state {
            State::Kept => (0_u8, 0, 0),
            State::Worn => (1, 0, u8::from(variant % 3 == 1)),
            State::Broken => (2, 1, 1 + variant % 3),
            State::Ruined => (1, 0, 1),
        };
        let bad = matches!(self.state, State::Broken | State::Ruined);
        let [first, last] = self.bed.long;
        let long = last - first;
        for number in 0..across {
            let part = (f32::from(number) + dice.between(0.2, 0.8)) / f32::from(across);
            let x = mix(first + 0.9, last - 0.9, part);
            let to = (x + dice.between(-0.9, 0.9)).clamp(first + 0.5, last - 0.5);
            let side = if dice.part() < 0.5 { 1.0 } else { -1.0 };
            let (from, end) = if dice.part() < 0.45 {
                (1.0, -1.0)
            } else {
                (1.0, dice.between(-0.6, 0.2))
            };
            let wide = half - 0.33;
            self.cracks.push(Crack {
                way: wander(
                    [x, side * from * wide],
                    [to, side * end * wide],
                    0.11,
                    0.8,
                    dice,
                ),
                half: 0.0,
                sealed: !bad && dice.part() < 0.7,
                step: 0.0,
                side: 1.0,
                reach: 0.0,
                weeds: if bad { 0.65 } else { 0.35 },
            });
        }
        // Most of a broken road lies flat. A plate of it tilts in half of the pieces, each its own way, large or small.
        let plates = match (self.state, variant) {
            (State::Broken, 1 | 5) => 1_u8,
            (State::Broken, 2) => 2,
            _ => 0,
        };
        for number in 0..plates {
            let turn = dice.between(0.0, std::f32::consts::TAU);
            let [sine, cosine] = crate::kit::sine_and_cosine(turn);
            let size = if number == 0 {
                dice.between(0.8, 1.5)
            } else {
                dice.between(0.35, 0.6)
            };
            let across = if (variant + number).is_multiple_of(2) {
                0.5
            } else {
                -0.5
            };
            let at = [
                first + long * dice.between(0.36, 0.64),
                half * (across + dice.between(-0.12, 0.12)),
            ];
            // The edge bends around the plate, so that it is no line.
            let round = dice.between(0.25, 0.6) * size;
            let ends = [-1.0, 1.0].map(|n| {
                [
                    at[0] + n * size * cosine - round * sine,
                    at[1] + n * size * sine + round * cosine,
                ]
            });
            let peak = [at[0] + 0.3 * round * sine, at[1] - 0.3 * round * cosine];
            let mut way = wander(ends[0], peak, 0.11, 0.9, dice);
            way.pop();
            way.extend(wander(peak, ends[1], 0.11, 0.9, dice));
            way.retain(|on| on[1].abs() < half - 0.4 && on[0] > first + 0.4 && on[0] < last - 0.4);
            if way.len() < 6 {
                continue;
            }
            self.cracks.push(Crack {
                way,
                half: 0.0,
                sealed: false,
                step: dice.between(0.022, 0.050) * size.clamp(0.6, 1.0),
                side: 1.0,
                reach: size * dice.between(0.9, 1.4),
                weeds: 0.8,
            });
        }
        for _ in 0..along {
            let from = [
                first + dice.between(0.06, 0.4) * long,
                dice.between(-0.8, 0.8) * half,
            ];
            let aside = (from[1] + dice.between(-1.4, 1.4)).clamp(0.4 - half, half - 0.4);
            let to = [first + dice.between(0.6, 0.94) * long, aside];
            self.cracks.push(Crack {
                way: wander(from, to, 0.11, 0.8, dice),
                half: 0.0,
                sealed: !bad && dice.part() < 0.6,
                step: 0.0,
                side: 1.0,
                reach: 0.0,
                weeds: if bad { 0.6 } else { 0.3 },
            });
        }
        // The joints between two bands go through the whole piece.
        for band in &self.bed.bands[1..] {
            let z = band[0];
            let wild = if z == 0.0 { 0.12 } else { 0.25 };
            self.cracks.push(Crack {
                way: wander([first, z], [last, z], 0.24, wild, dice),
                half: if bad { 0.007 } else { 0.004 },
                sealed: self.state == State::Kept,
                step: 0.0,
                side: 1.0,
                reach: 0.0,
                weeds: match self.state {
                    State::Kept => 0.0,
                    State::Worn => 0.25,
                    _ => 0.6,
                },
            });
        }
        for crack in self.cracks.iter_mut().filter(|crack| crack.half == 0.0) {
            crack.half = if crack.sealed {
                0.013
            } else {
                self.dice.between(0.0035, if bad { 0.011 } else { 0.007 })
            };
        }
        let dice = &mut self.dice;
        let turn = variant + u8::from(half > 5.0);
        for number in 0..holes {
            let bands = u8::try_from(self.bed.bands.len()).unwrap_or(1);
            let band = self.bed.bands[usize::from((turn + 2 * number + number / 2) % bands)];
            let size = [dice.between(0.22, 0.62), dice.between(0.18, 0.48)];
            let size = if bad { size } else { size.map(|n| n * 0.6) };
            let room = 1.55 * size[1];
            let near_middle = |z: f32| if z == 0.0 { 0.35 } else { 0.05 };
            let [low, high] = [
                band[0] + room + near_middle(band[0]),
                band[1] - room - near_middle(band[1]),
            ];
            let third = (long - 1.9) / f32::from(holes);
            let hole = Hole {
                at: [
                    first + 0.95 + (f32::from(number) + dice.between(0.2, 0.8)) * third,
                    if low < high {
                        dice.between(low, high)
                    } else {
                        f32::midpoint(band[0], band[1])
                    },
                ],
                size,
                deep: dice.between(0.045, 0.085) * if bad { 1.0 } else { 0.55 },
                seed: self.seed + 40 + u32::from(number),
            };
            let clear =
                |other: &Hole| apart(other.at, hole.at) > 1.7 * (other.size[0] + hole.size[0]);
            let edge =
                (self.bed.edge)(hole.at) > if self.bed.ragged[1] { 0.45 } else { 0.25 } + room;
            let clear = self.holes.iter().all(clear) && (self.bed.free)(hole.at) > 0.6;
            if clear && edge && (self.bed.within)(hole.at) {
                self.holes.push(hole);
            }
        }
    }

    /// The ground of each band.
    fn nets(&mut self) -> Vec<Net> {
        let mut nets = Vec::new();
        for band in self.bed.bands {
            let wide = band[1] - band[0];
            let [first, last] = self.bed.long;
            let count = [steps((last - first) / 0.61), steps(wide / 0.62)];
            let (from, to) = ([first, band[0]], [last, band[1]]);
            let mut points = scatter(from, to, count, &mut self.dice);
            let within = |at: &Flat| at[1] > band[0] + 0.02 && at[1] < band[1] - 0.02;
            let edge =
                |at: &Flat| at[0] <= first || at[0] >= last || at[1] <= band[0] || at[1] >= band[1];
            // On both sides of a crack that lifts the road.
            for crack in self.cracks.iter().filter(|crack| crack.step > 0.0) {
                points.retain(|at| edge(at) || crack.way.iter().all(|on| apart(*on, *at) > 0.15));
                for three in crack
                    .way
                    .windows(3)
                    .step_by(2)
                    .filter(|three| within(&three[1]))
                {
                    let long = apart(three[0], three[2]).max(1e-6);
                    let aside = [three[0][1] - three[2][1], three[2][0] - three[0][0]];
                    points.extend(
                        [-0.010, 0.010]
                            .map(|by| [0, 1].map(|n| three[1][n] + aside[n] / long * by)),
                    );
                }
            }
            for hole in &self.holes {
                let inside = hole.at[1] > band[0] && hole.at[1] < band[1];
                if inside {
                    points.retain(|at| edge(at) || hole.part(*at) > 1.55);
                    points.extend(hole.points().iter().filter(|at| within(at)));
                }
            }
            points.retain(|at| (self.bed.within)(*at) && (self.bed.edge)(*at) > -1e-3);
            points.extend(self.bed.rim(*band));
            nets.push(Net::over(&points, |at| self.height(at), self.bed.within));
        }
        nets
    }

    /// Newer asphalt over a hole or a pipe.
    fn patches(&mut self, top: &mut Part, variant: u8, height: &dyn Fn(Flat) -> f32) {
        let count = match self.state {
            State::Kept => u8::from(variant.is_multiple_of(2)),
            State::Worn => 1 + variant % 2,
            State::Broken => u8::from(variant % 2 == 1),
            State::Ruined => 0,
        };
        let long = self.bed.long[1] - self.bed.long[0];
        for number in 0..count {
            let dice = &mut self.dice;
            let half = [dice.between(0.35, 1.05), dice.between(0.3, 0.8)];
            let side = if (variant / 2 + number).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let room = self.bed.half - half[1] - 0.6;
            let at = [
                self.bed.long[0] + dice.between(half[0] + 0.45, long - half[0] - 0.45),
                side * dice.between(0.12, 1.0) * room,
            ];
            let near = |hole: &Hole| apart(hole.at, at) < half[0] + hole.size[0] + 0.3;
            if self.holes.iter().any(near) || (self.bed.edge)(at) < half[1] + 0.3 {
                continue;
            }
            let patch = Patch {
                at,
                half,
                turn: dice.between(-0.06, 0.06),
                light: dice.between(0.70, 0.88),
                seed: self.seed + 70 + u32::from(number),
            };
            patch.draw(top, height);
        }
    }

    /// The edge of a road without a kerb: it wanders, and breaks off over the gravel.
    fn crumbled(&self, top: &mut Part) {
        let rough = if self.state == State::Kept {
            0.05
        } else {
            0.15
        };
        let [first, last] = self.bed.long;
        let long = last - first;
        // As many points as the edge of the road has, so that no gap is between them.
        let [edge, fine] = [steps(long / 0.61), steps(long / 0.188)];
        let sides = [(0, -1.0), (self.bed.bands.len() - 1, 1.0)];
        for ((band, side), _) in sides
            .into_iter()
            .zip(self.bed.ragged)
            .filter(|(_, ragged)| *ragged)
        {
            let half = self.bed.half;
            let out = |part: f32, far: f32| {
                let x = mix(first, last, part);
                let wild = 0.5 + 0.5 * wave([x, side * 3.0], 0.42, self.seed + 21);
                let bite = 0.03 + inner(x - first, long) * rough * wild;
                [x, side * (half + bite + far)]
            };
            let on_edge = parts(edge).map(|part| [mix(first, last, part), side * half]);
            let mut points: Vec<Flat> = on_edge.collect();
            for part in parts(fine) {
                points.extend([out(part, 0.0), out(part, 0.035)]);
            }
            let low = |at: Flat| {
                let beyond = at[1].abs() - out((at[0] - first) / long, 0.0)[1].abs();
                let down = 0.02 * (at[1].abs() - half) + if beyond > 0.01 { 0.06 } else { 0.0 };
                (self.bed.section)([at[0], side * half]) - down
            };
            let net = Net::over(&points, low, |_| true);
            let look = |at: Point| Look {
                uv: self.on_tile(band, [at[0], at[2]]),
                tint: shade([1.0, 0.97, 0.94], 0.74, 1.0),
            };
            net.draw(top, look, |_| true, |_| None);
        }
    }
}

/// Where the sand over a ruin begins.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Begins {
    /// Both ends lie below it.
    Within,
    /// It comes up on this piece.
    Here,
}

/// Newer asphalt that lies a little higher: a rectangle with a rough edge.
pub(super) struct Patch {
    pub(super) at: Flat,
    pub(super) half: Flat,
    /// Its turn, small.
    pub(super) turn: f32,
    /// How light it is: the newer, the darker.
    pub(super) light: f32,
    pub(super) seed: u32,
}

impl Patch {
    pub(super) fn draw(&self, top: &mut Part, height: impl Fn(Flat) -> f32) {
        let mut dice = Dice::new(self.seed);
        let begins = [dice.part(), dice.part()];
        // A place on it, from -1 to 1.
        let place = |[right, down]: Flat, more: f32| {
            let [right, down] = [right * (self.half[0] + more), down * (self.half[1] + more)];
            [
                self.at[0] + right - down * self.turn,
                self.at[1] + down + right * self.turn,
            ]
        };
        let count = self.half.map(|half| steps(2.0 * half / 0.22));
        let mut outline: Vec<Flat> = Vec::new();
        outline.extend(parts(count[0]).flat_map(|n| [[2.0 * n - 1.0, -1.0], [2.0 * n - 1.0, 1.0]]));
        outline.extend(parts(count[1]).flat_map(|n| [[-1.0, 2.0 * n - 1.0], [1.0, 2.0 * n - 1.0]]));
        let rough = |on: Flat| 0.028 * wave(place(on, 0.0), 0.17, self.seed);
        let foot: Vec<Flat> = outline
            .iter()
            .map(|on| place(*on, rough(*on) + 0.02))
            .collect();
        let mut points = foot.clone();
        points.extend(outline.iter().map(|on| place(*on, rough(*on))));
        let inside = self.half.map(|half| steps(half / 0.35));
        for right in parts(inside[0]).skip(1).step_by(2) {
            for down in parts(inside[1]).skip(1).step_by(2) {
                let on = [right, down].map(|n| 1.6 * n - 0.8 + dice.between(-0.08, 0.08));
                points.push(place(on, 0.0));
            }
        }
        let on_foot = |at: Flat| foot.iter().any(|other| apart(*other, at) < 1e-4);
        let up = |at: Flat| {
            let own = if on_foot(at) {
                -0.004
            } else {
                0.010 + 0.003 * wave(at, 0.5, self.seed)
            };
            height(at) + own
        };
        let net = Net::over(&points, up, |_| true);
        let look = |at: Point| {
            let at = [at[0], at[2]];
            let dark = if on_foot(at) { 0.3 } else { 0.0 };
            let light = self.light + 0.05 * wave(at, 0.4, self.seed) - dark;
            Look {
                uv: [
                    (4.0 * at[0] - at[1]) / ROUND + begins[0],
                    (4.0 * at[1] + at[0]) / ROUND + begins[1],
                ],
                tint: shade([1.0, 0.98, 0.955], light, 1.0),
            }
        };
        net.draw(top, look, |_| true, |_| None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The points at one end of a piece, across and up, in order.
    fn end(part: &Part, x: f32) -> Vec<Flat> {
        let at = part.at.iter().filter(|at| (at[0] - x).abs() < 1e-3);
        let mut all: Vec<Flat> = at.map(|at| [at[2], at[1]]).collect();
        all.sort_by(|a, b| a[0].total_cmp(&b[0]));
        all.dedup();
        all
    }

    fn all(bed: &Bed) -> impl Iterator<Item = Piece> {
        let each = State::ALL
            .into_iter()
            .flat_map(|state| (0..VARIANTS).map(move |variant| (state, variant)));
        each.map(move |(state, variant)| {
            let name = Name::new("streets", "road_4", state);
            let seed = 100 * u32::from(variant) + 7;
            road(name, bed, variant, Begins::Within, seed)
        })
    }

    #[test]
    fn every_road_ends_at_the_same_height_across_so_two_of_them_meet() {
        for bed in [&TOWN, &COUNTY] {
            for piece in all(bed) {
                for part in &piece.near {
                    assert_eq!(part.problem(), None, "{:?}", piece.name);
                }
                let asphalt = &piece.near[0];
                for x in [0.0, LONG] {
                    let end = end(asphalt, x);
                    let within = end
                        .iter()
                        .filter(|on| on[0] > 0.0 && on[0] < 2.0 * bed.half);
                    for [across, up] in within {
                        let should = (bed.section)([x, across - bed.half]);
                        assert!(
                            (up - should).abs() < 1e-3,
                            "{:?} {across}: {up}",
                            piece.name
                        );
                    }
                    // The points lie at the same places in every piece.
                    assert!(end.iter().any(|on| (on[0] - bed.half).abs() < 1e-3));
                }
            }
        }
    }

    #[test]
    fn a_broken_road_has_holes_and_a_kept_one_has_none() {
        let deepest = |state: State| {
            let pieces = all(&TOWN).filter(|piece| piece.name.state == state);
            let low = pieces.flat_map(|piece| {
                let points = piece.near[0].at.clone().into_iter();
                points.map(|[_, up, across]| street(across - HALF) - up)
            });
            low.fold(0.0, f32::max)
        };
        assert!(deepest(State::Kept) < 0.012, "{}", deepest(State::Kept));
        assert!(deepest(State::Broken) > 0.05);
    }
}
