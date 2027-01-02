// SPDX-License-Identifier: GPL-3.0-only

//! [`Fallen`]: where every part of a limp body is.

use nvdata_resolve::FormId;
use nvsim_core::{HashState, StateHash};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};
use parry3d::math::{Pose, Rotation, Vector};

use super::limbs::{Limb, Limbs};
use super::posture::Posture;
use crate::rules::Rules;

/// The step in which a part at rest has its place. It is 1/64 of a unit, less than a millimetre.
const PLACE: f32 = 1.0 / 64.0;
/// The step in which a part at rest has the numbers of its turn. It is less than a hundredth of a degree.
const TURN: f32 = 1.0 / 32_768.0;
/// The steps in which two machines compare a body that still falls: a place, a turn and a speed.
const COMPARED: [f32; 3] = [1.0 / 16.0, 1.0 / 1024.0, 1.0 / 16.0];
/// The most parts of one body in a save.
const PARTS: usize = 256;
/// Further down than this, nearly a kilometre, nothing of a world is. Whoever fell through a hole lies there.
const DEEPEST: f32 = -65_536.0;
/// The largest number of a place, a speed or a push that is taken from outside.
const FAR: f32 = 1_048_576.0;

/// A body that has fallen down limp. All of it is state: every machine of a session has the same bits, and a save keeps them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fallen {
    /// From where the places of the parts count, in the space where the body is. These are whole numbers near the body, so
    /// that a part has the same precision everywhere in a world.
    pub origin: [f32; 3],
    /// In the order of the [`Limbs`]. Until the first tick there are none, and there are none ever for a body whose skeleton
    /// nobody can read.
    pub parts: Vec<Part>,
    /// What the next tick does first: it begins the fall, or pushes a body that lies there already.
    pub begins: Option<Begins>,
    /// For how many ticks something has held it.
    pub held: u16,
    /// For how many ticks it has hardly moved.
    pub calm: u8,
    /// Whether it lies still. Then no tick changes it, its speeds are zero, its places are in steps of 1/64 of a unit, and the
    /// four numbers of a turn in steps of 1/32,768.
    pub rests: bool,
    /// The thing on which they sat or lay who fell, when there was one. The body begins in it: thighs are flat on a seat, and a
    /// back is in its rest. So this thing lets a part go no deeper than it is, and never pushes it out. For a part that comes
    /// from outside that is the same as every other thing does.
    pub off: Option<FormId>,
}

/// A part of a limp body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    /// Where the middle of its weight is, from [`Fallen::origin`].
    pub at: [f32; 3],
    /// How it is turned: a quaternion X, Y, Z, W.
    pub turn: [f32; 4],
    /// How fast it is, in units and seconds.
    pub speed: [f32; 3],
    /// How fast it turns about each axis of the world, in radians and seconds.
    pub spin: [f32; 3],
}

/// How a fall begins.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Begins {
    /// How fast the body was, in units and seconds.
    pub speed: [f32; 3],
    /// What hit it.
    pub hit: Hit,
}

/// What hits a body.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Hit {
    /// How hard and which way, in kilograms times units in a second. Somebody of 80 kilograms who gets 8,000 is 100 units
    /// a second faster.
    pub push: [f32; 3],
    /// Where in the world. Without it the push goes into all of the body alike.
    pub place: Option<[f32; 3]>,
}

impl Hit {
    /// Whether all of its numbers are some that a body can be hit with.
    pub(crate) fn is_sound(&self) -> bool {
        let place = self.place.iter().flatten();
        self.push.iter().chain(place).all(|n| n.abs() <= FAR)
    }

    pub(crate) fn write(&self, out: &mut SectionWriter) {
        for n in self.push {
            out.f32(n);
        }
        out.bool(self.place.is_some());
        for n in self.place.unwrap_or_default() {
            out.f32(n);
        }
    }

    pub(crate) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let push = three(input)?;
        let has_place = input.bool()?;
        let place = three(input)?;
        Ok(Self {
            push,
            place: has_place.then_some(place),
        })
    }
}

/// Where somebody stands who begins to fall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stands {
    /// The middle of the feet, in the world.
    pub at: [f32; 3],
    /// How the skeleton is turned: a quaternion X, Y, Z, W.
    pub turn: [f32; 4],
}

impl Stands {
    /// Somebody who stands there and looks ahead along Y, turned clockwise by this angle in radians, as seen from above.
    #[must_use]
    pub fn turned(at: [f32; 3], around: f32) -> Self {
        let turn = Rotation::from_rotation_z(-around).to_array();
        Self { at, turn }
    }

    /// Somebody who stands there and looks at this place, seen from above. Right below or above it they look along Y.
    #[must_use]
    pub fn looking(at: [f32; 3], to: [f32; 3]) -> Self {
        let [east, north] = [to[0] - at[0], to[1] - at[1]];
        let far = (east * east + north * north).sqrt();
        // Half of the turn from Y: its cosine and its sine belong together like these two.
        let half = [far + north, -east];
        let turn = if far < 1e-3 {
            Rotation::IDENTITY
        } else if half[0] < far * 1e-3 {
            Rotation::from_xyzw(0.0, 0.0, 1.0, 0.0)
        } else {
            Rotation::from_xyzw(0.0, 0.0, half[1], half[0]).normalize()
        };
        let turn = turn.to_array();
        Self { at, turn }
    }
}

impl Fallen {
    /// Puts the parts where they are at rest in the skeleton, each with the speed with which the fall [begins](Self::begins).
    pub fn begin(&mut self, limbs: &Limbs, stands: &Stands) {
        self.begin_in(limbs, stands, None);
    }

    /// The same for somebody who does not stand, when a posture is given. What they [fall off](Self::off) is for the caller to
    /// say.
    pub fn begin_in(&mut self, limbs: &Limbs, stands: &Stands, posture: Option<&Posture>) {
        let speed = self.begins.unwrap_or_default().speed;
        self.origin = stands.at.map(f32::round);
        let feet = Vector::from_array(stands.at) - Vector::from_array(self.origin);
        let feet = feet + Vector::Z * posture.map_or(limbs.sunk, |posture| posture.sunk);
        let turn = Rotation::from_array(stands.turn).normalize();
        let stands_at = Pose::from_parts(feet, turn);
        let own = |(number, limb): (usize, &Limb)| {
            let own = posture.and_then(|posture| posture.parts.get(number));
            own.copied().unwrap_or(limb.rest)
        };
        let parts = limbs.parts.iter().enumerate().map(own).map(|own| {
            let place = stands_at * own;
            Part {
                at: place.translation.to_array(),
                turn: place.rotation.to_array(),
                speed,
                spin: (turn * limbs.tips).to_array(),
            }
        });
        self.parts = parts.collect();
    }

    /// How high its energy would lift all of it at once: that of its height over zero, and that of its movement. In units.
    ///
    /// Only a push makes it more. A fall keeps to that within a unit, and the tests hold every fall against it. Without a pull
    /// no height is as much as a movement, so there it is infinite.
    #[must_use]
    pub fn energy(&self, limbs: &Limbs, rules: &Rules) -> f32 {
        let parts = limbs.parts.iter().zip(&self.parts);
        let of = parts.map(|(limb, part)| {
            let spin = Rotation::from_array(part.turn).conjugate() * Vector::from_array(part.spin);
            let turns = spin.dot(limb.turns.inverse() * spin);
            let moves = Vector::from_array(part.speed).length_squared() / limb.light + turns;
            moves / 2.0 / rules.pull + part.at[2] / limb.light
        });
        self.origin[2] + of.sum::<f32>() / limbs.weight
    }

    /// Moves the origin after the body, when it is far from it.
    pub(super) fn follow(&mut self) {
        const NEAR: f32 = 256.0;
        let Some(first) = self.parts.first() else {
            return;
        };
        let way = first
            .at
            .map(|n| if n.abs() > NEAR { n.round() } else { 0.0 });
        if way.iter().any(|n| n.abs() > 0.0) {
            for (own, way) in self.origin.iter_mut().zip(way) {
                *own += way;
            }
            for part in &mut self.parts {
                for (own, way) in part.at.iter_mut().zip(way) {
                    *own -= way;
                }
            }
        }
    }

    /// Lets it lie where it is.
    pub(super) fn rest(&mut self) {
        let rounded = |n: f32, step: f32| (n / step).round() * step;
        for part in &mut self.parts {
            part.at = part.at.map(|n| rounded(n, PLACE));
            part.turn = part.turn.map(|n| rounded(n, TURN));
            part.speed = [0.0; 3];
            part.spin = [0.0; 3];
        }
        self.rests = true;
    }

    /// Whether it fell out of the world, so that nothing will ever hold it.
    pub(super) fn is_lost(&self) -> bool {
        self.origin[2] < DEEPEST
    }

    /// Lets it move again.
    pub(super) fn wake(&mut self) {
        self.rests = false;
        self.held = 0;
        self.calm = 0;
    }
}

impl HashState for Fallen {
    fn hash_state(&self, hash: &mut StateHash) {
        let [place, turn, speed] = COMPARED;
        hash.put(&self.rests);
        self.origin.iter().for_each(|n| hash.put(n));
        for part in &self.parts {
            part.at.iter().for_each(|n| hash.rounded(*n, place));
            part.turn.iter().for_each(|n| hash.rounded(*n, turn));
            part.speed.iter().for_each(|n| hash.rounded(*n, speed));
            part.spin.iter().for_each(|n| hash.rounded(*n, speed));
        }
        hash.put(&self.begins.is_some());
        hash.put(&self.held);
        hash.put(&self.calm);
        hash.put(&self.off.is_some());
        if let Some(thing) = &self.off {
            hash.put(thing);
        }
    }
}

impl Fallen {
    pub(crate) fn write(
        &self,
        keys: SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        let three = |out: &mut SectionWriter, all: [f32; 3]| all.iter().for_each(|n| out.f32(*n));
        three(out, self.origin);
        out.bool(self.rests);
        out.list(&self.parts, |out, part| {
            three(out, part.at);
            part.turn.iter().for_each(|n| out.f32(*n));
            // Most bodies in a save lie still, and none of those has a speed.
            if !self.rests {
                three(out, part.speed);
                three(out, part.spin);
            }
            Ok(())
        })?;
        out.bool(self.begins.is_some());
        if let Some(Begins { speed, hit }) = &self.begins {
            three(out, *speed);
            hit.write(out);
        }
        out.u16(self.held);
        out.u8(self.calm);
        out.bool(self.off.is_some());
        if let Some(thing) = self.off {
            out.form(&keys.to_stable(thing)?)?;
        }
        Ok(())
    }

    pub(crate) fn read(
        input: &mut SectionReader<'_>,
        keys: SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let mut fallen = Self::read_first(input)?;
        if input.bool()? {
            // Without the plugin of that thing, the thing is gone too.
            fallen.off = keys.from_stable(&input.form()?);
        }
        Ok(fallen)
    }

    /// What version 1 of the section had, and what every later one begins with.
    pub(super) fn read_first(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let mut fallen = Self {
            origin: three(input)?,
            rests: input.bool()?,
            ..Self::default()
        };
        let mut parts = Vec::new();
        input.list(|input| {
            let at = three(input)?;
            let turn = [input.f32()?, input.f32()?, input.f32()?, input.f32()?];
            let (speed, spin) = if fallen.rests {
                ([0.0; 3], [0.0; 3])
            } else {
                (three(input)?, three(input)?)
            };
            let length: f32 = turn.iter().map(|n| n * n).sum();
            if !(0.9..1.1).contains(&length) {
                return Err(input.wrong(format!("{turn:?} is not a turn")));
            }
            if parts.len() == PARTS {
                return Err(input.wrong("a body has too many parts"));
            }
            parts.push(Part {
                at,
                turn,
                speed,
                spin,
            });
            Ok(())
        })?;
        fallen.parts = parts;
        if input.bool()? {
            let speed = three(input)?;
            let hit = Hit::read(input)?;
            fallen.begins = Some(Begins { speed, hit });
        }
        fallen.held = input.u16()?;
        fallen.calm = input.u8()?;
        Ok(fallen)
    }
}

fn three(input: &mut SectionReader<'_>) -> Result<[f32; 3], SaveError> {
    let all = [input.f32()?, input.f32()?, input.f32()?];
    if all.iter().all(|n| n.abs() <= FAR) {
        Ok(all)
    } else {
        Err(input.wrong(format!("{all:?} is no place of a body")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body with one part, whose turn is no turn at all.
    fn body(origin: [f32; 3], at: [f32; 3]) -> Fallen {
        let part = Part {
            at,
            turn: [0.0, 0.0, 0.0, 1.0],
            speed: [0.0; 3],
            spin: [0.0; 3],
        };
        Fallen {
            origin,
            parts: vec![part],
            ..Fallen::default()
        }
    }

    #[test]
    fn the_origin_follows_a_part_that_is_far_and_nothing_moves_beside_it() {
        // A part far from the origin pulls the origin after it, and the body stays where it is in the world.
        let mut far = body([0.0; 3], [300.0, -300.0, 0.0]);
        far.follow();
        assert_eq!(far.origin, [300.0, -300.0, 0.0]);
        assert_eq!(far.parts[0].at, [0.0, 0.0, 0.0]);
        // Exactly as far as the edge is not far: nothing moves.
        let mut edge = body([0.0; 3], [256.0, 0.0, 0.0]);
        edge.follow();
        assert_eq!(edge.origin, [0.0; 3]);
        assert_eq!(edge.parts[0].at, [256.0, 0.0, 0.0]);
        // Near, nothing moves either.
        let mut near = body([0.0; 3], [100.0, 0.0, 0.0]);
        near.follow();
        assert_eq!(near.origin, [0.0; 3]);
        assert_eq!(near.parts[0].at, [100.0, 0.0, 0.0]);
    }
}
