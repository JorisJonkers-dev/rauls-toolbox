// SPDX-License-Identifier: GPL-3.0-only

//! The settings of the game and of Raul: `raul settings` and `raul config`.

use raul_job::SpecError;

use crate::env::Env;
use crate::family::Family;

/// The jobs and the groups of this family. No command has moved here yet.
#[allow(clippy::unnecessary_wraps, reason = "every family has this shape")]
pub(crate) fn family(_env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new().group(&["settings"], "Show and change the settings of the game."))
}
