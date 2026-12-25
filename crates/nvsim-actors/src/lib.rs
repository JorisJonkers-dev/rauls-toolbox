// SPDX-License-Identifier: GPL-3.0-only

//! Who has a body in the world.
//!
//! A person is a reference of `nvsim-world` that moves by itself. What the picture gets of one is a
//! [`PersonRow`](rows::person::PersonRow).

#![forbid(unsafe_code)]

mod look;
mod player;
mod velocity;

pub use look::{Look, NotALook};
pub use player::{FIRST, player_of};
pub use velocity::{NotAVelocity, Velocity};

/// The state of this domain, with the functions that change it: one module per file of `src/stores/`.
pub mod stores {
    include!(concat!(env!("OUT_DIR"), "/stores.rs"));
}

/// What readers outside the simulation can subscribe to: one module per file of `src/rows/`.
pub mod rows {
    include!(concat!(env!("OUT_DIR"), "/rows.rs"));
}
