// SPDX-License-Identifier: GPL-3.0-only

//! Whether the player owns the game, asked at every start.
//!
//! What a record means is for `nvplay-ownership` to say, which Raul asks too. Here is only where the engine gets what that
//! needs: the record that the plan names, the clock, and the copy of the game.

use std::path::Path;

use nvbase_time::{Clock as _, SystemClock};
use nvplay_contract::plan::LaunchPlan;
use nvplay_ownership::{Allowed, RecordFile, Refused, answer, copy_id};

/// The time now, in seconds since the Unix epoch.
pub fn now() -> u64 {
    // A clock before 1970 is one that was set back.
    u64::try_from(SystemClock.now_secs()).unwrap_or(0)
}

/// Asks whether the game of `plan` may start at the time `now`. The plan has no problems of its own. Of the game nothing is
/// opened but the start of its main file, and that only when the record allows a start for some copy of it.
///
/// # Errors
///
/// Returns why it may not.
pub fn ask(plan: &LaunchPlan, now: u64) -> Result<Allowed, Refused> {
    let record = RecordFile::at(&plan.ownership_record).load();
    if let Err(why) = &record {
        tracing::error!(%why, "the last check counts for nothing");
    }
    answer(record.as_ref(), now, &plan.games, || {
        // The first folder is that of the game itself, and the first game is the one that runs.
        let (data, game) = (plan.data_folders.first(), plan.games.first());
        let (data, game) = data.zip(game).ok_or("the launch plan names no game")?;
        copy_id(Path::new(data), *game)
    })
}

/// Remembers this start in the record, so that a clock that is set back later does not make the check younger. It stops
/// nobody when that does not work.
pub fn remember(plan: &LaunchPlan, now: u64) {
    if let Err(why) = RecordFile::at(&plan.ownership_record).saw(now) {
        tracing::warn!(%why, "the time of this start is not kept");
    }
}
