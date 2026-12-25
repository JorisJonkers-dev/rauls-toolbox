// SPDX-License-Identifier: GPL-3.0-only

//! An answer was chosen.

use nvdata_resolve::FormId;

/// The leader has chosen what to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The one he talks to.
    pub speaker: FormId,
    /// The player who leads. Nobody when a code mod chose and nobody led.
    pub player: Option<FormId>,
    /// The topic.
    pub topic: FormId,
}
