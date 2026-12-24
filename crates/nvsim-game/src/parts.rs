// SPDX-License-Identifier: GPL-3.0-only

//! What a domain hands over.

use nvsim_core::{FormKinds, SimSystem, Start};

use crate::Event;

/// What the domains bring to a simulation. The file of each adds its own with a function `register`.
#[derive(Default)]
pub struct Parts {
    /// The kinds of form.
    pub kinds: FormKinds,
    /// For every domain the function that adds its stores.
    pub stores: Vec<fn(&mut Start<'_>)>,
    /// The systems, in any order.
    pub systems: Vec<Box<dyn SimSystem<Event>>>,
}

impl Parts {
    /// The parts of every domain.
    pub fn of_every_domain() -> Self {
        let mut parts = Self::default();
        crate::domains::register(&mut parts);
        parts
    }
}
