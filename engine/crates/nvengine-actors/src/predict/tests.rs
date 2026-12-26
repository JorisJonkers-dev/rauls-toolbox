// SPDX-License-Identifier: GPL-3.0-only

use super::*;

fn ask(ahead: &mut Ahead, numbers: impl IntoIterator<Item = u64>) {
    for number in numbers {
        ahead.ask(number);
    }
}

fn numbers(ahead: &Ahead) -> Vec<u64> {
    ahead.waiting.iter().copied().collect()
}

#[test]
fn a_wish_waits_until_a_tick_answers_its_number_or_a_higher_one() {
    let mut ahead = Ahead::default();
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
        ahead.tick(answered);
        assert_eq!(numbers(&ahead), left, "{answered:?}");
    }
}

#[test]
fn a_simulation_that_never_answers_costs_no_more_than_ten_seconds_of_wishes() {
    let mut ahead = Ahead::default();
    ask(&mut ahead, 1..=1000);
    assert_eq!(numbers(&ahead), (601..=1000).collect::<Vec<_>>());
}
