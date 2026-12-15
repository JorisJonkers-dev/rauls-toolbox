// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-core
//! The safe point of a writing step. The cancellation flag itself is `nvbase_jobs::cancel`: the `nvmod` binary turns
//! SIGTERM, SIGINT (and Ctrl+C on Windows) into `request`; every writing step polls `requested` (through
//! [`step_point`]) between its sub-steps and fails with [`INTERRUPTED`], so the journal machinery that already undoes
//! a failed step undoes this one.

use nvbase_jobs::cancel::{INTERRUPTED, requested};
use std::time::{Duration, Instant};

/// How long [`step_point`] waits at a step named by `NVMOD_PAUSE_AT` before it gives up and goes on.
const PAUSE_LIMIT: Duration = Duration::from_secs(60);

/// The place between two sub-steps of a writing step. It fails when the test hook `NVMOD_FAIL_AT=<step>` names
/// this step, or when a stop was requested. `NVMOD_PAUSE_AT=<step>` is the test hook for a slow step: it creates
/// the file named by `NVMOD_PAUSE_FILE` (so a test knows the step is running) and waits up to a minute for a
/// stop request.
///
/// # Errors
/// The reason the step must stop: the injected failure or [`INTERRUPTED`].
pub fn step_point(step: &str) -> Result<(), String> {
    if std::env::var("NVMOD_FAIL_AT").is_ok_and(|v| v == step) {
        return Err(format!("injected failure at step `{step}` (NVMOD_FAIL_AT)"));
    }
    if std::env::var("NVMOD_PAUSE_AT").is_ok_and(|v| v == step) {
        if let Ok(marker) = std::env::var("NVMOD_PAUSE_FILE") {
            let _ = std::fs::write(marker, step);
        }
        let start = Instant::now();
        while !requested() && start.elapsed() < PAUSE_LIMIT {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    if requested() {
        return Err(format!("{INTERRUPTED} at step `{step}`"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_jobs::cancel::{enter, request, reset};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn a_request_makes_the_next_step_point_fail_and_reset_clears_it() {
        // One test owns the flag: the tests of this module run in one process.
        reset();
        assert!(step_point("anything").is_ok());
        request();
        assert!(requested());
        let why = step_point("lists").unwrap_err();
        assert!(why.contains(INTERRUPTED) && why.contains("lists"));
        reset();
        assert!(step_point("lists").is_ok());
        a_scope_obeys_its_own_flag_and_ignores_the_process_wide_request();
        assert!(!requested());
    }

    // Called by the test above, so one test owns the process-wide flag.
    fn a_scope_obeys_its_own_flag_and_ignores_the_process_wide_request() {
        std::thread::spawn(|| {
            let own = Arc::new(AtomicBool::new(false));
            {
                let _scope = enter(Arc::clone(&own));
                // A process-wide request does not stop a run that has its own flag.
                request();
                assert!(!requested());
                assert!(step_point("copy").is_ok());
                own.store(true, Ordering::SeqCst);
                assert!(requested());
                assert!(step_point("copy").unwrap_err().contains(INTERRUPTED));
                // A nested scope restores the outer one.
                let inner = Arc::new(AtomicBool::new(false));
                {
                    let _inner = enter(inner);
                    assert!(!requested());
                }
                assert!(requested());
            }
            // Outside the scope the process-wide request is read again.
            assert!(requested());
            reset();
        })
        .join()
        .unwrap();
    }
}
