// SPDX-License-Identifier: GPL-3.0-only
//! The value of a track at a time.
//!
//! Every function here is pure and gives the same bits on every system: it uses only what [`maths`](super::maths) uses,
//! in 64 bits, and rounds once at the end.

use super::maths::{Turn, between, from_angles, near, unit};
use super::{
    Channel, Curve, Key, Movement, Points, Rotation, Spline, Switch, TangentKey, TbcKey, Track,
    TransformTrack, Turning, Value,
};
use crate::model::Transform;

/// The degree of a spline (claim C37).
pub(super) const DEGREE: usize = 3;

/// What a track says about the place of a node. What it does not say is nothing here, and the node keeps its own
/// (claim C21).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pose {
    /// The move.
    pub translation: Option<[f32; 3]>,
    /// The turn as w, x, y and z, of length 1.
    pub rotation: Option<[f32; 4]>,
    /// The scale.
    pub scale: Option<f32>,
}

impl Pose {
    /// The place of a node that stands at `own` without the track. The four numbers of the turn become the three rows
    /// of a [`Transform`] (claim C32).
    #[must_use]
    pub fn over(&self, own: &Transform) -> Transform {
        let rotation = self.rotation.map(|turn| {
            let [w, x, y, z] = wide(&turn);
            [
                [
                    1.0 - 2.0 * (y * y + z * z),
                    2.0 * (x * y - w * z),
                    2.0 * (x * z + w * y),
                ],
                [
                    2.0 * (x * y + w * z),
                    1.0 - 2.0 * (x * x + z * z),
                    2.0 * (y * z - w * x),
                ],
                [
                    2.0 * (x * z - w * y),
                    2.0 * (y * z + w * x),
                    1.0 - 2.0 * (x * x + y * y),
                ],
            ]
            .map(narrow)
        });
        Transform {
            rotation: rotation.unwrap_or(own.rotation),
            scale: self.scale.unwrap_or(own.scale),
            translation: self.translation.unwrap_or(own.translation),
        }
    }
}

impl Track {
    /// The value at a time. Before its first key a track has the value of the first, and after its last that of the last
    /// (claim C25). The time is that of the sequence: how a sequence repeats and how fast it runs is not in it.
    ///
    /// The same track and time give the same bits on every system, and for a track that was read every number of the
    /// value is finite.
    #[must_use]
    pub fn at(&self, time: f32) -> Option<Value> {
        self.movement.as_ref().map(|movement| movement.at(time))
    }
}

impl Movement {
    /// See [`Track::at`].
    #[must_use]
    pub fn at(&self, time: f32) -> Value {
        match self {
            Self::Transform(track) => Value::Transform(track.at(time)),
            Self::Number(channel) => Value::Number(channel.at(time).map(|[n]| n)),
            Self::Point(channel) => Value::Point(channel.at(time)),
            Self::Colour(channel) => Value::Colour(channel.at(time)),
            Self::Switch(switch) => Value::Switch(switch.at(time)),
        }
    }
}

impl TransformTrack {
    /// See [`Track::at`].
    #[must_use]
    pub fn at(&self, time: f32) -> Pose {
        Pose {
            translation: self.translation.at(time),
            rotation: self.rotation.at(time),
            scale: self.scale.at(time).map(|[n]| n),
        }
    }
}

impl<const N: usize> Channel<N> {
    /// See [`Track::at`].
    #[must_use]
    pub fn at(&self, time: f32) -> Option<[f32; N]> {
        let moved = self.curve.as_ref().and_then(|curve| curve.at(time));
        moved.map(narrow).or(self.rest)
    }
}

impl Rotation {
    /// See [`Track::at`]. The four numbers have length 1.
    #[must_use]
    pub fn at(&self, time: f32) -> Option<[f32; 4]> {
        let moved = self.curve.as_ref().and_then(|curve| curve.at(time));
        let turn = moved.or(self.rest.map(|rest| unit(wide(&rest))));
        turn.map(narrow)
    }
}

impl Switch {
    /// See [`Track::at`].
    #[must_use]
    pub fn at(&self, time: f32) -> Option<bool> {
        let after = self.keys.partition_point(|(key, _)| *key <= time);
        let key = self.keys.get(after.saturating_sub(1));
        key.map(|(_, on)| *on).or(self.rest)
    }
}

fn wide<const N: usize>(numbers: &[f32; N]) -> [f64; N] {
    numbers.map(f64::from)
}

/// Rounds to the nearest number of 32 bits, which is the same everywhere.
#[allow(clippy::cast_possible_truncation)]
fn narrow<const N: usize>(numbers: [f64; N]) -> [f32; N] {
    numbers.map(|n| n as f32)
}

/// Something with a time.
trait Timed {
    fn time(&self) -> f32;
}

impl<const N: usize> Timed for Key<N> {
    fn time(&self) -> f32 {
        self.time
    }
}

impl<const N: usize> Timed for TangentKey<N> {
    fn time(&self) -> f32 {
        self.time
    }
}

impl<const N: usize> Timed for TbcKey<N> {
    fn time(&self) -> f32 {
        self.time
    }
}

/// Where a time is among keys.
enum Place<'a, K> {
    /// At a key, or outside all of them, where the nearest one counts.
    At(&'a K),
    /// After the key with this number, by this part of the way to the next one, which is above 0 and below 1.
    After(usize, f64),
}

fn place<K: Timed>(keys: &[K], time: f32) -> Option<Place<'_, K>> {
    let after = keys.partition_point(|key| key.time() <= time);
    let Some(before) = after.checked_sub(1) else {
        return keys.first().map(Place::At);
    };
    let first = &keys[before];
    let Some(second) = keys.get(after) else {
        return Some(Place::At(first));
    };
    let from = f64::from(first.time());
    let part = (f64::from(time) - from) / (f64::from(second.time()) - from);
    Some(if part > 0.0 {
        Place::After(before, part)
    } else {
        Place::At(first)
    })
}

/// The value at the key whose time has come.
fn step<const N: usize>(keys: &[Key<N>], time: f32) -> Option<[f64; N]> {
    place(keys, time).map(|place| match place {
        Place::At(key) => wide(&key.value),
        Place::After(first, _) => wide(&keys[first].value),
    })
}

/// The polynomial of the third degree that goes from one value to the other, with these tangents.
fn hermite<const N: usize>(ends: [[f64; N]; 2], tangents: [[f64; N]; 2], part: f64) -> [f64; N] {
    let rest = 1.0 - part;
    std::array::from_fn(|k| {
        let way = (ends[1][k] - ends[0][k]) * part * part * (3.0 - 2.0 * part);
        let bend = tangents[0][k] * rest - tangents[1][k] * part;
        ends[0][k] + way + part * rest * bend
    })
}

/// The curve of Kochanek and Bartels after a key (claims C28 and C29). `value` gives the value of a key, when it is
/// there: it is asked for the key before, this one, the next and the one after that.
fn tbc<const N: usize>(
    keys: &[TbcKey<N>],
    first: usize,
    part: f64,
    around: [Option<[f64; N]>; 4],
) -> [f64; N] {
    let time = |at: usize| f64::from(keys[at].time);
    let second = first + 1;
    let length = time(second) - time(first);
    let ends = [around[1].unwrap_or([0.0; N]), around[2].unwrap_or([0.0; N])];
    let way: [f64; N] = std::array::from_fn(|k| ends[1][k] - ends[0][k]);
    // The way of a piece that is not there is that of its neighbour, and so is its length.
    let before = around[0].map_or(way, |value| std::array::from_fn(|k| ends[0][k] - value[k]));
    let after = around[3].map_or(way, |value| std::array::from_fn(|k| value[k] - ends[1][k]));
    let length_before = around[0].map_or(length, |_| time(first) - time(first - 1));
    let length_after = around[3].map_or(length, |_| time(second + 1) - time(second));
    let tangent = |key: &TbcKey<N>, corner: f64, ways: [&[f64; N]; 2], beside: f64| {
        let [tension, bias] = [key.tension, key.bias].map(f64::from);
        let scale = (1.0 - tension) * length / (length + beside);
        let shares = [
            scale * (1.0 + corner) * (1.0 + bias),
            scale * (1.0 - corner) * (1.0 - bias),
        ];
        std::array::from_fn(|k| ways[0][k] * shares[0] + ways[1][k] * shares[1])
    };
    let corner = |at: usize| f64::from(keys[at].continuity);
    let leaving = tangent(&keys[first], corner(first), [&before, &way], length_before);
    let coming = tangent(&keys[second], -corner(second), [&way, &after], length_after);
    hermite(ends, [leaving, coming], part)
}

impl<const N: usize> Curve<N> {
    fn at(&self, time: f32) -> Option<[f64; N]> {
        match self {
            Self::Linear(keys) => place(keys, time).map(|place| match place {
                Place::At(key) => wide(&key.value),
                Place::After(first, part) => {
                    let [from, to] = [wide(&keys[first].value), wide(&keys[first + 1].value)];
                    std::array::from_fn(|k| from[k] + (to[k] - from[k]) * part)
                }
            }),
            Self::Hermite(keys) => place(keys, time).map(|place| match place {
                Place::At(key) => wide(&key.value),
                Place::After(first, part) => {
                    let (from, to) = (&keys[first], &keys[first + 1]);
                    hermite(
                        [wide(&from.value), wide(&to.value)],
                        [wide(&from.forward), wide(&to.backward)],
                        part,
                    )
                }
            }),
            Self::Tbc(keys) => place(keys, time).map(|place| match place {
                Place::At(key) => wide(&key.value),
                Place::After(first, part) => {
                    let value = |at: usize| keys.get(at).map(|key| wide(&key.value));
                    let before = first.checked_sub(1).and_then(value);
                    let around = [before, value(first), value(first + 1), value(first + 2)];
                    tbc(keys, first, part, around)
                }
            }),
            Self::Step(keys) => step(keys, time),
            Self::Spline(spline) => spline.at(time),
        }
    }
}

impl Turning {
    fn at(&self, time: f32) -> Option<Turn> {
        let turn = |numbers: &[f32; 4]| unit(wide(numbers));
        match self {
            Self::Linear(keys) | Self::Quadratic(keys) => {
                place(keys, time).map(|place| match place {
                    Place::At(key) => turn(&key.value),
                    Place::After(first, part) => {
                        let to = turn(&keys[first + 1].value);
                        between(&turn(&keys[first].value), to, part)
                    }
                })
            }
            Self::Tbc(keys) => place(keys, time).map(|place| match place {
                Place::At(key) => turn(&key.value),
                Place::After(first, part) => {
                    let value = |at: usize| keys.get(at).map(|key| turn(&key.value));
                    let from = turn(&keys[first].value);
                    let to = near(turn(&keys[first + 1].value), &from);
                    let before = first.checked_sub(1).and_then(value);
                    let before = before.map(|before| near(before, &from));
                    let after = value(first + 2).map(|after| near(after, &to));
                    unit(tbc(
                        keys,
                        first,
                        part,
                        [before, Some(from), Some(to), after],
                    ))
                }
            }),
            Self::Step(keys) => step(keys, time).map(unit),
            // Without any key it says nothing, so the value beside it counts (claim C19).
            Self::Angles([None, None, None]) => None,
            Self::Angles(axes) => {
                let angle = |axis: &Option<Curve<1>>| {
                    let angle = axis.as_ref().and_then(|curve| curve.at(time));
                    angle.map_or(0.0, |[angle]| angle)
                };
                Some(from_angles([
                    angle(&axes[0]),
                    angle(&axes[1]),
                    angle(&axes[2]),
                ]))
            }
            Self::Spline(spline) => spline.at(time).map(unit),
        }
    }
}

impl<const N: usize> Points<N> {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::Whole(points) => points.len(),
            Self::Packed { points, .. } => points.len(),
        }
    }

    fn get(&self, at: usize) -> [f64; N] {
        match self {
            Self::Whole(points) => wide(&points[at]),
            Self::Packed {
                offset,
                half_range,
                points,
            } => points[at]
                .map(|n| f64::from(*offset) + f64::from(*half_range) * f64::from(n) / 32_767.0),
        }
    }
}

impl<const N: usize> Spline<N> {
    /// The algorithm of de Boor: the four points around the time are drawn together three times.
    fn at(&self, time: f32) -> Option<[f64; N]> {
        // One more point than the degree makes the first piece, and each further point another one.
        let pieces = self.points.len().checked_sub(DEGREE).filter(|n| *n > 0)?;
        let [from, to, time] = [self.start, self.stop, time].map(f64::from);
        let part = (time - from) / (to - from);
        // Also for a time that is no number, and for a curve without a length.
        let part = if part > 0.0 { part.min(1.0) } else { 0.0 };
        let count = f64::from(u32::try_from(pieces).ok()?);
        let along = part * count;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        // from 0 to the number of pieces
        let piece = (along as usize).min(pieces - 1);
        // A knot is a whole number from 0 to the number of pieces, and the first and the last are there four times.
        let knot = |at: usize| {
            let at = at.saturating_sub(DEGREE).min(pieces);
            u32::try_from(at).map_or(count, f64::from)
        };
        let mut points: [[f64; N]; DEGREE + 1] =
            std::array::from_fn(|at| self.points.get(piece + at));
        for round in 1..=DEGREE {
            for at in (round..=DEGREE).rev() {
                let left = knot(piece + at);
                let right = knot(piece + at + DEGREE + 1 - round);
                let share = (along - left) / (right - left);
                points[at] = std::array::from_fn(|k| {
                    points[at - 1][k] * (1.0 - share) + points[at][k] * share
                });
            }
        }
        Some(points[DEGREE])
    }
}
