// SPDX-License-Identifier: GPL-3.0-only

//! The light of every room of a game, and the lamps in it.
//!
//! A [`RoomLight`] is what a cell or a template says of the light, and [`forms::cell::CellLight`] knows which of the two
//! gives each value. A [`forms::lamp::Lamp`] is what a lamp is, and [`forms::placed::OwnLight`] what one that hangs
//! somewhere has of its own. What play has set of them is beside them, in [`stores::rooms`] and [`stores::lamps`], and
//! those two say what counts now. [`NearLight`] puts it together for what is near a player, and [`rows`] hand that to
//! whoever draws. Nothing here draws. The claims are those of `specs/light/rooms-and-lamps.md`.

#![forbid(unsafe_code)]

mod args;
mod bridge;
mod changed;
mod commands;
mod marks;
mod near;
mod numbered;
mod room_light;
pub mod screen;
mod section;
#[cfg(test)]
mod testing;

pub use bridge::ScriptLight;
pub use changed::Changed;
pub use commands::{LightCommand, LightEvent};
pub use forms::lamp::{Lamp, LampValue};
pub use marks::{LampMark, Marks};
pub use near::NearLight;
pub use numbered::Numbered;
pub use room_light::{Part, RoomLight, RoomValue};
pub use section::LightSection;

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}

/// The state of this domain, with the functions that change it: one module per file of `src/stores/`.
pub mod stores {
    include!(concat!(env!("OUT_DIR"), "/stores.rs"));
}

/// The bodies of the script functions about light: one module per file of `src/functions/`.
pub mod functions {
    include!(concat!(env!("OUT_DIR"), "/functions.rs"));
}

/// What readers outside the simulation can subscribe to: one module per file of `src/rows/`.
pub mod rows {
    include!(concat!(env!("OUT_DIR"), "/rows.rs"));
}
