// SPDX-License-Identifier: GPL-3.0-only

//! A sound that somebody makes while it plays, and the samples of a file for whoever makes one.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use kira::Frame;
use kira::sound::streaming::Decoder;

use crate::decode::{Piece, Reader};
use crate::file::LARGEST;

/// Makes a sound while it plays, such as that of a film.
///
/// What plays it takes the samples on a thread of its own, up to about half a second before they are heard, and never in a
/// frame. Where there are none yet, the sound stands still until there are, so none is lost and
/// [`Sounds::position`](crate::Sounds::position) stands still as well.
///
/// After its last sample it is silent and goes on, so that its position still tells the time. It is over when somebody stops
/// it.
pub trait LiveSound: Send + Sync + 'static {
    /// How many samples a second has.
    fn rate(&self) -> u32;

    /// Puts the samples that come next behind those in `out`, left and right. It never waits.
    fn next(&self, out: &mut Vec<[f32; 2]>) -> Live;
}

/// What there was of a [`LiveSound`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Live {
    /// At least one sample.
    Samples,
    /// None yet.
    Later,
    /// None any more.
    Over,
}

/// How long to wait before asking again for samples that are not there yet.
const AGAIN: Duration = Duration::from_millis(2);

/// How many samples of silence are given at once.
const SILENCE: usize = 1024;

/// Gives the samples of a [`LiveSound`] to kira, which asks for them on a thread of its own.
pub struct LiveStream {
    sound: Arc<dyn LiveSound>,
    samples: Vec<[f32; 2]>,
    /// Whether nobody hears it any more. kira cannot tell while this waits for samples.
    stopped: Arc<AtomicBool>,
}

/// Ends the thread of a [`LiveStream`] when it goes.
pub struct Stops(Arc<AtomicBool>);

impl Drop for Stops {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Nothing was wrong with the sound: nobody hears it any more.
#[derive(Debug)]
pub struct Stopped;

impl LiveStream {
    pub fn new(sound: Arc<dyn LiveSound>) -> (Self, Stops) {
        let stopped = Arc::<AtomicBool>::default();
        let stream = Self {
            sound,
            samples: Vec::new(),
            stopped: Arc::clone(&stopped),
        };
        (stream, Stops(stopped))
    }
}

impl Decoder for LiveStream {
    type Error = Stopped;

    fn sample_rate(&self) -> u32 {
        self.sound.rate()
    }

    fn num_frames(&self) -> usize {
        usize::MAX
    }

    fn decode(&mut self) -> Result<Vec<Frame>, Stopped> {
        loop {
            if self.stopped.load(Ordering::Relaxed) {
                return Err(Stopped);
            }
            self.samples.clear();
            match self.sound.next(&mut self.samples) {
                Live::Over => return Ok(vec![Frame::ZERO; SILENCE]),
                Live::Samples if !self.samples.is_empty() => {
                    let frames = self.samples.iter();
                    let frames = frames.map(|[left, right]| Frame::new(*left, *right));
                    return Ok(frames.collect());
                }
                Live::Samples | Live::Later => std::thread::sleep(AGAIN),
            }
        }
    }

    /// It cannot go back, and kira only asks for the beginning before the first sample.
    fn seek(&mut self, _: usize) -> Result<usize, Stopped> {
        Ok(0)
    }
}

/// The samples of a sound file, from its beginning to its end, for whoever makes a [`LiveSound`] of them.
pub struct SoundSamples {
    reader: Reader,
    frames: Vec<Frame>,
}

impl std::fmt::Debug for SoundSamples {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SoundSamples")
            .field("rate", &self.rate())
            .finish_non_exhaustive()
    }
}

impl SoundSamples {
    /// Looks what is in the file: one of the [`EXTENSIONS`](crate::EXTENSIONS), whatever it is called.
    ///
    /// # Errors
    ///
    /// Returns why nothing of it can be heard.
    pub fn open(bytes: impl Into<Arc<[u8]>>) -> Result<Self, String> {
        let bytes = bytes.into();
        if bytes.len() > LARGEST {
            return Err(format!("the file has more than {LARGEST} bytes"));
        }
        let reader = Reader::open(bytes)?;
        let frames = Vec::new();
        Ok(Self { reader, frames })
    }

    /// How many samples a second has.
    #[must_use]
    pub const fn rate(&self) -> u32 {
        self.reader.rate()
    }

    /// Puts the next samples behind those in `out`, left and right, and silence for a part that is damaged. It may put none.
    /// Says whether the file goes on.
    pub fn read(&mut self, out: &mut Vec<[f32; 2]>) -> bool {
        self.frames.clear();
        let piece = self.reader.read(&mut self.frames);
        out.extend(self.frames.iter().map(|frame| [frame.left, frame.right]));
        piece != Piece::End
    }
}
