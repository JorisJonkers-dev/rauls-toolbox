// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! What every long job shows beside its bar, as a video player does: the time taken at the left end, the time left
//! (`-9:12`) at the right end and one short step line. The time left is smoothed, so it does not jump back and
//! forth, and it never goes negative.

/// How much of a new prediction of the total time is taken in; the rest stays with the old one.
const SMOOTHING: f64 = 0.15;
/// The least share of the job that must be done before its pace says anything.
const MIN_FRACTION: f32 = 0.02;
/// The least time a job must have run before its pace says anything.
const MIN_ELAPSED_SECONDS: f64 = 3.0;

/// The words while no estimate exists yet.
pub const ESTIMATING: &str = "estimating";
/// The words once a job runs past its estimate; never a negative time.
pub const OVER_ESTIMATE: &str = "taking longer than expected";
/// What stands where the time left would be once under a second is left: never `-0:00`.
pub const ALMOST_DONE: &str = "almost done";

/// The time a job still needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Left {
    /// No estimate exists yet.
    #[default]
    Estimating,
    /// This many whole seconds.
    Seconds(u64),
    /// The job runs past its estimate.
    Over,
}

impl Left {
    /// The words at the right end of the bar: `-9:12`, `estimating` or `taking longer than expected`.
    pub fn words(self) -> String {
        match self {
            Self::Estimating => ESTIMATING.to_owned(),
            Self::Seconds(0 | 1) => ALMOST_DONE.to_owned(),
            Self::Seconds(s) => format!("-{}", clock(s)),
            Self::Over => OVER_ESTIMATE.to_owned(),
        }
    }
}

/// A time as a player shows it: `0:42`, `9:12`, `1:02:09`.
pub fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Everything the progress widget shows for one job.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JobProgress {
    /// How far the job is, `0.0..=1.0`; `None` while it has not said.
    pub fraction: Option<f32>,
    /// The seconds the job has run, when known.
    pub elapsed: Option<u64>,
    /// The time left.
    pub left: Left,
    /// The one short step line, such as `Step 2 of 5`.
    pub step: String,
    /// What a run that counts its items reports; `None` for a run that does not, which keeps the plain bar.
    pub counts: Option<Counts>,
}

/// The counts of a run over `total` items: how many are done, skipped and failed. What is left of the total is
/// still to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// The items done well.
    pub done: u64,
    /// The items skipped.
    pub skipped: u64,
    /// The items that failed.
    pub failed: u64,
    /// The items in all.
    pub total: u64,
}

impl Counts {
    /// The shares of the bar, in the order they are drawn from its left end: failed, skipped, done. Each is its count
    /// over the total, and together they never pass 1. `None` while the total is unknown (zero).
    #[allow(clippy::cast_precision_loss)]
    pub fn shares(&self) -> Option<[f32; 3]> {
        if self.total == 0 {
            return None;
        }
        let total = self.total as f32;
        let mut left = 1.0_f32;
        let mut share = |n: u64| {
            let s = (n as f32 / total).min(left);
            left -= s;
            s
        };
        Some([share(self.failed), share(self.skipped), share(self.done)])
    }
}

impl JobProgress {
    /// The percentage under the bar, `49 %`, when the job has a fraction.
    pub fn percent_words(&self) -> Option<String> {
        self.fraction
            .map(|f| format!("{} %", (f.clamp(0.0, 1.0) * 100.0).round()))
    }
}

/// Smooths the prediction of a job's total time.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Smoother {
    total: Option<f64>,
}

impl Smoother {
    /// An estimator that has seen nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes in the job's pace: `elapsed` seconds in, `fraction` done. A job too young or too little done says
    /// nothing, and a fraction of 1 or more ends the estimate.
    pub fn observe(&mut self, elapsed: f64, fraction: Option<f32>) {
        let Some(fraction) = fraction else { return };
        if fraction >= 1.0 {
            self.total = Some(elapsed);
        } else if fraction >= MIN_FRACTION && elapsed >= MIN_ELAPSED_SECONDS {
            self.blend(elapsed / f64::from(fraction));
        }
    }

    /// Takes in a time left that the job itself estimates (`left` seconds, `elapsed` seconds in).
    pub fn observe_left(&mut self, elapsed: f64, left: f64) {
        self.blend(elapsed + left.max(0.0));
    }

    fn blend(&mut self, predicted: f64) {
        self.total = Some(match self.total {
            Some(old) => old + (predicted - old) * SMOOTHING,
            None => predicted,
        });
    }

    /// The time left at `elapsed` seconds: estimating before any estimate, over once the estimate is passed.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn left(&self, elapsed: f64) -> Left {
        match self.total {
            None => Left::Estimating,
            Some(total) if elapsed >= total => Left::Over,
            Some(total) => Left::Seconds((total - elapsed).ceil() as u64),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_shows_minutes_and_seconds_and_hours_only_when_needed() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(42), "0:42");
        assert_eq!(clock(552), "9:12");
        assert_eq!(clock(3600 + 2 * 60 + 9), "1:02:09");
    }

    #[test]
    fn the_time_left_reads_as_a_player_shows_it() {
        assert_eq!(Left::Seconds(552).words(), "-9:12");
        assert_eq!(Left::Estimating.words(), "estimating");
        assert_eq!(Left::Over.words(), "taking longer than expected");
    }

    #[test]
    fn nothing_is_estimated_before_the_job_has_a_pace() {
        let mut s = Smoother::new();
        assert_eq!(s.left(0.0), Left::Estimating);
        s.observe(1.0, Some(0.5));
        s.observe(10.0, Some(0.001));
        s.observe(10.0, None);
        assert_eq!(s.left(10.0), Left::Estimating);
    }

    #[test]
    fn the_pace_gives_the_time_left() {
        let mut s = Smoother::new();
        s.observe(60.0, Some(0.25));
        assert_eq!(s.left(60.0), Left::Seconds(180));
        assert_eq!(s.left(100.0), Left::Seconds(140));
    }

    #[test]
    fn a_change_of_pace_moves_the_estimate_a_little_at_a_time() {
        let mut s = Smoother::new();
        s.observe(60.0, Some(0.25)); // total 240
        s.observe(70.0, Some(0.5)); // the pace says 140
        let Left::Seconds(left) = s.left(70.0) else {
            panic!("an estimate exists");
        };
        // Far from the 70 s the new pace alone gives, and close to the 170 s the old one gave.
        assert!((150..=170).contains(&left), "left {left}");
    }

    #[test]
    fn a_job_past_its_estimate_is_over_never_negative() {
        let mut s = Smoother::new();
        s.observe(60.0, Some(0.5)); // total 120
        assert_eq!(s.left(119.0), Left::Seconds(1));
        assert_eq!(s.left(120.0), Left::Over);
        assert_eq!(s.left(500.0), Left::Over);
    }

    #[test]
    fn a_time_left_the_job_names_is_taken_in_too() {
        let mut s = Smoother::new();
        s.observe_left(30.0, 90.0);
        assert_eq!(s.left(30.0), Left::Seconds(90));
        s.observe_left(31.0, -5.0);
        assert!(matches!(s.left(31.0), Left::Seconds(_)));
    }

    #[test]
    fn a_finished_job_has_no_time_left() {
        let mut s = Smoother::new();
        s.observe(60.0, Some(0.5));
        s.observe(90.0, Some(1.0));
        assert_eq!(s.left(90.0), Left::Over);
    }

    #[test]
    fn the_percentage_is_words_of_its_own() {
        let p = JobProgress {
            fraction: Some(0.486),
            ..JobProgress::default()
        };
        assert_eq!(p.percent_words().as_deref(), Some("49 %"));
        assert_eq!(JobProgress::default().percent_words(), None);
    }

    #[test]
    fn the_shares_of_the_counts_run_failed_skipped_done_and_never_pass_the_total() {
        let c = Counts {
            done: 5,
            skipped: 2,
            failed: 3,
            total: 20,
        };
        assert_eq!(c.shares(), Some([0.15, 0.1, 0.25]));
        let over = Counts {
            done: 30,
            skipped: 0,
            failed: 0,
            total: 20,
        };
        assert_eq!(over.shares().map(|s| s[2]), Some(1.0));
        assert_eq!(Counts::default().shares(), None);
    }
}
