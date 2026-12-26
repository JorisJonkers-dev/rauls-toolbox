// SPDX-License-Identifier: GPL-3.0-only
//! Goes through the fields of a block that may be damaged: what reads of it counts, and the rest is as usual.

use crate::error::NifError;
use crate::io::Reader;
use crate::links::{Result, Wrong};
use crate::motion::LARGEST;

/// The fields of a block that may be damaged: what is not there, or is no number, is what is usual there.
pub(crate) struct Fields<'a> {
    pub r: Reader<'a>,
    /// All was there up to here, and every number was one.
    pub sound: bool,
    /// All was there up to here.
    pub whole: bool,
}

impl<'a> Fields<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self {
            r: Reader::new(bytes),
            sound: true,
            whole: true,
        }
    }

    pub(crate) fn or<T>(
        &mut self,
        usual: T,
        read: impl FnOnce(&mut Reader<'a>) -> crate::error::Result<T>,
    ) -> T {
        // Behind a field that is not there, nothing is at its place.
        if self.whole {
            if let Ok(read) = read(&mut self.r) {
                return read;
            }
            (self.whole, self.sound) = (false, false);
        }
        usual
    }

    pub(crate) fn number(&mut self, usual: f32) -> f32 {
        let read = self.or(usual, Reader::f32);
        number(read, usual, &mut self.sound)
    }

    /// Whether every field was there and sound, and nothing is behind them.
    pub(crate) fn ended(&self) -> bool {
        self.sound && self.r.remaining() == 0
    }

    /// Refuses the file when a field was not there.
    pub(crate) fn needed(&self, block: usize) -> Result<()> {
        if self.whole {
            Ok(())
        } else {
            Err(Wrong::from(NifError::Inconsistent("a property")).at(block))
        }
    }
}

/// The number, or what is usual when it is none or too large to be meant.
pub(crate) fn number(read: f32, usual: f32, sound: &mut bool) -> f32 {
    if read.abs() <= LARGEST {
        return read;
    }
    *sound = false;
    usual
}
