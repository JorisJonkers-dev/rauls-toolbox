// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-core
//! Cooperative cancellation. A binary turns SIGTERM, SIGINT (and Ctrl+C on Windows) into [`request`]; every long
//! step polls [`requested`] between its sub-steps and stops with [`INTERRUPTED`]. A flag polled between steps keeps
//! a crate free of `unsafe` and of any signal API. A caller that runs a job of its own gives it its own flag
//! ([`enter`]), so a process-wide request left behind by another run does not stop it.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};

/// The reason a step reports when it stopped because the run was interrupted.
pub const INTERRUPTED: &str = "interrupted by a termination request";

static REQUESTED: LazyLock<Arc<AtomicBool>> = LazyLock::new(Arc::default);

thread_local! {
    /// The stop flag of the run this thread is working for, when it was given one ([`enter`]).
    static SCOPE: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
}

/// While it lives, this thread's [`requested`] and [`step_point`] answer for the run's own flag and not for the
/// process-wide request. See [`enter`].
#[derive(Debug)]
#[must_use = "the scope ends when the guard is dropped"]
pub struct Scope {
    previous: Option<Arc<AtomicBool>>,
}

impl Drop for Scope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        SCOPE.with(|s| *s.borrow_mut() = previous);
    }
}

/// Make this thread's safe points ([`step_point`], [`requested`]) obey `flag` only, until the guard is dropped, so
/// one run of a library caller stops with its own token and a process-wide request (left set by a signal handler or
/// by another run) does not stop it. A thread that was given no scope keeps reading the process-wide request, which
/// is what the command line sets from SIGINT and SIGTERM. Scopes nest: the guard puts the outer one back.
pub fn enter(flag: Arc<AtomicBool>) -> Scope {
    let previous = SCOPE.with(|s| s.borrow_mut().replace(flag));
    Scope { previous }
}

/// The handle of one run's stop flag, for a caller that starts a job and may stop it from another thread. The
/// job polls it at its safe points; [`CancelToken::scope`] makes this thread's [`requested`] answer for it.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    /// A token that has not been cancelled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The token behind this thread's [`requested`]: of the run it works for when it is inside a [`enter`] scope, of
    /// the process-wide request otherwise. It is for work that waits in another thread or program, which would not see
    /// this thread's scope.
    #[must_use]
    pub fn current() -> Self {
        let own = SCOPE.with(|s| s.borrow().clone());
        Self(own.unwrap_or_else(|| Arc::clone(&REQUESTED)))
    }

    /// Ask the job to stop at its next safe point. Every clone of the token sees it.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Whether [`CancelToken::cancel`] was called on this token or a clone of it.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    /// Make this thread's [`requested`] and [`step_point`] answer for this token until the guard is dropped.
    pub fn scope(&self) -> Scope {
        enter(Arc::clone(&self.0))
    }

    /// The flag behind the token, for a library that has a cancel token of its own and builds it over a shared flag
    /// (so that a cancel of this token is a cancel of that one).
    #[must_use]
    pub fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.0)
    }
}

/// Ask the running command to stop at its next step.
pub fn request() {
    REQUESTED.store(true, Ordering::SeqCst);
}

/// Whether a stop was requested: by the run's own flag when this thread is inside a [`enter`] scope, by the
/// process-wide request otherwise.
#[must_use]
pub fn requested() -> bool {
    SCOPE.with(|s| {
        s.borrow().as_ref().map_or_else(
            || REQUESTED.load(Ordering::SeqCst),
            |f| f.load(Ordering::SeqCst),
        )
    })
}

/// Clear the request (tests only; a process never un-requests).
pub fn reset() {
    REQUESTED.store(false, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_seen_until_it_is_reset() {
        // One test owns the process-wide flag: the tests of this module run in one process.
        reset();
        assert!(!requested());
        request();
        assert!(requested());
        reset();
        assert!(!requested());
        a_scope_obeys_its_own_flag_and_ignores_the_process_wide_request();
        the_current_token_is_the_one_that_this_thread_obeys();
    }

    #[test]
    fn a_token_is_cancelled_for_every_clone_and_scopes_a_thread() {
        let token = CancelToken::new();
        let clone = token.clone();
        assert!(!token.is_cancelled());
        std::thread::spawn(move || {
            let _scope = clone.scope();
            assert!(!requested());
            clone.cancel();
            assert!(requested());
        })
        .join()
        .unwrap();
        assert!(token.is_cancelled());
        assert!(!CancelToken::default().is_cancelled());
    }

    #[test]
    fn the_flag_of_a_token_is_the_flag_of_its_clones() {
        let token = CancelToken::new();
        let flag = token.flag();
        assert!(!flag.load(Ordering::SeqCst));
        token.clone().cancel();
        assert!(flag.load(Ordering::SeqCst));
        flag.store(false, Ordering::SeqCst);
        assert!(!token.is_cancelled());
    }

    // Called by the first test, so one test owns the process-wide flag.
    fn the_current_token_is_the_one_that_this_thread_obeys() {
        reset();
        let whole = CancelToken::current();
        std::thread::spawn(|| {
            let run = CancelToken::new();
            let scope = run.scope();
            let current = CancelToken::current();
            run.cancel();
            // Another thread, which has no scope, sees the stop of this run.
            assert!(
                std::thread::spawn(move || current.is_cancelled())
                    .join()
                    .unwrap()
            );
            drop(scope);
            assert!(!CancelToken::current().is_cancelled());
        })
        .join()
        .unwrap();
        assert!(!whole.is_cancelled());
        request();
        assert!(whole.is_cancelled());
        reset();
    }

    // Called by the test above, so one test owns the process-wide flag.
    fn a_scope_obeys_its_own_flag_and_ignores_the_process_wide_request() {
        std::thread::spawn(|| {
            let own = Arc::new(AtomicBool::new(false));
            {
                let _scope = enter(Arc::clone(&own));
                request();
                assert!(!requested());
                own.store(true, Ordering::SeqCst);
                assert!(requested());
                let inner = Arc::new(AtomicBool::new(false));
                {
                    let _inner = enter(inner);
                    assert!(!requested());
                }
                assert!(requested());
            }
            assert!(requested());
            reset();
        })
        .join()
        .unwrap();
    }
}
