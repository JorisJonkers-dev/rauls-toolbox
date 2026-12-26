// SPDX-License-Identifier: GPL-3.0-only

//! The file of a sound, ready to be played.

use std::fmt;
use std::mem::size_of;
use std::sync::Arc;

use bevy::asset::Asset;
use bevy::reflect::TypePath;
use kira::Frame;
use nvengine_assets::{ConvertCtx, Converter, EngineAsset};

use crate::decode::{LONGEST, Piece, Reader};
use crate::live::LiveSound;

/// The formats that are read, by the extension of their files. [`AudioPlugins`](crate::AudioPlugins)
/// has a line for each.
pub const EXTENSIONS: [&str; 3] = ["wav", "ogg", "mp3"];

/// The largest file that is played, in bytes. A longer piece of music fits even when it is not
/// compressed. No real file has tested the number.
pub const LARGEST: usize = 256 * 1024 * 1024;

/// A sound with at most so many samples is decoded once and kept as it is: about eleven seconds at
/// 48 kHz, which take 4 MiB. Of a longer one the file is kept, and it is decoded while it plays.
pub const SHORT: usize = 512 * 1024;

/// A sound that was read. A copy of it shares the content.
#[derive(Asset, TypePath, Clone)]
pub struct SoundFile(pub(crate) Content);

#[derive(Clone)]
pub enum Content {
    /// The file is missing or cannot be read.
    Nothing,
    Short {
        rate: u32,
        samples: Arc<[Frame]>,
    },
    Long {
        rate: u32,
        /// How many samples there are.
        length: usize,
        bytes: Arc<[u8]>,
    },
    /// Somebody makes it while it plays.
    Live(Arc<dyn LiveSound>),
}

impl fmt::Debug for SoundFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, rate, samples) = match &self.0 {
            Content::Nothing => ("Nothing", 0, 0),
            Content::Short { rate, samples } => ("Short", *rate, samples.len()),
            Content::Long { rate, length, .. } => ("Long", *rate, *length),
            Content::Live(sound) => ("Live", sound.rate(), 0),
        };
        f.debug_struct(kind)
            .field("rate", &rate)
            .field("samples", &samples)
            .finish_non_exhaustive()
    }
}

impl SoundFile {
    /// Reads a file. It says what is wrong when nothing of it can be heard.
    pub(crate) fn read(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > LARGEST {
            return Err(format!("the file has more than {LARGEST} bytes"));
        }
        let bytes: Arc<[u8]> = bytes.into();
        let mut reader = Reader::open(Arc::clone(&bytes))?;
        let rate = reader.rate();
        let mut samples = Vec::new();
        let mut decoded = false;
        let ended = loop {
            match reader.read(&mut samples) {
                Piece::Whole => decoded = true,
                Piece::Damaged => {}
                Piece::End => break true,
            }
            if samples.len() > SHORT {
                break false;
            }
        };
        if !decoded || samples.is_empty() {
            return Err("there is nothing to hear in the file".to_owned());
        }
        if ended {
            let samples = samples.into();
            return Ok(Self(Content::Short { rate, samples }));
        }
        let length = samples.len() as u64 + reader.skip_to_end();
        let longest = u64::from(rate) * LONGEST.as_secs();
        match usize::try_from(length) {
            Ok(samples) if length <= longest => Ok(Self(Content::Long {
                rate,
                length: samples,
                bytes,
            })),
            _ => {
                let hours = LONGEST.as_secs() / 3600;
                Err(format!("the sound is longer than {hours} hours"))
            }
        }
    }

    /// What makes the sound while it plays, when it is such a one. A backend of a test takes the samples from it, as a sound
    /// device would.
    #[must_use]
    pub const fn live(&self) -> Option<&Arc<dyn LiveSound>> {
        match &self.0 {
            Content::Live(sound) => Some(sound),
            Content::Nothing | Content::Short { .. } | Content::Long { .. } => None,
        }
    }

    /// How much memory it takes.
    pub(crate) fn size(&self) -> usize {
        match &self.0 {
            Content::Nothing | Content::Live(_) => 0,
            Content::Short { samples, .. } => samples.len() * size_of::<Frame>(),
            Content::Long { bytes, .. } => bytes.len(),
        }
    }
}

impl EngineAsset for SoundFile {
    /// Every sound is read in the same way.
    type Kind = ();
    /// It has no part that is an asset of its own.
    type Needs = ();

    /// Silence, which takes no voice.
    fn placeholder((): ()) -> Self {
        Self(Content::Nothing)
    }
}

/// Reads the sounds of one of the [`EXTENSIONS`], by its place in the list. What is in the file
/// decides how it is read, because a name can be wrong.
#[derive(Debug)]
pub struct SoundConverter<const FORMAT: usize>;

impl<const FORMAT: usize> Converter for SoundConverter<FORMAT> {
    const EXTENSION: &'static str = EXTENSIONS[FORMAT];
    type Out = SoundFile;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<SoundFile, String> {
        SoundFile::read(bytes)
    }
}

/// What there is of a file that somebody wants to hear.
#[derive(Debug, Clone)]
pub enum Answer {
    /// It is being read.
    Loading,
    /// It can be played.
    Ready(SoundFile),
    /// It is missing or cannot be read, so nothing is heard. The run log knows of it.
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
