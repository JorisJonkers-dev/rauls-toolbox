// SPDX-License-Identifier: GPL-3.0-only

//! What the pieces of the road stop and of the city are made with: parts that gather by their surface, bands that run round a corner,
//! bars of any section, grids that take dirt, and dice that fall the same way every time.

use crate::kit::{Material, Part, Piece, Solid, State, Surface, sine_and_cosine};
use crate::write::Turn;

pub(crate) type Point = [f32; 3];
pub(crate) type Flat = [f32; 2];
/// What the colour of a surface is multiplied with.
pub(crate) type Tint = [u8; 3];

pub(crate) const WHITE: Tint = [255; 3];
/// Up.
pub(crate) const UP: Point = [0.0, 1.0, 0.0];
/// To the outside of a piece.
pub(crate) const OUT: Point = [0.0, 0.0, -1.0];

pub(crate) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The first and so many times the second.
pub(crate) fn plus(a: Point, b: Point, times: f32) -> Point {
    [0, 1, 2].map(|n| a[n] + b[n] * times)
}

pub(crate) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The same way, one long.
pub(crate) fn unit(a: Point) -> Point {
    let long = dot(a, a).sqrt();
    if long < 1e-9 { UP } else { a.map(|n| n / long) }
}

/// Part of the way from the first to the second.
pub(crate) fn between(a: f32, b: f32, part: f32) -> f32 {
    a + (b - a) * part
}

/// White, this much darker.
pub(crate) fn grey(light: f32) -> Tint {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is held between 0 and 255"
    )]
    let byte = (light * 255.0).clamp(0.0, 255.0) as u8;
    [byte; 3]
}

/// A number of things as a number that can be measured with.
pub(crate) fn count(of: usize) -> f32 {
    f32::from(u16::try_from(of).unwrap_or(u16::MAX))
}

/// So many places from the first to the last, with both.
pub(crate) fn places(from: f32, to: f32, steps: usize) -> impl Iterator<Item = f32> {
    (0..=steps).map(move |n| between(from, to, count(n) / count(steps.max(1))))
}

/// Dice that fall the same way for the same name.
#[derive(Debug, Clone)]
pub(crate) struct Dice(u32);

impl Dice {
    pub(crate) fn new(name: &str, state: State) -> Self {
        let all = name.bytes().chain(state.word().bytes());
        Self(all.fold(0x811c_9dc5, |sum, byte| {
            (sum ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        }))
    }

    /// From 0 to 1.
    pub(crate) fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        spread(self.0)
    }

    pub(crate) fn from(&mut self, low: f32, high: f32) -> f32 {
        between(low, high, self.roll())
    }

    /// Whether something happens that does so many times in one.
    pub(crate) fn chance(&mut self, part: f32) -> bool {
        self.roll() < part
    }

    /// A whole number below this one.
    pub(crate) fn below(&mut self, many: usize) -> usize {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is held below the number"
        )]
        let number = (self.roll() * count(many)) as usize;
        number.min(many.saturating_sub(1))
    }
}

/// Mixes the bits of a number and gives a part from 0 to 1.
fn spread(number: u32) -> f32 {
    let mut n = number;
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    n ^= n >> 15;
    let [_, _, high, low] = n.to_le_bytes();
    f32::from(u16::from_le_bytes([high, low])) / 65535.0
}

/// Soft clouds from 0 to 1 with patches of this size, for dirt that is not the same everywhere.
pub(crate) fn cloud(at: Point, size: f32, seed: u32) -> f32 {
    let scaled = at.map(|n| n / size);
    let low = scaled.map(f32::floor);
    let part = [0, 1, 2].map(|n| {
        let t = scaled[n] - low[n];
        t * t * (3.0 - 2.0 * t)
    });
    let value = |corner: [u8; 3]| {
        let mut sum = seed.wrapping_mul(0x9e37_79b9);
        for n in 0..3 {
            #[allow(clippy::cast_possible_truncation, reason = "a town is small")]
            let cell = (low[n] as i32).wrapping_add(i32::from(corner[n]));
            sum = (sum ^ cell.cast_unsigned()).wrapping_mul(0x0100_0193);
            sum ^= sum >> 13;
        }
        spread(sum)
    };
    let row = |y, z| between(value([0, y, z]), value([1, y, z]), part[0]);
    let layer = |z| between(row(0, z), row(1, z), part[1]);
    between(layer(0), layer(1), part[2])
}

/// A piece while it is made. What has the same surface becomes one part.
#[derive(Debug, Clone)]
pub(crate) struct Build {
    pub(crate) state: State,
    pub(crate) dice: Dice,
    parts: Vec<Part>,
}

impl Build {
    pub(crate) fn new(name: &str, state: State) -> Self {
        Self {
            state,
            dice: Dice::new(name, state),
            parts: Vec::new(),
        }
    }

    /// Whether it is at least this far gone.
    pub(crate) fn is(&self, at_least: State) -> bool {
        self.state >= at_least
    }

    /// One of four numbers, by the state.
    pub(crate) fn by<T: Copy>(&self, all: [T; 4]) -> T {
        all[self.state as usize]
    }

    /// Whether something is gone, which is so for these parts of all in the four states.
    pub(crate) fn gone(&mut self, parts: [f32; 4]) -> bool {
        let part = self.by(parts);
        self.dice.chance(part)
    }

    /// Draws with a surface, and gives what was drawn this tint.
    pub(crate) fn on(&mut self, surface: Surface, tint: Tint, draw: impl FnOnce(&mut Part)) {
        let same = |part: &Part| part.surface == surface && !is_film(part);
        let found = self.parts.iter().position(same);
        let number = found.unwrap_or_else(|| {
            self.parts.push(Part::new(surface));
            self.parts.len() - 1
        });
        let part = &mut self.parts[number];
        let first = part.at.len();
        draw(part);
        part.tint.resize(part.at.len(), [255; 4]);
        for one in &mut part.tint[first..] {
            *one = times(*one, tint.map(|n| f32::from(n) / 255.0));
        }
    }

    /// The same with another place of the picture each time, so that two sheets beside each other have other stains.
    pub(crate) fn patch(&mut self, surface: Surface, tint: Tint, draw: impl FnOnce(&mut Part)) {
        let by = [self.dice.roll(), self.dice.roll()];
        let same = |part: &&Part| part.surface == surface && !is_film(part);
        let known = self.parts.iter().find(same);
        let first = known.map_or(0, |part| part.uv.len());
        self.on(surface, tint, draw);
        let part = self.parts.iter_mut().find(|part| same(&&**part));
        for uv in part.into_iter().flat_map(|part| &mut part.uv[first..]) {
            *uv = [uv[0] + by[0], uv[1] + by[1]];
        }
    }

    /// Draws a film that gets thin at its edges. What is drawn says with [`fade`] how solid it is at each point.
    pub(crate) fn film(&mut self, surface: Surface, draw: impl FnOnce(&mut Part)) {
        let same = |part: &Part| part.surface == surface && is_film(part);
        let mut one = Part::new(surface);
        draw(&mut one);
        one.tint.resize(one.at.len(), [255; 4]);
        match self.parts.iter().position(same) {
            Some(number) => self.parts[number].append(&one),
            None => self.parts.push(one),
        }
    }

    /// Draws something as if it stood at 0, 0, 0, and puts it there.
    pub(crate) fn put(&mut self, at: Point, turn: Point, draw: impl FnOnce(&mut Self)) {
        let before: Vec<usize> = self.parts.iter().map(|part| part.at.len()).collect();
        draw(self);
        let turn = Turn::new(turn);
        for (number, part) in self.parts.iter_mut().enumerate() {
            let first = before.get(number).copied().unwrap_or(0);
            part.turn_from(first, at, &turn);
        }
    }

    /// Moves every point by what this says for its place, as a roof sags. The normals stay.
    pub(crate) fn bend(&mut self, by: impl Fn(Point) -> Point) {
        for at in self.parts.iter_mut().flat_map(|part| &mut part.at) {
            *at = plus(*at, by(*at), 1.0);
        }
    }

    /// Multiplies the tint of every point with what this says for its place and the way it faces.
    pub(crate) fn weather(&mut self, with: impl Fn(Point, Point) -> [f32; 3]) {
        for part in &mut self.parts {
            // Sand is the dirt itself.
            if part.surface.glows || part.surface.kind == Material::Sand {
                continue;
            }
            for (number, tint) in part.tint.iter_mut().enumerate() {
                *tint = times(*tint, with(part.at[number], part.normals[number]));
            }
        }
    }

    /// Makes everything darker by its place, what glows too.
    pub(crate) fn shade_all(&mut self, light: impl Fn(Point) -> f32) {
        for part in &mut self.parts {
            for (at, tint) in part.at.iter().zip(&mut part.tint) {
                *tint = times(*tint, [light(*at); 3]);
            }
        }
    }

    /// The dirt of the open: splashes at the foot, shade below, and patches everywhere, more of it in a worse state.
    pub(crate) fn dirt_of_the_open(&mut self) {
        let much = self.by([0.6, 0.75, 0.9, 1.0]);
        self.weather(|at, faces| {
            let patch = cloud(at, 0.55, 7);
            let foot = (1.0 - at[1] / (0.35 + 0.5 * patch)).clamp(0.0, 1.0) * much;
            let below = if faces[1] < -0.5 { 0.26 } else { 0.0 };
            let light = (1.0 - below) * (1.0 - 0.22 * much * cloud(at, 1.3, 3));
            // Splashed earth: red stays more than blue.
            [0.62, 0.72, 0.84].map(|away| light * (1.0 - foot * away * 0.72))
        });
    }

    /// The piece: its parts are what is near.
    pub(crate) fn into_piece(self, piece: Piece) -> Piece {
        Piece {
            near: self.into_parts(),
            ..piece
        }
    }

    /// What was drawn until now.
    pub(crate) fn parts(&self) -> &[Part] {
        &self.parts
    }

    pub(crate) fn into_parts(self) -> Vec<Part> {
        let mut parts = self.parts;
        parts.retain(|part| !part.triangles.is_empty());
        parts
    }
}

/// Whether one sees what is behind a part at one of its points.
fn is_film(part: &Part) -> bool {
    part.tint.iter().any(|tint| tint[3] < u8::MAX)
}

/// Says how solid a film is at the last four points, from 0 to 1. None of a film is whole, so that it stays one.
pub(crate) fn fade(part: &mut Part, solid: [f32; 4]) {
    let first = part.at.len().saturating_sub(4);
    part.tint.resize(part.at.len(), [255; 4]);
    for (tint, solid) in part.tint[first..].iter_mut().zip(solid) {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is held between 0 and 254"
        )]
        let byte = (solid.clamp(0.0, 1.0) * 254.0) as u8;
        tint[3] = byte;
    }
}

fn times(tint: [u8; 4], with: [f32; 3]) -> [u8; 4] {
    let part = |n: usize| {
        let light = (f32::from(tint[n]) * with[n]).round().clamp(0.0, 255.0);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is held between 0 and 255"
        )]
        let byte = light as u8;
        byte
    };
    [part(0), part(1), part(2), tint[3]]
}

/// A flat shape without a hollow that faces this way, whichever way round its corners come.
pub(crate) fn face(part: &mut Part, corners: &[Point], toward: Point) {
    let sum = corners.windows(2).skip(1).fold([0.0; 3], |sum, pair| {
        let [a, b] = [pair[0], pair[1]].map(|corner| plus(corner, corners[0], -1.0));
        plus(sum, cross(a, b), 1.0)
    });
    if dot(sum, toward) < 0.0 {
        let turned: Vec<Point> = corners.iter().rev().copied().collect();
        part.flat(&turned);
    } else {
        part.flat(corners);
    }
}

/// Four corners with their normals and their places in metres on the surface.
pub(crate) fn quad(part: &mut Part, corners: [Point; 4], normals: [Point; 4], places: [Flat; 4]) {
    let first = u32::try_from(part.at.len()).expect("a part has few points");
    part.at.extend(corners);
    part.normals.extend(normals.map(unit));
    let surface = part.surface;
    let uv = places.map(|[right, down]| surface.uv(right, down));
    part.uv.extend(uv);
    if !part.tint.is_empty() {
        part.tint.resize(part.at.len(), [255; 4]);
    }
    let [a, b, c, d] = corners;
    let one = cross(plus(b, a, -1.0), plus(c, a, -1.0));
    let other = cross(plus(c, a, -1.0), plus(d, a, -1.0));
    let toward = normals.iter().fold([0.0; 3], |sum, n| plus(sum, *n, 1.0));
    let round = if dot(plus(one, other, 1.0), toward) < 0.0 {
        [[0, 2, 1], [0, 3, 2]]
    } else {
        [[0, 1, 2], [0, 2, 3]]
    };
    let triangles = round.map(|three| three.map(|n| n + first));
    part.triangles.extend(triangles);
}

/// A place on the line that a band follows: where it is, where outside is, and how many metres from the start.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Step {
    pub(crate) at: Flat,
    pub(crate) out: Flat,
    pub(crate) long: f32,
}

/// The plane in which a line lies: where 0, 0 is, its two axes, and what is up from it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Plane {
    pub(crate) from: Point,
    pub(crate) right: Point,
    pub(crate) on: Point,
    pub(crate) up: Point,
}

/// The ground: the line is drawn as on a map, to the east and to the south.
pub(crate) const GROUND: Plane = Plane {
    from: [0.0; 3],
    right: [1.0, 0.0, 0.0],
    on: [0.0, 0.0, 1.0],
    up: UP,
};

impl Plane {
    pub(crate) fn point(&self, [x, y]: Flat, up: f32) -> Point {
        plus(self.from, self.way([x, y], up), 1.0)
    }

    fn way(&self, [x, y]: Flat, up: f32) -> Point {
        let along = plus(self.right.map(|n| n * x), self.on, y);
        plus(along, self.up, up)
    }
}

/// A straight line along X that has its outside to the north, as the front of a piece has it.
pub(crate) fn straight(from: f32, to: f32, z: f32, steps: usize) -> Vec<Step> {
    let all = places(from, to, steps);
    all.map(|x| Step {
        at: [x, z],
        out: [0.0, -1.0],
        long: x,
    })
    .collect()
}

/// A line round a corner: a part of a circle about a middle, the angles counted from the east to the south.
pub(crate) fn bend(middle: Flat, radius: f32, [from, to]: Flat, steps: usize) -> Vec<Step> {
    let all = places(from, to, steps);
    all.map(|angle| {
        let [sine, cosine] = sine_and_cosine(angle);
        Step {
            at: [middle[0] + cosine * radius, middle[1] + sine * radius],
            out: [cosine, sine],
            long: angle * radius,
        }
    })
    .collect()
}

/// One line after the other. The metres go on.
pub(crate) fn joined(lines: &[Vec<Step>]) -> Vec<Step> {
    let mut all: Vec<Step> = Vec::new();
    for step in lines.iter().flatten() {
        let long = all.last().map_or(0.0, |last| {
            let [x, y] = [0, 1].map(|n| step.at[n] - last.at[n]);
            last.long + (x * x + y * y).sqrt()
        });
        all.push(Step { long, ..*step });
    }
    all
}

/// A line in lengths of so many steps, each beginning where the one before ends.
pub(crate) fn lengths(line: &[Step], steps: usize) -> impl Iterator<Item = &[Step]> {
    let last = line.len().saturating_sub(1);
    let begins = (0..last).step_by(steps.max(1));
    begins.map(move |from| &line[from..=(from + steps).min(last)])
}

/// Two ways softened into each other when they differ by less than 55 degrees.
fn soft(own: Flat, near: Option<Flat>) -> Flat {
    match near {
        Some(near) if own[0] * near[0] + own[1] * near[1] > 0.57 => {
            [own[0] + near[0], own[1] + near[1]]
        }
        _ => own,
    }
}

/// Where the surface between two points of a section faces, and how long it is there.
fn faces(a: Flat, b: Flat) -> (Flat, f32) {
    let [x, y] = [b[0] - a[0], b[1] - a[1]];
    let long = (x * x + y * y).sqrt().max(1e-6);
    ([y / long, -x / long], long)
}

/// A band along a line. The section goes from below to above, each point with how far it is outside of the line and how high;
/// going up, it faces out. Its corners look round below 55 degrees, and sharper ones are edges.
pub(crate) fn band(part: &mut Part, plane: &Plane, line: &[Step], section: &[Flat]) {
    let ways: Vec<(Flat, f32)> = section
        .windows(2)
        .map(|pair| faces(pair[0], pair[1]))
        .collect();
    let mut down = 0.0;
    for (number, pair) in section.windows(2).enumerate() {
        let (own, long) = ways[number];
        let beside = |n: Option<usize>| n.and_then(|n| ways.get(n)).map(|(way, _)| *way);
        let normals = [number.checked_sub(1), Some(number + 1)].map(|n| soft(own, beside(n)));
        let next = down - long;
        for steps in line.windows(2) {
            let point = |step: &Step, [out, up]: Flat| {
                plane.point([0, 1].map(|n| step.at[n] + step.out[n] * out), up)
            };
            let normal = |step: &Step, [out, up]: Flat| plane.way(step.out.map(|n| n * out), up);
            let round = [(0, 0), (1, 0), (1, 1), (0, 1)];
            quad(
                part,
                round.map(|(step, high)| point(&steps[step], pair[high])),
                round.map(|(step, high)| normal(&steps[step], normals[high])),
                round.map(|(step, high)| [steps[step].long, [down, next][high]]),
            );
        }
        down = next;
    }
}

/// The section of a ribbed sheet: half-round ribs that stand out from `foot`, one above the other.
pub(crate) fn ribs([from, to]: Flat, number: usize, deep: f32, foot: f32) -> Vec<Flat> {
    const HALF_ROUND: [Flat; 5] = [
        [0.0, 0.0],
        [0.707, 0.146],
        [1.0, 0.5],
        [0.707, 0.854],
        [0.0, 1.0],
    ];
    let high = (to - from) / count(number);
    let all = (0..number).flat_map(|n| {
        let own = HALF_ROUND.into_iter().skip(usize::from(n > 0));
        own.map(move |[out, up]| [foot + out * deep, from + (count(n) + up) * high])
    });
    all.collect()
}

/// A bar from one point to another with this section, which goes round against the clock seen from its end, to the right and
/// up. It is closed at both ends.
pub(crate) fn bar(part: &mut Part, section: &[Flat], from: Point, to: Point, up: Point) {
    let ahead = plus(to, from, -1.0);
    let long = dot(ahead, ahead).sqrt();
    let ahead = unit(ahead);
    let right = unit(cross(up, ahead));
    let up = cross(ahead, right);
    let turned = |[x, y]: Flat| plus(right.map(|n| n * x), up, y);
    let size = section.len();
    let flank = |n: usize| faces(section[n % size], section[(n + 1) % size]);
    let mut across = 0.0;
    for n in 0..size {
        let (own, wide) = flank(n);
        let [a, b] = [section[n], section[(n + 1) % size]].map(turned);
        let [first, last] =
            [flank(n + size - 1), flank(n + 1)].map(|(near, _)| turned(soft(own, Some(near))));
        let next = across + wide;
        quad(
            part,
            [(from, a), (from, b), (to, b), (to, a)].map(|(end, corner)| plus(end, corner, 1.0)),
            [first, last, last, first],
            [[0.0, across], [0.0, next], [long, next], [long, across]],
        );
        across = next;
    }
    for (end, faces) in [(from, ahead.map(|n| -n)), (to, ahead)] {
        let corners = section.iter().map(|one| plus(end, turned(*one), 1.0));
        fill(part, &corners.collect::<Vec<_>>(), faces);
    }
}

/// A rectangle about its middle with its corners cut off, for [`bar`].
pub(crate) fn boxed(wide: f32, high: f32, cut: f32) -> Vec<Flat> {
    let [x, y] = [wide / 2.0, high / 2.0];
    if cut <= 0.0 {
        return vec![[-x, -y], [x, -y], [x, y], [-x, y]];
    }
    let cut = cut.min(x * 0.9).min(y * 0.9);
    vec![
        [-x + cut, -y],
        [x - cut, -y],
        [x, -y + cut],
        [x, y - cut],
        [x - cut, y],
        [-x + cut, y],
        [-x, y - cut],
        [-x, -y + cut],
    ]
}

/// An angle iron, with its corner at 0, 0.
pub(crate) fn angle(side: f32, thick: f32) -> Vec<Flat> {
    vec![
        [0.0, 0.0],
        [side, 0.0],
        [side, thick],
        [thick, thick],
        [thick, side],
        [0.0, side],
    ]
}

/// A channel about its middle, open to the right.
pub(crate) fn channel(wide: f32, high: f32, thick: f32) -> Vec<Flat> {
    let [x, y] = [wide / 2.0, high / 2.0];
    vec![
        [-x, -y],
        [x, -y],
        [x, -y + thick],
        [-x + thick, -y + thick],
        [-x + thick, y - thick],
        [x, y - thick],
        [x, y],
        [-x, y],
    ]
}

/// A wide-flange beam about its middle.
pub(crate) fn beam(wide: f32, high: f32, thick: f32) -> Vec<Flat> {
    let [x, y, t] = [wide / 2.0, high / 2.0, thick / 2.0];
    vec![
        [-x, -y],
        [x, -y],
        [x, -y + thick],
        [t, -y + thick],
        [t, y - thick],
        [x, y - thick],
        [x, y],
        [-x, y],
        [-x, y - thick],
        [-t, y - thick],
        [-t, -y + thick],
        [-x, -y + thick],
    ]
}

/// Fills a flat outline that may have hollows, by cutting off one ear after the other.
pub(crate) fn fill(part: &mut Part, corners: &[Point], toward: Point) {
    let toward = unit(toward);
    let area =
        |a: Point, b: Point, c: Point| dot(cross(plus(b, a, -1.0), plus(c, a, -1.0)), toward);
    let fans = corners.windows(2).skip(1);
    let whole: f32 = fans.map(|pair| area(corners[0], pair[0], pair[1])).sum();
    let mut left = corners.to_vec();
    if whole < 0.0 {
        left.reverse();
    }
    while left.len() > 2 {
        let size = left.len();
        let around = |n: usize| [(n + size - 1) % size, n, (n + 1) % size];
        let ear = (0..size).find(|&n| {
            let [a, b, c] = around(n).map(|n| left[n]);
            let inside = |p: &Point| [(a, b), (b, c), (c, a)].map(|(a, b)| area(a, b, *p));
            // A corner on the cut is in the way too: beyond it the outline goes on.
            let others = left.iter().filter(|p| ![a, b, c].contains(p));
            area(a, b, c) > 1e-9
                && !others
                    .clone()
                    .any(|p| inside(p).iter().all(|part| *part > -1e-9))
        });
        if let Some(n) = ear {
            part.flat(&around(n).map(|n| left[n]));
        }
        left.remove(ear.unwrap_or(0));
    }
}

/// A flat field cut into so many parts to the right and up, so that dirt can lie on it unevenly. It goes from a corner along
/// two sides and faces this way.
pub(crate) fn grid(
    part: &mut Part,
    from: Point,
    [right, up]: [Point; 2],
    [across, high]: [usize; 2],
    toward: Point,
) {
    // The picture lies on the axes of the piece, so it goes on from one field to the next.
    let along = |at: Point, side: Point| dot(at, unit(side));
    for x in 0..across {
        for y in 0..high {
            let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| {
                let one = plus(from, right, count(x + a) / count(across));
                plus(one, up, count(y + b) / count(high))
            });
            let places = corners.map(|at| [along(at, right), -along(at, up)]);
            quad(part, corners, [toward; 4], places);
        }
    }
}

/// A box from its lowest corner to its highest, with cut edges.
pub(crate) fn crate_of(part: &mut Part, low: Point, high: Point, cut: f32) {
    let middle = [0, 1, 2].map(|n| f32::midpoint(low[n], high[n]));
    let half = [0, 1, 2].map(|n| (high[n] - low[n]) / 2.0);
    part.block(middle, half, cut);
}

/// A box that stops somebody, from its lowest corner to its highest.
pub(crate) fn solid(low: Point, high: Point) -> Solid {
    Solid::Box {
        centre: [0, 1, 2].map(|n| f32::midpoint(low[n], high[n])),
        half: [0, 1, 2].map(|n| (high[n] - low[n]) / 2.0),
        yaw: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;

    fn part() -> Part {
        Part::new(Surface::new(Material::Steel, State::Worn))
    }

    fn volume(part: &Part) -> f32 {
        let all = part.triangles.iter().map(|three| {
            let [a, b, c] = three.map(|n| part.at[n as usize]);
            dot(a, cross(b, c)) / 6.0
        });
        all.sum()
    }

    #[test]
    fn a_bar_is_closed_and_as_large_as_its_section() {
        for section in [
            boxed(0.2, 0.1, 0.0),
            angle(0.1, 0.02),
            channel(0.1, 0.2, 0.02),
            beam(0.2, 0.2, 0.02),
        ] {
            let ends = section.iter().zip(section.iter().cycle().skip(1));
            let area = ends.map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f32>() / 2.0;
            let mut one = part();
            let to = [1.0, 2.0, 2.0];
            bar(&mut one, &section, [1.0, 0.0, 0.0], to, [1.0, 0.0, 0.0]);
            assert_eq!(one.problem(), None);
            let size = area * 8.0_f32.sqrt();
            assert!((volume(&one) - size).abs() < 1e-3, "{section:?}");
        }
    }

    #[test]
    fn a_band_faces_out_on_a_wall_and_round_a_corner() {
        let line = joined(&[
            straight(3.0, 1.0, 0.0, 1),
            bend([1.0, 1.0], 1.0, [-FRAC_PI_2, -PI], 6),
        ]);
        let mut one = part();
        band(&mut one, &GROUND, &line, &ribs([0.4, 1.2], 6, 0.02, -0.02));
        assert_eq!(one.problem(), None);
        for (at, normal) in one.at.iter().zip(&one.normals) {
            let middle = [at[0].max(1.0), at[1], 1.0];
            assert!(dot(plus(*at, middle, -1.0), *normal) > -0.03);
        }
        let last = line.last().expect("the line has steps");
        assert!(last.at[0].abs() < 1e-5 && (last.at[1] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn dice_and_clouds_are_the_same_every_time_and_between_0_and_1() {
        let rolls = || {
            let mut dice = Dice::new("wall", State::Worn);
            (0..200).map(|_| dice.roll()).collect::<Vec<f32>>()
        };
        let first = rolls();
        assert_eq!(first, rolls());
        assert!(first.iter().all(|one| (0.0..=1.0).contains(one)));
        let mean = first.iter().sum::<f32>() / 200.0;
        assert!((0.4..0.6).contains(&mean), "{mean}");
        assert!((0.0..=1.0).contains(&cloud([1.2, -4.0, 7.7], 0.5, 1)));
    }
}
