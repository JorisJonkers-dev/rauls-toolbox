// SPDX-License-Identifier: GPL-3.0-only

//! Films: pictures with sound, over the whole screen.
//!
//! [`FilmSource`] is the one interface of a film, whatever its file is like. [`FilmPlayer`] plays one: a thread of its own
//! reads it a little ahead, the clock of its sound says how far it is, and a picture that is late is left out.
//!
//! [`ColourFilm`] is the film of the tests, made by code.

#![forbid(unsafe_code)]

mod clock;
mod colours;
mod line;
mod player;
mod source;

pub use colours::{ColourFilm, FIELDS, Field, PICTURES, RATE};
pub use player::{FilmEnd, FilmPlayer, Heard, PATIENCE};
pub use source::{FilmFrame, FilmInfo, FilmSource, LARGEST, Picture, Piece};
