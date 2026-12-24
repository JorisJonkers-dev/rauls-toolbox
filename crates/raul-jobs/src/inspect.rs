// SPDX-License-Identifier: GPL-3.0-only

//! What is in a file of the game or of a mod: `raul inspect`.

use raul_job::SpecError;

use crate::env::Env;
use crate::family::Family;

/// The jobs and the groups of this family. No command has moved here yet.
#[allow(clippy::unnecessary_wraps, reason = "every family has this shape")]
pub(crate) fn family(_env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new().group(
        &["inspect"],
        "Look inside the files of the game and of mods.",
    ))
}
