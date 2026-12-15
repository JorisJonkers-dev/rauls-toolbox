// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-backup
//! UTC time as whole seconds for the snapshot ids and the day arithmetic of pruning. The arithmetic lives in
//! `nvbase-time`; the time now is read here, with the `NVMOD_NOW` variable as the test seam of the programs.

use nvbase_time::{Clock, EnvClock};

pub use nvbase_time::{day_of, format_utc, parse_utc};

/// The time now in whole seconds, or `NVMOD_NOW` when it is set to a number of seconds.
#[must_use]
pub fn now() -> i64 {
    EnvClock::new("NVMOD_NOW").now_secs()
}
