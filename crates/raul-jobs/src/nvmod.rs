// SPDX-License-Identifier: GPL-3.0-only

//! Carries a job of `nvmod-api` into a job of this crate: its progress, its cancel, its error and its result.
//!
//! A job that reads calls [`carry`] in the closure of its entry. A job that changes something calls it twice: in its
//! plan with the dry run of the request, and in its apply without.

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::uniform::failure_of;
use nvmod_api::{JobError, Progress};
use nvmod_instance::{NotStaged, NvmodInstance};
use serde_json::json;

use crate::env::KnownInstance;

/// The failure of a job that reads the Staging tree of a Profile of the Instance called `instance`, when there is none:
/// `profile stage` comes first.
pub(crate) fn not_staged(instance: &str, missing: &NotStaged) -> Failure {
    Failure::refused(missing.to_string()).with_first(
        "profile_stage",
        json!({"instance": instance, "profile": missing.profile}),
    )
}

/// Refuses a Profile without a Staging tree, for a job that reads one. An Instance that cannot be opened and a Profile
/// that is not there are left to the job, which has its own words for them.
pub(crate) fn needs_staging(
    instance: &KnownInstance,
    profile: Option<&str>,
) -> Result<(), Failure> {
    let Ok(opened) = NvmodInstance::open_read_only(&instance.folder) else {
        return Ok(());
    };
    let Ok(profile) = opened.resolve_profile(profile) else {
        return Ok(());
    };
    match opened.staged_data(&profile) {
        Ok(_) => Ok(()),
        Err(missing) => Err(not_staged(&instance.name, &missing)),
    }
}

/// Hands the events of a job of `nvmod-api` on. The label is the job's own (`mods.list.reading`), and a step that does
/// not count has zero of zero.
struct Forward<'a>(&'a mut dyn ProgressSink);

impl ProgressSink<nvmod_api::Event> for Forward<'_> {
    fn report(&mut self, event: &nvmod_api::Event) {
        self.0.report(&nvbase_jobs::Event::new(
            event.label,
            event.done.unwrap_or(0),
            event.total.unwrap_or(0),
        ));
    }
}

/// Runs `job`, a call of a job of `nvmod-api`, with `progress` and `cancel`, and makes the outcome out of its result
/// with `outcome`. A failure keeps its kind and its words, so the exit code stays the one of `nvmod`.
#[allow(
    dead_code,
    reason = "the families that use it come with the steps #3 to #11"
)]
pub(crate) fn carry<T, U>(
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
    job: impl FnOnce(&mut dyn Progress, &CancelToken) -> Result<nvmod_api::Outcome<T>, JobError>,
    outcome: impl FnOnce(T) -> U,
) -> Outcome<U, Failure> {
    match job(&mut Forward(progress), cancel) {
        Ok(nvmod_api::Outcome::Done(done)) => Outcome::Completed(outcome(done)),
        Ok(nvmod_api::Outcome::Cancelled) => Outcome::Cancelled,
        Err(error) => Outcome::Failed(failure_of(&error)),
    }
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::{FailureKind, NoProgress};
    use nvmod_api::ErrorKind;

    use super::*;

    /// A made-up job in the shape of `nvmod-api`: it counts to `to`, refuses to count to nothing, and stops when it is
    /// asked to.
    fn count(
        to: u64,
        progress: &mut dyn Progress,
        cancel: &CancelToken,
    ) -> Result<nvmod_api::Outcome<u64>, JobError> {
        if to == 0 {
            let why = "nothing to count";
            return Err(JobError::new(ErrorKind::Refused, "count", why));
        }
        progress.report(&nvmod_api::Event::step("begin", "count.begin"));
        for done in 1..=to {
            if cancel.is_cancelled() {
                return Ok(nvmod_api::Outcome::Cancelled);
            }
            progress.report(&nvmod_api::Event {
                done: Some(done),
                total: Some(to),
                ..nvmod_api::Event::step("count", "count.count")
            });
        }
        Ok(nvmod_api::Outcome::Done(to))
    }

    #[test]
    fn the_result_and_every_event_come_through() {
        let mut seen = Vec::new();
        let mut progress = |event: &nvbase_jobs::Event| seen.push(event.clone());
        let ended = carry(
            &mut progress,
            &CancelToken::new(),
            |progress, cancel| count(2, progress, cancel),
            |counted| format!("{counted} counted"),
        );
        assert_eq!(ended, Outcome::Completed("2 counted".to_owned()));
        assert_eq!(
            seen,
            [
                nvbase_jobs::Event::new("count.begin", 0, 0),
                nvbase_jobs::Event::new("count.count", 1, 2),
                nvbase_jobs::Event::new("count.count", 2, 2),
            ]
        );
    }

    #[test]
    fn a_cancel_reaches_the_job_and_is_an_outcome() {
        let cancel = CancelToken::new();
        cancel.cancel();
        let ended = carry(
            &mut NoProgress,
            &cancel,
            |progress, cancel| count(2, progress, cancel),
            |counted| counted,
        );
        assert_eq!(ended, Outcome::Cancelled);
    }

    #[test]
    fn a_refusal_of_the_job_is_a_failure() {
        let ended = carry(
            &mut NoProgress,
            &CancelToken::new(),
            |progress, cancel| count(0, progress, cancel),
            |counted| counted,
        );
        assert_eq!(ended, Outcome::Failed(Failure::refused("nothing to count")));
    }

    #[test]
    fn a_failure_keeps_its_kind_and_its_words() {
        for (kind, expected) in [
            (ErrorKind::Refused, FailureKind::Refused),
            (ErrorKind::Corrupt, FailureKind::Corrupt),
            (ErrorKind::Failed, FailureKind::Failed),
            (ErrorKind::Internal, FailureKind::Internal),
        ] {
            let ended = carry(
                &mut NoProgress,
                &CancelToken::new(),
                |_, _| Err::<nvmod_api::Outcome<()>, _>(JobError::new(kind, "made.up", "a reason")),
                |()| (),
            );
            let Outcome::Failed(failure) = ended else {
                panic!("not a failure: {ended:?}");
            };
            assert_eq!(failure.kind, expected);
            assert_eq!(failure.summary, "a reason");
        }
    }
}
