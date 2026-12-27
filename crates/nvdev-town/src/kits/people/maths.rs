// SPDX-License-Identifier: GPL-3.0-only

//! Points, turns and noise. Only what every system rounds in the same way: no sine of the standard library.

use crate::kit::sine_and_cosine;

/// A point or a direction.
pub type V3 = [f32; 3];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn times(a: V3, by: f32) -> V3 {
    [a[0] * by, a[1] * by, a[2] * by]
}

/// The first and so many times the second.
pub fn plus(a: V3, b: V3, by: f32) -> V3 {
    add(a, times(b, by))
}

pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn long(a: V3) -> f32 {
    dot(a, a).sqrt()
}

/// The same direction, one long. What has no length points up.
pub fn unit(a: V3) -> V3 {
    let long = long(a);
    if long < 1e-12 {
        [0.0, 1.0, 0.0]
    } else {
        times(a, 1.0 / long)
    }
}

pub fn mix(a: f32, b: f32, much: f32) -> f32 {
    a + (b - a) * much
}

pub fn mix3(a: V3, b: V3, much: f32) -> V3 {
    [0, 1, 2].map(|n| mix(a[n], b[n], much))
}

/// From 0 at `from` to 1 at `to`, level at both ends. It goes down when `to` is the smaller one.
pub fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 1 in the middle and 0 from a distance of 1 on, round at the top: a brush.
pub fn dab(far: f32) -> f32 {
    let left = (1.0 - far * far).max(0.0);
    left * left
}

/// A turn, as a quaternion: x, y, z, w.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat(pub [f32; 4]);

impl Quat {
    pub const NONE: Self = Self([0.0, 0.0, 0.0, 1.0]);

    /// About an axis that is one long, in degrees, against the clock seen from its end.
    pub fn about(axis: V3, degrees: f32) -> Self {
        let [sine, cosine] = sine_and_cosine(degrees.to_radians() * 0.5);
        Self([axis[0] * sine, axis[1] * sine, axis[2] * sine, cosine])
    }

    /// About X, then about Y, then about Z.
    pub fn xyz(x: f32, y: f32, z: f32) -> Self {
        let [x, y, z] = [
            Self::about([1.0, 0.0, 0.0], x),
            Self::about([0.0, 1.0, 0.0], y),
            Self::about([0.0, 0.0, 1.0], z),
        ];
        z.after(y).after(x)
    }

    /// The shortest turn from one direction to another.
    pub fn between(from: V3, to: V3) -> Self {
        let (from, to) = (unit(from), unit(to));
        let [x, y, z] = cross(from, to);
        Self([x, y, z, 1.0 + dot(from, to)]).level()
    }

    fn level(self) -> Self {
        let long = self.0.iter().map(|n| n * n).sum::<f32>().sqrt();
        if long < 1e-9 {
            return Self::NONE;
        }
        Self(self.0.map(|n| n / long))
    }

    /// This turn after that one.
    pub fn after(self, first: Self) -> Self {
        let [ax, ay, az, aw] = self.0;
        let [bx, by, bz, bw] = first.0;
        Self([
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ])
        .level()
    }

    pub fn back(self) -> Self {
        let [x, y, z, w] = self.0;
        Self([-x, -y, -z, w])
    }

    pub fn turn(self, v: V3) -> V3 {
        let [x, y, z, w] = self.0;
        let axis = [x, y, z];
        let side = times(cross(axis, v), 2.0);
        add(plus(v, side, w), cross(axis, side))
    }

    /// On the way from this turn to that one.
    pub fn mix(self, to: Self, much: f32) -> Self {
        let near: f32 = (0..4).map(|n| self.0[n] * to.0[n]).sum();
        let sign = if near < 0.0 { -1.0 } else { 1.0 };
        Self([0, 1, 2, 3].map(|n| mix(self.0[n], to.0[n] * sign, much))).level()
    }
}

/// A turn and then a move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub turn: Quat,
    pub at: V3,
}

impl Place {
    pub fn point(&self, v: V3) -> V3 {
        add(self.turn.turn(v), self.at)
    }
}

/// Numbers by chance, the same for the same seed.
#[derive(Debug, Clone)]
pub struct Chance(u32);

impl Chance {
    pub fn new(seed: u32) -> Self {
        Self(mixed(seed ^ 0x9e37_79b9) | 1)
    }

    /// From 0 to 1.
    pub fn any(&mut self) -> f32 {
        self.0 = mixed(self.0.wrapping_add(0x6d2b_79f5));
        share(self.0)
    }

    /// From one number to another.
    pub fn between(&mut self, from: f32, to: f32) -> f32 {
        mix(from, to, self.any())
    }
}

fn mixed(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x45d9_f3b5);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n ^ (n >> 14)
}

#[allow(clippy::cast_precision_loss, reason = "24 bits fit")]
fn share(n: u32) -> f32 {
    (n >> 8) as f32 / 16_777_216.0
}

/// A cell of space: a number for its place and a seed.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "only which cell it is matters"
)]
fn cell(at: [f32; 3], seed: u32) -> u32 {
    let [x, y, z] = at.map(|n| n as i32 as u32);
    mixed(
        x.wrapping_mul(0x8da6_b343)
            ^ y.wrapping_mul(0xd816_3841)
            ^ z.wrapping_mul(0xcb1a_b31f)
            ^ seed.wrapping_mul(0x9e37_79b1),
    )
}

/// Soft noise in space, from -1 to 1, with humps about as large as 1.
pub fn noise(at: V3, seed: u32) -> f32 {
    let low = at.map(f32::floor);
    let inner: [f32; 3] = [0, 1, 2].map(|n| {
        let t = at[n] - low[n];
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    });
    let corner = |x: f32, y: f32, z: f32| share(cell([low[0] + x, low[1] + y, low[2] + z], seed));
    let along = |y: f32, z: f32| mix(corner(0.0, y, z), corner(1.0, y, z), inner[0]);
    let up = |z: f32| mix(along(0.0, z), along(1.0, z), inner[1]);
    mix(up(0.0), up(1.0), inner[2]) * 2.0 - 1.0
}

/// Noise with smaller noise on it.
pub fn rough(at: V3, steps: u32, seed: u32) -> f32 {
    let (mut sum, mut much, mut size, mut all) = (0.0, 1.0, 1.0, 0.0);
    for step in 0..steps {
        sum += noise(times(at, size), seed.wrapping_add(step * 101)) * much;
        all += much;
        much *= 0.5;
        size *= 2.03;
    }
    sum / all
}

/// How far it is to the nearest and to the second nearest of points that are strewn in space, one in each cell.
pub fn spots(at: V3, seed: u32) -> [f32; 2] {
    let low = at.map(f32::floor);
    let mut near = [9.0_f32; 2];
    for number in 0..27_u8 {
        let step = [number % 3, number / 3 % 3, number / 9].map(|n| f32::from(n) - 1.0);
        let here = add(low, step);
        let one = cell(here, seed);
        let place = [one, mixed(one ^ 0x5bd1), mixed(one ^ 0x7ab3)].map(share);
        let away = sub(add(here, place), at);
        let far = dot(away, away);
        if far < near[0] {
            near = [far, near[0]];
        } else if far < near[1] {
            near[1] = far;
        }
    }
    near.map(f32::sqrt)
}
