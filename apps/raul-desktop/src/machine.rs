// SPDX-License-Identifier: GPL-3.0-only

//! What the jobs need of the machine. The window and the program `raul` fill it with the same code, so that the locks of
//! an Instance, the programs and the network are the same behind both.

use raul_jobs::{Env, Runner};

#[path = "../../../crates/raul/src/seams.rs"]
mod seams;

pub use seams::programs_ended;

/// Ends an update that was cut off, or confirms or takes back a new one, as `raul` does at its start. A power cut
/// during the exchange can leave only the window to start.
pub fn settle_update() {
    use raul_core::selfupdate::Running;
    use raul_core::selfupdate::install::Startup;

    match Running::this_program(raul_core::build_info::VERSION).settle() {
        Ok(Startup::Nothing | Startup::Confirmed) => {}
        Ok(Startup::Recovered) => {
            tracing::warn!("an update that was interrupted is undone; start Raul again");
        }
        Ok(Startup::RolledBack(why)) => {
            tracing::warn!("the update did not work and is taken back; start Raul again. {why}");
        }
        Err(error) => tracing::warn!("an update could not be settled: {error}"),
    }
}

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
    Runner::over(env).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
