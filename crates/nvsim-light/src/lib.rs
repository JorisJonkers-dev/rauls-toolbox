// SPDX-License-Identifier: GPL-3.0-only

//! The light of every room of a game, and the lamps in it.
//!
//! A [`RoomLight`] is what a cell or a template says of the light, and [`forms::cell::CellLight`] knows which of the two
//! gives each value. A [`forms::lamp::Lamp`] is what a lamp is, and [`forms::placed::OwnLight`] what one that hangs
//! somewhere has of its own. What play has set of them is beside them, in [`stores::rooms`] and [`stores::lamps`], and
//! those two say what counts now. Nothing here draws. The claims are those of `specs/light/rooms-and-lamps.md`.

#![forbid(unsafe_code)]

mod changed;
mod marks;
mod numbered;
mod room_light;
mod section;
#[cfg(test)]
mod testing;

pub use changed::Changed;
pub use forms::lamp::{Lamp, LampValue};
pub use marks::{LampMark, Marks};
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
