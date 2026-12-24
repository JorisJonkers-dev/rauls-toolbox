// SPDX-License-Identifier: GPL-3.0-only

//! The accounts that Raul uses: `raul account`.

use raul_job::SpecError;

use crate::env::Env;
use crate::family::Family;

/// The jobs and the groups of this family. No command has moved here yet.
#[allow(clippy::unnecessary_wraps, reason = "every family has this shape")]
pub(crate) fn family(_env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new().group(&["account"], "Set and check the accounts that Raul uses."))
}
