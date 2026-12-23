// SPDX-License-Identifier: GPL-3.0-only
//! The way from the threads that log to the one that writes: bounded in bytes, so that a slow disk costs records and
//! not time or memory.

use std::collections::BTreeMap;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nvdiag_contract::log::Level;

/// The most bytes of events that wait for the writer.
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
/// How long a warning or an error waits for room.
pub const WAIT_FOR_ROOM: Duration = Duration::from_millis(50);

/// How many records of each level were lost.
pub type Lost = BTreeMap<&'static str, u64>;

struct State<T> {
    items: Vec<T>,
    bytes: usize,
    /// The number of the next record. A lost one has a number too, so a gap shows where it was.
    next: u64,
    lost: Lost,
    /// The writer has items that are not in the file yet.
    busy: bool,
    /// Nothing is taken in any more.
    closed: bool,
}

/// A queue with one reader.
pub struct Queue<T> {
    state: Mutex<State<T>>,
    /// Something came in, or the queue was closed.
    filled: Condvar,
    /// The writer took the items, or finished with them.
    emptied: Condvar,
    max_bytes: usize,
}

/// What the writer gets at once.
pub struct Batch<T> {
    pub items: Vec<T>,
    /// What was lost after these items, and the number of the record that says so.
    pub lost: Option<(u64, Lost)>,
    /// Nothing comes after this.
    pub last: bool,
}

impl<T> Queue<T> {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            state: Mutex::new(State {
                items: Vec::new(),
                bytes: 0,
                next: 0,
                lost: Lost::new(),
                busy: false,
                closed: false,
            }),
            filled: Condvar::new(),
            emptied: Condvar::new(),
            max_bytes,
        }
    }

    /// No code that can panic runs under this lock except `make`, which leaves the state whole.
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds what `make` returns for the number of the record. Returns false when there was no room: at once for
    /// `info` and below, after a short wait for `warn` and `error`.
    pub fn push(&self, level: Level, bytes: usize, make: impl FnOnce(u64) -> T) -> bool {
        // One item that is larger than the whole queue goes in when it is alone.
        let full = |state: &State<T>| {
            !state.closed && !state.items.is_empty() && state.bytes + bytes > self.max_bytes
        };
        let mut state = self.lock();
        if full(&state) && matches!(level, Level::Warn | Level::Error) {
            state = self
                .emptied
                .wait_timeout_while(state, WAIT_FOR_ROOM, |state| full(state))
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        if state.closed {
            return false;
        }
        let number = state.next;
        state.next += 1;
        if full(&state) {
            *state.lost.entry(level.as_str()).or_default() += 1;
            return false;
        }
        let item = make(number);
        state.items.push(item);
        state.bytes += bytes;
        drop(state);
        self.filled.notify_one();
        true
    }

    /// Waits until there is something, but not longer than `wait`, and takes everything. The writer calls [`Queue::done`]
    /// when it has dealt with the batch.
    pub fn take(&self, wait: Duration) -> Batch<T> {
        let mut state = self
            .filled
            .wait_timeout_while(self.lock(), wait, |state| {
                state.items.is_empty() && !state.closed
            })
            .unwrap_or_else(PoisonError::into_inner)
            .0;
        let items = std::mem::take(&mut state.items);
        state.bytes = 0;
        state.busy = true;
        let lost = std::mem::take(&mut state.lost);
        let lost = (!lost.is_empty()).then(|| {
            state.next += 1;
            (state.next - 1, lost)
        });
        let closed = state.closed;
        drop(state);
        self.emptied.notify_all();
        Batch {
            items,
            lost,
            last: closed,
        }
    }

    /// The writer is done with the batch it took.
    pub fn done(&self) {
        self.lock().busy = false;
        self.emptied.notify_all();
    }

    /// Waits until everything that is in the queue now is dealt with. Returns false when that takes longer than
    /// `limit`.
    pub fn flush(&self, limit: Duration) -> bool {
        let waited = self
            .emptied
            .wait_timeout_while(self.lock(), limit, |state| {
                state.busy || !state.items.is_empty()
            })
            .unwrap_or_else(PoisonError::into_inner);
        !waited.1.timed_out()
    }

    /// Takes nothing in from now on. What is in the queue is still written.
    pub fn close(&self) {
        self.lock().closed = true;
        self.filled.notify_all();
        self.emptied.notify_all();
    }

    /// The writer has gone: whatever is left is lost, and nobody waits for it.
    pub fn abandon(&self) {
        let mut state = self.lock();
        state.closed = true;
        state.busy = false;
        state.items = Vec::new();
        state.bytes = 0;
        drop(state);
        self.emptied.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdiag_testkit::{covers, ids};
    use std::time::Instant;

    const SOON: Duration = Duration::from_secs(5);

    #[test]
    fn without_a_writer_a_warning_returns_in_time_and_the_losses_are_counted() {
        covers(&[ids::log::run::RUN_LOG_BOUNDED]);
        let queue = Queue::new(10);
        assert!(queue.push(Level::Info, 8, |number| number));
        let start = Instant::now();
        assert!(!queue.push(Level::Info, 8, |number| number));
        assert!(!queue.push(Level::Debug, 8, |number| number));
        assert!(start.elapsed() < WAIT_FOR_ROOM);
        assert!(!queue.push(Level::Warn, 8, |number| number));
        assert!(start.elapsed() >= WAIT_FOR_ROOM);
        assert!(!queue.flush(Duration::from_millis(1)));

        let batch = queue.take(SOON);
        assert_eq!((batch.items, batch.last), (vec![0], false));
        let lost = Lost::from([("debug", 1), ("info", 1), ("warn", 1)]);
        assert_eq!(batch.lost, Some((4, lost)));
        assert!(
            queue.push(Level::Info, 80, |number| number),
            "alone it fits"
        );
        let batch = queue.take(SOON);
        assert_eq!((batch.items, batch.lost), (vec![5], None));
    }

    #[test]
    fn a_warning_gets_in_when_the_writer_makes_room() {
        let queue = Queue::new(1);
        queue.push(Level::Info, 1, |_| "first");
        std::thread::scope(|scope| {
            let warning = scope.spawn(|| queue.push(Level::Warn, 1, |_| "second"));
            std::thread::sleep(Duration::from_millis(5));
            assert_eq!(queue.take(SOON).items, ["first"]);
            assert!(warning.join().unwrap());
        });
        assert_eq!(queue.take(SOON).items, ["second"]);
    }

    #[test]
    fn a_flush_waits_for_the_writer_to_finish() {
        let queue = Queue::new(10);
        assert!(queue.flush(Duration::ZERO));
        queue.push(Level::Info, 1, |_| ());
        let _batch = queue.take(SOON);
        assert!(!queue.flush(Duration::from_millis(1)));
        queue.done();
        assert!(queue.flush(Duration::from_millis(1)));
    }

    #[test]
    fn a_closed_queue_gives_what_it_has_and_takes_nothing() {
        let queue = Queue::new(10);
        queue.push(Level::Info, 1, |_| ());
        queue.close();
        assert!(!queue.push(Level::Error, 1, |_| ()));
        let batch = queue.take(SOON);
        assert_eq!((batch.items.len(), batch.last), (1, true));
        queue.push(Level::Info, 1, |_| ());
        queue.abandon();
        assert!(queue.flush(Duration::ZERO));
    }

    #[test]
    fn an_empty_queue_gives_an_empty_batch_when_the_time_is_up() {
        let batch = Queue::<()>::new(1).take(Duration::ZERO);
        assert!(batch.items.is_empty() && batch.lost.is_none() && !batch.last);
    }
}
