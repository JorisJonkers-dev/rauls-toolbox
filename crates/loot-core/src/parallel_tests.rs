// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
use super::*;
use loot_testkit::{covers, ids};

#[test]
fn map_returns_the_results_in_the_order_of_the_items_for_any_thread_count() {
    covers(&[ids::tool::cli::PARALLEL_SORT]);
    let items: Vec<u64> = (0..500).collect();
    let expected: Vec<u64> = items.iter().map(|x| x * x).collect();
    for threads in [1, 2, 3, 16, 64] {
        assert_eq!(
            map(&items, threads, |x| x * x),
            expected,
            "{threads} threads"
        );
    }
}

#[test]
fn map_of_no_items_is_empty() {
    let items: Vec<u8> = Vec::new();
    assert_eq!(map(&items, 8, |x| *x), Vec::<u8>::new());
}

#[test]
fn an_automatic_thread_count_is_at_least_one_and_at_most_the_cap() {
    let count = threads(0);
    assert!((1..=MAX_THREADS).contains(&count));
}

#[test]
fn a_requested_thread_count_is_used_as_given() {
    assert_eq!(threads(3), 3);
}

#[test]
fn a_chunked_budget_never_lets_the_total_pass_the_limit() {
    let budget = SharedBudget::new(1000, 64);
    let taken: Vec<usize> = map(&[(); 8], 8, |()| {
        let mut holder = budget.holder();
        while holder.take() {}
        let count = holder.count();
        holder.keep(count);
        count
    });
    assert!(taken.iter().sum::<usize>() <= 1000);
}
