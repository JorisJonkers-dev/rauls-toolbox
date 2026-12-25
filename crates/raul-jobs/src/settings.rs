// SPDX-License-Identifier: GPL-3.0-only

//! The settings of the game and of Raul: `raul settings` and `raul config`.

mod config;
mod game;

use raul_job::SpecError;

use crate::env::Env;
use crate::family::Family;

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    let family = Family::new()
        .group(&["config"], "Show and change the settings of Raul itself.")
        .group(&["settings"], "Show and change the settings of the game.");
    game::jobs(env, config::jobs(env, family)?)
}
