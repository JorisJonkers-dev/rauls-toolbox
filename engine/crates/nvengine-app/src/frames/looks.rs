// SPDX-License-Identifier: GPL-3.0-only

//! What the threads of a frame had of the processor while it went on.
//!
//! A frame can be late with nothing wrong in it: its threads were ready, and no processor was free. Nobody sees that in the
//! times of its parts. The system counts it for each thread, and the thread that watches looks at the two worlds and at the pool
//! that works for both of them, so it costs those nothing. Threads that load or read are not of a frame.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::clock::{Clock, Frame, Of, milliseconds};
use super::kernel::{Counters, Thread, named};

/// So many looks are kept: a frame that took longer than that is one whose beginning nobody knows.
const KEPT: usize = 4096;
/// How the threads of the pool begin with their names. The system keeps fifteen bytes of a name.
const POOL: &str = "Compute Task Po";
/// How often somebody looks whether the pool has more threads.
const SEEKS: Duration = Duration::from_secs(1);

/// How long threads were ready to run while a frame went on and no processor was free for them, in milliseconds. Another program
/// had it, or another thread of this one.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Waited {
    /// The main world.
    pub main: f64,
    /// The render world, which is the same thread when it has none of its own.
    pub render: f64,
    /// The one of the pool that waited longest.
    pub pool: f64,
}

impl Waited {
    /// The longest of them. So much the frame was late at least, when it was waiting for that thread.
    #[must_use]
    pub fn most(&self) -> f64 {
        self.main.max(self.render).max(self.pool)
    }
}

/// What they had at one moment.
#[derive(Debug, Clone, Default)]
struct Look {
    /// In milliseconds since the clock began.
    at: f64,
    of: [Counters; 2],
    /// How long each thread of the pool had waited, in the order in which they were found.
    pool: Vec<u64>,
}

/// The threads, and what they had at the last looks.
#[derive(Debug, Default)]
pub struct Looks {
    /// The threads of the two worlds, each with its number.
    pub threads: [Option<(u64, Thread)>; 2],
    /// Those of the pool. A new one comes last and none goes, so each keeps its place.
    pool: Vec<(u64, Thread)>,
    sought: Option<Instant>,
    kept: VecDeque<Look>,
}

impl Looks {
    /// Notes what all of them have now.
    pub fn looks(&mut self, clock: &Clock) {
        for (thread, of) in self.threads.iter_mut().zip([Of::Main, Of::Render]) {
            let number = clock.thread(of);
            if thread.as_ref().map(|(number, _)| *number) != number {
                *thread = number.map(|number| (number, Thread::of(number)));
            }
        }
        if self.sought.is_none_or(|sought| sought.elapsed() > SEEKS) {
            self.sought = Some(Instant::now());
            for number in named(POOL) {
                if self.pool.iter().all(|(known, _)| *known != number) {
                    self.pool.push((number, Thread::of(number)));
                }
            }
        }
        let of = [0, 1].map(|of| {
            let thread = self.threads[of].as_ref();
            thread.map_or(Counters::default(), |(_, thread)| thread.counters())
        });
        let pool = self.pool.iter().map(|(_, thread)| thread.waited());
        self.keeps(Look {
            pool: pool.collect(),
            of,
            at: clock.milliseconds(),
        });
    }

    fn keeps(&mut self, look: Look) {
        self.kept.push_back(look);
        if self.kept.len() > KEPT {
            self.kept.pop_front();
        }
    }

    /// What a frame got: from the last look before it to the first one after it. Nothing of the waiting when the system does not
    /// say it.
    pub fn during(&self, frame: &Frame) -> ([Counters; 2], Option<Waited>) {
        let ends = frame.begins + frame.took;
        let first = self.kept.partition_point(|look| look.at <= frame.begins);
        let last = self.kept.partition_point(|look| look.at < ends);
        let first = self.kept.get(first.saturating_sub(1));
        let last = self.kept.get(last).or(self.kept.back());
        let (Some(first), Some(last)) = (first, last) else {
            return Default::default();
        };
        let of = [0, 1].map(|of| last.of[of].since(&first.of[of]));
        // A thread that the system knows has run before.
        let is_known = last.of[0].ran > 0;
        // One that was found in between has waited since then, as far as anybody knows.
        let pool = last.pool.iter().zip(&first.pool);
        let pool = pool.map(|(now, before)| now.saturating_sub(*before));
        let waited = Waited {
            main: milliseconds(of[0].waited),
            render: milliseconds(of[1].waited),
            pool: milliseconds(pool.max().unwrap_or_default()),
        };
        (of, is_known.then_some(waited))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A look in which the main world has run so long and all have waited so long, in milliseconds.
    fn look(at: u32, ran: u64, waited: [u64; 2], pool: &[u64]) -> Look {
        let of = waited.map(|waited| Counters {
            ran: ran * 1_000_000,
            waited: waited * 1_000_000,
            read: 0,
        });
        Look {
            at: at.into(),
            of,
            pool: pool.iter().map(|waited| waited * 1_000_000).collect(),
        }
    }

    fn during(looks: &[Look], begins: f64, took: f64) -> Option<Waited> {
        let mut all = Looks::default();
        for look in looks {
            all.keeps(look.clone());
        }
        all.during(&Frame::new(1, begins, took)).1
    }

    #[test]
    fn a_frame_has_what_its_threads_waited_for_a_processor_while_it_went_on() {
        let looks = [
            look(0, 1, [5, 7], &[100, 40]),
            look(10, 9, [5, 7], &[100, 40]),
            // One of the pool waited 3 ms and the other 1. A third one was found.
            look(20, 12, [6, 7], &[103, 41, 900]),
            look(30, 14, [8, 9], &[150, 41, 900]),
        ];
        let frame = during(&looks, 11.0, 8.5).unwrap();
        let waited = Waited {
            main: 1.0,
            render: 0.0,
            pool: 3.0,
        };
        assert_eq!(frame, waited);
        assert!((frame.most() - 3.0).abs() < 1e-9);
        // The next one has what came after that, and nothing twice.
        let next = during(&looks, 20.0, 9.5).unwrap();
        assert!((next.pool - 47.0).abs() < 1e-9 && (next.main - 2.0).abs() < 1e-9);
    }

    #[test]
    fn nobody_knows_it_where_the_system_does_not_say_it() {
        let looks = [
            look(0, 0, [0, 0], &[]),
            look(10, 0, [0, 0], &[]),
            look(20, 0, [0, 0], &[]),
        ];
        assert_eq!(during(&looks, 11.0, 5.0), None);
        assert_eq!(during(&[], 11.0, 5.0), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_threads_of_the_pool_are_found_by_their_name() {
        let ends = std::sync::Arc::new(std::sync::Barrier::new(3));
        let begins = std::sync::Arc::new(std::sync::Barrier::new(3));
        let threads = ["Compute Task Pool (0)", "Async Compute Task Pool (0)"].map(|name| {
            let (begins, ends) = (begins.clone(), ends.clone());
            let thread = std::thread::Builder::new().name(name.to_owned());
            let waits = move || {
                begins.wait();
                ends.wait();
            };
            thread.spawn(waits).unwrap()
        });
        begins.wait();
        let clock = Clock::new();
        clock.begins();
        let mut looks = Looks::default();
        looks.looks(&clock);
        looks.looks(&clock);
        assert_eq!(looks.pool.len(), 1);
        let last = looks.kept.back().unwrap();
        assert_eq!(last.pool.len(), 1);
        assert!(last.of[0].ran > 0);
        ends.wait();
        for thread in threads {
            thread.join().unwrap();
        }
    }
}
