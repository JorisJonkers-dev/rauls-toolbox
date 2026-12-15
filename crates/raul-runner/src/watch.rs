// SPDX-License-Identifier: GPL-3.0-only
//! The rules that decide when a running program is stopped: the output cap, the timeout, a stop request and the grace
//! period after one. They are pure: they get the time as a [`Duration`] read from a [`nvbase_time::Monotonic`] clock,
//! and answer what to do, so a test drives time itself and no program has to run or to be raced.

use std::time::Duration;

/// Where a stop stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Stop {
    /// Nobody asked.
    None,
    /// The group was asked to end at this time of the clock.
    Asked(Duration),
    /// The group was forced to end, for this reason (`None` for a stop request whose grace ran out).
    Forced(Option<String>),
}

/// What the runner does to the program's group after a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signal {
    /// Nothing.
    Nothing,
    /// Ask it to end.
    Ask,
    /// Force it to end.
    Force,
}

/// The limits of one run, and the times they were set at.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Watch {
    /// The clock's time when the timeout runs out; `None` for no deadline.
    pub deadline: Option<Duration>,
    /// The timeout, for the words of the failure.
    pub timeout: Duration,
    /// The output cap, for the words of the failure.
    pub max_output: usize,
    /// How long a stop request waits before it forces.
    pub grace: Duration,
}

impl Watch {
    /// The limits of a run that starts at `now`. A timeout too large to add is no deadline.
    pub(crate) fn new(
        now: Duration,
        timeout: Duration,
        max_output: usize,
        grace: Duration,
    ) -> Watch {
        Watch {
            deadline: now.checked_add(timeout),
            timeout,
            max_output,
            grace,
        }
    }

    fn timed_out(&self, now: Duration) -> bool {
        self.deadline.is_some_and(|d| now >= d)
    }

    /// The words of a failure because of the output cap.
    pub(crate) fn over_cap(&self) -> String {
        format!("it wrote more than the cap of {} bytes", self.max_output)
    }

    fn too_long(&self) -> String {
        format!("it ran longer than {:?}", self.timeout)
    }

    /// The next stop state and what to do about it. The output cap and the timeout force the group at once, a stop
    /// request asks it and forces it once the grace period has passed.
    pub(crate) fn step(
        &self,
        state: Stop,
        over: bool,
        stop_requested: bool,
        now: Duration,
    ) -> (Stop, Signal) {
        match state {
            Stop::None if over => (Stop::Forced(Some(self.over_cap())), Signal::Force),
            Stop::None if self.timed_out(now) => {
                (Stop::Forced(Some(self.too_long())), Signal::Force)
            }
            Stop::None if stop_requested => (Stop::Asked(now), Signal::Ask),
            Stop::Asked(at) if now.saturating_sub(at) >= self.grace => {
                (Stop::Forced(None), Signal::Force)
            }
            other => (other, Signal::Nothing),
        }
    }

    /// Why a run that collects its output (no stop request, no grace) must be ended now, if it must: the cap first,
    /// then a cancel of the whole job (with its words), then the timeout.
    pub(crate) fn reason_to_end(
        &self,
        over: bool,
        cancelled: Option<&str>,
        now: Duration,
    ) -> Option<String> {
        if over {
            Some(self.over_cap())
        } else if let Some(words) = cancelled {
            Some(words.to_owned())
        } else if self.timed_out(now) {
            Some(self.too_long())
        } else {
            None
        }
    }
}

/// Clocks for the tests of this crate that run a real program.
#[cfg(all(test, unix))]
pub(crate) mod fakes {
    use nvbase_time::Monotonic;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    /// A clock that moves one step every time it is read, whatever the real time is.
    #[derive(Debug)]
    pub(crate) struct Ticking {
        step: Duration,
        reads: AtomicU64,
    }

    impl Ticking {
        pub(crate) fn new(step: Duration) -> Ticking {
            Ticking {
                step,
                reads: AtomicU64::new(0),
            }
        }
    }

    impl Monotonic for Ticking {
        fn now(&self) -> Duration {
            let reads =
                u32::try_from(self.reads.fetch_add(1, Ordering::SeqCst)).unwrap_or(u32::MAX);
            self.step.saturating_mul(reads)
        }
    }

    /// A clock at zero until the program under test has made `gate` exist, and an hour after that: the program says
    /// when its timeout may run out, so the timeout cannot come before the program is ready for it.
    #[derive(Debug)]
    pub(crate) struct Gated(pub(crate) PathBuf);

    impl Monotonic for Gated {
        fn now(&self) -> Duration {
            if self.0.exists() {
                Duration::from_secs(3600)
            } else {
                Duration::ZERO
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_time::{ManualMonotonic, Monotonic};

    const SEC: Duration = Duration::from_secs(1);

    fn watch(clock: &ManualMonotonic, timeout: Duration) -> Watch {
        Watch::new(clock.now(), timeout, 1000, SEC)
    }

    #[test]
    fn nothing_happens_before_the_deadline() {
        let clock = ManualMonotonic::new();
        let w = watch(&clock, 10 * SEC);
        clock.advance(Duration::from_millis(9_999));
        assert_eq!(
            w.step(Stop::None, false, false, clock.now()),
            (Stop::None, Signal::Nothing)
        );
    }

    #[test]
    fn the_deadline_forces_the_group_and_says_how_long_it_was() {
        let clock = ManualMonotonic::new();
        let w = watch(&clock, 10 * SEC);
        clock.advance(10 * SEC);
        let (state, signal) = w.step(Stop::None, false, false, clock.now());
        assert_eq!(signal, Signal::Force);
        assert_eq!(
            state,
            Stop::Forced(Some("it ran longer than 10s".to_owned()))
        );
    }

    #[test]
    fn the_deadline_counts_from_the_time_the_run_started_at() {
        let clock = ManualMonotonic::new();
        clock.advance(100 * SEC);
        let w = watch(&clock, 5 * SEC);
        assert_eq!(w.deadline, Some(105 * SEC));
        clock.advance(4 * SEC);
        assert_eq!(
            w.step(Stop::None, false, false, clock.now()).1,
            Signal::Nothing
        );
        clock.advance(SEC);
        assert_eq!(
            w.step(Stop::None, false, false, clock.now()).1,
            Signal::Force
        );
    }

    #[test]
    fn a_timeout_too_large_to_add_is_no_deadline() {
        let clock = ManualMonotonic::new();
        clock.advance(SEC);
        let w = watch(&clock, Duration::MAX);
        assert_eq!(w.deadline, None);
        clock.advance(1000 * SEC);
        assert_eq!(
            w.step(Stop::None, false, false, clock.now()).1,
            Signal::Nothing
        );
    }

    #[test]
    fn the_cap_wins_over_the_deadline_and_a_stop_request() {
        let clock = ManualMonotonic::new();
        let w = watch(&clock, SEC);
        clock.advance(2 * SEC);
        let (state, signal) = w.step(Stop::None, true, true, clock.now());
        assert_eq!(signal, Signal::Force);
        assert_eq!(
            state,
            Stop::Forced(Some("it wrote more than the cap of 1000 bytes".to_owned()))
        );
    }

    #[test]
    fn the_deadline_wins_over_a_stop_request() {
        let clock = ManualMonotonic::new();
        let w = watch(&clock, SEC);
        clock.advance(SEC);
        let (state, _) = w.step(Stop::None, false, true, clock.now());
        assert!(matches!(state, Stop::Forced(Some(_))), "{state:?}");
    }

    #[test]
    fn a_stop_request_asks_first_and_forces_only_after_the_grace_period() {
        let clock = ManualMonotonic::new();
        let w = watch(&clock, 100 * SEC);
        clock.advance(3 * SEC);
        let (state, signal) = w.step(Stop::None, false, true, clock.now());
        assert_eq!((state.clone(), signal), (Stop::Asked(3 * SEC), Signal::Ask));
        // Asking again does nothing, and neither does waiting less than the grace.
        clock.advance(Duration::from_millis(999));
        let (state, signal) = w.step(state, false, true, clock.now());
        assert_eq!(
            (state.clone(), signal),
            (Stop::Asked(3 * SEC), Signal::Nothing)
        );
        clock.advance(Duration::from_millis(1));
        let (state, signal) = w.step(state, false, true, clock.now());
        assert_eq!((state, signal), (Stop::Forced(None), Signal::Force));
    }

    #[test]
    fn a_state_that_is_already_forced_stays_and_signals_nothing() {
        let clock = ManualMonotonic::new();
        let w = watch(&clock, SEC);
        clock.advance(50 * SEC);
        let forced = Stop::Forced(None);
        assert_eq!(
            w.step(forced.clone(), true, true, clock.now()),
            (forced, Signal::Nothing)
        );
    }

    #[test]
    fn a_run_that_collects_its_output_ends_for_the_cap_then_a_cancel_then_the_deadline() {
        let clock = ManualMonotonic::new();
        let w = watch(&clock, SEC);
        assert_eq!(w.reason_to_end(false, None, clock.now()), None);
        clock.advance(SEC);
        assert_eq!(
            w.reason_to_end(false, None, clock.now()),
            Some("it ran longer than 1s".to_owned())
        );
        assert_eq!(
            w.reason_to_end(false, Some("cancelled"), clock.now()),
            Some("cancelled".to_owned())
        );
        let reason = w
            .reason_to_end(true, Some("cancelled"), clock.now())
            .unwrap();
        assert!(reason.contains("cap of 1000"), "{reason}");
    }
}
