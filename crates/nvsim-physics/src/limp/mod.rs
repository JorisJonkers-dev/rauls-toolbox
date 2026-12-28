// SPDX-License-Identifier: GPL-3.0-only

//! Who falls down limp: the parts of the body, the joints between them, and where they come to rest.
//!
//! `docs/design/bodies-that-fall.md` says what belongs to the state and what every machine works out for its picture alone.
//! [`Limbs`] are what a body consists of, and [`Fallen`] is where its parts are. The system [`Fall`] moves them.

mod fallen;
mod limbs;
mod posture;
mod room;
mod row;
mod run;
mod section;
mod step;
mod touch;

use std::sync::Arc;

use parry3d::math::Vector;

pub use fallen::{Begins, Fallen, Hit, Part, Stands};
pub use limbs::{Limb, Limbs};
pub use posture::{On, Posture};
pub use row::FallenRow;
pub use run::{Fall, Limp};
pub use section::{FallenBodies, FallenSection};

use crate::rules::Rules;
use crate::solids::Solids;

/// How much of a push goes into the part that is hit. The rest goes into all of the body, so that somebody light is thrown
/// back and does not only lose their head.
const INTO_THE_PART: f32 = 0.5;

/// Moves a limp body by one tick. `solids` are what is solid in the cell of [`Fallen::origin`] and around it.
///
/// It is a pure function: the same body among the same solids is at the same bits afterwards, on every system.
pub fn fall_on(
    fallen: &mut Fallen,
    limbs: &Limbs,
    rules: &Rules,
    seconds: f32,
    solids: &[Arc<Solids>],
) {
    if fallen.parts.len() != limbs.parts.len() {
        // The skeleton is another one than when the body fell, so nobody knows any more which part is which.
        return;
    }
    if let Some(begins) = fallen.begins.take() {
        fallen.wake();
        push(fallen, limbs, &begins.hit, rules.pushes);
    }
    if !fallen.rests {
        step::step(fallen, limbs, rules, seconds, solids);
    }
}

/// Gives a hit to the body: one share to the part that is the nearest to its place, and the other to all of them.
fn push(fallen: &mut Fallen, limbs: &Limbs, hit: &Hit, times: f32) {
    let whole = Vector::from_array(hit.push) * times;
    let share = if hit.place.is_some() {
        INTO_THE_PART
    } else {
        0.0
    };
    let all = whole * ((1.0 - share) / limbs.weight);
    for part in &mut fallen.parts {
        part.speed = (Vector::from_array(part.speed) + all).to_array();
    }
    let Some(place) = hit.place else {
        return;
    };
    let place = Vector::from_array(place) - Vector::from_array(fallen.origin);
    let distance = |part: &Part| Vector::from_array(part.at).distance_squared(place);
    let parts = fallen.parts.iter_mut().zip(&limbs.parts);
    let nearest = parts.min_by(|(one, _), (other, _)| distance(one).total_cmp(&distance(other)));
    if let Some((part, limb)) = nearest {
        let more = whole * (share * limb.light);
        part.speed = (Vector::from_array(part.speed) + more).to_array();
    }
}

#[cfg(test)]
mod tests;
