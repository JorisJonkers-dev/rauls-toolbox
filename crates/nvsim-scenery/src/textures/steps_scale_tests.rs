// SPDX-License-Identifier: GPL-3.0-only

//! The tests of the steps at scale: ten thousand raises that wait, and ten thousand loads that failed
//! and may be tried again only when their wait is over.

use super::super::aim::Level;
use super::steps_tests::{check, counted, report_done, sight, top};
use super::*;

#[test]
fn ten_thousand_waiting_raises_cost_a_constant_look_per_step() {
    // Ten thousand textures, each wanting one raise of 5.5 MB against an allowance of 8 MB: one load a
    // step. Every step — also the empty ones — looks at a constant number of entries, not at all ten
    // thousand that wait.
    let setting = Setting {
        fov_y: std::f64::consts::FRAC_PI_2,
        sharpness: 1.0,
    };
    let n = 10_000_u32;
    // A chain whose smallest size costs 1 byte and every larger size 5.5 MB: the bytes grow with the size.
    let chain = || {
        Chain::new(
            (0..11_u32)
                .map(|i| Level {
                    size: 1024 >> i,
                    bytes: if i == 10 { 1 } else { 5_500_000 },
                })
                .collect(),
        )
        .unwrap()
    };
    let limit = 60_000_000_000;
    let mut budget = Budget::new(limit, 8_000_000, 10_000, setting);
    for id in 1..=n {
        assert!(budget.add_texture(TextureId(id), chain()));
    }
    let changes: Vec<Change> = (1..=n)
        .map(|id| Change::Seen {
            thing: ThingId(id),
            texture: TextureId(id),
            sight: sight(2),
        })
        .collect();
    let plan = budget.step(&changes);
    check(&budget, &plan, limit);
    assert!(
        budget.looked() < 100 * u64::from(n),
        "the first step looked at {} entries for {n} changes",
        budget.looked()
    );
    assert_eq!(
        plan.load.len(),
        n as usize,
        "every floor loads in the first step"
    );
    report_done(&mut budget, &plan);
    // Every following step loads one raise and looks at a constant number of entries, until the aim is
    // reached: the first of the line, the one candidate by lack that does not fit what is left, and the
    // report of the one load. The line is kept in an ordered map, so no step walks all ten thousand.
    let mut steps = 0_usize;
    loop {
        let before = budget.looked();
        let plan = budget.step(&[]);
        report_done(&mut budget, &plan);
        let looked = budget.looked() - before;
        assert!(
            looked <= 5,
            "step {steps} looked at {looked} entries with ten thousand waiting"
        );
        steps += 1;
        if plan.give_up.is_empty() && plan.load.is_empty() {
            break;
        }
        assert!(steps <= n as usize + 2, "no rest within {steps} steps");
    }
    assert_eq!(
        steps,
        n as usize + 1,
        "one raise a step for {n} textures, then rest"
    );
    for id in 1..=n {
        assert_eq!(top(&budget, id), 9);
    }
    assert_eq!(budget.total(), counted(&budget));
    // The smallest sizes alone do not fit: everyone in sight holds their smallest size, and the plan says
    // by how much the limit is exceeded.
    let mut budget = Budget::new(5_000, 100_000, 100_000, setting);
    for id in 1..=n {
        assert!(budget.add_texture(TextureId(id), chain()));
    }
    let plan = budget.step(&changes);
    check(&budget, &plan, 5_000);
    report_done(&mut budget, &plan);
    assert_eq!(budget.total(), 10_000);
    assert_eq!(plan.over, 5_000);
    for id in 1..=n {
        assert_eq!(top(&budget, id), 10);
    }
    let plan = budget.step(&[]);
    assert!(plan.give_up.is_empty() && plan.load.is_empty());
    assert_eq!(plan.over, 5_000);
}

#[test]
fn ten_thousand_failed_loads_cost_nothing_until_their_wait_is_over() {
    // Ten thousand textures whose floor load fails: the failed loads wait in the order of the step at
    // which they may be tried again, so an empty step looks at none of them — where the old code walked
    // all ten thousand in every step — and a recompute that changes no need looks at none of them
    // either.
    let setting = Setting {
        fov_y: std::f64::consts::FRAC_PI_2,
        sharpness: 1.0,
    };
    let n = 10_000_u32;
    // A chain whose every size costs one byte.
    let chain = || {
        Chain::new(
            (0..11_u32)
                .map(|i| Level {
                    size: 1024 >> i,
                    bytes: 1,
                })
                .collect(),
        )
        .unwrap()
    };
    let mut budget = Budget::new(1_000_000, 100_000, 100_000, setting);
    for id in 1..=n {
        assert!(budget.add_texture(TextureId(id), chain()));
    }
    let changes: Vec<Change> = (1..=n)
        .map(|id| Change::Seen {
            thing: ThingId(id),
            texture: TextureId(id),
            sight: sight(1000),
        })
        .collect();
    let plan = budget.step(&changes);
    assert_eq!(
        plan.load.len(),
        n as usize,
        "every floor loads in the first step"
    );
    for planned in &plan.load {
        assert!(budget.failed(planned.texture, planned.id));
    }
    assert_eq!(budget.total(), 0);
    // A recompute that changes no need — the limit moved down — keeps every failure and its due step,
    // and looks at none of them: the count is the aim's two passes over the ten thousand textures and
    // the rebuild's one look at each, 30,000 in all, and not one look at the ten thousand failures.
    let before = budget.looked();
    budget.set_limit(500);
    let plan = budget.step(&[]);
    assert!(
        plan.load.is_empty(),
        "the recompute tried a failed size again"
    );
    assert_eq!(budget.failures.len(), n as usize, "no failure was dropped");
    assert_eq!(
        budget.looked() - before,
        30_000,
        "the recompute looked at something besides the aim and the textures"
    );
    // The steps of the wait look at none of the ten thousand failed loads.
    for step in 3..=u64::from(RETRY_STEPS) {
        let before = budget.looked();
        let plan = budget.step(&[]);
        assert!(
            plan.load.is_empty(),
            "step {step} tried a failed size again"
        );
        assert_eq!(
            budget.looked() - before,
            0,
            "step {step} looked at failed loads that are not due"
        );
    }
    // When the wait is over, all are tried again in the one step they are due.
    let plan = budget.step(&[]);
    assert_eq!(
        plan.load.len(),
        n as usize,
        "every failed size is tried again when its wait is over"
    );
}
