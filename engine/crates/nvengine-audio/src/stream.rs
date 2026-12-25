// SPDX-License-Identifier: GPL-3.0-only

//! A long sound, decoded while it plays.

use std::convert::Infallible;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use kira::Frame;
use kira::sound::streaming::Decoder;

use crate::decode::{Piece, Reader};

/// How many samples of silence are given at once when the file has no more.
const SILENCE: usize = 4096;

/// Gives the samples of a file to kira, which asks for them on a thread of its own.
///
/// kira has a decoder too. It waits for ever for the samples of a file that ends before the length
/// that it states, and a panic in it would leave a voice that never ends. This one has silence for
/// both, so a sound always has the length that was counted when its file was read.
pub struct Stream {
    bytes: Arc<[u8]>,
    rate: u32,
    length: usize,
    at: At,
}

enum At {
    /// Nothing was read yet.
    Start,
    Reading(Box<Reader>),
    /// The file has no more.
    End,
}

impl Stream {
    pub const fn new(bytes: Arc<[u8]>, rate: u32, length: usize) -> Self {
        Self {
            bytes,
            rate,
            length,
            at: At::Start,
        }
    }

    /// The samples of the next packet that has some, and nothing at the end of the file.
    fn next(&mut self) -> Option<Vec<Frame>> {
        if matches!(self.at, At::Start) {
            let reader = Reader::open(Arc::clone(&self.bytes)).ok()?;
            self.at = At::Reading(Box::new(reader));
        }
        let At::Reading(reader) = &mut self.at else {
            return None;
        };
        let mut samples = Vec::new();
        while samples.is_empty() {
            if reader.read(&mut samples) == Piece::End {
                return None;
            }
        }
        Some(samples)
    }
}

impl Decoder for Stream {
    type Error = Infallible;

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn num_frames(&self) -> usize {
        self.length
    }

    fn decode(&mut self) -> Result<Vec<Frame>, Infallible> {
        // After a panic nothing is read any more, so it does not matter what is half done.
        let samples = catch_unwind(AssertUnwindSafe(|| self.next()))
            .ok()
            .flatten();
        Ok(samples.unwrap_or_else(|| {
            self.at = At::End;
            vec![Frame::ZERO; SILENCE]
        }))
    }

    /// Goes back to the beginning, whatever is asked for. kira reads on from there to the place that
    /// it wants, and it only ever wants the beginning, when a sound repeats.
    fn seek(&mut self, _: usize) -> Result<usize, Infallible> {
        self.at = At::Start;
        Ok(0)
    }
}
