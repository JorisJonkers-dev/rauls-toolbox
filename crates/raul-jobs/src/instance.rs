// SPDX-License-Identifier: GPL-3.0-only

//! Instances: `raul instance`. The packages add `undo` and `trash` to the group.

use raul_job::SpecError;

use crate::env::Env;
use crate::family::Family;

/// The jobs and the groups of this family. No command has moved here yet.
#[allow(clippy::unnecessary_wraps, reason = "every family has this shape")]
pub(crate) fn family(_env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new().group(
        &["instance"],
        "Make an Instance, import one, and go back to how it was.",
    ))
}
