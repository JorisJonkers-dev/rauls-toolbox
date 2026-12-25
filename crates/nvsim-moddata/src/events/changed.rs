// SPDX-License-Identifier: GPL-3.0-only

//! A mod gave a value or took one away.

use nvdata_resolve::FormId;
use nvsim_core::ModId;

use crate::data::Place;

/// The value under this name changed, or is gone. The event does not say what it is: that is nobody's business but the
/// mod's own, and the events are for everybody.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Whose value it is.
    pub id: ModId,
    /// The form that it is about, when it is about one.
    pub form: Option<FormId>,
    /// Its name.
    pub name: String,
}

impl Event {
    pub(crate) fn new(id: ModId, place: &Place, name: String) -> Self {
        let form = match place {
            Place::Form(form) => Some(*form),
            Place::Game | Place::Gone(_) => None,
        };
        Self { id, form, name }
    }
}
