// SPDX-License-Identifier: GPL-3.0-only

//! How many forms were looked at, for the tests that hold a tick to a limit. Without the feature `counted` nobody counts.

use std::cell::Cell;

thread_local! {
    /// By the thread, so that tests that run at once do not count each other. A tick runs on one thread.
    static LOOKED: Cell<u64> = const { Cell::new(0) };
}

/// How many forms this thread has looked at: each that was asked for by its id, and each id that a list of ids gave.
#[must_use]
pub fn forms_looked_at() -> u64 {
    LOOKED.get()
}

/// Counts one more.
pub(super) fn one() {
    LOOKED.set(LOOKED.get() + 1);
}
