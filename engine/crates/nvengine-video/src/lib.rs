// SPDX-License-Identifier: GPL-3.0-only

//! Films: pictures with sound, over the whole screen.
//!
//! [`FilmSource`] is the one interface of a film, whatever its file is like. [`FilmPlayer`] plays one: a thread of its own
//! reads it a little ahead, the clock of its sound says how far it is, and a picture that is late is left out.
//!
//! [`Films`] is where the engine asks for one. It is shown over everything else, the world of a player who is alone rests
//! meanwhile, and a [`FilmOver`] says when it is over. [`names`] has the films that the original games ask for.
//!
//! [`SlideFilm`] is a film made of pictures, words and a sound, from a small text file. [`ColourFilm`] is the film of the
//! tests, made by code.
//!
//! [`VideoPlugins`] is this crate's one plugin group. It comes after the groups of `nvengine-input`, `nvengine-audio` and
//! `nvengine-ui-bevy`.

#![forbid(unsafe_code)]

mod clock;
mod colours;
mod files;
mod films;
mod line;
pub mod names;
mod player;
mod screen;
mod slide;
mod source;
mod world;

use bevy::app::{PluginGroup, PluginGroupBuilder};

pub use colours::{ColourFilm, FIELDS, Field, PICTURES, RATE};
pub use files::{FilmBytes, FilmFile, FilmFiles, Folders};
pub use films::{ASKS, FilmId, FilmOver, FilmReader, FilmRequest, Films, FilmsPlugin};
pub use player::{FilmEnd, FilmPlayer, Heard, PATIENCE};
pub use screen::{DrawFilmsPlugin, FilmWords};
pub use slide::SlideFilm;
pub use source::{FilmFrame, FilmInfo, FilmSource, LARGEST, Picture, Piece};

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct VideoPlugins;

impl PluginGroup for VideoPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(FilmsPlugin)
            .add(DrawFilmsPlugin)
    }
}
