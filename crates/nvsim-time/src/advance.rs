// SPDX-License-Identifier: GPL-3.0-only

//! The system that moves the clock.

use nvsim_core::{Access, Change, SimSystem, SystemId};

use crate::stores::clock::{CLOCK, HOME, clock};
use crate::stores::rate::{RATE, rate};

/// Moves the clock one tick on, after the commands of the tick.
#[derive(Debug, Clone, Copy)]
pub struct Advance;

impl Advance {
    /// Its name. A system that reads the clock runs after it.
    pub const ID: SystemId = SystemId("time.advance");
}

impl<E> SimSystem<E> for Advance {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        Access::new().writes(CLOCK).reads(RATE)
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let next = clock(change).next(rate(change));
        // A clock that stands still has not changed, and no reader is told.
        if next != clock(change) {
            change.write(CLOCK).insert(HOME, next);
        }
    }
}
