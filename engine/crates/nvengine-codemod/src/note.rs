// SPDX-License-Identifier: GPL-3.0-only

//! What the host has to say about a mod, for the run log and for the player.

use std::fmt;

use nvsim_core::{ModId, Tick};

use crate::manifest::Scope;
use crate::runtime::Trap;

/// One line about a mod. Whoever runs the host writes it into the run log, with the mod and the
/// tick as fields of their own. Texts of the mod in it are cut and cleaned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The tick in which it happened.
    pub tick: Tick,
    /// The mod.
    pub id: ModId,
    /// What happened.
    pub what: What,
}

/// What a [`Note`] is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    /// The mod logged this line.
    Said(String),
    /// A call into the mod failed.
    Failed {
        /// What was called: the events, a hook or a function by its name.
        call: String,
        /// Why it stopped.
        trap: Trap,
    },
    /// Somebody called this function of the mod, which does not run. The caller got an empty value.
    NotRunning(String),
    /// The mod wants to be told about a form of a plugin that is not in the load order. Nothing
    /// will come.
    NoPlugin(Scope),
}

impl fmt::Display for What {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Said(line) => f.write_str(line),
            Self::Failed { call, trap } => write!(f, "{call}: {trap}"),
            Self::NotRunning(function) => write!(
                f,
                "`{function}` was called and its mod does not run; the caller got an empty value"
            ),
            Self::NoPlugin(scope) => write!(
                f,
                "the mod wants to know about `{scope}`, and that plugin is not in the load order"
            ),
        }
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.id, self.what)
    }
}
