// SPDX-License-Identifier: GPL-3.0-only

//! The helpers of all the step tests, and the unit tests of the step machine over one texture or two.

use super::super::aim::{Level, natural_level};
use super::super::need::Sight;
use super::*;

/// The setting of the tests: a right angle, one texel wanted for each pixel.
pub(crate) const SETTING: Setting = Setting {
    fov_y: std::f64::consts::FRAC_PI_2,
    sharpness: 1.0,
};

/// The largest size of the test chain.
const SIZE: u32 = 1024;

/// The metres one pixel covers at a thing 50 metres away, in a picture 1000 pixels high, a right angle.
fn metres_per_pixel() -> f64 {
    2.0 * 50.0 * (SETTING.fov_y / 2.0).tan() / 1000.0
}

/// A sight that needs exactly `need` pixels of the test chain: one pixel shows
/// `SIZE / (need - 0.5)` texels of the largest size, which rounds up to `need` whatever the last bit of
/// the floats does.
pub(crate) fn sight(need: u32) -> Sight {
    assert!((1..=SIZE).contains(&need));
    let tpp = f64::from(SIZE) * SETTING.sharpness / (f64::from(need) - 0.5);
    let sight = Sight {
        distance: 50.0,
        density: tpp / metres_per_pixel(),
        picture_height: 1000.0,
    };
    assert_eq!(needed_size(&sight, &SETTING, SIZE), need);
    sight
}

/// A sight that needs exactly `need` pixels of a texture whose largest size is `largest`.
pub(crate) fn sight_for(need: u32, largest: u32) -> Sight {
    assert!((1..=largest).contains(&need));
    let metres_per_pixel = 2.0 * 50.0 * (SETTING.fov_y / 2.0).tan() / 1000.0;
    let tpp = f64::from(largest) * SETTING.sharpness / (f64::from(need) - 0.5);
    let sight = Sight {
        distance: 50.0,
        density: tpp / metres_per_pixel,
        picture_height: 1000.0,
    };
    assert_eq!(needed_size(&sight, &SETTING, largest), need);
    sight
}

/// A chain of eleven sizes, 1024 down to 1, each costing its size in bytes: 2047 bytes held whole.
pub(crate) fn chain() -> Chain {
    Chain::new(
        (0..11_u32)
            .map(|i| {
                let size = SIZE >> i;
                Level {
                    size,
                    bytes: u64::from(size),
                }
            })
            .collect(),
    )
    .unwrap()
}

/// A chain whose sizes cost their size squared.
pub(crate) fn chain_squared() -> Chain {
    Chain::new(
        (0..11_u32)
            .map(|i| {
                let size = SIZE >> i;
                Level {
                    size,
                    bytes: u64::from(size) * u64::from(size),
                }
            })
            .collect(),
    )
    .unwrap()
}

/// A chain whose bytes grow more slowly than the sizes: 64 bytes for the largest size down to 1 byte, so
/// the raises of a need of 100 all fit an allowance of 8 bytes while a near texture's do not.
pub(crate) fn chain_flat() -> Chain {
    Chain::new(
        (0..11_u32)
            .map(|i| {
                let size = SIZE >> i;
                Level {
                    size,
                    bytes: u64::from((size / 16).max(1)),
                }
            })
            .collect(),
    )
    .unwrap()
}

/// The bytes that count, worked out from the textures again: the levels `top..len` of each, held or under
/// way, to check the bookkeeping.
pub(crate) fn counted(budget: &Budget) -> u64 {
    budget
        .textures
        .values()
        .map(|t| {
            t.chain.levels()[t.top as usize..]
                .iter()
                .fold(0_u64, |sum, level| sum.saturating_add(level.bytes))
        })
        .sum()
}

/// The invariants every step must hold: the bookkeeping, the limit, and nobody finer than its need.
pub(crate) fn check(budget: &Budget, plan: &Plan, limit: u64) {
    assert_eq!(budget.total(), counted(budget), "the bookkeeping drifted");
    assert_eq!(plan.over, budget.total().saturating_sub(limit));
    let floors: u64 = budget
        .textures
        .values()
        .filter(|t| !t.needs.is_empty())
        .map(|t| t.chain.bytes(t.chain.len() - 1))
        .sum();
    assert!(
        budget.total() <= limit || (floors > limit && budget.total() <= floors),
        "held {} against a limit of {limit} and floors of {floors}",
        budget.total()
    );
    for texture in budget.textures.values() {
        let need = texture.need();
        if need > 0 && texture.top < texture.chain.len() {
            assert!(
                texture.top >= natural_level(&texture.chain, need),
                "a texture holds a finer size than its need covers"
            );
        }
    }
}

/// The largest level whose bytes count of a texture, for the assertions.
pub(crate) fn top(budget: &Budget, id: u32) -> u32 {
    budget.textures[&TextureId(id)].top
}

/// Whether a texture has a load under way.
pub(crate) fn under_way(budget: &Budget, id: u32) -> bool {
    budget.textures[&TextureId(id)].under_way.is_some()
}

/// The sizes of the loads of a plan.
pub(crate) fn loads(plan: &Plan) -> Vec<u32> {
    plan.load.iter().map(|p| p.size).collect()
}

/// The sizes of the give-ups of a plan.
pub(crate) fn given_up(plan: &Plan) -> Vec<u32> {
    plan.give_up.iter().map(|p| p.size).collect()
}

/// Reports every load of the plan as done, as a caller whose reads finish within the picture.
pub(crate) fn report_done(budget: &mut Budget, plan: &Plan) {
    for planned in &plan.load {
        assert!(
            budget.loaded(planned.texture, planned.id),
            "the budget refused a load it planned"
        );
    }
}

/// Steps with the changes and reports every load as done.
pub(crate) fn step_done(budget: &mut Budget, changes: &[Change]) -> Plan {
    let plan = budget.step(changes);
    report_done(budget, &plan);
    plan
}

/// Steps with no changes and reports every load as done, until a step plans nothing; gives the plans.
pub(crate) fn settle(budget: &mut Budget, bound: usize) -> Vec<Plan> {
    let mut plans = Vec::new();
    for _ in 0..bound {
        let plan = budget.step(&[]);
        let rest = plan.give_up.is_empty() && plan.load.is_empty();
        report_done(budget, &plan);
        plans.push(plan);
        if rest {
            return plans;
        }
    }
    panic!("no rest within {bound} steps");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_that_comes_into_sight_loads_its_sizes_smallest_first() {
        let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
        assert!(budget.add_texture(TextureId(1), chain()));
        // One size a step: a texture has at most one load under way, and the reads finish within the
        // picture, so the next size is planned in the next step.
        let first = step_done(
            &mut budget,
            &[Change::Seen {
                thing: ThingId(1),
                texture: TextureId(1),
                sight: sight(600),
            }],
        );
        assert_eq!(loads(&first), [1]);
        assert_eq!(first.give_up, []);
        assert_eq!(first.over, 0);
        assert!(!under_way(&budget, 1));
        let plans = settle(&mut budget, 20);
        let sizes: Vec<u32> = plans.iter().flat_map(loads).collect();
        assert_eq!(sizes, [2, 4, 8, 16, 32, 64, 128, 256, 512, 1024]);
        assert_eq!(plans.last(), Some(&Plan::default()));
        assert_eq!(top(&budget, 1), 0);
        assert_eq!(budget.total(), 2047);
        assert_eq!(budget.total(), counted(&budget));
        assert_eq!(budget.evaluations(), 1);
        // A step that changes nothing and has reached the aim does nothing at all.
        let looked = budget.looked();
        for _ in 0..3 {
            assert_eq!(budget.step(&[]), Plan::default());
        }
        assert_eq!(budget.looked(), looked);
        assert_eq!(budget.evaluations(), 1);
    }

    #[test]
    fn one_texture_on_many_things_the_thing_that_needs_the_most_counts() {
        let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
        budget.add_texture(TextureId(1), chain());
        step_done(
            &mut budget,
            &[
                Change::Seen {
                    thing: ThingId(1),
                    texture: TextureId(1),
                    sight: sight(200),
                },
                Change::Seen {
                    thing: ThingId(2),
                    texture: TextureId(1),
                    sight: sight(900),
                },
            ],
        );
        assert_eq!(budget.textures[&TextureId(1)].need(), 900);
        settle(&mut budget, 20);
        assert_eq!(top(&budget, 1), 0);
        // The near thing goes away: the need falls to 200, covered by the size of 256, and the two
        // largest sizes are given up at once.
        let plan = step_done(&mut budget, &[Change::Gone { thing: ThingId(2) }]);
        assert_eq!(budget.textures[&TextureId(1)].need(), 200);
        assert_eq!(given_up(&plan), [1024, 512]);
        assert_eq!(loads(&plan), Vec::<u32>::new());
        assert_eq!(top(&budget, 1), 2);
        assert_eq!(budget.total(), 511);
        assert_eq!(budget.total(), counted(&budget));
    }

    #[test]
    fn a_texture_whose_things_all_go_away_is_given_up() {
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
        settle(&mut budget, 20);
        assert_eq!(budget.total(), 2047);
        let plan = step_done(&mut budget, &[Change::Gone { thing: ThingId(1) }]);
        assert_eq!(plan.give_up.len(), 11);
        assert_eq!(plan.load, []);
        assert_eq!(budget.total(), 0);
        // A change that names a thing that is not seen does nothing.
        let plan = budget.step(&[Change::Gone { thing: ThingId(99) }]);
        assert_eq!(plan, Plan::default());
        // A change that names a texture that was never added is ignored, and does not panic.
        let evaluations = budget.evaluations();
        let plan = budget.step(&[Change::Seen {
            thing: ThingId(77),
            texture: TextureId(99),
            sight: sight(500),
        }]);
        assert_eq!(plan, Plan::default());
        assert_eq!(budget.evaluations(), evaluations);
        assert_eq!(budget.total(), 0);
    }

    #[test]
    fn nobody_gets_more_than_it_needs() {
        let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
        budget.add_texture(TextureId(1), chain());
        budget.add_texture(TextureId(2), chain());
        step_done(
            &mut budget,
            &[
                Change::Seen {
                    thing: ThingId(1),
                    texture: TextureId(1),
                    sight: sight(100),
                },
                Change::Seen {
                    thing: ThingId(2),
                    texture: TextureId(2),
                    sight: sight(1000),
                },
            ],
        );
        settle(&mut budget, 30);
        for (id, texture) in &budget.textures {
            let need = texture.need();
            if need > 0 && texture.top < texture.chain.len() {
                // The largest size held never exceeds the smallest size that covers the need.
                assert!(
                    texture.top >= natural_level(&texture.chain, need),
                    "texture {id:?} holds too fine a size"
                );
            }
        }
        assert_eq!(top(&budget, 1), 3);
        assert_eq!(top(&budget, 2), 0);
    }

    #[test]
    fn a_need_that_changes_inside_its_band_moves_nothing() {
        let mut budget = Budget::new(10_000, 10_000, 10_000, SETTING);
        budget.add_texture(TextureId(1), chain());
        step_done(
            &mut budget,
            &[Change::Seen {
                thing: ThingId(1),
                texture: TextureId(1),
                sight: sight(100),
            }],
        );
        settle(&mut budget, 20);
        assert_eq!(top(&budget, 1), 3);
        let looked = budget.looked();
        // 110 is inside the band of the banded need of 100 (covered by 128): nothing moves, and the aim
        // is not even worked out anew.
        let plan = budget.step(&[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(110),
        }]);
        assert_eq!(plan, Plan::default());
        assert_eq!(
            budget.looked(),
            looked + 1,
            "only the change itself was looked at"
        );
        assert_eq!(budget.evaluations(), 2);
        assert_eq!(top(&budget, 1), 3);
        // 200 is clearly above 128 * 1.25 = 160: the banded need moves, and the aim follows it.
        let plan = step_done(
            &mut budget,
            &[Change::Seen {
                thing: ThingId(1),
                texture: TextureId(1),
                sight: sight(200),
            }],
        );
        assert_eq!(loads(&plan), [256]);
        assert_eq!(top(&budget, 1), 2);
        assert_eq!(budget.total(), counted(&budget));
    }

    #[test]
    fn the_limit_can_be_changed_and_the_aim_follows() {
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
        settle(&mut budget, 20);
        assert_eq!(budget.total(), 2047);
        // A lower limit: the aim gives up what no longer fits, at once and for free.
        budget.set_limit(300);
        let plan = budget.step(&[]);
        assert_eq!(given_up(&plan), [1024, 512, 256]);
        assert_eq!(loads(&plan), Vec::<u32>::new());
        assert_eq!(budget.total(), 255);
        assert!(budget.total() <= 300);
        assert_eq!(plan.over, 0);
        // A higher limit: the aim loads back towards what the need covers, one size a step.
        budget.set_limit(10_000);
        let first = step_done(&mut budget, &[]);
        assert_eq!(given_up(&first), Vec::<u32>::new());
        assert_eq!(loads(&first), [256]);
        let plans = settle(&mut budget, 20);
        let sizes: Vec<u32> = plans.iter().flat_map(loads).collect();
        assert_eq!(sizes, [512, 1024]);
        assert_eq!(budget.total(), 2047);
        assert_eq!(budget.total(), counted(&budget));
    }

    #[test]
    fn the_same_limit_set_in_every_picture_still_rests() {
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
        settle(&mut budget, 20);
        // A caller that sets the limit in every picture, to the same value: nothing is ever marked old.
        for _ in 0..5 {
            budget.set_limit(10_000);
            let looked = budget.looked();
            assert_eq!(budget.step(&[]), Plan::default());
            assert_eq!(budget.looked(), looked, "the same limit marked the aim old");
        }
        // A changed limit does mark it old.
        budget.set_limit(300);
        let plan = budget.step(&[]);
        assert_eq!(given_up(&plan), [1024, 512, 256]);
    }

    #[test]
    fn moving_many_things_costs_work_that_grows_with_what_changed() {
        // The work a step does grows with the things that changed, not with all things times all things:
        // moving k things on one texture costs a fixed number of looks per thing, so the counted cost is
        // linear in k. `looked` is counted by hand where the code does the work, so this test sees a walk
        // only when the walk is counted: it shows that the counted work is linear in k, and cannot see a
        // walk that forgot to count.
        let growth = |k: u32| {
            let mut budget = Budget::new(100_000, 100_000, 100_000, SETTING);
            for id in 1..=4 {
                budget.add_texture(TextureId(id), chain());
            }
            let seen = |need: u32| {
                (1..=k)
                    .map(|thing| Change::Seen {
                        thing: ThingId(thing),
                        texture: TextureId(1),
                        sight: sight(need),
                    })
                    .collect::<Vec<_>>()
            };
            step_done(&mut budget, &seen(100));
            settle(&mut budget, 30);
            let before = budget.looked();
            step_done(&mut budget, &seen(200));
            budget.looked() - before
        };
        let four = growth(4);
        let eight = growth(8);
        let thirty_two = growth(32);
        assert_eq!(
            thirty_two - four,
            7 * (eight - four),
            "32 moves cost {thirty_two} looks, 8 cost {eight}, 4 cost {four}: not linear in the things moved"
        );
        assert!(
            eight - four <= 4 * 16,
            "4 more moves cost {} looks: more than a fixed number per thing",
            eight - four
        );
    }
}
