// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! A count shared by threads that must stay at or below a limit: the budget of items (files, records) that
//! the bounded readers of the data crates may keep for all the files of one run together.

use std::sync::atomic::{AtomicUsize, Ordering};

/// A count shared by threads that must stay at or below a limit, taken in chunks so that the threads rarely touch
/// it. With a chunk of 1 it is exact: an item is refused exactly when it would pass the limit.
#[derive(Debug)]
pub struct SharedBudget {
    used: AtomicUsize,
    limit: usize,
    chunk: usize,
}

impl SharedBudget {
    /// A budget of `limit` items, reserved `chunk` at a time.
    #[must_use]
    pub fn new(limit: usize, chunk: usize) -> Self {
        Self {
            used: AtomicUsize::new(0),
            limit,
            chunk: chunk.max(1),
        }
    }

    /// Items taken so far (reservations included).
    #[must_use]
    pub fn used(&self) -> usize {
        self.used.load(Ordering::Relaxed)
    }

    /// A reservation for one user of the budget.
    #[must_use]
    pub const fn holder(&self) -> Holder<'_> {
        Holder {
            budget: self,
            reserved: 0,
            count: 0,
        }
    }
}

/// What one reader has taken from a [`SharedBudget`]: it counts items and reserves a chunk whenever it runs out.
/// Dropping it gives back everything it reserved; [`Holder::keep`] keeps `kept` items and gives back the rest.
#[derive(Debug)]
pub struct Holder<'a> {
    budget: &'a SharedBudget,
    reserved: usize,
    count: usize,
}

impl Holder<'_> {
    /// Take one more item; false when the reservation it needs passes the limit (nothing is taken then).
    ///
    /// With a chunk of 1 this is exact. With a larger chunk it can refuse up to a chunk per holder early, so a
    /// caller that gets a refusal from a chunked budget repeats the work with a chunk of 1 to get the exact answer.
    pub fn take(&mut self) -> bool {
        if self.count == self.reserved {
            let chunk = self.budget.chunk;
            let before = self.budget.used.fetch_add(chunk, Ordering::Relaxed);
            if before.saturating_add(chunk) > self.budget.limit {
                self.budget.used.fetch_sub(chunk, Ordering::Relaxed);
                return false;
            }
            self.reserved += chunk;
        }
        self.count += 1;
        true
    }

    /// Items taken by this holder.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Keep `kept` items of the budget for good (at most what was taken) and give back the rest.
    pub fn keep(mut self, kept: usize) {
        let kept = kept.min(self.reserved);
        self.budget
            .used
            .fetch_sub(self.reserved - kept, Ordering::Relaxed);
        self.reserved = 0;
    }
}

impl Drop for Holder<'_> {
    fn drop(&mut self) {
        if self.reserved > 0 {
            self.budget.used.fetch_sub(self.reserved, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SharedBudget;

    #[test]
    fn an_exact_budget_refuses_exactly_the_item_past_the_limit() {
        let budget = SharedBudget::new(3, 1);
        let mut holder = budget.holder();
        assert!(holder.take() && holder.take() && holder.take());
        assert!(!holder.take());
        assert_eq!(holder.count(), 3);
    }

    #[test]
    fn dropping_a_holder_gives_its_reservation_back() {
        let budget = SharedBudget::new(10, 4);
        {
            let mut holder = budget.holder();
            assert!(holder.take());
        }
        assert_eq!(budget.used(), 0);
    }

    #[test]
    fn keeping_part_of_a_reservation_gives_the_rest_back() {
        let budget = SharedBudget::new(10, 4);
        let mut holder = budget.holder();
        for _ in 0..5 {
            assert!(holder.take());
        }
        holder.keep(2);
        assert_eq!(budget.used(), 2);
    }
}
