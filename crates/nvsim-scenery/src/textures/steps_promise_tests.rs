// SPDX-License-Identifier: GPL-3.0-only

//! The test of the promise of the lines: what waits without interruption is planned after at most as many
//! steps as there were others before it in its line when it joined, and one more. The bookkeeping is
//! written from the text of the module alone — at joining it counts who is before it in the line, and
//! nothing else — and it watches both lines while loads are reported late, fail, are cancelled and come
//! back, and the limit changes.

use super::super::aim::Level;
use super::steps_tests::{SETTING, check, sight_for};
use super::*;

/// A small deterministic generator, so the cases are the same on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// One wait tracked from the outside, with the bookkeeping the text gives: the step after which the wait
/// was first seen, and how many others were before it in its line when it joined.
#[derive(Debug, Clone, Copy)]
struct Waiter {
    texture: TextureId,
    /// The level held while waiting; the load that ends the wait plans `top - 1`.
    top: u32,
    joined: u64,
    before: u64,
}

/// A report scheduled for a planned load: the step at which it is made, and whether the read is done or
/// fails. `cancelled` is set when a plan names the load as cancelled before the report is made.
#[derive(Debug, Clone, Copy)]
struct Pending {
    due: u64,
    texture: TextureId,
    load: LoadId,
    done: bool,
    cancelled: bool,
}

/// The two lines as the text describes them, kept from the outside: each in the order the waits joined,
/// which is the order of the places. Observed after every call to the budget that can change a wait.
#[derive(Default)]
struct Lines {
    /// The last step that ran.
    step: u64,
    floors: Vec<Waiter>,
    raises: Vec<Waiter>,
    /// How many waits were seen through to their load and checked against the promise.
    checked: u64,
    /// The longest any checked wait waited.
    max_wait: u64,
    /// The most others any wait had before it when it joined.
    max_before: u64,
}

/// Reconciles one model line with what the budget shows. `seen` is what the budget shows now, in the
/// order of the texture numbers: (id, is floor, level held). Waits that began since the last observation
/// join at the end of the line, in that order — the order the text gives for waits that begin in the same
/// step. Waits that ended leave; one whose load the plan names is checked against the promise. Gives how
/// many waits were checked, the longest wait, and the most others any wait had before it.
fn reconcile_line(
    line: &mut Vec<Waiter>,
    is_floor: bool,
    seen: &[(TextureId, bool, u32)],
    plan: Option<&Plan>,
    step: u64,
) -> (u64, u64, u64) {
    let mut checked = 0_u64;
    let mut max_wait = 0_u64;
    let mut max_before = 0_u64;
    // Waits that ended.
    let mut at = 0;
    while at < line.len() {
        let waiter = line[at];
        let still = seen
            .iter()
            .find(|&&(id, f, _)| id == waiter.texture && f == is_floor);
        if let Some(&(_, _, top)) = still {
            assert_eq!(
                top, waiter.top,
                "the level held changed under a wait that kept waiting"
            );
            at += 1;
            continue;
        }
        let load = plan.and_then(|p| p.load.iter().find(|pl| pl.texture == waiter.texture));
        if let Some(pl) = load {
            assert_eq!(
                pl.level + 1,
                waiter.top,
                "the load planned is not the wait that ended"
            );
            let elapsed = step - waiter.joined;
            assert!(
                elapsed <= waiter.before + 1,
                "the wait of {:?} waited {elapsed} steps with {} before it when it joined",
                waiter.texture,
                waiter.before
            );
            checked += 1;
            max_wait = max_wait.max(elapsed);
        } else {
            assert!(
                plan.is_some(),
                "a wait of {:?} ended between two steps without a plan",
                waiter.texture
            );
            // Left unplanned: given up, cancelled, out of sight, or waiting out a failure. The promise
            // says nothing about a wait that ended.
        }
        line.remove(at);
    }
    // Waits that began, appended in the order of the texture numbers.
    for &(id, f, top) in seen {
        if f != is_floor || line.iter().any(|w| w.texture == id) {
            continue;
        }
        let before = u64::try_from(line.len()).unwrap_or(u64::MAX);
        line.push(Waiter {
            texture: id,
            top,
            joined: step,
            before,
        });
        max_before = max_before.max(before);
    }
    // The promise, for the waits still waiting: the first of the line loads in every step, so a wait
    // with `before` others before it when it joined cannot still be waiting after `before` steps have
    // passed since it joined.
    for waiter in line.iter() {
        assert!(
            step - waiter.joined <= waiter.before,
            "the wait of {:?} has waited {} steps with {} before it when it joined",
            waiter.texture,
            step - waiter.joined,
            waiter.before
        );
    }
    (checked, max_wait, max_before)
}

impl Lines {
    /// Observes the budget after a step, with the plan the step returned.
    fn after_step(&mut self, budget: &Budget, plan: &Plan) {
        self.step += 1;
        self.reconcile(budget, Some(plan));
    }

    /// Observes the budget after a report between two steps.
    fn after_report(&mut self, budget: &Budget) {
        self.reconcile(budget, None);
    }

    /// Reconciles the model with what the budget shows. A wait is a floor wait when the texture holds
    /// nothing, is in sight, the aim wants at least its smallest size, no load is under way and no
    /// failure is waited out; a raise wait when it holds something coarser than the aim wants, under
    /// the same conditions.
    fn reconcile(&mut self, budget: &Budget, plan: Option<&Plan>) {
        let step = self.step;
        let mut seen: Vec<(TextureId, bool, u32)> = Vec::new();
        for (id, t) in &budget.textures {
            let len = t.chain.len();
            let aimed = budget.aim.levels.get(id).copied().unwrap_or(len);
            if t.needs.is_empty() || t.under_way.is_some() || budget.failures.contains_key(id) {
                continue;
            }
            if t.top == len && aimed < len {
                seen.push((*id, true, t.top));
            } else if t.top < len && t.top > aimed {
                seen.push((*id, false, t.top));
            }
        }
        for (line, is_floor) in [(&mut self.floors, true), (&mut self.raises, false)] {
            let (checked, max_wait, max_before) = reconcile_line(line, is_floor, &seen, plan, step);
            self.checked += checked;
            self.max_wait = self.max_wait.max(max_wait);
            self.max_before = self.max_before.max(max_before);
        }
    }
}

/// Makes the reports that are due at `now`, in the order they were scheduled, and observes the budget
/// after each.
fn process_due(budget: &mut Budget, pending: &mut Vec<Pending>, now: u64, lines: &mut Lines) {
    let mut at = 0;
    while at < pending.len() {
        if pending[at].due <= now {
            let report = pending.remove(at);
            let ok = if report.done {
                budget.loaded(report.texture, report.load)
            } else {
                budget.failed(report.texture, report.load)
            };
            assert_eq!(
                ok, !report.cancelled,
                "a report for a load said {ok} when cancelled was {}",
                report.cancelled
            );
            lines.after_report(budget);
        } else {
            at += 1;
        }
    }
}

/// A made-up scene: a budget with a few textures with made-up chains, a limit often below what they
/// cost, and small allowances (never 0, so both lines are served), so the lines queue up. Gives the
/// budget, the largest size of each texture, and the bytes everything costs whole.
fn scene(rng: &mut Rng) -> (Budget, Vec<u32>, u64) {
    let count = 2 + rng.below(12);
    let mut budget = Budget::new(0, 1 + rng.below(6), 1 + rng.below(10), SETTING);
    let mut largest = Vec::new();
    let mut whole = 0_u64;
    for at in 0..count {
        let big = 1_u32 << rng.below(9);
        let depths = u64::from(big.trailing_zeros()) + 1;
        let depth = u32::try_from(1 + rng.below(depths)).expect("a depth below ten");
        let mut levels: Vec<Level> = Vec::new();
        let mut bytes = 1 + rng.below(1000);
        for i in (0..depth).rev() {
            levels.push(Level {
                size: big >> i,
                bytes,
            });
            whole = whole.saturating_add(bytes);
            bytes = bytes.saturating_add(rng.below(1000));
        }
        levels.reverse();
        let chain = Chain::new(levels).expect("a halving chain whose bytes grow with the size");
        largest.push(chain.levels()[0].size);
        assert!(budget.add_texture(
            TextureId(1 + u32::try_from(at).expect("a small index")),
            chain
        ));
    }
    budget.set_limit(rng.below(whole.saturating_mul(2).saturating_add(1)));
    (budget, largest, whole)
}

/// One random case: things come into sight, move and go out of sight in random batches over many
/// steps, the limit changes now and then, and every planned load is reported late by up to three
/// steps, done or failed. Gives the bookkeeping of the case.
fn run_case(case: u64) -> Lines {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ case.wrapping_mul(0x100_0000_01B3));
    let (mut budget, largest, whole) = scene(&mut rng);
    let count = u64::try_from(largest.len()).expect("a small number of textures");
    let mut lines = Lines::default();
    let mut seen: Vec<(ThingId, TextureId)> = Vec::new();
    let mut pending: Vec<Pending> = Vec::new();
    let mut thing = 0_u32;
    for _ in 1..60_u64 {
        let mut changes = Vec::new();
        if lines.step == 0 {
            // Everything comes into sight at once, each wanting its largest size, so the lines queue
            // up from the first step.
            for (at, big) in largest.iter().enumerate() {
                thing += 1;
                let id = TextureId(1 + u32::try_from(at).expect("a small index"));
                changes.push(Change::Seen {
                    thing: ThingId(thing),
                    texture: id,
                    sight: sight_for(*big, *big),
                });
                seen.push((ThingId(thing), id));
            }
        }
        for _ in 0..rng.below(4) {
            match rng.below(3) {
                0 => {
                    // A new thing comes into sight on a random texture with a random need.
                    thing += 1;
                    let at =
                        usize::try_from(rng.below(count)).expect("an index inside the textures");
                    let id = TextureId(1 + u32::try_from(at).expect("a small index"));
                    let need = u32::try_from(1 + rng.below(u64::from(largest[at])))
                        .expect("a need at most the largest size");
                    changes.push(Change::Seen {
                        thing: ThingId(thing),
                        texture: id,
                        sight: sight_for(need, largest[at]),
                    });
                    seen.push((ThingId(thing), id));
                }
                1 => {
                    // A thing already seen moves: a new random need on the same texture.
                    if !seen.is_empty() {
                        let at = usize::try_from(
                            rng.below(u64::try_from(seen.len()).unwrap_or(u64::MAX)),
                        )
                        .expect("an index inside the seen things");
                        let (th, id) = seen[at];
                        let big = largest[usize::try_from(id.0 - 1).expect("a small id")];
                        let need = u32::try_from(1 + rng.below(u64::from(big)))
                            .expect("a need at most the largest size");
                        changes.push(Change::Seen {
                            thing: th,
                            texture: id,
                            sight: sight_for(need, big),
                        });
                    }
                }
                _ => {
                    // A thing goes out of sight.
                    if !seen.is_empty() {
                        let at = usize::try_from(
                            rng.below(u64::try_from(seen.len()).unwrap_or(u64::MAX)),
                        )
                        .expect("an index inside the seen things");
                        let (th, _) = seen.remove(at);
                        changes.push(Change::Gone { thing: th });
                    }
                }
            }
        }
        if rng.below(8) == 0 {
            budget.set_limit(rng.below(whole.saturating_mul(2).saturating_add(1)));
        }
        let limit = budget.limit;
        let plan = budget.step(&changes);
        check(&budget, &plan, limit);
        for cancelled in &plan.cancelled {
            for report in &mut pending {
                if report.texture == cancelled.texture && report.load == cancelled.id {
                    report.cancelled = true;
                }
            }
        }
        lines.after_step(&budget, &plan);
        // Schedule the reports of the planned loads: late by up to three steps, done or failed.
        for planned in &plan.load {
            pending.push(Pending {
                due: lines.step + rng.below(4),
                texture: planned.texture,
                load: planned.id,
                done: rng.below(4) != 0,
                cancelled: false,
            });
        }
        process_due(&mut budget, &mut pending, lines.step, &mut lines);
    }
    // The reports still pending are made late, after the scene.
    let now = lines.step + 10;
    process_due(&mut budget, &mut pending, now, &mut lines);
    lines
}

#[test]
fn the_promise_holds_with_late_failed_and_cancelled_loads_and_a_changing_limit() {
    let mut total = Lines::default();
    for case in 0..1_000_u64 {
        let lines = run_case(case);
        total.checked += lines.checked;
        total.max_wait = total.max_wait.max(lines.max_wait);
        total.max_before = total.max_before.max(lines.max_before);
    }
    assert!(
        total.checked > 5_000,
        "only {} waits were seen through to their load: the promise was barely exercised",
        total.checked
    );
    assert!(
        total.max_before > 2,
        "no wait ever had more than {} others before it: the lines never queued up",
        total.max_before
    );
    assert!(
        total.max_wait > 1,
        "no wait ever waited more than {} step: the promise was not stressed",
        total.max_wait
    );
}
