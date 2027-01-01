// SPDX-License-Identifier: GPL-3.0-only

//! Roofs: rows of shingles that lie over each other, curl and fly away, the wood below them, eaves, ridges and gutters.
//!
//! A piece of roof looks along -Z: its eave is there, the wall below it is at Z 0, and it goes up along +Z to the ridge. Y 0
//! is the top of the walls.

use super::timber::{
    Board, Dice, End, Heap, LAP, Point, STUD, facing, mix, plane, plus, quad, unit,
};
use super::{Paint, bare_wood, zinc};
use crate::kit::{MODULE, Material, Part, Solid, State, Surface};
use crate::map::noise::{noise, smooth};

/// How far the eave goes out over the wall: 18 inches, and the roof over a gable: 12 inches.
pub(super) const EAVE: f32 = 0.4572;
pub(super) const RAKE: f32 = 0.3048;
/// How high the shingles are above the top of the wall, straight up.
const ABOVE: f32 = 0.175;
/// A tab of a shingle: 12 inches.
const TAB: f32 = 0.3048;
/// The wood below the shingles.
const DECK: f32 = 0.022;

/// How a roof slopes, and how far it goes from the wall to the ridge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Slope {
    /// How much it goes up in a metre.
    pub(super) pitch: f32,
    /// From the wall to the ridge, level.
    pub(super) run: f32,
}

impl Slope {
    /// Up along the roof, and away from it.
    fn axes(self) -> [Point; 2] {
        let along = unit([0.0, self.pitch, 1.0]);
        [along, [0.0, along[2], -along[1]]]
    }

    /// How long it is from the eave to the ridge.
    fn long(self) -> f32 {
        (self.run + EAVE) * (1.0 + self.pitch * self.pitch).sqrt()
    }

    /// A place so far to the side, up from the eave, and out from the shingles.
    fn at(self, x: f32, up: f32, out: f32) -> Point {
        let [along, away] = self.axes();
        let eave = [x, ABOVE - self.pitch * EAVE, -EAVE];
        plus(plus(eave, along, up), away, out)
    }

    /// How high the shingles are above the top of the walls, so far in from the wall.
    pub(super) fn high(self, from_wall: f32) -> f32 {
        ABOVE + self.pitch * from_wall
    }

    /// How high the ridge is above the top of the walls.
    pub(super) fn ridge(self) -> f32 {
        ABOVE + self.pitch * self.run
    }
}

/// How many tabs are gone, curl, and how much wood is gone below them.
const fn harm(state: State) -> [f32; 3] {
    match state {
        State::Kept => [0.0, 0.02, 0.0],
        State::Worn => [0.018, 0.10, 0.0],
        State::Broken => [0.10, 0.20, 0.10],
        State::Ruined => [0.30, 0.22, 0.52],
    }
}

/// The surface of shingles from the left to the right.
struct Shingles {
    surface: Surface,
    slope: Slope,
    x: [f32; 2],
    state: State,
    /// Whether it is as wide as a piece, whose edges have to fit the next one.
    fits: bool,
}

impl Shingles {
    /// How far the roof sags at most.
    const fn deep(&self) -> f32 {
        match self.state {
            State::Kept => 0.010,
            State::Worn => 0.028,
            State::Broken => 0.050,
            State::Ruined => 0.085,
        }
    }

    /// No roof is flat after sixty years: it sags between the rafters.
    fn sag(&self, x: f32, up: f32) -> f32 {
        let [left, right] = self.x;
        let part = (x - left) / (right - left);
        if self.fits {
            -self.deep() * 4.0 * part * (1.0 - part) * noise([up * 0.8, 3.0 + left], 0x5a9)
        } else {
            0.0
        }
    }

    /// Whether the wood is gone at a place too, so that one looks into the roof.
    fn open(&self, x: f32, up: f32) -> bool {
        let [_, _, gone] = harm(self.state);
        let [left, right] = self.x;
        // A hole does not end at the edge of a piece, so there is none.
        let inside = !self.fits || (x > left + 0.25 && x < right - 0.25);
        gone > 0.0
            && inside
            && up > 0.5
            && noise([x * 1.1 + 5.0, up * 0.9 + gone * 7.0], 0x401e) > 1.0 - 0.75 * gone - 0.12
    }

    fn add(&self, heap: &mut Heap, dice: &mut Dice) {
        self.deck(heap);
        let long = self.slope.long();
        let [left, right] = self.x;
        let [gone, curls, _] = harm(self.state);
        let mut row = 0_u8;
        loop {
            let low = f32::from(row) * LAP;
            if low > long - 0.01 {
                break;
            }
            let high = (low + LAP).min(long);
            // The tabs of the picture: those of every other row are half a tab further.
            let shift = if row.is_multiple_of(2) {
                0.5 * TAB
            } else {
                0.0
            };
            let mut ends = vec![left];
            let mut x = (left / TAB).floor() * TAB + shift;
            while x < right - 0.01 {
                if x > left + 0.01 {
                    ends.push(x);
                }
                x += TAB;
            }
            ends.push(right);
            // Tabs that lie as they should are one strip, up to a quarter of the piece.
            let mut start = ends[0];
            for pair in ends.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let middle = f32::midpoint(a, b);
                let at_edge = self.fits && b - a < TAB * 0.9;
                let bad =
                    0.3 + 3.2 * smooth(noise([middle * 0.8, low * 0.7 + 9.0], 0x611), 0.5, 0.85);
                let open = self.open(middle, low + LAP / 2.0);
                let lost = !at_edge && dice.hits(gone * bad);
                let lifts = !at_edge && dice.hits(curls * bad);
                if open || lost || lifts {
                    if a > start + 0.001 {
                        self.strip(heap, dice, row, [start, a], [low, high], [0.0; 2], 1.0);
                    }
                    if lost && !open {
                        // What was below it: older wood, or the shingle of the row below, dark because no sun was on it.
                        self.bare(heap, [a, b], [low, high]);
                    } else if lifts && !open {
                        let up = [dice.of(0.0, 0.030), dice.of(0.0, 0.030)];
                        let light = dice.of(0.8, 1.05);
                        self.strip(heap, dice, row, [a, b], [low, high], up, light);
                    }
                    start = b;
                } else if b - start > (right - left) / 4.0 {
                    self.strip(heap, dice, row, [start, b], [low, high], [0.0; 2], 1.0);
                    start = b;
                }
            }
            if right > start + 0.001 {
                self.strip(heap, dice, row, [start, right], [low, high], [0.0; 2], 1.0);
            }
            row += 1;
        }
    }

    fn uv(part: &Part, x: f32, up: f32) -> [f32; 2] {
        let [tile, tall] = part.surface.kind.facts().metres;
        [-x / tile, -up / tall]
    }

    /// A strip of a row: its face, the shade below the next row, and its lower edge.
    #[allow(
        clippy::too_many_arguments,
        reason = "every number is of this strip only"
    )]
    fn strip(
        &self,
        heap: &mut Heap,
        dice: &mut Dice,
        row: u8,
        x: [f32; 2],
        [low, high]: [f32; 2],
        lifts: [f32; 2],
        light: f32,
    ) {
        let part = heap.on(self.surface);
        let light = light * dice.of(0.90, 1.0);
        let uneven = [dice.off(0.004), dice.off(0.004)];
        let at = |side: usize, up: f32| {
            let part = (up - low) / LAP;
            let out = mix(0.007 + lifts[side], 0.002, part) + self.sag(x[side], up);
            let up = if part < 0.01 && row > 0 {
                up + uneven[side]
            } else {
                up
            };
            self.slope.at(x[side], up, out)
        };
        let [_, away] = self.slope.axes();
        let corners = [(1, low), (0, low), (0, high), (1, high)];
        let uv = corners
            .map(|(side, up)| Self::uv(part, x[side], up.clamp(low + 0.0005, high - 0.0005)));
        // It is darker below the next row.
        quad(
            part,
            corners.map(|(side, up)| at(side, up)),
            [away; 4],
            uv,
            [light, light, light * 0.84, light * 0.84],
        );
        let [along, _] = self.slope.axes();
        let edge = [at(0, low), at(1, low)];
        let inner = edge.map(|at| {
            let under = plus(at, away, -0.009 - lifts[0].max(lifts[1]));
            plus(under, along, 0.004)
        });
        // The picture has a dark line between two rows, which the edge does not have.
        let uv = Self::uv(part, x[0], low + LAP / 2.0);
        quad(
            part,
            [edge[0], edge[1], inner[1], inner[0]],
            [unit(plus(along.map(|n| -n), away, 0.7)); 4],
            [uv; 4],
            [0.62; 4],
        );
    }

    /// The dark wood below all of them, so that nobody sees the ground through a gap at a shingle that lifts.
    fn deck(&self, heap: &mut Heap) {
        const STEP: f32 = 0.254;
        let dark = heap.on(bare_wood(State::Worn));
        let [_, away] = self.slope.axes();
        let out = if self.fits {
            -0.012 - self.deep()
        } else {
            -0.012
        };
        let [left, right] = self.x;
        let long = self.slope.long();
        let mut add = |x: [f32; 2], up: [f32; 2]| {
            let four = [(x[0], up[0]), (x[1], up[0]), (x[1], up[1]), (x[0], up[1])];
            let four = four.map(|(x, up)| self.slope.at(x, up, out));
            facing(dark, four, away, 0.16);
        };
        if harm(self.state)[2] == 0.0 {
            add(self.x, [0.02, long]);
            return;
        }
        let mut up = 0.02;
        while up < long {
            let top = (up + STEP).min(long);
            let (mut x, mut from) = (left, left);
            while x < right - 0.01 {
                let next = (x + STUD).min(right);
                if self.open(f32::midpoint(x, next), f32::midpoint(up, top)) {
                    if x > from {
                        add([from, x], [up, top]);
                    }
                    from = next;
                }
                x = next;
            }
            if right > from {
                add([from, right], [up, top]);
            }
            up = top;
        }
    }

    /// The wood where a shingle is gone.
    fn bare(&self, heap: &mut Heap, x: [f32; 2], [low, high]: [f32; 2]) {
        let wood = heap.on(bare_wood(self.state));
        let from = wood.at.len();
        let at = |side: usize, up: f32| self.slope.at(x[side], up, -0.004 + self.sag(x[side], up));
        let [_, away] = self.slope.axes();
        facing(
            wood,
            [at(1, low), at(0, low), at(0, high), at(1, high)],
            away,
            0.66,
        );
        for number in from..wood.at.len() {
            let [_, y, _] = wood.at[number];
            wood.uv[number][1] = -y / 0.9;
        }
    }
}

/// Two modules of a roof from its eave to its ridge.
pub(super) fn slope(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, slope: Slope) {
    let width = 2.0 * MODULE;
    if state >= State::Broken {
        attic(heap, slope);
    }
    let shingles = Shingles {
        surface: paint.roof(state),
        slope,
        x: [0.0, width],
        state,
        fits: true,
    };
    shingles.add(heap, dice);
    let whole = state >= State::Broken;
    let long = slope.long();
    let [_, away] = slope.axes();
    let under = away.map(|n| -n);
    let bare = bare_wood(state);
    // The wood seen from below: at the eave, and everywhere where one can look in.
    let seen = if whole { long } else { 0.72 };
    let step = 0.254;
    let mut up = 0.0;
    while up < seen {
        let top = (up + step).min(seen);
        let mut x = 0.0;
        while x < width - 0.01 {
            let next = if whole { (x + STUD).min(width) } else { width };
            if !whole || !shingles.open(f32::midpoint(x, next), f32::midpoint(up, top)) {
                let corners = [(x, up), (next, up), (next, top), (x, top)];
                let corners = corners.map(|(x, up)| slope.at(x, up, -DECK + shingles.sag(x, up)));
                facing(
                    heap.on(bare),
                    corners,
                    under,
                    if up < 0.5 { 0.62 } else { 0.4 },
                );
            }
            x = next;
        }
        up = top;
    }
    // Rafters, whose ends one sees below the eave.
    let mut x = STUD / 2.0;
    while x < width {
        let to = if whole { long - 0.02 } else { 0.70 };
        let out = -DECK - 0.066;
        let [from, to] = [0.015, to].map(|up| slope.at(x - 0.019, up, out + shingles.sag(x, up)));
        Board::new(from, to, [1.0, 0.0, 0.0], 0.13, 0.038)
            .beam()
            .ends([End::Sawn, End::Hidden])
            .light(dice.of(0.6, 0.78))
            .add(heap.on(if whole { bare } else { paint.trim(state) }), dice);
        x += STUD;
    }
    // The board that closes the wall between them, and the one along the eave.
    let trim = heap.on(paint.trim(state));
    let front = [0.0, 0.0, -1.0];
    let top = ABOVE - 0.035;
    plane(
        trim,
        [
            [width, -0.12, -0.02],
            [0.0, -0.12, -0.02],
            [0.0, top, -0.02],
            [width, top, -0.02],
        ],
        0.5,
    );
    if state != State::Ruined {
        let [eave_a, eave_b] = [0.0, width].map(|x| slope.at(x, 0.012, -0.085));
        Board::new(eave_a, eave_b, front, 0.150, 0.020)
            .ends([End::Hidden; 2])
            .add(trim, dice);
    }
    let points = [
        slope.at(0.0, 0.0, 0.0),
        slope.at(width, 0.0, 0.0),
        slope.at(0.0, long, 0.0),
        slope.at(width, long, 0.0),
    ];
    let lower = points.map(|at| plus(at, away, -0.12));
    heap.solid
        .push(Solid::Hull(points.into_iter().chain(lower).collect()));
}

/// The end of a roof over a gable: a strip of shingles, the board along its edge, and what one sees below. It is on the +X
/// side of the wall, or on the -X side.
pub(super) fn end(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    state: State,
    slope: Slope,
    right: bool,
) {
    let x = if right { [0.0, RAKE] } else { [-RAKE, 0.0] };
    let (edge, side) = if right { (RAKE, 1.0) } else { (-RAKE, -1.0) };
    let shingles = Shingles {
        surface: paint.roof(state),
        slope,
        x,
        state: if state == State::Ruined {
            State::Broken
        } else {
            state
        },
        fits: false,
    };
    shingles.add(heap, dice);
    let long = slope.long();
    let [_, away] = slope.axes();
    let bare = heap.on(bare_wood(state));
    let corners = [(x[0], 0.0), (x[1], 0.0), (x[1], long), (x[0], long)];
    let corners = corners.map(|(x, up)| slope.at(x, up, -DECK));
    facing(bare, corners, away.map(|n| -n), 0.55);
    // Small beams that carry it.
    let mut up = 0.55;
    while up < long - 0.2 {
        let [from, to] = [-side * 0.02, edge - side * 0.02].map(|x| slope.at(x, up, -DECK - 0.09));
        Board::new(from, to, away, 0.040, 0.085)
            .beam()
            .ends([End::Hidden; 2])
            .light(0.6)
            .add(heap.on(paint.trim(state)), dice);
        up += 3.0 * STUD;
    }
    let trim = heap.on(paint.trim(state));
    let gone = if state >= State::Broken {
        dice.of(0.0, 0.8)
    } else {
        0.0
    };
    let ends = [
        if gone > 0.1 { End::Broken } else { End::Sawn },
        End::Hidden,
    ];
    let [from, to] = [gone, long].map(|up| slope.at(edge, up, -0.092));
    Board::new(from, to, [side, 0.0, 0.0], 0.172, 0.022)
        .ends(ends)
        .add(trim, dice);
    // A narrow one below the shingles throws a line of shade.
    let [from, to] = [0.0, long].map(|up| slope.at(edge + side * 0.022, up, -0.028));
    Board::new(from, to, [side, 0.0, 0.0], 0.040, 0.016)
        .ends([End::Sawn, End::Hidden])
        .light(0.95)
        .add(trim, dice);
}

/// The cap over a ridge, so long. Its origin is where the two slopes meet; it goes along X.
pub(super) fn ridge(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    state: State,
    pitch: f32,
    width: f32,
) {
    let side = unit([0.0, -pitch, 1.0]);
    let roof = paint.roof(state);
    let lost = harm(state)[0] * 1.5;
    let count = if width < MODULE { 4_u8 } else { 18 };
    let each = width / f32::from(count);
    for number in 0..count {
        if dice.hits(lost) {
            continue;
        }
        let [a, b] = [number, number + 1].map(|n| f32::from(n) * each);
        let wide = 0.152 + dice.off(0.006);
        let light = dice.of(0.86, 1.0);
        let part = heap.on(roof);
        let from = dice.of(0.0, 5.0).floor() * TAB;
        for sign in [1.0_f32, -1.0] {
            let down = [0.0, side[1], side[2] * sign];
            let away = [0.0, side[2], -side[1] * sign];
            // Each lies on the one before it.
            let place = |x: f32, down_by: f32, out: f32| {
                plus(plus([x, 0.006, 0.0], down, down_by), away, out)
            };
            let [p, q, r, s] = [
                place(a, 0.0, 0.016),
                place(b + 0.02, 0.0, 0.005),
                place(b + 0.02, wide, 0.004),
                place(a, wide, 0.013),
            ];
            let uv = [[0.0, 0.10], [0.147, 0.10], [0.147, 0.02], [0.0, 0.02]]
                .map(|[x, y]| [(from + x) / 1.524, y / 1.524]);
            let light = [light, light, light * 0.94, light * 0.94];
            if sign > 0.0 {
                quad(
                    part,
                    [q, p, s, r],
                    [away; 4],
                    [uv[1], uv[0], uv[3], uv[2]],
                    light,
                );
            } else {
                quad(part, [p, q, r, s], [away; 4], uv, light);
            }
            // The two edges.
            let [low_p, low_s] = [place(a, 0.0, 0.0), place(a, wide, 0.0)];
            facing(part, [p, s, low_s, low_p], [-1.0, 0.0, 0.0], 0.45);
            let foot = place(b, wide, -0.004);
            facing(part, [s, r, foot, low_s], down, 0.45);
        }
    }
}

/// Two modules of a gutter below an eave, with the straps that hold it. Its origin is that of the piece of roof.
pub(super) fn gutter(heap: &mut Heap, dice: &mut Dice, state: State, slope: Slope) {
    const SIDES: u8 = 6;
    let width = 2.0 * MODULE;
    let zinc = heap.on(zinc(state));
    let radius = 0.058;
    let middle = slope.at(0.0, 0.0, -0.045);
    let [y, z] = [middle[1] - 0.012, middle[2] - 0.020 - radius];
    let hangs = match state {
        State::Kept => 0.004,
        State::Worn => 0.022,
        State::Broken | State::Ruined => dice.of(0.05, 0.16),
    };
    let cuts = 6_u8;
    for step in 0..cuts {
        let [a, b] = [step, step + 1].map(|n| f32::from(n) / f32::from(cuts));
        let sag = |part: f32| -hangs * 4.0 * part * (1.0 - part);
        for side in 0..SIDES {
            let round = |n: u8| {
                let angle = std::f32::consts::PI * f32::from(n) / f32::from(SIDES);
                crate::kit::sine_and_cosine(angle)
            };
            let [[s1, c1], [s2, c2]] = [round(side), round(side + 1)];
            let at = |part: f32, sine: f32, cosine: f32, radius: f32| {
                [
                    part * width,
                    y + sag(part) - sine * radius,
                    z - cosine * radius,
                ]
            };
            let outer = [
                at(a, s1, c1, radius),
                at(b, s1, c1, radius),
                at(b, s2, c2, radius),
                at(a, s2, c2, radius),
            ];
            let normals = [
                [0.0, -s1, -c1],
                [0.0, -s1, -c1],
                [0.0, -s2, -c2],
                [0.0, -s2, -c2],
            ];
            let uv = |x: f32, n: u8| [x * width / 0.5, f32::from(n) * 0.06];
            let places = [uv(a, side), uv(b, side), uv(b, side + 1), uv(a, side + 1)];
            quad(zinc, outer, normals, places, [0.95; 4]);
            let thin = radius - 0.003;
            let inner = [
                at(a, s2, c2, thin),
                at(b, s2, c2, thin),
                at(b, s1, c1, thin),
                at(a, s1, c1, thin),
            ];
            let normals = normals.map(|normal: Point| normal.map(|n| -n));
            let normals = [normals[2], normals[2], normals[0], normals[0]];
            quad(
                zinc,
                inner,
                normals,
                [places[3], places[2], places[1], places[0]],
                [0.5; 4],
            );
        }
        // The rolled edge.
        let edge = |part: f32| [part * width, y + sag(part), z - radius];
        zinc.tint.resize(zinc.at.len(), [255; 4]);
        zinc.tube(&[(edge(a), 0.006), (edge(b), 0.006)], 5);
    }
    let mut x = 0.2;
    while x < width {
        if !dice.hits(harm(state)[0]) {
            let part = x / width;
            let sag = -hangs * 4.0 * part * (1.0 - part);
            Board::new(
                [x, y + sag + 0.004, z - radius],
                [x, y + 0.012, z + radius + 0.02],
                [0.0, 1.0, 0.0],
                0.022,
                0.003,
            )
            .add(zinc, dice);
        }
        x += 0.81;
    }
}

/// The pipe from a gutter to the ground, at the edge of a wall that looks along -Z. Its origin is the foot of the wall.
pub(super) fn downpipe(heap: &mut Heap, dice: &mut Dice, state: State, high: f32, slope: Slope) {
    let zinc = heap.on(zinc(state));
    let eave = slope.at(0.0, 0.0, -0.045);
    let [top, out] = [high + eave[1] - 0.065, eave[2] - 0.078];
    let radius = 0.034;
    let x = 0.17;
    let near = -0.062;
    // A worn one has come apart at a joint and leans away from the wall.
    let leans = if state >= State::Worn {
        dice.of(0.0, 0.05)
    } else {
        0.0
    };
    let points = [
        [x, top, out],
        [x, top - 0.07, out],
        [x, top - 0.34, near - 0.01],
        [x, top - 0.42, near],
        [x + leans * 0.4, 0.62, near - leans],
        [x + leans * 0.5, 0.17, near - leans],
        [x + leans * 0.5, 0.09, near - leans - 0.03],
        [x + leans * 0.5, 0.05, near - leans - 0.17],
    ];
    let path: Vec<_> = points.into_iter().map(|at| (at, radius)).collect();
    zinc.tube(&path, 10);
    for y in [0.75, high * 0.5, high - 0.55] {
        let ring = [(-0.012, 0.0385), (0.012, 0.0385)];
        let part = ((high - y) / high).clamp(0.0, 1.0);
        let middle = [x + leans * 0.4 * part, y, near - leans * part];
        zinc.tube(
            &ring.map(|(up, radius)| (plus(middle, [0.0, 1.0, 0.0], up), radius)),
            10,
        );
        zinc.block([x, y, -0.02], [0.055, 0.011, 0.012], 0.0);
    }
    zinc.tint.resize(zinc.at.len(), [255; 4]);
}

/// A slope from afar.
pub(super) fn far(paint: &Paint, state: State, slope: Slope, [left, right]: [f32; 2]) -> Vec<Part> {
    let mut heap = Heap::default();
    let long = slope.long();
    let [_, away] = slope.axes();
    let corners = [(right, 0.0), (left, 0.0), (left, long), (right, long)];
    let corners = corners.map(|(x, up)| slope.at(x, up, 0.0));
    let part = heap.on(paint.roof(state));
    facing(part, corners, away, 0.93);
    facing(
        part,
        corners.map(|at| plus(at, away, -0.1)),
        away.map(|n| -n),
        0.4,
    );
    heap.parts
}

/// What a fire left of two modules of a roof: rafters, some of them broken, and the plate that they stand on.
pub(super) fn rafters(heap: &mut Heap, dice: &mut Dice, state: State, slope: Slope) {
    let width = 2.0 * MODULE;
    let burnt = Surface::new(Material::BareBoards, state)
        .seed(4)
        .colour([62, 54, 48]);
    let long = slope.long();
    let part = heap.on(burnt);
    Board::new(
        [0.0, 0.03, 0.10],
        [width, 0.03, 0.10],
        [0.0, 0.0, -1.0],
        0.09,
        0.09,
    )
    .beam()
    .ends([End::Hidden; 2])
    .add(part, dice);
    let mut x = STUD / 2.0;
    while x < width {
        if !dice.hits(0.2) {
            let broken = dice.hits(0.55);
            let to = if broken {
                dice.of(0.3, 0.8) * long
            } else {
                long - 0.03
            };
            let [from, to] =
                [dice.of(0.0, 0.2), to].map(|up| slope.at(x - 0.019, up, -DECK - 0.066));
            Board::new(from, to, [1.0, 0.0, 0.0], 0.12, 0.036)
                .beam()
                .ends([End::Broken, if broken { End::Broken } else { End::Hidden }])
                .bent([0.0, -dice.of(0.0, 0.05), 0.0])
                .light(dice.of(0.6, 1.0))
                .add(part, dice);
        }
        x += STUD;
    }
}

/// The floor of the attic, which one sees through a hole in the roof.
fn attic(heap: &mut Heap, slope: Slope) {
    let width = 2.0 * MODULE;
    let wood = heap.on(bare_wood(State::Broken));
    let corners = [
        [0.0, 0.02, 0.1],
        [width, 0.02, 0.1],
        [width, 0.02, slope.run],
        [0.0, 0.02, slope.run],
    ];
    facing(wood, corners, [0.0, 1.0, 0.0], 0.30);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::STOREY;

    #[test]
    fn a_roof_of_three_modules_goes_up_by_a_half() {
        let slope = Slope {
            pitch: 0.5,
            run: 3.0 * MODULE,
        };
        assert!((slope.ridge() - ABOVE - 1.8288).abs() < 1e-4);
        let top = slope.at(0.0, slope.long(), 0.0);
        assert!((top[1] - slope.ridge()).abs() < 1e-4 && (top[2] - slope.run).abs() < 1e-4);
        assert!(slope.ridge() < STOREY);
    }
}
