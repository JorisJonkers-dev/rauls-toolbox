// SPDX-License-Identifier: GPL-3.0-only

//! What scripts say has happened.

use nvdata_resolve::FormId;

use crate::capabilities::{MessageShown, SoundPlayed};
use crate::stores::stops::Stopped;

/// Something that a script did for the player to see or to hear, or that somebody who looks for a fault wants to know.
/// It changes nothing that the simulation keeps.
///
/// It exists so that a script asks nothing of the engine: the engine reads the event log and shows what is there. The
/// [`EventRecord`](nvsim_core::EventRecord) around it says which script it was.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptEvent {
    /// A message is shown.
    MessageShown(MessageShown),
    /// A sound is played.
    SoundPlayed(SoundPlayed),
    /// A script could not go on. It is said the first time, the tenth, the hundredth and so on.
    Stopped(Stopped),
    /// The scripts of a tick took so many steps that those from this reference on wait for the next one. It is said when
    /// that begins.
    Waits(FormId),
}
