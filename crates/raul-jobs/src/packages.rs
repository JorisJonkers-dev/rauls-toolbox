// SPDX-License-Identifier: GPL-3.0-only

//! Mods as packages: install, downloads, undo, trash, overwrite and sweep. Its commands are in the groups of the mods and
//! of the Instance.

use raul_job::SpecError;

use crate::env::Env;
use crate::family::Family;

/// The jobs and the groups of this family. No command has moved here yet.
#[allow(clippy::unnecessary_wraps, reason = "every family has this shape")]
pub(crate) fn family(_env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new())
}
