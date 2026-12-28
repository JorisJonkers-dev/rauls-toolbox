// SPDX-License-Identifier: GPL-3.0-only

//! Who has fallen down limp, and where every part of them is.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, StoreKey};

use crate::PhysicsEvent;
use crate::events::{fell, rests};
use crate::limp::{Begins, Fallen, Hit};
use crate::stores::motion::MOTION;

/// Everybody who has fallen, also those who lie still.
pub const FALLEN: StoreKey<Fallen> = StoreKey::new("physics.fallen");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(FALLEN, []);
}

/// Lets somebody fall down limp: from now on nothing but the ground and the walls holds them. They keep the speed that they
/// had. Whoever lies already is only pushed. A death, a script and a code mod all come through here.
///
/// The parts of the body are there after the next tick, because only then is it asked what they stand between.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when the hit has a number that is none or too large. Nothing is changed
/// then.
pub fn fall<E: From<PhysicsEvent>>(
    change: &mut Change<'_, E>,
    body: FormId,
    hit: Hit,
) -> Result<(), Refusal> {
    if !hit.is_sound() {
        let reason = format!("nobody can be hit with {hit:?}");
        return Err(Refusal::Impossible { reason });
    }
    let motion = change.read(MOTION).get(body).copied();
    let speed = motion.unwrap_or_default().speed;
    let known = change.read(FALLEN).get(body).cloned();
    let falls = known.is_none();
    let mut fallen = known.unwrap_or_default();
    // Two hits in one tick are one: the second one counts for the place.
    let before = fallen.begins.take().unwrap_or(Begins {
        speed,
        ..Begins::default()
    });
    let mut push = hit.push;
    for (own, more) in push.iter_mut().zip(before.hit.push) {
        *own += more;
    }
    fallen.begins = Some(Begins {
        speed: before.speed,
        hit: Hit {
            push,
            place: hit.place.or(before.hit.place),
        },
    });
    change.write(FALLEN).insert(body, fallen);
    if falls {
        change.emit(PhysicsEvent::from(fell::Event { body, hit }).into());
    }
    Ok(())
}

/// Says that a body lies still.
pub(crate) fn lies<E: From<PhysicsEvent>>(change: &mut Change<'_, E>, body: FormId) {
    change.emit(PhysicsEvent::from(rests::Event { body }).into());
}
