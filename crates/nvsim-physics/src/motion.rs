// SPDX-License-Identifier: GPL-3.0-only

//! [`Motion`]: how a body moves.

use nvsim_core::{HashState, StateHash};

/// The step in which two machines compare a speed: less than a unit in ten seconds.
const STEP: f32 = 1.0 / 16.0;

/// How a body moves at the end of a tick. The default stands nowhere yet: it falls until something holds it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Motion {
    /// How far it comes in a second along X, Y and Z, in units of a plugin file: what it did in this tick, so against a
    /// wall it is nothing. On the ground the part along Z is that of the slope. A step up or down does not count.
    pub speed: [f32; 3],
    /// Whether something holds it.
    pub on_ground: bool,
}

impl HashState for Motion {
    fn hash_state(&self, hash: &mut StateHash) {
        for number in self.speed {
            hash.rounded(number, STEP);
        }
        hash.put(&self.on_ground);
    }
}
