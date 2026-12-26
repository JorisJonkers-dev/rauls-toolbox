// SPDX-License-Identifier: GPL-3.0-only

//! The own body of a guest by itself. What a guest sees of it is in `src/own/late.rs`.

use std::time::Instant;

use super::made::{FLAT, RUN, STAND, TICK, TO_THE_STEPS, World, stands, step};
use super::*;

/// The rows of somebody who runs from there, one for each tick.
fn running(world: &World, from: [f32; 3]) -> impl Iterator<Item = PersonRow> {
    let first = stands(from);
    let next = move |row: &PersonRow| Some(with(row, step(world, body_of(row), RUN)));
    std::iter::successors(Some(first), next)
}

fn ask(ahead: &mut Ahead, numbers: impl IntoIterator<Item = u64>) {
    for number in numbers {
        ahead.ask(number, RUN);
    }
}

fn numbers(ahead: &Ahead) -> Vec<u64> {
    ahead.waiting.iter().map(|asked| asked.number).collect()
}

#[test]
fn a_wish_waits_until_a_tick_answers_its_number_or_a_higher_one() {
    let world = World::new();
    let rows: Vec<_> = running(&world, FLAT).take(8).collect();
    let mut ahead = Ahead::new(&rows[0]);
    ask(&mut ahead, [3, 4, 6, 7]);
    for (answered, left) in [
        (None, vec![3, 4, 6, 7]),
        // It was another command of the player.
        (Some(2), vec![3, 4, 6, 7]),
        (Some(3), vec![4, 6, 7]),
        (None, vec![4, 6, 7]),
        // The host put two of them into one batch, and another command after them.
        (Some(6), vec![7]),
        (Some(9), vec![]),
    ] {
        ahead.tick(&rows[0], answered, TICK);
        assert_eq!(numbers(&ahead), left, "{answered:?}");
        assert_eq!(ahead.waits(), !left.is_empty());
    }
}

#[test]
fn the_body_is_moved_on_by_every_wish_that_waits_and_by_each_only_once() {
    let world = World::new();
    let rows: Vec<_> = running(&world, FLAT).take(8).collect();
    let mut ahead = Ahead::new(&rows[0]);
    ask(&mut ahead, 1..=3);
    let steps = ahead.go(Some(&world.mover()));
    // To the bit what the simulation will say.
    assert_eq!(steps.rows, rows[1..=3]);
    assert!(!steps.at_once);
    assert_eq!(ahead.go(Some(&world.mover())), Steps::default());

    // The answers are what was expected, and nothing is worked out but the next wish.
    assert_eq!(ahead.tick(&rows[1], Some(1), TICK), 0);
    assert_eq!(ahead.tick(&rows[2], Some(2), TICK), 0);
    ask(&mut ahead, [4]);
    let asked = world.asked.get();
    assert_eq!(ahead.go(Some(&world.mover())).rows, rows[4..=4]);
    assert_eq!(world.asked.get(), asked + 1);
}

#[test]
fn a_wish_that_is_answered_before_a_picture_goes_on_with_the_row() {
    let world = World::new();
    let rows: Vec<_> = running(&world, FLAT).take(4).collect();
    let mut ahead = Ahead::new(&rows[0]);
    ask(&mut ahead, 1..=2);
    let ticks = [1, 2].map(|number| ahead.tick(&rows[number], Some(number as u64), TICK));
    assert_eq!(ticks, [1, 1]);
    assert_eq!(ahead.tick(&rows[3], None, TICK), 1, "nobody waits for it");
}

#[test]
fn what_the_simulation_says_counts_and_the_rest_is_worked_out_from_there() {
    let world = World::new();
    let mut ahead = Ahead::new(&stands(FLAT));
    ask(&mut ahead, 1..=3);
    ahead.go(Some(&world.mover()));
    // Something was in the way that a guest does not know.
    let held = stands([FLAT[0], FLAT[1] - 30.0, FLAT[2]]);
    ahead.tick(&held, Some(1), TICK);
    ask(&mut ahead, [4]);
    let wanted = running(&world, held.position.xyz()).nth(3).unwrap();
    assert_eq!(ahead.go(Some(&world.mover())).rows, [wanted]);
}

#[test]
fn a_simulation_that_is_a_tick_behind_moves_nobody_unless_it_stays_so() {
    let world = World::new();
    let rows: Vec<_> = running(&world, FLAT).take(100).collect();
    let mut ahead = Ahead::new(&rows[0]);
    ask(&mut ahead, 1..=3);
    ahead.go(Some(&world.mover()));
    for number in 1..=40 {
        ahead.tick(&rows[number - 1], Some(number as u64), TICK);
        ask(&mut ahead, [number as u64 + 3]);
        let row = ahead.go(Some(&world.mover())).rows[0];
        // Half a second is thirty answers.
        let behind = usize::from(number > 30);
        assert_eq!(row, rows[number + 3 - behind], "{number}");
    }
}

#[test]
fn an_answer_that_fits_again_begins_the_half_second_anew() {
    let world = World::new();
    let rows: Vec<_> = running(&world, FLAT).take(100).collect();
    let mut ahead = Ahead::new(&rows[0]);
    ask(&mut ahead, 1..=3);
    ahead.go(Some(&world.mover()));
    for number in 1..=60 {
        // Every tenth tick has two wishes at once, and then the simulation is where it should be.
        let behind = usize::from(number % 10 != 0);
        ahead.tick(&rows[number - behind], Some(number as u64), TICK);
        ask(&mut ahead, [number as u64 + 3]);
        let row = ahead.go(Some(&world.mover())).rows[0];
        assert_eq!(row, rows[number + 3], "{number}");
    }
}

#[test]
fn when_everything_is_answered_even_a_small_difference_counts() {
    let world = World::new();
    let rows: Vec<_> = running(&world, FLAT).take(4).collect();
    let mut ahead = Ahead::new(&rows[0]);
    ask(&mut ahead, 1..=2);
    ahead.go(Some(&world.mover()));
    ahead.tick(&rows[1], Some(2), TICK);
    ask(&mut ahead, [3]);
    assert_eq!(ahead.go(Some(&world.mover())).rows, [rows[2]]);
}

#[test]
fn a_door_and_another_space_are_seen_at_once() {
    let mut world = World::new();
    let mut ahead = Ahead::new(&stands(FLAT));
    ask(&mut ahead, 1..=2);
    ahead.go(Some(&world.mover()));
    // Another player opened the door: no wish of this one is answered with it, and no wish is new.
    let there = stands(TO_THE_STEPS);
    assert_eq!(ahead.tick(&there, None, TICK), 0);
    let goes_on = |from: [f32; 3], ticks| Steps {
        rows: vec![running(&World::new(), from).nth(ticks).unwrap()],
        at_once: true,
    };
    let steps = ahead.go(Some(&world.mover()));
    assert_eq!(steps, goes_on(TO_THE_STEPS, 2));
    // The next space has nearly the same place.
    let near = [TO_THE_STEPS[0] + 10.0, TO_THE_STEPS[1], TO_THE_STEPS[2]];
    ahead.tick(&stands(near), None, TICK);
    world.space = nvsim_testkit::id(0, 9);
    let steps = ahead.go(Some(&world.mover()));
    assert_eq!(steps, goes_on(near, 2));
    ask(&mut ahead, [3]);
    assert!(!ahead.go(Some(&world.mover())).at_once);
    // A door that comes with the last answer was seen with its row.
    ahead.tick(&stands(FLAT), Some(3), TICK);
    ask(&mut ahead, [4]);
    assert!(!ahead.go(Some(&world.mover())).at_once);
}

#[test]
fn without_a_mover_nothing_is_worked_out_and_nothing_waits() {
    let world = World::new();
    let mut ahead = Ahead::new(&stands(FLAT));
    ask(&mut ahead, 1..=2);
    ahead.go(Some(&world.mover()));
    ask(&mut ahead, 3..=4);
    // Somebody pushes the body before the world rests, and no wish is answered with it.
    let row = stands([FLAT[0], FLAT[1] + 20.0, FLAT[2]]);
    ahead.tick(&row, None, TICK);
    let steps = ahead.go(None);
    assert_eq!(steps.rows, [row; 2]);
    assert!(!steps.at_once && !ahead.waits());
    ahead.ask(5, STAND);
    assert_eq!(ahead.go(Some(&world.mover())).rows, [row]);
    // The wishes from before are answered later, and move nobody a second time.
    assert_eq!(ahead.tick(&row, Some(3), TICK), 0);
    assert_eq!(ahead.go(Some(&world.mover())), Steps::default());
}

#[test]
fn a_simulation_that_never_answers_costs_no_more_than_ten_seconds_of_wishes() {
    let mut ahead = Ahead::new(&stands(FLAT));
    ask(&mut ahead, 1..=1000);
    assert_eq!(numbers(&ahead), (601..=1000).collect::<Vec<_>>());
}

/// A guest at the longest delay, in a cell with 206 boxes. Every answer is another one than was worked out, so all wishes
/// are worked out again in every tick.
#[test]
#[ignore = "a measurement: cargo test -p nvengine-actors --lib -- --ignored --nocapture longest"]
fn the_longest_delay_fits_into_a_frame() {
    const TICKS: u32 = 2000;
    let world = World::new();
    let rows = [0.0, 60.0].map(|aside| stands([FLAT[0] + 200.0, FLAT[1] + 650.0 + aside, FLAT[2]]));
    for (what, are_right) in [
        ("as expected", true),
        ("another place in every tick", false),
    ] {
        let mut ahead = Ahead::new(&rows[0]);
        ask(&mut ahead, 1..=MOST as u64);
        ahead.go(Some(&world.mover()));
        let begin = Instant::now();
        for tick in 1..=TICKS {
            let number = u64::from(tick);
            let row = if are_right {
                with(&rows[0], ahead.waiting[0].after.unwrap())
            } else {
                rows[tick as usize % 2]
            };
            ahead.tick(&row, Some(number), TICK);
            ahead.ask(number + MOST as u64, if are_right { STAND } else { RUN });
            assert_eq!(ahead.go(Some(&world.mover())).rows.len(), 1);
        }
        let tick = begin.elapsed().as_secs_f64() * 1000.0 / f64::from(TICKS);
        println!("{MOST} wishes, {what}: {tick:.3} ms in a frame with a tick");
        // The README has the numbers. A frame of 60 in a second has 16.7 ms.
        assert!(tick < 16.7);
    }
}
