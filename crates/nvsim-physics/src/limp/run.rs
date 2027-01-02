// SPDX-License-Identifier: GPL-3.0-only

//! [`Fall`]: the system that moves every limp body.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, SimSystem, SystemId};
use parry3d::math::{Rotation, Vector};

use super::fallen::{Fallen, Stands};
use super::limbs::Limbs;
use super::posture::On;
use super::{fall_on, step};
use crate::PhysicsEvent;
use crate::around::{Around, Move};
use crate::cache::SolidsCache;
use crate::cell::CellKey;
use crate::events::{fell, rests, stays};
use crate::rules::Rules;
use crate::stores::fallen::FALLEN;

/// Every so many ticks a body that lies still is asked whether anything still holds it.
const LOOKS: u64 = 60;

/// Somebody who falls or lies, as the other domains know them.
#[derive(Debug, Clone)]
pub struct Limp {
    /// What their place counts in, as for [`Moving`](crate::Moving).
    pub space: FormId,
    /// Whether the space is a room without a grid.
    pub room: bool,
    /// Where they stand. It counts only in the tick in which they begin to fall.
    pub stands: Stands,
    /// What their body consists of. Nothing when nothing can move it, or when nobody can read its skeleton: then it stays as it
    /// is.
    pub limbs: Option<Arc<Limbs>>,
    /// What they sit or lie on, when they do not stand. It counts only in the tick in which they begin to fall.
    pub on: Option<On>,
}

/// Moves every body that has fallen, until it lies still.
#[derive(Debug)]
pub struct Fall<A> {
    around: A,
    rules: Rules,
    cache: Arc<SolidsCache>,
}

impl<A> Fall<A> {
    /// Its name. It runs after [`Move`], which leaves out who has fallen.
    pub const ID: SystemId = SystemId("physics.fall");

    /// The system with these answers and rules, and with the solids that [`Move`] uses.
    pub const fn new(around: A, rules: Rules, cache: Arc<SolidsCache>) -> Self {
        Self {
            around,
            rules,
            cache,
        }
    }
}

impl<E: From<PhysicsEvent>, A: Around<E>> SimSystem<E> for Fall<A> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        self.around
            .access(Access::new().writes(FALLEN).after(Move::<A>::ID))
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let looks = |id: FormId| (change.tick().0.wrapping_add(id.as_u64())).is_multiple_of(LOOKS);
        let bodies: Vec<_> = change
            .read(FALLEN)
            .iter()
            .filter(|(id, fallen)| {
                let is_there = !fallen.parts.is_empty() && !fallen.is_lost();
                !fallen.rests || fallen.begins.is_some() || (is_there && looks(*id))
            })
            .map(|(id, fallen)| (id, fallen.clone()))
            .collect();
        if bodies.is_empty() {
            return;
        }
        let seconds = self.around.seconds(change);
        if !(seconds > 0.0 && seconds <= 1.0) {
            return;
        }
        let mut around = BTreeMap::new();
        let mut done = Vec::new();
        let mut said: Vec<PhysicsEvent> = Vec::new();
        for (id, was) in bodies {
            let Some(limp) = self.around.limp(change, id) else {
                continue;
            };
            let mut fallen = was.clone();
            let Some(limbs) = &limp.limbs else {
                // Nothing is known that could fall, so this is done once and costs nothing from then on.
                fallen.begins = None;
                fallen.rests = true;
                if !was.rests {
                    said.push(stays::Event { body: id }.into());
                }
                done.push((id, fallen, None));
                continue;
            };
            let is_new = fallen.begins.is_some() && fallen.parts.is_empty();
            if is_new {
                let posture = limp.on.as_ref().and_then(|on| on.posture.as_deref());
                fallen.begin_in(limbs, &limp.stands, posture);
                fallen.off = limp.on.as_ref().map(|on| on.thing);
            }
            let Some(cell) = CellKey::at(limp.space, limp.room, fallen.origin) else {
                continue;
            };
            let solids = around.entry(cell).or_insert_with(|| {
                self.cache
                    .around(cell, |cell| self.around.contents(change, cell))
            });
            if is_new {
                fallen.finds_room(limbs, &limp.stands, solids);
                let hit = fallen.begins.unwrap_or_default().hit;
                said.push(fell::Event { body: id, hit }.into());
            }
            if fallen.rests && fallen.begins.is_none() {
                if step::is_held(&fallen, limbs, &self.rules, solids) {
                    continue;
                }
                fallen.wake();
            }
            fall_on(&mut fallen, limbs, &self.rules, seconds, solids);
            if fallen.rests && !was.rests {
                said.push(rests::Event { body: id }.into());
            }
            if fallen != was {
                let place = place(&fallen, limbs);
                done.push((id, fallen, place));
            }
        }
        for (id, fallen, place) in done {
            change.write(FALLEN).insert(id, fallen);
            if let Some(place) = place {
                self.around.moved(change, id, place);
            }
        }
        for event in said {
            change.emit(event.into());
        }
        self.cache.end_tick();
    }
}

/// Where the person is now, for everybody who asks: under the first part, as low as the lowest one.
fn place(fallen: &Fallen, limbs: &Limbs) -> Option<[f32; 3]> {
    let first = fallen.parts.first()?;
    let low = fallen
        .parts
        .iter()
        .zip(&limbs.parts)
        .flat_map(|(part, limb)| {
            let turn = Rotation::from_array(part.turn);
            let at = Vector::from_array(part.at);
            limb.balls
                .iter()
                .map(move |ball| (at + turn * ball.at).z - ball.radius)
        });
    let low = low.fold(f32::MAX, f32::min);
    let [x, y, z] = fallen.origin;
    Some([x + first.at[0], y + first.at[1], z + low])
}

#[cfg(test)]
mod tests {
    use parry3d::math::{Matrix, Pose};

    use super::super::fallen::Part;
    use super::super::limbs::{Ball, Limb};
    use super::*;

    /// A part with this one ball, at rest where it stands.
    fn limb(ball: Ball) -> Limb {
        Limb {
            bone: String::new(),
            rest: Pose::IDENTITY,
            middle: Vector::ZERO,
            light: 1.0,
            turns: Matrix::IDENTITY,
            balls: vec![ball],
            reach: 0.0,
            friction: 1.0,
            slows: [0.0; 2],
        }
    }

    #[test]
    fn the_place_of_a_body_is_under_its_first_part_and_as_low_as_its_lowest_ball() {
        // The origin is at (10, 20, 30) and the first part at (1, 2, 3) from it. Its one ball hangs
        // 1 below the middle of the part and has a radius of 0.5, so the lowest point of the body
        // is at 3 - 1 - 0.5 = 1.5 from the origin, and the place is (11, 22, 31.5).
        let fallen = Fallen {
            origin: [10.0, 20.0, 30.0],
            parts: vec![Part {
                at: [1.0, 2.0, 3.0],
                turn: [0.0, 0.0, 0.0, 1.0],
                speed: [0.0; 3],
                spin: [0.0; 3],
            }],
            ..Fallen::default()
        };
        let limbs = Limbs {
            parts: vec![limb(Ball {
                at: Vector::new(0.0, 0.0, -1.0),
                radius: 0.5,
            })],
            joints: Vec::new(),
            apart: Vec::new(),
            starts: vec![0],
            weight: 1.0,
            tips: Vector::ZERO,
            sunk: 0.0,
        };
        assert_eq!(place(&fallen, &limbs), Some([11.0, 22.0, 31.5]));
    }
}
