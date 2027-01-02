// SPDX-License-Identifier: GPL-3.0-only

//! The tests of the reports of loads: a planned load counts from the plan under its own number and is
//! held when reported done by that number; a failed one frees its bytes and waits before it is tried
//! again; a load the aim no longer wants is cancelled, named in the plan, and never named in a give-up;
//! and a late report of a cancelled load is never taken for a new load of the same size.

use super::steps_tests::{
    SETTING, chain, counted, given_up, loads, settle, sight, step_done, top, under_way,
};
use super::*;

/// A budget in which load A of the smallest size of texture 1 was planned, cancelled when the thing went
/// out of sight, and load B of the same size was planned when it came back. Gives the budget and the two
/// numbers, which are never the same.
fn cancelled_and_planned_again() -> (Budget, LoadId, LoadId) {
    let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
    budget.add_texture(TextureId(1), chain());
    let first = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(600),
    }]);
    assert_eq!(loads(&first), [1]);
    let a = first.load[0].id;
    let gone = budget.step(&[Change::Gone { thing: ThingId(1) }]);
    assert_eq!(
        gone.cancelled.len(),
        1,
        "the load under way is named as cancelled"
    );
    assert_eq!(gone.cancelled[0].id, a);
    assert_eq!(gone.give_up, []);
    assert_eq!(budget.total(), 0);
    let back = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(600),
    }]);
    assert_eq!(loads(&back), [1]);
    let b = back.load[0].id;
    assert_ne!(a, b, "a load number is never used twice");
    assert_eq!(budget.total(), 1, "B's bytes count from the plan");
    (budget, a, b)
}

#[test]
fn a_planned_load_counts_from_the_plan_and_is_held_when_reported() {
    let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
    budget.add_texture(TextureId(1), chain());
    let plan = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(600),
    }]);
    // The floor is planned: its bytes count at once, and the size is under way, not yet held.
    assert_eq!(loads(&plan), [1]);
    assert_eq!(budget.total(), 1);
    assert_eq!(top(&budget, 1), 10);
    assert!(under_way(&budget, 1));
    let id = plan.load[0].id;
    // Nothing else is planned while the load is under way.
    assert_eq!(budget.step(&[]), Plan::default());
    // Reported done by its number: the size is held, and the next one is planned in the next step.
    assert!(budget.loaded(TextureId(1), id));
    assert!(!under_way(&budget, 1));
    assert_eq!(budget.total(), 1);
    let plan = budget.step(&[]);
    assert_eq!(loads(&plan), [2]);
    assert_eq!(budget.total(), 3);
    assert_eq!(budget.total(), counted(&budget));
}

#[test]
fn a_failed_load_frees_its_bytes_and_waits_before_it_is_tried_again() {
    let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
    budget.add_texture(TextureId(1), chain());
    let plan = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(600),
    }]);
    assert_eq!(loads(&plan), [1]);
    let id = plan.load[0].id;
    // The read fails: the bytes are freed, the size is not held, and the bookkeeping is whole again.
    assert!(budget.failed(TextureId(1), id));
    assert_eq!(budget.total(), 0);
    assert_eq!(top(&budget, 1), 11);
    assert_eq!(budget.total(), counted(&budget));
    assert!(!under_way(&budget, 1));
    // Not tried again in the steps of the wait: a broken file is not read in every picture.
    for step in 1..RETRY_STEPS {
        let plan = budget.step(&[]);
        assert!(
            plan.load.is_empty(),
            "step {step} tried the failed size again"
        );
        assert_eq!(budget.total(), 0);
    }
    // After the wait it is tried again, and this time the read finishes and the loading goes on.
    let plan = budget.step(&[]);
    assert_eq!(loads(&plan), [1]);
    let id = plan.load[0].id;
    assert!(budget.loaded(TextureId(1), id));
    let plan = budget.step(&[]);
    assert_eq!(loads(&plan), [2]);
    assert_eq!(budget.total(), counted(&budget));
}

#[test]
fn a_failed_load_is_tried_again_at_once_when_the_need_changes() {
    let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
    budget.add_texture(TextureId(1), chain());
    let plan = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(600),
    }]);
    assert_eq!(loads(&plan), [1]);
    let id = plan.load[0].id;
    assert!(budget.failed(TextureId(1), id));
    assert_eq!(budget.total(), 0);
    // The need falls clearly before the wait is over: the size is tried again in the very next step.
    let plan = step_done(
        &mut budget,
        &[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(200),
        }],
    );
    assert_eq!(loads(&plan), [1]);
    assert_eq!(budget.total(), counted(&budget));
}

#[test]
fn a_texture_out_of_sight_while_its_load_is_under_way() {
    let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
    budget.add_texture(TextureId(1), chain());
    let plan = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(600),
    }]);
    assert_eq!(loads(&plan), [1]);
    let floor = plan.load[0].id;
    assert!(budget.loaded(TextureId(1), floor));
    let plan = budget.step(&[]);
    assert_eq!(loads(&plan), [2]);
    let under = plan.load[0].id;
    assert!(under_way(&budget, 1));
    // The thing goes out of sight while the load of 2 is under way: the held size is given up, the load
    // under way is cancelled and named so the caller can stop the read, and the bytes are whole again.
    let plan = budget.step(&[Change::Gone { thing: ThingId(1) }]);
    assert_eq!(given_up(&plan), [1]);
    assert_eq!(plan.load, []);
    assert_eq!(plan.cancelled.len(), 1);
    assert_eq!(plan.cancelled[0].id, under);
    assert_eq!(plan.cancelled[0].level, 9);
    assert_eq!(budget.total(), 0);
    assert_eq!(budget.total(), counted(&budget));
    assert_eq!(top(&budget, 1), 11);
    // The late reports of the cancelled load name a number that is not under way: false, and no change.
    assert!(!budget.loaded(TextureId(1), under));
    assert!(!budget.failed(TextureId(1), under));
    assert_eq!(budget.total(), 0);
    assert_eq!(budget.total(), counted(&budget));
}

#[test]
fn a_load_the_aim_no_longer_wants_is_cancelled_and_never_named() {
    let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
    budget.add_texture(TextureId(1), chain());
    step_done(
        &mut budget,
        &[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(600),
        }],
    );
    // Load down to the size of 32 held, with the load of 64 under way.
    for expected in [2_u32, 4, 8, 16, 32] {
        let plan = budget.step(&[]);
        assert_eq!(loads(&plan), [expected]);
        let id = plan.load[0].id;
        assert!(budget.loaded(TextureId(1), id));
    }
    let plan = budget.step(&[]);
    assert_eq!(loads(&plan), [64]);
    let under = plan.load[0].id;
    assert!(under_way(&budget, 1));
    assert_eq!(top(&budget, 1), 4);
    // The need falls clearly to 12, covered by the size of 16: the aim wants only up to 16, so the load
    // of 64 under way is cancelled and named, and only the held size of 32 is given up.
    let plan = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(12),
    }]);
    assert_eq!(given_up(&plan), [32], "a size never held was named");
    assert_eq!(plan.load, []);
    assert_eq!(plan.cancelled.len(), 1);
    assert_eq!(plan.cancelled[0].id, under);
    assert_eq!(plan.over, 0);
    assert_eq!(top(&budget, 1), 6);
    assert!(!under_way(&budget, 1));
    assert_eq!(budget.total(), 31);
    assert_eq!(budget.total(), counted(&budget));
    // The late report of the cancelled load is answered false.
    assert!(!budget.loaded(TextureId(1), under));
    assert_eq!(budget.total(), 31);
}

#[test]
fn a_late_failure_of_a_cancelled_load_is_not_taken_for_the_new_one() {
    // Before B's own report: the late failure of A changes nothing, and B is still under way.
    let (mut budget, a, b) = cancelled_and_planned_again();
    assert!(!budget.failed(TextureId(1), a));
    assert!(under_way(&budget, 1));
    assert_eq!(budget.total(), 1, "B's bytes still count");
    assert_eq!(budget.total(), counted(&budget));
    assert!(budget.loaded(TextureId(1), b));
    assert_eq!(top(&budget, 1), 10);
    // After B's own report: the late failure of A changes nothing, and B stays held.
    let (mut budget, a, b) = cancelled_and_planned_again();
    assert!(budget.loaded(TextureId(1), b));
    assert!(!budget.failed(TextureId(1), a));
    assert_eq!(budget.total(), 1);
    assert_eq!(top(&budget, 1), 10);
    assert!(!under_way(&budget, 1));
    assert_eq!(budget.total(), counted(&budget));
}

#[test]
fn a_late_done_of_a_cancelled_load_is_not_taken_for_the_new_one() {
    // Before B's own report: the late done of A is not taken for B, which is still under way; when B
    // then fails, its bytes are freed, so nothing is counted that nothing holds.
    let (mut budget, a, b) = cancelled_and_planned_again();
    assert!(!budget.loaded(TextureId(1), a));
    assert!(under_way(&budget, 1));
    assert_eq!(budget.total(), 1, "B's bytes still count");
    assert!(budget.failed(TextureId(1), b));
    assert_eq!(budget.total(), 0);
    assert_eq!(budget.total(), counted(&budget));
    // After B's own report: the late done of A changes nothing, and B stays held.
    let (mut budget, a, b) = cancelled_and_planned_again();
    assert!(budget.loaded(TextureId(1), b));
    assert!(!budget.loaded(TextureId(1), a));
    assert_eq!(budget.total(), 1);
    assert_eq!(top(&budget, 1), 10);
    assert_eq!(budget.total(), counted(&budget));
}

#[test]
fn reports_that_name_no_load_under_way_are_harmless() {
    let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
    budget.add_texture(TextureId(1), chain());
    // Unknown texture, unknown number, never planned: no panic, no change, and the caller is told.
    assert!(!budget.loaded(TextureId(99), LoadId(1)));
    assert!(!budget.failed(TextureId(99), LoadId(1)));
    assert!(!budget.loaded(TextureId(1), LoadId(1)));
    assert!(!budget.failed(TextureId(1), LoadId(1)));
    assert_eq!(budget.total(), 0);
    assert_eq!(budget.step(&[]), Plan::default());
    // A duplicate report and a failure after a done name no load under way: nothing changes.
    let plan = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(600),
    }]);
    assert_eq!(loads(&plan), [1]);
    let id = plan.load[0].id;
    assert!(budget.loaded(TextureId(1), id));
    assert!(
        !budget.loaded(TextureId(1), id),
        "a duplicate report says so"
    );
    assert!(
        !budget.failed(TextureId(1), id),
        "a failure after a done says so"
    );
    assert_eq!(budget.total(), 1);
    assert!(!under_way(&budget, 1));
}

#[test]
fn a_texture_that_comes_back_after_a_failure_is_tried_again() {
    // A texture whose thing goes out of sight and comes back: the failure is dropped with the sight, and
    // the coming back tries the size at once, the need having changed.
    let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
    budget.add_texture(TextureId(1), chain());
    let plan = budget.step(&[Change::Seen {
        thing: ThingId(1),
        texture: TextureId(1),
        sight: sight(600),
    }]);
    assert_eq!(loads(&plan), [1]);
    let id = plan.load[0].id;
    assert!(budget.failed(TextureId(1), id));
    let plan = budget.step(&[Change::Gone { thing: ThingId(1) }]);
    assert!(plan.give_up.is_empty() && plan.load.is_empty());
    let plan = step_done(
        &mut budget,
        &[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(600),
        }],
    );
    assert_eq!(loads(&plan), [1]);
    settle(&mut budget, 20);
    assert_eq!(top(&budget, 1), 0);
    assert_eq!(budget.total(), counted(&budget));
}
