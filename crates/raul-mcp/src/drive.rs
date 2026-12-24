// SPDX-License-Identifier: GPL-3.0-only

//! Running a job inside the server's process: on a thread of its own, with its progress passed on as it comes and a
//! cancel that reaches the job's token.

use std::future::Future;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome};
use raul_job::{Done, Job, Phase, run_phase};
use serde_json::Value;

/// Cancels the job of a call that is dropped before the job has ended, since nobody waits for it any more.
struct CancelOnDrop(CancelToken);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

/// Runs `job` as far as `phase` says, with `request`, until it ends. Each progress event is passed to `on_progress`
/// while the job runs. When `cancelled` completes, the job's cancel token is cancelled; the job ends at its next safe
/// point and its outcome is returned as usual. `held` is kept until the job has ended, also when the future is dropped
/// before that, so its owner can wait for the job.
pub async fn drive(
    job: Arc<dyn Job>,
    request: Value,
    phase: Phase,
    held: impl Send + 'static,
    cancelled: impl Future<Output = ()>,
    mut on_progress: impl FnMut(Event),
) -> Outcome<Done, Failure> {
    let token = CancelToken::new();
    let (sender, mut events) = tokio::sync::mpsc::unbounded_channel::<Event>();
    let worker_token = token.clone();
    let token = CancelOnDrop(token);
    let mut worker = tokio::task::spawn_blocking(move || {
        let _held = held;
        let mut sink = |event: &Event| {
            // The receiver is gone only when the call was dropped; the job ends at its next safe point anyway.
            let _ = sender.send(event.clone());
        };
        run_phase(job.as_ref(), phase, request, &mut sink, &worker_token)
    });
    let mut cancelled = std::pin::pin!(cancelled);
    let mut cancel_seen = false;
    loop {
        tokio::select! {
            Some(event) = events.recv() => on_progress(event),
            () = &mut cancelled, if !cancel_seen => {
                token.0.cancel();
                cancel_seen = true;
            }
            joined = &mut worker => {
                while let Ok(event) = events.try_recv() {
                    on_progress(event);
                }
                return joined
                    .unwrap_or_else(|_| Outcome::Failed(Failure::internal("the job stopped with an internal error")));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use nvbase_jobs::ProgressSink;
    use raul_job::{Entry, JobSpec, Verdict};
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};
    use serde_json::json;
    use tokio::sync::Notify;

    use super::*;

    #[derive(Debug, Deserialize, JsonSchema)]
    #[serde(default, deny_unknown_fields)]
    struct Req {
        /// What the job does: `steps`, `wait` or `panic`.
        mode: String,
    }

    impl Default for Req {
        fn default() -> Self {
            Self {
                mode: "steps".to_owned(),
            }
        }
    }

    #[derive(Debug, Serialize, JsonSchema)]
    struct Out {
        /// A count.
        n: u32,
    }

    fn job() -> Arc<dyn Job> {
        let spec = JobSpec::of::<Req, Out>(&["fake"], "A fake.", "Under test.", "page")
            .finish()
            .unwrap();
        Arc::new(Entry::new(
            spec,
            |request: Req, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
                assert_ne!(request.mode, "panic", "made up");
                for step in 0..3 {
                    progress.report(&Event::new("step", step, 3));
                    if request.mode == "wait" {
                        while !cancel.is_cancelled() {
                            std::thread::sleep(Duration::from_millis(1));
                        }
                        return Outcome::<Out, Failure>::Cancelled;
                    }
                }
                Outcome::Completed(Out { n: 3 })
            },
            |out| out.n.to_string(),
            |_| Verdict::Clean,
        ))
    }

    #[tokio::test]
    async fn a_job_runs_and_every_progress_event_arrives_before_the_outcome() {
        let mut seen = Vec::new();
        let outcome = drive(
            job(),
            json!({}),
            Phase::Run,
            (),
            std::future::pending(),
            |event: Event| {
                seen.push(event.done);
            },
        )
        .await;
        assert_eq!(seen, [0, 1, 2]);
        assert!(matches!(outcome, Outcome::Completed(done) if done.text == "3"));
    }

    #[tokio::test]
    async fn cancelling_reaches_the_job_and_its_outcome_is_cancelled() {
        let stop = Arc::new(Notify::new());
        let waiter = Arc::clone(&stop);
        let mut seen = Vec::new();
        let outcome = drive(
            job(),
            json!({"mode": "wait"}),
            Phase::Run,
            (),
            async move { waiter.notified().await },
            |event: Event| {
                seen.push(event.done);
                stop.notify_one();
            },
        )
        .await;
        assert_eq!(outcome, Outcome::Cancelled);
        assert_eq!(seen, [0]);
    }

    #[tokio::test]
    async fn a_call_that_is_dropped_cancels_its_job_and_holds_on_until_it_has_ended() {
        let (held, mut ended) = tokio::sync::mpsc::channel::<()>(1);
        let started = Arc::new(Notify::new());
        let seen = Arc::clone(&started);
        let call = drive(
            job(),
            json!({"mode": "wait"}),
            Phase::Run,
            held,
            std::future::pending(),
            move |_event| seen.notify_one(),
        );
        tokio::select! {
            _ = call => panic!("the job waits for a cancel"),
            () = started.notified() => {}
        }
        // The call is dropped now. The job sees that, ends, and lets go.
        assert_eq!(ended.recv().await, None);
    }

    #[tokio::test]
    async fn a_panic_in_the_job_is_an_internal_failure() {
        let outcome = drive(
            job(),
            json!({"mode": "panic"}),
            Phase::Run,
            (),
            std::future::pending(),
            |_event: Event| {},
        )
        .await;
        assert_eq!(
            outcome,
            Outcome::Failed(Failure::internal("the job stopped with an internal error"))
        );
    }

    #[tokio::test]
    async fn a_request_that_does_not_fit_is_an_invalid_failure() {
        let outcome = drive(
            job(),
            json!({"mode": 3}),
            Phase::Run,
            (),
            std::future::pending(),
            |_event: Event| {},
        )
        .await;
        assert!(
            matches!(outcome, Outcome::Failed(failure) if failure.kind == nvbase_jobs::FailureKind::Invalid)
        );
    }

    #[tokio::test]
    async fn the_plan_phase_returns_the_plan_and_applies_nothing() {
        use std::sync::Mutex;

        use raul_job::{ChangingEntry, Planned};

        let applied = Arc::new(Mutex::new(0_u32));
        let counter = Arc::clone(&applied);
        let spec = JobSpec::of::<Req, Out>(&["fake", "change"], "Changes.", "Under test.", "page")
            .changes(true)
            .finish()
            .unwrap();
        let job: Arc<dyn Job> = Arc::new(ChangingEntry::<Req, (), Out>::new(
            spec,
            |_request, progress, _cancel| {
                progress.report(&Event::new("planning", 0, 1));
                Outcome::<Planned<()>, Failure>::Completed(Planned {
                    changes: vec!["change a thing".to_owned()],
                    data: (),
                })
            },
            move |_request, (), _progress, _cancel| {
                *counter.lock().unwrap() += 1;
                Outcome::<Out, Failure>::Completed(Out { n: 1 })
            },
            |out| out.n.to_string(),
            |_| Verdict::Clean,
        ));
        let mut seen = Vec::new();
        let outcome = drive(
            Arc::clone(&job),
            json!({}),
            Phase::Plan,
            (),
            std::future::pending(),
            |event: Event| seen.push(event.label),
        )
        .await;
        let Outcome::Completed(done) = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(done.value["changes"], json!(["change a thing"]));
        assert_eq!(seen, ["planning"]);
        assert_eq!(*applied.lock().unwrap(), 0, "a plan applies nothing");
        let ran = drive(
            job,
            json!({}),
            Phase::Run,
            (),
            std::future::pending(),
            |_event: Event| {},
        )
        .await;
        assert!(matches!(ran, Outcome::Completed(done) if done.text == "1"));
        assert_eq!(*applied.lock().unwrap(), 1);
    }
}
