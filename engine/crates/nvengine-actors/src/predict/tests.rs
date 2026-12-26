// SPDX-License-Identifier: GPL-3.0-only

//! The own body of a guest by itself. What a guest sees of it is in `src/own/late.rs`.

use super::made::{FLAT, RUN, World, stands, step};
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
        ahead.tick(&rows[0], answered);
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
    // To the bit what the simulation will say.
    assert_eq!(ahead.go(&world.mover()), rows[1..=3]);
    assert_eq!(ahead.go(&world.mover()), []);

    // The answers are what was expected, and nothing is worked out but the next wish.
    assert_eq!(ahead.tick(&rows[1], Some(1)), 0);
    assert_eq!(ahead.tick(&rows[2], Some(2)), 0);
    ask(&mut ahead, [4]);
    let asked = world.asked.get();
    assert_eq!(ahead.go(&world.mover()), rows[4..=4]);
    assert_eq!(world.asked.get(), asked + 1);
}

#[test]
fn a_wish_that_is_answered_before_a_picture_goes_on_with_the_row() {
    let world = World::new();
    let rows: Vec<_> = running(&world, FLAT).take(4).collect();
    let mut ahead = Ahead::new(&rows[0]);
    ask(&mut ahead, 1..=2);
    let ticks = [1, 2].map(|number| ahead.tick(&rows[number], Some(number as u64)));
    assert_eq!(ticks, [1, 1]);
    assert_eq!(ahead.tick(&rows[3], None), 1, "nobody waits for it");
}

#[test]
fn what_the_simulation_says_counts_and_the_rest_is_worked_out_from_there() {
    let world = World::new();
    let mut ahead = Ahead::new(&stands(FLAT));
    ask(&mut ahead, 1..=3);
    ahead.go(&world.mover());
    // Something was in the way that a guest does not know.
    let held = stands([FLAT[0], FLAT[1] - 30.0, FLAT[2]]);
    ahead.tick(&held, Some(1));
    ask(&mut ahead, [4]);
    let wanted = running(&world, held.position.xyz()).nth(3).unwrap();
    assert_eq!(ahead.go(&world.mover()), [wanted]);
}

#[test]
fn a_simulation_that_never_answers_costs_no_more_than_ten_seconds_of_wishes() {
    let mut ahead = Ahead::new(&stands(FLAT));
    ask(&mut ahead, 1..=1000);
    assert_eq!(numbers(&ahead), (601..=1000).collect::<Vec<_>>());
}
