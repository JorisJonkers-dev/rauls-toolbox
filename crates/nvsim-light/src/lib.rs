// SPDX-License-Identifier: GPL-3.0-only

//! The light of every room of a game, and the lamps in it.
//!
//! A [`RoomLight`] is what a cell or a template says of the light, and [`forms::cell::CellLight`] knows which of the two
//! gives each value. A [`forms::lamp::Lamp`] is what a lamp is, and [`forms::placed::OwnLight`] what one that hangs
//! somewhere has of its own. Nothing here draws. The claims are those of `specs/light/rooms-and-lamps.md`.

#![forbid(unsafe_code)]

mod marks;
mod numbered;
mod room_light;
#[cfg(test)]
mod testing;

pub use forms::lamp::{Lamp, LampValue};
pub use marks::{LampMark, Marks};
pub use numbered::Numbered;
pub use room_light::{Part, RoomLight, RoomValue};

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}
