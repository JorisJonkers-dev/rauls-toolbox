// SPDX-License-Identifier: GPL-3.0-only

//! The file of a sound, ready to be played.

use std::fmt;
use std::sync::Arc;

/// The left and the right side of a sound at one moment, each from -1 to 1.
pub type Sample = [f32; 2];

/// A sound that was read. A copy of it shares the content.
#[derive(Clone)]
pub struct SoundFile {
    /// How many samples a second has.
    pub(crate) rate: u32,
    pub(crate) samples: Arc<[Sample]>,
}

impl fmt::Debug for SoundFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SoundFile")
            .field("rate", &self.rate)
            .field("samples", &self.samples.len())
            .finish()
    }
}

/// What there is of a file that somebody wants to hear.
#[derive(Debug, Clone)]
pub enum Answer {
    /// It is being read.
    Loading,
    /// It can be played.
    Ready(SoundFile),
    /// It is missing or cannot be read, so nothing is heard. Whoever gives this answer has told the
    /// run log.
    Nothing,
}

/// Gives the files of sounds.
///
/// It exists so that choosing the voices needs no file. It never waits, because it is asked in a
/// frame, and for a file that is not there yet in every frame again.
pub trait SoundFiles {
    /// The file at this path of the game.
    fn get(&mut self, path: &str) -> Answer;
}
