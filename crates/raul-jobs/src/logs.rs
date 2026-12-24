// SPDX-License-Identifier: GPL-3.0-only

//! The job of `raul logs`: the run logs, over the job of `nvdiag-api`. This module gives it the folder and the time.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{Failure, Outcome};
use nvbase_time::{Clock, SystemClock};
use nvdiag_api::{LogsOutcome, LogsRequest, Moment};
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecError, Verdict};

use crate::env::Env;
use crate::family::Family;

const HELP: &str = "Shows the log of the last run, or of the runs asked for. The logs are on this machine only. The \
filter is a small language: compare a key with =, !=, <, <=, > or >=, as in level >= warn; ask for a module and all \
below it with target: name; for a range with tick in 1..9; for a pattern with msg ~ \"text\"; for a key that is there \
with has peer; and combine with and, or, not and parentheses. The keys are level, ts, seq, target, run_id, msg, \
spans, session, tick, mod, form, peer, op, step, tool, tool_version, exit_code, duration_ms and repeated, and \
fields.name for a value that belongs to one kind of record. Comparing a key that a record lacks is false. A line \
that is not a record, such as one that a crash cut off, is skipped and reported. With follow, new records are shown as \
they come, also those of runs that start later, until you stop the command.";

/// Records are what was asked for, whatever they say, so showing them is never a problem found.
fn verdict(_: &LogsOutcome) -> Verdict {
    Verdict::Clean
}

/// `logs`: the run logs in `folder`, with `since` counted back from `clock`.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub fn logs(
    folder: Option<PathBuf>,
    clock: impl Clock + Send + Sync + 'static,
) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<LogsRequest, LogsOutcome>(
        &["logs"],
        "Show, filter and count the run logs.",
        HELP,
        "run-logs",
    )
    .faces(Faces::only(Face::Cli).with(Face::Window))
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        move |request: LogsRequest, progress, cancel| match &folder {
            None => Outcome::Failed(Failure::refused(
                "this program does not know where the run logs are",
            )),
            Some(folder) => nvdiag_api::logs(
                &request,
                folder,
                Moment::from_unix(clock.now_secs()),
                progress,
                cancel,
            ),
        },
        nvdiag_api::text,
        verdict,
    )))
}

/// The jobs of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new().job(logs(env.logs.clone(), SystemClock)?))
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::{CancelToken, NoProgress};
    use nvbase_time::FixedClock;
    use serde_json::json;

    use super::*;

    fn run(job: &dyn Job, request: serde_json::Value) -> Outcome<raul_job::Done, Failure> {
        job.run(request, &mut NoProgress, &CancelToken::new())
    }

    #[test]
    fn the_newest_run_is_filtered_by_the_time_of_the_clock() {
        let temp = tempfile::tempdir().unwrap();
        let line = |second: u32, msg: &str| {
            json!({"ts": format!("1970-01-01T00:00:{second:02}Z"), "level": "info", "msg": msg})
                .to_string()
        };
        std::fs::write(
            temp.path().join("run-1.ndjson"),
            [line(1, "early"), line(50, "late")].join("\n"),
        )
        .unwrap();
        let job = logs(Some(temp.path().to_owned()), FixedClock(60)).unwrap();
        let Outcome::Completed(done) = run(job.as_ref(), json!({"since": "30s"})) else {
            panic!("did not complete");
        };
        assert_eq!(done.text, "1970-01-01T00:00:50Z info  late");
        assert_eq!(done.verdict, Verdict::Clean);
        assert_eq!(done.value["matched"], 1);
    }

    #[test]
    fn a_program_without_a_log_folder_says_so() {
        let job = logs(None, FixedClock(0)).unwrap();
        let Outcome::Failed(failure) = run(job.as_ref(), json!({})) else {
            panic!("did not fail");
        };
        assert_eq!(failure.kind, nvbase_jobs::FailureKind::Refused);
    }

    #[test]
    fn the_help_is_one_line_and_names_every_key_of_the_language() {
        let job = logs(None, FixedClock(0)).unwrap();
        let help = &job.spec().help;
        assert!(!help.contains('\\') && !help.contains("  "), "{help}");
        for key in nvdiag_api::KEYS {
            assert!(help.contains(key), "{key}");
        }
        assert!(!job.spec().faces.contains(Face::Mcp));
    }
}
