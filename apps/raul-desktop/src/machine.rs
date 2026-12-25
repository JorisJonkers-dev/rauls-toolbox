// SPDX-License-Identifier: GPL-3.0-only

//! What the jobs need of the machine. The window and the program `raul` fill it with the same code, so that the locks of
//! an Instance, the programs and the network are the same behind both.

use raul_jobs::{Env, Runner};
use std::sync::Arc;

#[path = "../../../crates/raul/src/seams.rs"]
mod seams;

pub use seams::programs_ended;

/// What the settings say now, with the seams filled in.
#[must_use]
pub fn env() -> Env {
    seams::fill(raul_jobs::load_env())
}

/// The runner over every job of this build, for the settings of now.
///
/// # Errors
///
/// Fails when the jobs do not fit together, which a test of `raul-jobs` rules out.
pub fn runner() -> Result<Runner, String> {
    runner_over(&env())
}

/// The runner over every job of this build, on `env`.
///
/// # Errors
///
/// As [`runner`].
pub fn runner_over(env: &Env) -> Result<Runner, String> {
    let registry = raul_jobs::registry(env).map_err(|error| error.to_string())?;
    Ok(Runner::new(Arc::new(registry)))
}

#[cfg(test)]
mod tests;
