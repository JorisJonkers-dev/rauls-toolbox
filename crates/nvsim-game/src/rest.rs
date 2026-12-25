// SPDX-License-Identifier: GPL-3.0-only

//! The world at rest: P21 in `docs/design/README.md`.
//!
//! While somebody talks to the players, or while a player who is alone has the pause menu open, the ticks go on and
//! nothing of the world happens in them. This is the one question about it. [`Phase::rests`](crate::parts::Phase::rests)
//! says who obeys it.

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Refusal};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_quests::stores::players::PLAYERS;
use nvsim_time::stores::pause::{PAUSE, is_paused};

use crate::Event;

/// Whether the world rests. It follows from the state, so a save and a machine that joins have it too, and it counts from
/// the moment in a tick in which it begins.
///
/// A pause counts only while nobody else plays: with others the menu is open and the time goes on. So it is no fault
/// when somebody joins a game that is paused.
pub fn rests(change: &Change<'_, Event>) -> bool {
    let is_alone = change.read(PLAYERS).len() <= 1;
    nvsim_dialogue::rests(change.read(TALKS)) || is_alone && is_paused(change.read(PAUSE))
}

/// Why nobody uses this now: nothing of the world happens while it rests.
pub fn refusal(change: &Change<'_, Event>, thing: FormId) -> Option<Refusal> {
    let reason = if change.read(TALKS).get(thing).is_some() {
        format!("{thing} talks already")
    } else if rests(change) {
        "nobody uses anything while the world stands still".to_owned()
    } else {
        return None;
    };
    Some(Refusal::Impossible { reason })
}

/// Adds what [`rests`] reads.
pub fn reads(access: Access) -> Access {
    access.reads(TALKS).reads(PLAYERS).reads(PAUSE)
}
