// SPDX-License-Identifier: GPL-3.0-only

//! [`step_body`]: where a body is one tick later.

mod near;

use std::sync::Arc;

use parry3d::bounding_volume::Aabb;
use parry3d::math::Vector;

use crate::motion::Motion;
use crate::rules::Rules;
use crate::solids::{Piece, Solids};
use near::{CLOSE, Gap, Hit, Near, SKIN, Touch};

/// How often a way is bent by what is met on it in one tick. What is left of it after that is not gone.
const TURNS: usize = 6;
/// How often a body is pushed out of what it is in, in one tick.
const PUSHES: usize = 8;
/// A push further than this ends the tick, because what is around the new place is not known yet.
const FAR_PUSH: f32 = 1.0;
/// How far upwards the way from a thing to a body has to point so that the thing holds it. A body that comes up a stair
/// first touches the edge of a step far out on its round lower half, so this is little.
const HOLDS: f32 = 1.0 / 32.0;
/// The same for a body that falls: it is not caught by an edge that it only brushes.
const CATCHES: f32 = 0.5;

/// Two directions whose product is more than this are parts of one slope: about 6 degrees.
const SAME: f32 = 0.995;

/// A thing above a floor is even with it when the two differ by less than this: about 6 degrees.
const EVEN: f32 = 0.1;

/// What a body wants in one tick.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wish {
    /// Where it wants to go over the ground, along the X and the Y of the world. A length of 1 is full speed, and more is
    /// no faster.
    pub walk: [f32; 2],
    /// Whether it wants to jump now. That does something only while it stands.
    pub jump: bool,
}

/// A body: where the middle of its feet is, in the world, and how it moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    /// X, Y and Z, with the axes and the unit of a plugin file.
    pub at: [f32; 3],
    /// How it moves.
    pub motion: Motion,
}

/// Where a body stands, and which way what holds it faces.
#[derive(Debug, Clone, Copy)]
struct Stand {
    at: Vector,
    floor: Vector,
}

/// Where a body is one tick of `seconds` later, and how it moves then.
///
/// It is a pure function: the same body, wish, rules and solids give the same bits, on every system and however often it is
/// asked. So a guest of a session can call it again for every wish that the host has not answered yet. `solids` are those
/// of the cell in which the body is and of the cells around it, as
/// [`SolidsCache::around`](crate::SolidsCache::around) gives them.
///
/// The README tells how it works and where its limits are.
#[must_use]
pub fn step_body(
    body: Body,
    wish: Wish,
    rules: &Rules,
    seconds: f32,
    solids: &[Arc<Solids>],
) -> Body {
    let go = way(wish.walk) * (rules.speed * seconds);
    let speed = possible(body.motion.speed, rules.fastest);
    let near = near(body.at, speed, go.length(), rules, seconds, solids);
    let mover = Mover {
        go,
        seconds,
        flat: rules.flat(),
        near,
    };
    let start = mover.out_of_things();
    let (end, motion) = if start.length() > FAR_PUSH {
        (start, Motion::default())
    } else {
        let stand = body.motion.on_ground.then(|| mover.settle(start)).flatten();
        match stand {
            Some(stand) if !wish.jump => mover.walk(stand),
            Some(stand) => {
                let up = Vector::Z * rules.jump_speed();
                mover.fly(stand.at, go / seconds + up)
            }
            None => mover.fly(start, speed),
        }
    };
    let at = [0, 1, 2].map(|axis| plain(body.at[axis] + end[axis]));
    let body = Body { at, motion };
    if motion.speed[2] <= -rules.fastest {
        on_land(body, rules, solids)
    } else {
        body
    }
}

/// The way of a wish, with a length of 1 at most. One that is no number is none.
fn way([x, y]: [f32; 2]) -> Vector {
    let way = Vector::new(x, y, 0.0);
    if way.is_finite() {
        way.clamp_length_max(1.0)
    } else {
        Vector::ZERO
    }
}

/// The speed of a body, no faster than it can be: over the ground, and up or down. So who falls as fast as he can does that
/// also while he goes on. One that is no number is none.
fn possible(speed: [f32; 3], fastest: f32) -> Vector {
    let speed = Vector::from_array(speed);
    if !speed.is_finite() {
        return Vector::ZERO;
    }
    let speed = speed.clamp(Vector::splat(-fastest), Vector::splat(fastest));
    let over_ground = speed.with_z(0.0).clamp_length_max(fastest);
    over_ground.with_z(speed.z)
}

/// Without the sign of a zero.
fn plain(number: f32) -> f32 {
    if number == 0.0 { 0.0 } else { number }
}

/// A body that falls as fast as it can and is under the land was put there. The land takes it up.
fn on_land(body: Body, rules: &Rules, solids: &[Arc<Solids>]) -> Body {
    let land = solids
        .iter()
        .find_map(|solids| solids.ground_below(body.at));
    match land {
        Some(land) if land > body.at[2] + rules.height => Body {
            at: [body.at[0], body.at[1], land + SKIN],
            motion: Motion::default(),
        },
        _ => body,
    }
}

/// Every piece that a body can meet in this tick.
fn near<'a>(
    eye: [f32; 3],
    speed: Vector,
    go: f32,
    rules: &'a Rules,
    seconds: f32,
    solids: &[Arc<Solids>],
) -> Near<'a> {
    let [x, y, z] = (speed.abs() * seconds).to_array();
    let side = rules.radius + go + x + y + 2.0 * FAR_PUSH;
    let most = z + (rules.pull * seconds + rules.jump_speed()) * seconds;
    let up = most + rules.step + 2.0 * FAR_PUSH;
    let around = Aabb::new(
        Vector::new(-side, -side, -up),
        Vector::new(side, side, up + rules.height),
    );
    let mut pieces = Vec::new();
    for solids in solids {
        solids.near(eye, &around, &mut pieces);
    }
    let pieces = pieces.into_iter().map(|piece| (piece, piece.bounds()));
    Near {
        rules,
        pieces: pieces.collect(),
    }
}

struct Mover<'a> {
    near: Near<'a>,
    /// The way that is wished in this tick.
    go: Vector,
    seconds: f32,
    /// [`Rules::flat`].
    flat: f32,
}

impl Mover<'_> {
    /// Where the body is after everything in it has pushed it out, the deepest thing first. When there is no place without
    /// anything in it, it is the best one that was found, which can be where it was.
    fn out_of_things(&self) -> Vector {
        let mut at = Vector::ZERO;
        let (mut best, mut depth) = (at, f32::MAX);
        for _ in 0..=PUSHES {
            let pushes = self.near.touching(at, self.near.rules.radius + SKIN / 2.0);
            let pushes = pushes.map(|(piece, gap)| match gap {
                Gap::At(touch) => (
                    self.near.rules.radius - touch.distance,
                    touch.out * (self.near.kept() - touch.distance),
                ),
                Gap::Far | Gap::Inside => {
                    let out = self.way_out(at, piece);
                    (out.length(), out)
                }
            });
            let Some((deepest, push)) = pushes.max_by(|one, other| one.0.total_cmp(&other.0))
            else {
                return at;
            };
            if deepest < depth {
                (best, depth) = (at, deepest);
            }
            at += push;
        }
        best
    }

    /// The shortest way out of a piece in which the middle of the body is: over the side to which it is nearest. Ground
    /// pushes straight up, so that nobody comes out of a hill beside it.
    fn way_out(&self, at: Vector, piece: &Piece) -> Vector {
        let line = self.near.line(at);
        let ways = piece.sides().map(|side| {
            let deepest = piece.behind(side, line.a).max(piece.behind(side, line.b));
            (deepest + self.near.kept(), side)
        });
        let nearest = ways
            .into_iter()
            .min_by(|one, other| one.0.total_cmp(&other.0));
        let (way, side) = nearest.expect("a piece has sides");
        match piece {
            Piece::Ground(_) => Vector::Z * (way / side.z),
            Piece::Block(..) => side * way,
        }
    }

    /// Which way the thing faces that holds a body here, when one does: what is flat enough to stand on, by its side or by
    /// the round lower half of the body on it. `least` says how far upwards the way from it to the body points at least.
    fn floor(&self, at: Vector, least: f32) -> Option<Vector> {
        let touching = self.near.touching(at, self.near.kept() + 2.0 * CLOSE);
        let floors = touching.filter_map(|(piece, gap)| {
            let Gap::At(touch) = gap else { return None };
            let faces = self.near.faces(piece, &touch);
            let edge = || (faces.z >= least).then(|| side(piece, &touch));
            let floor = Some(faces).filter(|faces| faces.z >= self.flat);
            floor.or_else(edge).filter(|floor| floor.z >= self.flat)
        });
        floors.max_by(|one, other| one.z.total_cmp(&other.z))
    }

    /// Which way the ground under a body goes: that of a [`Mover::floor`], or of the bottom between things that are all too
    /// steep. The way down between those has to be flat enough too. Where there is none the body cannot leave, and the
    /// ground is level.
    fn ground(&self, at: Vector, least: f32) -> Option<Vector> {
        self.floor(at, least).or_else(|| {
            let touching = self.near.touching(at, self.near.kept() + 2.0 * CLOSE);
            let mut walls: Vec<_> = touching
                .filter_map(|(piece, gap)| match gap {
                    Gap::At(touch) => Some(self.near.faces(piece, &touch)),
                    Gap::Far | Gap::Inside => None,
                })
                .collect();
            // Of two that face nearly the same way the steeper one counts. They are parts of one slope.
            walls.sort_by(|one, other| one.z.total_cmp(&other.z));
            let mut between = Walls::default();
            for wall in walls {
                if between.walls.iter().all(|other| other.dot(wall) < SAME) {
                    between.walls.push(wall);
                }
            }
            if between.walls.is_empty() {
                return None;
            }
            let down = between.go_along(-Vector::Z).normalize_or_zero();
            let ground = (Vector::Z - down * down.z).normalize_or_zero();
            Some(ground).filter(|ground| ground.z >= self.flat)
        })
    }

    /// Where a body stands that stood before: here, or up to one step lower.
    fn settle(&self, mut at: Vector) -> Option<Stand> {
        let mut left = Vector::Z * -self.near.rules.step;
        let mut walls = Walls::default();
        for _ in 0..TURNS {
            if let Some(floor) = self.ground(at, HOLDS) {
                return Some(Stand { at, floor });
            }
            let hit = self.near.first(at, left)?;
            let share = hit.gone / left.length();
            at += left * share;
            let wall = walls.met(&hit);
            left = walls.along(wall, left * (1.0 - share));
        }
        None
    }

    /// One tick of a body that stands.
    fn walk(&self, stand: Stand) -> (Vector, Motion) {
        if self.go == Vector::ZERO {
            let speed = [0.0; 3];
            let on_ground = true;
            return (stand.at, Motion { speed, on_ground });
        }
        let straight = self.over_ground(stand, self.go);
        let end = self
            .over_step(stand, straight)
            .or_else(|| self.settle(straight));
        let at = end.map_or(straight, |stand| stand.at);
        let moved = (at - stand.at) / self.seconds;
        let floor = end.map_or(Vector::Z, |stand| stand.floor);
        let up = lifted(moved.with_z(0.0), floor).z;
        let motion = Motion {
            speed: [moved.x, moved.y, up].map(plain),
            on_ground: end.is_some(),
        };
        (at, motion)
    }

    /// How far a body comes over the ground. The way is the one seen from above, and the ground lifts it. What is flat
    /// enough lifts it anew, and everything else is a wall, along which it goes on.
    fn over_ground(&self, stand: Stand, way: Vector) -> Vector {
        let Stand { mut at, mut floor } = stand;
        let mut left = way;
        let mut walls = Walls::default();
        for _ in 0..TURNS {
            let ahead = lifted(left, floor);
            let Some(hit) = self.near.first(at, ahead) else {
                return at + ahead;
            };
            let share = hit.gone / ahead.length();
            at += ahead * share;
            left *= 1.0 - share;
            let out = walls.met(&hit);
            if out.z >= self.flat {
                floor = out;
                continue;
            }
            // The floor lifts every way, so what stops one is not where the wall faces as seen from above: it is the
            // crease between the two. Nothing goes along a ceiling that is even with the floor.
            let wall = out - floor * (out.z / floor.z);
            if wall.length() < EVEN {
                return at;
            }
            let wall = wall.with_z(0.0).normalize();
            left = walls.along(wall, left);
            if left == Vector::ZERO {
                return at;
            }
        }
        at
    }

    /// Where a body comes that lifts its feet: up one step, on, and down again. It has to come further than it did
    /// `straight` on, and to stand there on something that is no higher than a step.
    fn over_step(&self, stand: Stand, straight: Vector) -> Option<Stand> {
        let far = |at: Vector| (at - stand.at).dot(self.go) / self.go.length();
        if far(straight) >= self.go.length() - CLOSE {
            return None;
        }
        let step = self.near.rules.step;
        let up = Vector::Z
            * self
                .near
                .first(stand.at, Vector::Z * step)
                .map_or(step, |hit| hit.gone);
        let floor = Vector::Z;
        let over = self.over_ground(
            Stand {
                at: stand.at + up,
                floor,
            },
            self.go,
        );
        if far(over) <= far(straight) + CLOSE {
            return None;
        }
        let hit = self.near.first(over, -up)?;
        let at = over - Vector::Z * hit.gone;
        let floor = self.ground(at, HOLDS)?;
        let is_a_step = hit.touch.on.z <= stand.at.z + step + SKIN;
        is_a_step.then_some(Stand { at, floor })
    }

    /// One tick of a body that nothing holds.
    fn fly(&self, start: Vector, mut speed: Vector) -> (Vector, Motion) {
        let rules = self.near.rules;
        speed.z = (speed.z - rules.pull * self.seconds).max(-rules.fastest);
        if self.go != Vector::ZERO {
            let change = self.go / self.seconds - speed.with_z(0.0);
            speed += change.clamp_length_max(rules.steering * self.seconds);
        }
        let falls = speed.z <= 0.0;
        let mut at = start;
        let mut left = speed * self.seconds;
        let mut walls = Walls::default();
        for _ in 0..TURNS {
            let Some(hit) = self.near.first(at, left) else {
                at += left;
                break;
            };
            let share = hit.gone / left.length();
            at += left * share;
            let wall = walls.met(&hit);
            walls.walls.push(wall);
            left = walls.in_the_air(left * (1.0 - share), self.flat);
            if falls && self.ground(at, CATCHES).is_some() {
                let speed = ((at - start) / self.seconds).with_z(0.0);
                return (
                    at,
                    Motion {
                        speed: speed.to_array().map(plain),
                        on_ground: true,
                    },
                );
            }
            speed = walls.in_the_air(speed, self.flat);
            if left == Vector::ZERO {
                break;
            }
        }
        (
            at,
            Motion {
                speed: speed.to_array().map(plain),
                on_ground: false,
            },
        )
    }
}

/// A way over the map, so that it stays on a floor that faces there.
fn lifted(way: Vector, floor: Vector) -> Vector {
    way.with_z(-(floor.x * way.x + floor.y * way.y) / floor.z)
}

/// The side of a piece that a point is on. On an edge it is the one that faces upwards most.
fn side(piece: &Piece, touch: &Touch) -> Vector {
    let sides = piece.sides().into_iter();
    let has_it = sides.filter(|side| piece.behind(*side, touch.on) <= CLOSE);
    let highest = has_it.max_by(|one, other| one.z.total_cmp(&other.z));
    highest.unwrap_or(touch.out)
}

/// The walls that a body met on one way.
#[derive(Default)]
struct Walls {
    walls: Vec<Vector>,
    met: Vec<Vector>,
}

impl Walls {
    /// Which way the thing faces that the body meets now.
    ///
    /// It is the side that is touched. Who goes along a side and meets it still touches an edge that stands out from it,
    /// such as the upper one of a wall that leans over. Then the way out from there counts, or he would hang on it.
    fn met(&mut self, hit: &Hit) -> Vector {
        if self.met.contains(&hit.faces) {
            return hit.touch.out;
        }
        self.met.push(hit.faces);
        hit.faces
    }

    /// Adds a wall and gives the part of a way that goes into none of them: along one, along the edge between two, or
    /// nothing.
    fn along(&mut self, wall: Vector, way: Vector) -> Vector {
        self.walls.push(wall);
        self.go_along(way)
    }

    /// The part of a way through the air that goes into none of them.
    ///
    /// What is too steep to stand on lifts nobody. Otherwise the way over the ground would turn into height, and one jump
    /// would lead up a mountain. Where it would lift a body it stops him as an upright wall does, and he can slide down.
    fn in_the_air(&self, way: Vector, flat: f32) -> Vector {
        let along = self.go_along(way);
        let is_steep = self.walls.iter().all(|wall| wall.z < flat);
        if !is_steep || along.z <= way.z.max(0.0) {
            return along;
        }
        let upright = |wall: &Vector| wall.with_z(wall.z.min(0.0)).normalize();
        let upright = Self {
            walls: self.walls.iter().map(upright).collect(),
            met: Vec::new(),
        };
        self.go_along(upright.go_along(way))
    }

    fn go_along(&self, way: Vector) -> Vector {
        // What is left of a way that goes nearly straight into a corner is no way.
        const LITTLE: f32 = 1.0 / 1024.0;
        let least = way.length() * LITTLE;
        let is_free = |way: &Vector| {
            let length = way.length();
            length > least
                && self
                    .walls
                    .iter()
                    .all(|wall| wall.dot(*way) >= -length * LITTLE / 4.0)
        };
        let one = self
            .walls
            .iter()
            .map(|wall| way - *wall * way.dot(*wall).min(0.0));
        let pairs = (1..self.walls.len()).flat_map(|other| (0..other).map(move |one| (one, other)));
        let edges = pairs.map(|(one, other)| {
            let edge = self.walls[one].cross(self.walls[other]).normalize_or_zero();
            edge * way.dot(edge)
        });
        one.chain(edges).find(is_free).unwrap_or(Vector::ZERO)
    }
}

#[cfg(test)]
mod tests;
