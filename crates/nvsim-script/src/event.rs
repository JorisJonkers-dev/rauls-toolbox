// SPDX-License-Identifier: GPL-3.0-only

//! What scripts say has happened.

use crate::capabilities::{MessageShown, SoundPlayed};

/// Something that a script did for the player to see or to hear. It changes nothing that the simulation keeps.
///
/// It exists so that a script asks nothing of the engine: the engine reads the event log and shows what is there. The
/// [`EventRecord`](nvsim_core::EventRecord) around it says which script it was.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptEvent {
    /// A message is shown.
    MessageShown(MessageShown),
    /// A sound is played.
    SoundPlayed(SoundPlayed),
}
