// SPDX-License-Identifier: GPL-3.0-only
//! What holds two bodies together: a hinge, a ball, a slide, a spring (claims C39 to C43 of `specs/nif/solid-shapes.md`).

use std::collections::{HashMap, HashSet};

use super::read::{Found, lengths, number};
use super::{LARGEST, SolidBody, UNITS};
use crate::io::Reader;
use crate::links::{Links, Result, Wrong, ended};
use crate::model::{Transform, Why};

type Read<T> = std::result::Result<T, Wrong>;

/// What holds two bodies together, where they are at rest.
#[derive(Debug, Clone, PartialEq)]
pub struct Joint {
    /// How they can still move.
    pub kind: JointKind,
    /// The two bodies. Nothing stands for one that the file does not name or that was not read.
    pub ends: [Option<JointEnd>; 2],
    /// The line about which a hinge turns, as a direction in the space of the model with any length. Nothing for every
    /// other kind, and for a hinge without a direction or without a body.
    pub axis: Option<[f32; 3]>,
}

/// One of the bodies that a joint holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JointEnd {
    /// Its number in [`SolidModel::bodies`](super::SolidModel::bodies).
    pub body: usize,
    /// Where the joint holds it, in the space of the model and in units of the plugin files. The two ends of a joint
    /// are at one place as a rule, but for a spring.
    pub point: [f32; 3],
}

/// How two bodies can still move (claim C40). One that can break or give way counts as what it is besides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JointKind {
    /// They share a point: `bhkBallAndSocketConstraint`, and each link of a `bhkBallSocketConstraintChain`.
    Ball,
    /// They share a line: `bhkHingeConstraint`.
    Hinge,
    /// The same, from one angle to another: `bhkLimitedHingeConstraint`.
    LimitedHinge,
    /// One goes along a line on the other: `bhkPrismaticConstraint`.
    Slide,
    /// They share a point and can lean only so far: `bhkRagdollConstraint`.
    Ragdoll,
    /// They keep their distance: `bhkStiffSpringConstraint`.
    Spring,
}

/// A chain of balls, which is one block for many joints.
const CHAIN: &[u8] = b"bhkBallSocketConstraintChain";
/// What can break or give way, around another joint.
const BREAKS: &[u8] = b"bhkBreakableConstraint";
const GIVES_WAY: &[u8] = b"bhkMalleableConstraint";
/// The number of the second one, when it stands in the first.
const GIVES_WAY_NUMBER: u32 = 13;

/// The last stream with the older order of the fields (claim C40).
const OLD_STREAM: u32 = 16;

/// Which vectors of four numbers a kind has, and what follows them.
pub(crate) struct Layout {
    pub vectors: usize,
    /// Which of them are the points on the two bodies.
    pub points: [usize; 2],
    /// Which of them are the line of a hinge.
    pub axes: Option<[usize; 2]>,
    /// How many single numbers follow.
    pub numbers: usize,
    /// Whether what drives it comes last.
    pub motor: bool,
}

impl JointKind {
    /// Every kind.
    pub const ALL: [Self; 6] = [
        Self::Ball,
        Self::Hinge,
        Self::LimitedHinge,
        Self::Slide,
        Self::Ragdoll,
        Self::Spring,
    ];

    /// The name of the type of its block.
    #[must_use]
    pub const fn block(self) -> &'static str {
        match self {
            Self::Ball => "bhkBallAndSocketConstraint",
            Self::Hinge => "bhkHingeConstraint",
            Self::LimitedHinge => "bhkLimitedHingeConstraint",
            Self::Slide => "bhkPrismaticConstraint",
            Self::Ragdoll => "bhkRagdollConstraint",
            Self::Spring => "bhkStiffSpringConstraint",
        }
    }

    /// Its number, by which one that stands in another is named.
    const fn number(self) -> u32 {
        match self {
            Self::Ball => 0,
            Self::Hinge => 1,
            Self::LimitedHinge => 2,
            Self::Slide => 6,
            Self::Ragdoll => 7,
            Self::Spring => 8,
        }
    }

    /// Which vectors say how a joint can turn, as a line and a direction across it for each body (claims C3 and C5 of
    /// `specs/nif/joints.md`). Nothing for a joint that turns every way or not at all.
    pub(crate) const fn turns(self, old: bool) -> Option<TurnVectors> {
        let (along, across, is_second) = match self {
            Self::Ball | Self::Spring => return None,
            Self::LimitedHinge if old => ([1, 5], [3, 6], true),
            Self::Ragdoll if old => ([2, 5], [1, 4], false),
            Self::Hinge | Self::LimitedHinge | Self::Slide | Self::Ragdoll => {
                ([0, 4], [1, 5], false)
            }
        };
        Some(TurnVectors {
            along,
            across,
            is_second,
        })
    }

    pub(crate) const fn layout(self, old: bool) -> Layout {
        let (vectors, points, axes, numbers) = match self {
            Self::Ball => (2, [0, 1], None, 0),
            Self::Spring => (2, [0, 1], None, 1),
            Self::Hinge => (8, [3, 7], Some([0, 4]), 0),
            Self::Slide => (8, [3, 7], None, 3),
            Self::LimitedHinge if old => (7, [0, 4], Some([1, 5]), 3),
            Self::LimitedHinge => (8, [3, 7], Some([0, 4]), 3),
            Self::Ragdoll if old => (6, [0, 3], None, 6),
            Self::Ragdoll => (8, [3, 7], None, 6),
        };
        let driven = matches!(self, Self::LimitedHinge | Self::Slide | Self::Ragdoll);
        Layout {
            vectors,
            points,
            axes,
            numbers,
            motor: driven && !old,
        }
    }
}

/// The vectors by which a joint turns, by their number.
pub(crate) struct TurnVectors {
    pub along: [usize; 2],
    pub across: [usize; 2],
    /// Whether that across is the second one of the two that a hinge has, a quarter turn further on than the first.
    pub is_second: bool,
}

/// The most single numbers that a kind has.
const MOST_NUMBERS: usize = 6;

/// A joint as its block has it: with the blocks of the bodies, and each vector in the space of its body.
pub(crate) struct Raw {
    pub kind: JointKind,
    pub bodies: [i32; 2],
    pub points: [[f32; 3]; 2],
    axes: Option<[[f32; 3]; 2]>,
    /// The line and the direction across it of each body, of any length and as the file has them.
    pub turns: Option<[[[f32; 3]; 2]; 2]>,
    /// What follows the vectors, in its order, and then zeros. Any of them can be no number.
    pub numbers: [f32; MOST_NUMBERS],
}

/// The joints that were met, until the places of all bodies are known.
#[derive(Default)]
pub(crate) struct Joints {
    /// The blocks that were looked at. Both bodies can name one.
    seen: HashSet<usize>,
    /// Each with its block and the number of the body that names it.
    pub raw: Vec<(usize, usize, Raw)>,
    /// The number and the place of each body, by its block.
    pub bodies: HashMap<usize, (usize, Transform)>,
}

impl Joints {
    /// Notes a body that was read, and reads the joints that it names. One that does not read costs only itself.
    pub(crate) fn of_body(
        &mut self,
        links: &mut Links<'_>,
        number: usize,
        found: &Found,
    ) -> Result<()> {
        self.bodies.insert(found.block, (number, found.place));
        for joint in &found.joints {
            let Some(joint) = links.link(found.block, *joint)? else {
                continue;
            };
            if !self.seen.insert(joint) {
                continue;
            }
            let (kind, stream) = (links.kind(joint), links.profile().user_version2);
            let Ok(bytes) = links.look_at(joint, kind) else {
                links.leave_out(joint, Why::Joint);
                continue;
            };
            // A link of a chain takes more here than in the file.
            links.spend(joint, bytes.len().saturating_mul(4))?;
            match read(kind, bytes, stream <= OLD_STREAM) {
                Ok(Some(all)) => {
                    let all = all.into_iter().map(|raw| (joint, number, raw));
                    self.raw.extend(all);
                }
                Ok(None) => links.leave_out(joint, Why::Joint),
                Err(_) => links.leave_out(joint, Why::Damaged),
            }
        }
        Ok(())
    }

    /// Gives each body the joints that it names.
    pub(super) fn finish(self, links: &mut Links<'_>, bodies: &mut [SolidBody]) {
        for (block, owner, raw) in self.raw {
            let mut damaged = false;
            let places = raw.bodies.map(|link| {
                let body = links.link(block, link);
                damaged |= body.is_err();
                self.bodies.get(&body.ok()??)
            });
            let ends = std::array::from_fn(|end| {
                let (body, place) = places[end]?;
                let point = place.point(raw.points[end]);
                if point.iter().any(|n| !n.is_finite() || n.abs() > LARGEST) {
                    damaged = true;
                    return None;
                }
                Some(JointEnd { body: *body, point })
            });
            let axis = places.iter().zip(raw.axes.unwrap_or_default());
            let mut axis = axis.filter_map(|(place, axis)| Some(place.as_ref()?.1.direction(axis)));
            let axis = axis.next().filter(|axis| axis.iter().any(|n| *n != 0.0));
            // Half a joint would hold its body to the world.
            if damaged {
                links.leave_out(block, Why::Damaged);
                continue;
            }
            bodies[owner].joints.push(Joint {
                kind: raw.kind,
                ends,
                axis,
            });
        }
    }
}

/// The joints of a block. Nothing for a type that is not known.
fn read(kind: &[u8], bytes: &[u8], old: bool) -> Read<Option<Vec<Raw>>> {
    let mut reader = Reader::new(bytes);
    let r = &mut reader;
    let plain = JointKind::ALL
        .iter()
        .find(|one| one.block().as_bytes() == kind);
    let all = if let Some(plain) = plain {
        let bodies = bodies(r)?;
        vec![fields(r, *plain, bodies, old)?]
    } else if kind == CHAIN {
        chain(r)?
    } else if kind == GIVES_WAY {
        let bodies = bodies(r)?;
        vec![gives_way(r, bodies, old)?]
    } else if kind == BREAKS {
        let bodies = bodies(r)?;
        let number = r.u32()?;
        let one = if number == GIVES_WAY_NUMBER {
            self::bodies(r)?;
            gives_way(r, bodies, old)?
        } else {
            inner(r, number, bodies, old)?
        };
        r.take(4 + 1)?; // how much it bears, and whether it is gone afterwards
        vec![one]
    } else {
        return Ok(None);
    };
    ended(r)?;
    Ok(Some(all))
}

/// What every joint begins with (claim C39): two bodies.
fn bodies(r: &mut Reader<'_>) -> Read<[i32; 2]> {
    if r.u32()? != 2 {
        return Err(Wrong("holds another number of bodies than two"));
    }
    let bodies = [r.i32()?, r.i32()?];
    r.u32()?; // when it is worked out
    Ok(bodies)
}

fn gives_way(r: &mut Reader<'_>, bodies: [i32; 2], old: bool) -> Read<Raw> {
    let number = r.u32()?;
    let one = inner(r, number, bodies, old)?;
    r.f32()?; // how strong it is
    Ok(one)
}

/// A joint that stands in another. It names its bodies once more; those of the outer one count (claim C41).
fn inner(r: &mut Reader<'_>, number: u32, outer: [i32; 2], old: bool) -> Read<Raw> {
    let kind = JointKind::ALL.iter().find(|one| one.number() == number);
    let kind = kind.ok_or(Wrong("has a joint of an unknown kind in it"))?;
    bodies(r)?;
    fields(r, *kind, outer, old)
}

fn fields(r: &mut Reader<'_>, kind: JointKind, bodies: [i32; 2], old: bool) -> Read<Raw> {
    let layout = kind.layout(old);
    let vectors: Vec<[f32; 4]> = r.vecs(layout.vectors)?;
    let mut numbers = [0.0; MOST_NUMBERS];
    for number in &mut numbers[..layout.numbers] {
        *number = r.f32()?;
    }
    if layout.motor {
        // Claim C40: how long what drives it is, by its kind.
        let motor = match r.u8()? {
            0 => 0,
            1 => 25,
            2 => 18,
            3 => 17,
            _ => return Err(Wrong("has a motor of an unknown kind")),
        };
        r.take(motor)?;
    }
    let vector = |at: usize, unit| {
        let [x, y, z, _] = vectors[at];
        lengths([x, y, z], unit)
    };
    let both =
        |[first, second]: [usize; 2], unit| Read::Ok([vector(first, unit)?, vector(second, unit)?]);
    let turns = kind.turns(old).map(|turns| {
        [0, 1].map(|end| {
            let along = xyz(vectors[turns.along[end]]);
            let across = xyz(vectors[turns.across[end]]);
            let across = if turns.is_second {
                cross(across, along)
            } else {
                across
            };
            [along, across]
        })
    });
    Ok(Raw {
        kind,
        bodies,
        points: both(layout.points, UNITS)?,
        axes: layout.axes.map(|axes| both(axes, 1.0)).transpose()?,
        turns,
        numbers,
    })
}

const fn xyz([x, y, z, _]: [f32; 4]) -> [f32; 3] {
    [x, y, z]
}

pub(crate) fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A chain (claim C42): two points for each link, and one body more than links.
fn chain(r: &mut Reader<'_>) -> Read<Vec<Raw>> {
    let points = r.count32("points of a chain", 16)?;
    let points: Vec<[f32; 4]> = r.vecs(points)?;
    for _ in 0..4 {
        number(r.f32()?)?;
    }
    let count = r.count32("bodies of a chain", 4)?;
    let chained = r.i32s(count)?;
    bodies(r)?;
    if points.len() != 2 * count.saturating_sub(1) {
        return Err(Wrong("is a chain with more or fewer points than links"));
    }
    let point = |[x, y, z, _]: [f32; 4]| lengths([x, y, z], UNITS);
    let (pairs, _) = points.as_chunks::<2>();
    let links = pairs.iter().zip(chained.windows(2));
    let links = links.map(|(points, bodies)| {
        Ok(Raw {
            kind: JointKind::Ball,
            bodies: [bodies[0], bodies[1]],
            points: [point(points[0])?, point(points[1])?],
            axes: None,
            turns: None,
            numbers: [0.0; MOST_NUMBERS],
        })
    });
    links.collect()
}
