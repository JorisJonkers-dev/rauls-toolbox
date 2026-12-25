// SPDX-License-Identifier: GPL-3.0-only

//! How every body moves, and the functions that change it.

use std::collections::BTreeSet;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, StoreKey};

use crate::PhysicsEvent;
use crate::events::thrown;
use crate::motion::Motion;

/// The motion of every body that moved in the last tick.
pub const MOTION: StoreKey<Motion> = StoreKey::new("physics.motion");

/// Adds the store of this file. The build calls it.
///
/// It starts empty. A body without an entry falls until something holds it, which is within its first tick when it stands
/// on something.
pub fn register(start: &mut Start<'_>) {
    start.store(MOTION, []);
}

/// Throws a body: from now on it flies with this speed, whatever it stood on, and one event says so. An explosion, a script
/// and a code mod all come through here.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when the speed has a number that is infinite or none, or when there is no
/// body with this id. Nothing is changed then. A body that came into the world after the last tick has none here yet, so
/// it can be thrown from the next one on.
pub fn throw<E: From<PhysicsEvent>>(
    change: &mut Change<'_, E>,
    body: FormId,
    speed: [f32; 3],
) -> Result<(), Refusal> {
    let impossible = |reason| Err(Refusal::Impossible { reason });
    if !speed.iter().all(|number| number.is_finite()) {
        return impossible(format!("{speed:?} is not a speed"));
    }
    if change.read(MOTION).get(body).is_none() {
        return impossible(format!("nothing with the id {body} moves"));
    }
    let on_ground = false;
    set_motion(change, body, Motion { speed, on_ground });
    change.emit(PhysicsEvent::from(thrown::Event { body, speed }).into());
    Ok(())
}

/// Writes how a body moves when that has changed, so that a body at rest is no change that anybody is told of.
pub(crate) fn set_motion<E>(change: &mut Change<'_, E>, body: FormId, motion: Motion) {
    if change.read(MOTION).get(body) != Some(&motion) {
        change.write(MOTION).insert(body, motion);
    }
}

/// Takes out every body that is not among these.
pub(crate) fn forget_all_but<E>(change: &mut Change<'_, E>, bodies: impl Iterator<Item = FormId>) {
    let bodies: BTreeSet<_> = bodies.collect();
    let known = change.read(MOTION).iter().map(|(id, _)| id);
    let gone: Vec<_> = known.filter(|id| !bodies.contains(id)).collect();
    for id in gone {
        change.write(MOTION).remove(id);
    }
}

#[cfg(test)]
mod tests {
    use nvsim_core::{EventLog, EventSeq, Origin, SystemId, Tick};
    use nvsim_testkit::id;

    use super::*;
    use crate::testing::stores;

    const RULE: Origin = Origin::System(SystemId("a rule"));

    #[test]
    fn a_throw_changes_the_motion_and_says_so() {
        let (mut stores, mut events) = (stores(), EventLog::<PhysicsEvent>::new(4, EventSeq(0)));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        let (body, on_ground) = (id(0, 1), true);
        let stands = Motion {
            on_ground,
            ..Motion::default()
        };
        set_motion(&mut change, body, stands);
        let speed = [10.0, 0.0, 400.0];
        assert_eq!(throw(&mut change, body, speed), Ok(()));
        let flies = Motion {
            speed,
            on_ground: false,
        };
        assert_eq!(change.read(MOTION).get(body), Some(&flies));

        let refused = |body, speed, change: &mut _| match throw(change, body, speed) {
            Err(Refusal::Impossible { reason }) => reason,
            other => panic!("{other:?}"),
        };
        let reason = refused(body, [0.0, f32::INFINITY, 0.0], &mut change);
        assert_eq!(reason, "[0.0, inf, 0.0] is not a speed");
        let reason = refused(id(0, 2), speed, &mut change);
        assert_eq!(reason, "nothing with the id 00000002 moves");
        assert_eq!(change.read(MOTION).get(body), Some(&flies));
        let said: Vec<_> = events.since(EventSeq(0)).unwrap().collect();
        assert_eq!(said.len(), 1);
        assert_eq!(said[0].event, thrown::Event { body, speed }.into());
    }

    #[test]
    fn who_is_not_named_is_forgotten() {
        let (mut stores, mut events) = (stores(), EventLog::<PhysicsEvent>::new(4, EventSeq(0)));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        for local in 1..=3 {
            set_motion(&mut change, id(0, local), Motion::default());
        }
        forget_all_but(&mut change, [id(0, 2), id(0, 9)].into_iter());
        let left: Vec<_> = change.read(MOTION).iter().map(|(id, _)| id).collect();
        assert_eq!(left, [id(0, 2)]);
    }
}
