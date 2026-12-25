// SPDX-License-Identifier: GPL-3.0-only

//! Starting the game or a program, and stopping a game: `raul play`, `raul run` and `raul exec`.

mod exec;
mod game;
mod needs;
mod original;
mod program;
mod session;
mod stop;

pub(crate) use game::can_play;

use raul_job::SpecError;

use crate::env::Env;
use crate::family::Family;

const PAGE: &str = "launch-and-run";

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    exec::jobs(
        env,
        Family::new().job(game::play(env)?).job(program::run(env)?),
    )
}

#[cfg(test)]
pub(crate) mod tests;
