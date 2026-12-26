// SPDX-License-Identifier: GPL-3.0-only

//! The marks of a lamp and of a cell: single bits with a meaning.

use nvsim_core::{HashState, StateHash};

/// A set of marks, by their numbers from 0 to 31.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Marks(pub u32);

impl Marks {
    /// Whether the mark with this number is set. Marks from 32 on are never set, because there is none.
    #[must_use]
    pub const fn has(self, mark: u8) -> bool {
        self.0 & bit(mark) != 0
    }

    /// The same marks with this one set or taken away.
    #[must_use]
    pub const fn with(self, mark: u8, on: bool) -> Self {
        if on {
            Self(self.0 | bit(mark))
        } else {
            Self(self.0 & !bit(mark))
        }
    }
}

const fn bit(mark: u8) -> u32 {
    match 1_u32.checked_shl(mark as u32) {
        Some(bit) => bit,
        None => 0,
    }
}

impl HashState for Marks {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.0);
    }
}

/// What a mark of a lamp means: claims C13 and C14. Only [`LampMark::OffAtStart`] is a rule here. The others are for
/// whoever draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LampMark {
    /// No page says what it does.
    Dynamic = 0,
    /// It can be carried.
    Carried = 1,
    /// It takes light away.
    Negative = 2,
    /// It flickers.
    Flicker = 3,
    /// It is dark until a script takes this mark away: claim C19.
    OffAtStart = 5,
    /// It flickers slowly.
    FlickerSlow = 6,
    /// It pulses.
    Pulse = 7,
    /// It pulses slowly.
    PulseSlow = 8,
    /// It lights a cone.
    Spot = 9,
    /// It lights a cone, in which things throw a shadow.
    SpotShadow = 10,
    /// Its colour shifts.
    ColourShift = 11,
    /// Its colour shifts slowly.
    ColourShiftSlow = 12,
}

impl LampMark {
    /// Whether a lamp with these marks has this one.
    #[must_use]
    pub const fn is_in(self, marks: Marks) -> bool {
        marks.has(self as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_the_bit_with_its_number() {
        let marks = Marks(0x20);
        assert!(LampMark::OffAtStart.is_in(marks) && !LampMark::Flicker.is_in(marks));
        assert_eq!(marks.with(2, true), Marks(0x24));
        assert_eq!(marks.with(2, true).with(5, false), Marks(4));
        assert_eq!(marks.with(31, true), Marks(0x8000_0020));
        assert_eq!(marks.with(32, true), marks);
        assert!(!Marks(u32::MAX).has(32));
    }
}
