// SPDX-License-Identifier: GPL-3.0-only

//! What moves a particle: the modifiers of a system that change its speed or its place, one after the other in each step.
//!
//! What a modifier has is `[documented]` in `specs/nif/particles.md`. How it moves a particle is said by no page. So every
//! function here that says it is a `[hypothesis]`, and the only place that does.

use nvdata_nif::model::Transform;
use nvdata_nif::particles::{
    Collider, ColliderShape, Decay, Driven, Field, Force, Modifier, ModifierKind, Symmetry, System,
};

use crate::chance::{For, Key};
use crate::clock::{Number, Switched};
use crate::maths::{
    Turn, Vector, add, cross, direction, dot, exponential, length, less, narrow, power, times,
    turned,
};

/// The time for which the numbers of the files that count for a step stand, in seconds. `[hypothesis]`: the share of a drag is
/// what goes in one picture of the tool that made the file, of which there are 30 in a second.
pub const TICK: f32 = 1.0 / 30.0;

/// Where a particle is and where it goes, in the space of the model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub place: Vector,
    /// In units for each second.
    pub speed: Vector,
}

/// One modifier that moves particles.
#[derive(Debug, Clone, PartialEq)]
pub struct Acting {
    is_on: Switched,
    /// The object that it counts from, in the space of the model.
    from: Vector,
    does: Act,
}

#[derive(Debug, Clone, PartialEq)]
enum Act {
    Gravity {
        axis: Axis,
        is_ball: bool,
        strength: Number,
        decay: f32,
        shakes: f32,
    },
    Drag {
        axis: Vector,
        /// How much of the speed stays in a step.
        keeps: f32,
        range: Option<f32>,
        end: Option<f32>,
    },
    Bomb {
        axis: Vector,
        speed: f32,
        decay: f32,
        rule: Decay,
        symmetry: Symmetry,
    },
    Field {
        magnitude: Number,
        attenuation: Number,
        end: Option<Number>,
        field: Pushes,
    },
    Colliders(Vec<Wall>),
    Position,
}

/// A direction in the space of the model, or in that of the world.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Axis {
    direction: Vector,
    in_world: bool,
}

/// What only one type of field has.
#[derive(Debug, Clone, PartialEq)]
enum Pushes {
    Vortex(Vector),
    Gravity(Vector),
    Drag(Option<Vector>),
    Turbulence(f32),
    Air { along: Vector, friction: Number },
    Radial,
}

/// Something that particles bump into.
#[derive(Debug, Clone, PartialEq)]
struct Wall {
    middle: Vector,
    shape: WallShape,
    bounce: f32,
    dies: bool,
    spawner: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum WallShape {
    /// The normal, and the two sides with half of their lengths.
    Plane(Vector, [(Vector, f32); 2]),
    Ball(f32),
}

/// What happens to a particle that bumped into something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bump {
    pub dies: bool,
    /// The modifier that makes new ones from it.
    pub spawner: Option<usize>,
}

/// One step of one particle.
#[derive(Debug, Clone, Copy)]
pub struct Moment<'a> {
    pub key: Key,
    /// Which step of its life.
    pub number: u32,
    /// The age of the system at its beginning, in seconds.
    pub seconds: f64,
    /// How long it is, in seconds.
    pub step: f32,
    /// From the directions of the world to those of the model.
    pub from_world: &'a Turn,
}

/// How a pull and a bomb get weaker with the distance.
fn weaker(decay: f32, away: f32) -> f32 {
    if decay == 0.0 {
        return 1.0;
    }
    narrow(exponential(-f64::from(decay) * f64::from(away)))
}

/// How a field gets weaker with the distance.
fn faded(attenuation: f32, away: f32) -> f32 {
    power(away.max(1.0), -attenuation)
}

/// How much of a drag is there so far away: all of it up to the first distance, and nothing from the second one on.
fn reaches(range: Option<f32>, end: Option<f32>, away: f32) -> f32 {
    match (range, end) {
        (_, Some(end)) if away >= end => 0.0,
        (Some(range), Some(end)) if away > range => (end - away) / (end - range),
        _ => 1.0,
    }
}

fn unit(v: Vector) -> Vector {
    direction(v).unwrap_or([0.0; 3])
}

fn number_of<T: Copy, const N: usize>(all: &[T; N], number: u32) -> Option<T> {
    all.get(usize::try_from(number).ok()?).copied()
}

impl Acting {
    /// What a modifier of a system does in steps of this length. Nothing for one that does not move particles.
    pub fn of(
        modifier: &Modifier,
        system: &System,
        places: &[Transform],
        step: f32,
    ) -> Option<Self> {
        let own = system.object;
        let name = &modifier.name;
        let driven = |number, rest| Number::of(system, name, number, rest);
        let (object, does) = match &modifier.kind {
            ModifierKind::Gravity {
                object,
                axis,
                decay,
                strength,
                force,
                turbulence,
                turbulence_scale,
                in_world,
            } => {
                let place = &places[object.unwrap_or(own)];
                let axis = Axis {
                    direction: unit(if *in_world {
                        *axis
                    } else {
                        place.direction(*axis)
                    }),
                    in_world: *in_world,
                };
                let act = Act::Gravity {
                    axis,
                    is_ball: number_of(&Force::ALL, *force) == Some(Force::Ball),
                    strength: driven(Driven::GravityStrength, *strength),
                    decay: *decay,
                    shakes: turbulence * turbulence_scale,
                };
                (*object, act)
            }
            ModifierKind::Drag {
                object,
                axis,
                share,
                range,
                end,
            } => {
                let axis = places[object.unwrap_or(own)].direction(*axis);
                let keeps = power((1.0 - share).clamp(0.0, 1.0), step / TICK);
                let (range, end) = (*range, *end);
                let act = Act::Drag {
                    axis: unit(axis),
                    keeps,
                    range,
                    end,
                };
                (*object, act)
            }
            ModifierKind::Bomb {
                object,
                axis,
                decay,
                speed,
                rule,
                symmetry,
            } => {
                let act = Act::Bomb {
                    axis: unit(places[object.unwrap_or(own)].direction(*axis)),
                    speed: *speed,
                    decay: *decay,
                    rule: number_of(&Decay::ALL, *rule).unwrap_or(Decay::None),
                    symmetry: number_of(&Symmetry::ALL, *symmetry).unwrap_or(Symmetry::Ball),
                };
                (*object, act)
            }
            ModifierKind::Field { object, .. } => {
                let place = &places[object.unwrap_or(own)];
                (*object, field_of(modifier, system, place)?)
            }
            ModifierKind::Colliders { colliders } => {
                let walls = colliders.iter().map(|one| Wall::of(one, own, places));
                (None, Act::Colliders(walls.collect()))
            }
            ModifierKind::Position => (None, Act::Position),
            _ => return None,
        };
        Some(Self {
            is_on: Switched::modifier(system, name, modifier.active),
            from: places[object.unwrap_or(own)].translation,
            does,
        })
    }

    /// Does its part of a step.
    pub fn act(&self, motion: &mut Motion, moment: &Moment<'_>) -> Option<Bump> {
        if !self.is_on.is_on(moment.seconds) {
            return None;
        }
        let Moment { step, .. } = *moment;
        let away = less(motion.place, self.from);
        let mut push = |by: Vector| motion.speed = add(motion.speed, times(by, step));
        match &self.does {
            Act::Gravity {
                axis,
                is_ball,
                strength,
                decay,
                shakes,
            } => {
                let direction = if *is_ball {
                    unit(times(away, -1.0))
                } else if axis.in_world {
                    turned(moment.from_world, axis.direction)
                } else {
                    axis.direction
                };
                let distance = if *is_ball {
                    length(away)
                } else {
                    dot(away, direction).abs()
                };
                let pull = strength.at(moment.seconds) * weaker(*decay, distance);
                push(times(direction, pull));
                if *shakes != 0.0 {
                    let key = moment.key.with(u64::from(moment.number));
                    push(times(key.any_way([For::Shake, For::ShakeAround]), *shakes));
                }
            }
            Act::Drag {
                axis,
                keeps,
                range,
                end,
            } => {
                let keeps = 1.0 + (keeps - 1.0) * reaches(*range, *end, length(away));
                let along = dot(motion.speed, *axis);
                motion.speed = add(motion.speed, times(*axis, along * (keeps - 1.0)));
            }
            Act::Bomb {
                axis,
                speed,
                decay,
                rule,
                symmetry,
            } => {
                let along = times(*axis, dot(away, *axis));
                let from = match symmetry {
                    Symmetry::Ball => away,
                    Symmetry::Cylinder => less(away, along),
                    Symmetry::Plane => along,
                };
                let distance = length(from);
                let share = match rule {
                    Decay::None => 1.0,
                    Decay::Linear => (1.0 - decay * distance).max(0.0),
                    Decay::Exponential => weaker(*decay, distance),
                };
                push(times(unit(from), speed * share));
            }
            Act::Field {
                magnitude,
                attenuation,
                end,
                field,
            } => {
                let distance = length(away);
                let end = end.as_ref().map(|end| end.at(moment.seconds));
                if end.is_none_or(|end| distance <= end) {
                    let strength = magnitude.at(moment.seconds)
                        * faded(attenuation.at(moment.seconds), distance);
                    motion.speed = field.push(motion.speed, away, strength, moment);
                }
            }
            Act::Colliders(walls) => {
                return walls.iter().find_map(|wall| wall.stop(motion, step));
            }
            Act::Position => motion.place = add(motion.place, times(motion.speed, step)),
        }
        None
    }
}

/// A field, with the place of the object that it counts from.
fn field_of(modifier: &Modifier, system: &System, place: &Transform) -> Option<Act> {
    let ModifierKind::Field {
        magnitude,
        attenuation,
        ends,
        end,
        field,
        ..
    } = &modifier.kind
    else {
        return None;
    };
    let driven = |number, rest| Number::of(system, &modifier.name, number, rest);
    let along = |v: Vector| unit(place.direction(v));
    let field = match *field {
        Field::Vortex { direction } => Pushes::Vortex(along(direction)),
        Field::Gravity { direction } => Pushes::Gravity(along(direction)),
        Field::Drag { one_way, direction } => Pushes::Drag(one_way.then(|| along(direction))),
        Field::Turbulence { frequency } => Pushes::Turbulence(frequency),
        Field::Air {
            direction,
            friction,
            ..
        } => Pushes::Air {
            along: along(direction),
            friction: driven(Driven::AirFriction, friction),
        },
        Field::Radial { .. } => Pushes::Radial,
    };
    let end = end.filter(|_| *ends);
    Some(Act::Field {
        magnitude: driven(Driven::FieldMagnitude, *magnitude),
        attenuation: driven(Driven::FieldAttenuation, *attenuation),
        end: end.map(|end| driven(Driven::FieldEnd, end)),
        field,
    })
}

impl Pushes {
    /// The speed after a step in this field.
    fn push(&self, speed: Vector, away: Vector, strength: f32, moment: &Moment<'_>) -> Vector {
        let step = moment.step;
        let by = |direction: Vector| add(speed, times(direction, strength * step));
        // A brake stops a particle and never turns it round.
        let braked = |other: Vector, by: f32| add(speed, times(other, by.clamp(0.0, 1.0)));
        match self {
            Self::Vortex(axis) => by(unit(cross(*axis, away))),
            Self::Gravity(direction) => by(*direction),
            Self::Radial => by(unit(times(away, -1.0))),
            Self::Drag(None) => braked(times(speed, -1.0), strength * step),
            Self::Drag(Some(axis)) => braked(times(*axis, -dot(speed, *axis)), strength * step),
            Self::Turbulence(frequency) => {
                let time = (moment.seconds * f64::from(frequency.max(0.0))).floor();
                let key = moment.key.with(time.to_bits());
                by(key.any_way([For::Shake, For::ShakeAround]))
            }
            Self::Air { along, friction } => {
                let air = times(*along, strength);
                let share = friction.at(moment.seconds) * step / TICK;
                braked(less(air, speed), share)
            }
        }
    }
}

impl Wall {
    fn of(collider: &Collider, own: usize, places: &[Transform]) -> Self {
        let place = &places[collider.object.unwrap_or(own)];
        let shape = match collider.shape {
            ColliderShape::Plane {
                width,
                height,
                across,
                along,
            } => {
                let [across, along] = [across, along].map(|side| unit(place.direction(side)));
                let half = |side: f32| side * place.scale * 0.5;
                let sides = [(across, half(width)), (along, half(height))];
                WallShape::Plane(unit(cross(across, along)), sides)
            }
            ColliderShape::Ball { radius } => WallShape::Ball(radius * place.scale),
        };
        Self {
            middle: place.translation,
            shape,
            bounce: collider.bounce,
            dies: collider.dies,
            spawner: collider.spawner.filter(|_| collider.spawns),
        }
    }

    /// Turns a particle round that would go through it in this step.
    fn stop(&self, motion: &mut Motion, step: f32) -> Option<Bump> {
        let before = less(motion.place, self.middle);
        let after = add(before, times(motion.speed, step));
        let normal = match &self.shape {
            WallShape::Plane(normal, sides) => {
                let [from, to] = [before, after].map(|place| dot(place, *normal));
                let goes_through = (from > 0.0) != (to > 0.0);
                let is_beside = |(side, half): &(Vector, f32)| dot(after, *side).abs() > *half;
                if !goes_through || sides.iter().any(is_beside) {
                    return None;
                }
                *normal
            }
            WallShape::Ball(radius) => {
                let normal = direction(before)?;
                if length(after) >= *radius || dot(motion.speed, normal) >= 0.0 {
                    return None;
                }
                normal
            }
        };
        let into = dot(motion.speed, normal);
        let back = add(motion.speed, times(normal, -2.0 * into));
        motion.speed = times(back, self.bounce);
        Some(Bump {
            dies: self.dies,
            spawner: self.spawner,
        })
    }
}
