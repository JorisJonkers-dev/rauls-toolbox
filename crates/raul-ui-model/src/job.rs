// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The job events of view model, and the table that keeps them in order.

use crate::error::ExitClass;
use serde::{Deserialize, Serialize};

/// Identifies a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct JobId(pub u64);

/// How a job ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// It did what was asked.
    Completed,
    /// A dry run: nothing was written.
    DryRun,
    /// A failed step was undone; nothing is left behind.
    RolledBack,
    /// A step failed and the partial result was kept so the run can continue.
    KeptPartial,
    /// It was refused before anything changed.
    Refused,
    /// It failed and the state is not known to be clean (needs a decision).
    Failed,
    /// It was stopped on request before it wrote anything, so nothing is left behind. A stopped job that
    /// writes ends as what the command reported ([`Outcome::RolledBack`], [`Outcome::KeptPartial`]) or, when it
    /// was cut off before it could report, as [`Outcome::Failed`].
    Cancelled,
}

impl Outcome {
    /// What a screen says of it.
    pub fn words(self) -> &'static str {
        match self {
            Self::Completed => "Done",
            Self::DryRun => "Dry run: nothing was written",
            Self::RolledBack => "Failed and undone: nothing is left behind",
            Self::KeptPartial => "Stopped part way: the finished steps are kept",
            Self::Refused => "Refused: nothing was changed",
            Self::Failed => "Failed: the state is not known, run the Doctor",
            Self::Cancelled => "Cancelled: nothing was written",
        }
    }
}

/// What a job reports. Events of one job carry a `seq` that grows; a stale or repeated one is dropped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobEvent {
    /// The job exists.
    Started {
        /// The job.
        id: JobId,
        /// The operation, as its command words (`setup`).
        op: String,
        /// Whether the job writes to the Instance (a dry run and a read do not).
        writes: bool,
        /// Whether Cancel is offered.
        cancellable: bool,
    },
    /// Progress in a phase.
    Progress {
        /// The job.
        id: JobId,
        /// Order of the event.
        seq: u64,
        /// The phase in words.
        phase: String,
        /// Units done.
        done: u64,
        /// Units in all; `None` is "no estimate yet".
        total: Option<u64>,
        /// A line to show.
        message: Option<String>,
        /// The minutes the job still needs, when its Component estimates them; kept from the last estimate when an
        /// event has none.
        #[serde(default)]
        minutes_left: Option<u64>,
    },
    /// A log line (never game data).
    Log {
        /// The job.
        id: JobId,
        /// Order of the event.
        seq: u64,
        /// The line.
        line: String,
    },
    /// The job is over.
    Finished {
        /// The job.
        id: JobId,
        /// Order of the event.
        seq: u64,
        /// How it ended.
        outcome: Outcome,
        /// The exit class.
        exit: ExitClass,
    },
}

impl JobEvent {
    /// The event as it counts for a command that `command_writes`, or only reads. A stream's `started` line says only
    /// whether the run is a dry run, so for a read it must not take the single writer slot.
    #[must_use]
    pub fn of_command(mut self, command_writes: bool) -> Self {
        if let Self::Started { writes, .. } = &mut self {
            *writes &= command_writes;
        }
        self
    }
}

/// The state of a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobState {
    /// Going.
    Running,
    /// Cancel was requested; waiting for the job to finish.
    Cancelling,
    /// Over.
    Finished(Outcome),
}

/// What a screen shows of one job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobView {
    /// The job.
    pub id: JobId,
    /// The operation.
    pub op: String,
    /// Whether the job writes to the Instance.
    pub writes: bool,
    /// Whether Cancel is offered.
    pub cancellable: bool,
    /// The state.
    pub state: JobState,
    /// The phase.
    pub phase: String,
    /// Units done.
    pub done: u64,
    /// Units in all.
    pub total: Option<u64>,
    /// The minutes the job still needs, as its Component last estimated them; `None` until it has.
    pub minutes_left: Option<u64>,
    /// The last lines.
    pub log_tail: Vec<String>,
    /// What a job has finished with, one name for each line `landed: <name>` it logged (a download names each Mod
    /// whose file came in). Unlike `log_tail` it is not cut short, so a page that looks only now and then misses none.
    pub landed: Vec<String>,
    /// The files that failed to come, with the words the command gave (`failed: <file>: <why>` lines), none cut short.
    pub failures: Vec<(String, String)>,
    /// The Mods whose file was there already (`there: <name>` lines), none cut short; each is in `landed` too.
    pub there: Vec<String>,
    /// The mods whose file could not be chosen, with why (`unresolved: <mod>: <why>` lines), none cut short.
    pub unresolved: Vec<(String, String)>,
    /// Where a download stands, as its last `tally` said; `None` before the first. Done, skipped, failed and by hand
    /// add up with what is left to the total, so a progress bar can draw them as segments.
    pub tally: Option<Tally>,
    /// The files the job skipped (`skipped: <file>` lines), none cut short.
    pub skipped: Vec<String>,
    /// The exit class once finished.
    pub exit: Option<ExitClass>,
    last_seq: u64,
}

impl JobView {
    /// The share of the job done, when its total is known and above zero: what the progress bar fills.
    #[must_use]
    pub fn progress_fraction(&self) -> Option<f32> {
        // A download's own tally counts every file with the same total as the bar and the words: done, already there,
        // failed and by hand over all. While files are still being looked up, the look-up's own count is the progress.
        if let Some(t) = self.tally.filter(|t| t.total > 0)
            && !self.phase.starts_with("Looking up")
        {
            #[allow(clippy::cast_precision_loss)]
            let seen = (t.done + t.skipped + t.failed + t.by_hand).min(t.total) as f32;
            #[allow(clippy::cast_precision_loss)]
            return Some(seen / t.total as f32);
        }
        let total = self.total.filter(|t| *t > 0)?;
        #[allow(clippy::cast_precision_loss)]
        Some(self.done.min(total) as f32 / total as f32)
    }

    /// The counts of a job that reports files one by one, for the segmented bar: the files finished, skipped and
    /// failed over the files in all. `None` while the total is unknown.
    #[must_use]
    pub fn counts(&self) -> Option<crate::progress::Counts> {
        // A download's own tally is exact (done excludes failed and skipped), so it wins when the command sent one.
        if let Some(t) = self.tally.filter(|t| t.total > 0) {
            return Some(crate::progress::Counts {
                done: t.done,
                skipped: t.skipped,
                failed: t.failed,
                total: t.total,
            });
        }
        let total = self.total.filter(|t| *t > 0)?;
        Some(crate::progress::Counts {
            done: self.done,
            skipped: self.skipped.len() as u64,
            failed: self.failures.len() as u64,
            total,
        })
    }

    /// "12 of 63", or "no estimate yet": the text form of the progress.
    pub fn progress_text(&self) -> String {
        match self.total {
            Some(t) => format!("{} of {t}", self.done),
            None => "no estimate yet".to_owned(),
        }
    }
}

const LOG_TAIL: usize = 200;

/// The refusals of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobError {
    /// Another job that writes holds the Instance.
    Busy(JobId),
    /// No job with this id.
    Unknown(JobId),
    /// The job is already over or already cancelling.
    NotCancellable(JobId),
}

/// What happened to an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applied {
    /// It changed the table.
    Yes,
    /// It was stale, repeated or for a job that is over, and was dropped.
    Dropped,
}

/// The job table: one writing job at a time, ordered events.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobTable {
    jobs: Vec<JobView>,
}

impl JobTable {
    /// The jobs, oldest first.
    pub fn jobs(&self) -> &[JobView] {
        &self.jobs
    }

    /// One job.
    pub fn get(&self, id: JobId) -> Option<&JobView> {
        self.jobs.iter().find(|j| j.id == id)
    }

    /// The job that is running and writes, if any.
    pub fn writing(&self) -> Option<JobId> {
        self.jobs
            .iter()
            .find(|j| matches!(j.state, JobState::Running | JobState::Cancelling) && j.writes)
            .map(|j| j.id)
    }

    /// Refuses a second writing job (`ViewError::Busy`).
    ///
    /// # Errors
    /// [`JobError::Busy`] with the job that holds the Instance.
    pub fn check_can_start_writer(&self) -> Result<(), JobError> {
        self.writing().map_or(Ok(()), |id| Err(JobError::Busy(id)))
    }

    /// Asks a job to stop. The state is `Cancelling` until its `Finished` arrives.
    ///
    /// # Errors
    /// [`JobError::Unknown`] or [`JobError::NotCancellable`].
    pub fn request_cancel(&mut self, id: JobId) -> Result<(), JobError> {
        let job = self
            .jobs
            .iter_mut()
            .find(|j| j.id == id)
            .ok_or(JobError::Unknown(id))?;
        if job.state != JobState::Running || !job.cancellable {
            return Err(JobError::NotCancellable(id));
        }
        job.state = JobState::Cancelling;
        Ok(())
    }

    /// Applies one event. Events for a finished job, repeats and events that arrive out of order are dropped, so
    /// a late event after cancel cannot revive a job.
    pub fn apply(&mut self, event: JobEvent) -> Applied {
        match event {
            JobEvent::Started {
                id,
                op,
                writes,
                cancellable,
            } => {
                if self.get(id).is_some() {
                    return Applied::Dropped;
                }
                self.jobs.push(JobView {
                    id,
                    op,
                    writes,
                    cancellable,
                    state: JobState::Running,
                    phase: String::new(),
                    done: 0,
                    total: None,
                    minutes_left: None,
                    log_tail: Vec::new(),
                    landed: Vec::new(),
                    failures: Vec::new(),
                    there: Vec::new(),
                    unresolved: Vec::new(),
                    tally: None,
                    skipped: Vec::new(),
                    exit: None,
                    last_seq: 0,
                });
                Applied::Yes
            }
            JobEvent::Progress {
                id,
                seq,
                phase,
                done,
                total,
                message,
                minutes_left,
            } => self.with_live(id, seq, |j| {
                j.phase = phase;
                // An event without a total says nothing about the count: the last known count and total stand, so a
                // bar that has had a fraction stays determinate (a phase that starts, a message-only line).
                if total.is_some() {
                    j.done = done;
                    j.total = total;
                }
                // A phase that starts has no estimate of its own: the last one stands until a new one comes.
                if minutes_left.is_some() {
                    j.minutes_left = minutes_left;
                }
                if let Some(m) = message {
                    push_log(j, m);
                }
            }),
            JobEvent::Log { id, seq, line } => self.with_live(id, seq, |j| push_log(j, line)),
            JobEvent::Finished {
                id,
                seq,
                outcome,
                exit,
            } => self.with_live(id, seq, |j| {
                j.state = JobState::Finished(outcome);
                j.exit = Some(exit);
            }),
        }
    }

    fn with_live(&mut self, id: JobId, seq: u64, f: impl FnOnce(&mut JobView)) -> Applied {
        match self.jobs.iter_mut().find(|j| j.id == id) {
            Some(j) if !matches!(j.state, JobState::Finished(_)) && seq > j.last_seq => {
                j.last_seq = seq;
                f(j);
                Applied::Yes
            }
            _ => Applied::Dropped,
        }
    }
}

/// The events of a command that streams nothing: `Started`, one `Log` per line and `Finished`, in order. This is
/// the fallback for a long command that prints one report at the end, so its job still shows in the table.
pub fn final_record(
    id: JobId,
    op: &str,
    writes: bool,
    outcome: Outcome,
    exit: ExitClass,
    lines: &[String],
) -> Vec<JobEvent> {
    let mut events = vec![JobEvent::Started {
        id,
        op: op.to_owned(),
        writes,
        cancellable: false,
    }];
    let mut seq = 0;
    for line in lines {
        seq += 1;
        events.push(JobEvent::Log {
            id,
            seq,
            line: line.clone(),
        });
    }
    events.push(JobEvent::Finished {
        id,
        seq: seq + 1,
        outcome,
        exit,
    });
    events
}

/// The start of the line that carries a download's tally: `tally: <done> <skipped> <failed> <by hand> <total>`.
pub const TALLY_PREFIX: &str = "tally:";

/// How far a download of files has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Tally {
    /// Fetched and checked in this run.
    pub done: u64,
    /// There already, so not fetched.
    pub skipped: u64,
    /// Failed.
    pub failed: u64,
    /// Left for a hand download.
    pub by_hand: u64,
    /// All files of the run, those skipped included.
    pub total: u64,
}

/// The start of a log line that names a finished item: see [`JobView::landed`].
pub const LANDED_PREFIX: &str = "landed: ";

/// The start of a log line that names a Mod whose file was there already: it counts as landed too, and is kept apart
/// in [`JobView::there`] for the summary of the run.
pub const THERE_PREFIX: &str = "there: ";

fn push_log(job: &mut JobView, line: String) {
    if let Some(rest) = line.strip_prefix(TALLY_PREFIX) {
        let n: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|t| t.parse().ok())
            .collect();
        if let [done, skipped, failed, by_hand, total] = n[..] {
            job.tally = Some(Tally {
                done,
                skipped,
                failed,
                by_hand,
                total,
            });
        }
        // A tally is a count, not a line to read: it does not fill the log.
        return;
    }
    if let Some((file, why)) = line
        .strip_prefix("failed: ")
        .and_then(|r| r.split_once(": "))
    {
        job.failures.push((file.to_owned(), why.to_owned()));
    }
    if let Some((who, why)) = line
        .strip_prefix("unresolved: ")
        .and_then(|r| r.split_once(": "))
    {
        job.unresolved.push((who.to_owned(), why.to_owned()));
    }
    if let Some(file) = line.strip_prefix("skipped: ") {
        job.skipped.push(file.to_owned());
    }
    if let Some(name) = line.strip_prefix(LANDED_PREFIX) {
        job.landed.push(name.to_owned());
    }
    if let Some(name) = line.strip_prefix(THERE_PREFIX) {
        job.there.push(name.to_owned());
        job.landed.push(name.to_owned());
    }
    job.log_tail.push(line);
    if job.log_tail.len() > LOG_TAIL {
        job.log_tail.remove(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started(table: &mut JobTable, id: u64) {
        let applied = table.apply(JobEvent::Started {
            id: JobId(id),
            op: "setup".into(),
            writes: true,
            cancellable: true,
        });
        assert_eq!(applied, Applied::Yes);
    }

    fn progress(id: u64, seq: u64, done: u64) -> JobEvent {
        JobEvent::Progress {
            id: JobId(id),
            seq,
            phase: "init".into(),
            done,
            total: Some(5),
            message: Some(format!("step {done}")),
            minutes_left: None,
        }
    }

    #[test]
    fn the_minutes_left_stay_until_a_new_estimate_comes() {
        let mut t = JobTable::default();
        started(&mut t, 1);
        assert_eq!(t.get(JobId(1)).unwrap().minutes_left, None);
        let with = |seq, minutes_left| JobEvent::Progress {
            id: JobId(1),
            seq,
            phase: "terrain".into(),
            done: 1,
            total: Some(5),
            message: None,
            minutes_left,
        };
        t.apply(with(1, Some(12)));
        assert_eq!(t.get(JobId(1)).unwrap().minutes_left, Some(12));
        t.apply(with(2, None));
        assert_eq!(
            t.get(JobId(1)).unwrap().minutes_left,
            Some(12),
            "a phase that starts has no estimate of its own"
        );
        t.apply(with(3, Some(11)));
        assert_eq!(t.get(JobId(1)).unwrap().minutes_left, Some(11));
    }

    #[test]
    fn a_known_fraction_is_not_dropped_by_an_event_without_a_total() {
        let mut t = JobTable::default();
        started(&mut t, 1);
        t.apply(progress(1, 1, 2));
        assert_eq!(t.get(JobId(1)).unwrap().progress_fraction(), Some(0.4));
        // A phase starting, and a message-only line, carry no total: the bar must stay determinate.
        t.apply(JobEvent::Progress {
            id: JobId(1),
            seq: 2,
            phase: "init".into(),
            done: 0,
            total: None,
            message: Some("Building".into()),
            minutes_left: None,
        });
        let j = t.get(JobId(1)).unwrap();
        assert_eq!(j.total, Some(5), "the total the job reported stays");
        assert_eq!(j.done, 2, "the last count stays");
        assert_eq!(j.progress_fraction(), Some(0.4));
        assert_eq!(j.progress_text(), "2 of 5");
    }

    #[test]
    fn a_job_without_any_total_has_no_fraction() {
        let mut t = JobTable::default();
        started(&mut t, 1);
        t.apply(JobEvent::Progress {
            id: JobId(1),
            seq: 1,
            phase: "init".into(),
            done: 0,
            total: None,
            message: None,
            minutes_left: None,
        });
        assert_eq!(t.get(JobId(1)).unwrap().progress_fraction(), None);
    }

    #[test]
    fn a_cancelled_job_finishes_from_cancelling_and_late_events_are_dropped() {
        let mut t = JobTable::default();
        started(&mut t, 1);
        t.request_cancel(JobId(1)).unwrap();
        assert_eq!(t.writing(), Some(JobId(1)), "still holds the Instance");
        for (seq, outcome) in [(2, Outcome::Cancelled), (3, Outcome::Failed)] {
            let applied = t.apply(JobEvent::Finished {
                id: JobId(1),
                seq,
                outcome,
                exit: ExitClass::Ok,
            });
            assert_eq!(
                applied,
                if seq == 2 {
                    Applied::Yes
                } else {
                    Applied::Dropped
                }
            );
        }
        assert_eq!(
            t.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Cancelled)
        );
        assert!(t.writing().is_none());
        assert!(Outcome::Cancelled.words().contains("Cancelled"));
        assert!(Outcome::Failed.words().contains("Doctor"));
    }

    #[test]
    fn events_are_ordered_and_deduplicated() {
        let mut t = JobTable::default();
        started(&mut t, 1);
        assert_eq!(
            t.apply(JobEvent::Started {
                id: JobId(1),
                op: "x".into(),
                writes: false,
                cancellable: false
            }),
            Applied::Dropped
        );
        assert_eq!(t.apply(progress(1, 2, 2)), Applied::Yes);
        assert_eq!(t.apply(progress(1, 1, 1)), Applied::Dropped);
        assert_eq!(t.apply(progress(1, 2, 2)), Applied::Dropped);
        let j = t.get(JobId(1)).unwrap();
        assert_eq!(j.done, 2);
        assert_eq!(j.progress_text(), "2 of 5");
    }

    #[test]
    fn late_event_after_finish_is_ignored() {
        let mut t = JobTable::default();
        started(&mut t, 1);
        t.apply(JobEvent::Finished {
            id: JobId(1),
            seq: 3,
            outcome: Outcome::RolledBack,
            exit: ExitClass::StepFailedRolledBack,
        });
        assert_eq!(t.apply(progress(1, 4, 4)), Applied::Dropped);
        assert_eq!(
            t.apply(JobEvent::Log {
                id: JobId(1),
                seq: 9,
                line: "x".into()
            }),
            Applied::Dropped
        );
        let j = t.get(JobId(1)).unwrap();
        assert_eq!(j.state, JobState::Finished(Outcome::RolledBack));
        assert_eq!(j.exit, Some(ExitClass::StepFailedRolledBack));
        assert!(t.writing().is_none());
    }

    #[test]
    fn one_writer_at_a_time_and_cancel_is_a_request() {
        let mut t = JobTable::default();
        assert!(t.check_can_start_writer().is_ok());
        started(&mut t, 1);
        assert_eq!(t.check_can_start_writer(), Err(JobError::Busy(JobId(1))));
        assert_eq!(t.request_cancel(JobId(2)), Err(JobError::Unknown(JobId(2))));
        t.request_cancel(JobId(1)).unwrap();
        assert_eq!(t.get(JobId(1)).unwrap().state, JobState::Cancelling);
        assert_eq!(
            t.request_cancel(JobId(1)),
            Err(JobError::NotCancellable(JobId(1)))
        );
        assert_eq!(t.writing(), Some(JobId(1)));
        t.apply(JobEvent::Finished {
            id: JobId(1),
            seq: 1,
            outcome: Outcome::Completed,
            exit: ExitClass::Ok,
        });
        assert!(t.check_can_start_writer().is_ok());
    }

    #[test]
    fn only_a_command_that_writes_can_start_as_a_writer() {
        let started = |writes| JobEvent::Started {
            id: JobId(1),
            op: "lod".into(),
            writes,
            cancellable: true,
        };
        assert_eq!(started(true).of_command(false), started(false));
        assert_eq!(started(true).of_command(true), started(true));
        assert_eq!(
            started(false).of_command(true),
            started(false),
            "a dry run of a writing command writes nothing"
        );
        assert_eq!(progress(1, 1, 1).of_command(false), progress(1, 1, 1));
    }

    #[test]
    fn a_final_record_runs_a_job_from_start_to_finish() {
        let mut t = JobTable::default();
        for e in final_record(
            JobId(3),
            "sort",
            true,
            Outcome::RolledBack,
            ExitClass::StepFailedRolledBack,
            &["a".to_owned(), "b".to_owned()],
        ) {
            assert_eq!(t.apply(e), Applied::Yes);
        }
        let j = t.get(JobId(3)).unwrap();
        assert_eq!(j.log_tail, ["a", "b"]);
        assert_eq!(j.state, JobState::Finished(Outcome::RolledBack));
        assert!(t.writing().is_none());
    }

    #[test]
    fn log_tail_is_bounded_and_progress_without_total_has_text() {
        let mut t = JobTable::default();
        started(&mut t, 1);
        for i in 1..=210 {
            t.apply(JobEvent::Log {
                id: JobId(1),
                seq: i,
                line: format!("l{i}"),
            });
        }
        let j = t.get(JobId(1)).unwrap();
        assert_eq!(j.log_tail.len(), 200);
        assert_eq!(j.log_tail[0], "l11");
        assert_eq!(j.progress_text(), "no estimate yet");
        assert_eq!(t.jobs().len(), 1);
    }
}
