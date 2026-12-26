// SPDX-License-Identifier: GPL-3.0-only

//! What a film is, whatever its file is like.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

/// The most pixels that a film has from side to side, and from top to bottom.
pub const LARGEST: u32 = 4096;

/// A film that is read from its beginning to its end.
///
/// It is made for a file with one row of pictures and several of sound: it hands out what comes next, in the order in which
/// the file has it. A thread of its own asks for it, a little ahead of what is seen, so it may take its time.
pub trait FilmSource: Send {
    /// How large the film is and which sounds it has. It never changes.
    fn info(&self) -> FilmInfo;

    /// What comes next, and nothing at the end.
    ///
    /// `now` is how far the film was shown. A picture that is over by then is not seen any more, so it can be left out or handed
    /// out without having been worked out. The sound is always wanted.
    ///
    /// # Errors
    ///
    /// Returns what cannot be read. It costs only that piece: who plays the film asks for the next one, and gets nothing when it
    /// cannot go on from there.
    fn next(&mut self, now: Duration) -> Result<Option<Piece>, String>;
}

/// How large a film is, and which sounds it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilmInfo {
    /// How wide and how high it is, in pixels.
    pub size: [u32; 2],
    /// How many samples a second has, for each sound that goes with the pictures: several languages, for example. A film without
    /// sound has none.
    pub sounds: Vec<u32>,
}

/// A piece of a film.
#[derive(Debug, Clone)]
pub enum Piece {
    /// A picture. They come in the order of their times.
    Frame(FilmFrame),
    /// The next samples of one of the sounds.
    Sound {
        /// Which of the [`FilmInfo::sounds`] goes on.
        of: usize,
        /// When they are heard, counted from the beginning of the film. They follow the ones before without a gap, unless this
        /// is much later: then a piece was lost, and there is silence in its place.
        at: Duration,
        /// Left and right.
        samples: Vec<[f32; 2]>,
    },
}

/// A picture with its time.
#[derive(Debug, Clone)]
pub struct FilmFrame {
    /// When it comes, counted from the beginning of the film.
    pub at: Duration,
    /// How long it stays. When it was the last one, the film ends with it. Otherwise it stays until the next one comes.
    pub lasts: Duration,
    /// What is seen. Two frames can share one picture.
    pub picture: Arc<Picture>,
    /// What is written over it.
    pub words: Option<Arc<str>>,
}

impl FilmFrame {
    /// When it is over.
    #[must_use]
    pub const fn end(&self) -> Duration {
        self.at.saturating_add(self.lasts)
    }
}

/// A picture in memory.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    size: [u32; 2],
    pixels: Vec<u8>,
}

impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Picture")
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl Picture {
    /// A picture of this width and height. The pixels have four bytes each, red, green, blue and one that counts for nothing,
    /// with the usual curve of brightness. They go from the left to the right and from the top down. There is none when their
    /// number is another one.
    #[must_use]
    pub fn new(size: [u32; 2], pixels: Vec<u8>) -> Option<Self> {
        let [wide, high] = size.map(|length| usize::try_from(length).unwrap_or(usize::MAX));
        let bytes = wide.checked_mul(high)?.checked_mul(4)?;
        (bytes == pixels.len() && bytes > 0).then_some(Self { size, pixels })
    }

    /// How wide and how high it is, in pixels.
    #[must_use]
    pub const fn size(&self) -> [u32; 2] {
        self.size
    }

    /// The bytes of its pixels.
    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}
