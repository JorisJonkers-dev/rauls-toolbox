// SPDX-License-Identifier: GPL-3.0-only

//! [`Changed`]: what play has set of one light.

use std::collections::BTreeMap;

use nvsim_core::{HashState, Refusal, StateHash};
use nvsim_save::{SaveError, SectionReader, SectionWriter};

use crate::{Marks, Numbered};

/// The numbers and the marks that play has set of a cell, a template or a lamp. Everything else is as the plugin has it,
/// also when a newer plugin has another value.
#[derive(Debug, Clone, PartialEq)]
pub struct Changed<V> {
    /// As they were set. What a light makes of a number that does not fit is its own matter.
    values: BTreeMap<V, f32>,
    /// Which marks were set or taken away.
    decided: Marks,
    /// Which of those are set.
    on: Marks,
}

impl<V> Default for Changed<V> {
    fn default() -> Self {
        Self {
            values: BTreeMap::new(),
            decided: Marks::default(),
            on: Marks::default(),
        }
    }
}

impl<V: Numbered> Changed<V> {
    /// The numbers that were set, each with its value.
    pub fn values(&self) -> impl ExactSizeIterator<Item = (V, f32)> {
        self.values.iter().map(|(which, to)| (*which, *to))
    }

    /// These marks with those of play.
    #[must_use]
    pub const fn marks(&self, first: Marks) -> Marks {
        Marks(first.0 & !self.decided.0 | self.on.0)
    }

    /// The same with this number.
    #[must_use]
    pub fn with(mut self, which: V, to: f32) -> Self {
        self.values.insert(which, to);
        self
    }

    /// The same with this mark set or taken away.
    #[must_use]
    pub const fn with_mark(mut self, mark: u8, on: bool) -> Self {
        self.decided = self.decided.with(mark, true);
        self.on = self.on.with(mark, on);
        self
    }

    /// Writes it: the list of the numbers, each with its place in [`Numbered::ALL`] as `u8` and its value as `f32`, and
    /// the two sets of marks as `u32`.
    pub(crate) fn write(&self, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.list(&self.values, |out, (which, to)| {
            out.u8(which.number());
            out.f32(*to);
            Ok(())
        })?;
        out.u32(self.decided.0);
        out.u32(self.on.0);
        Ok(())
    }

    /// Reads what [`Changed::write`] wrote. Play can set these marks of such a light and no others.
    pub(crate) fn read(input: &mut SectionReader<'_>, can: Marks) -> Result<Self, SaveError> {
        let mut values = BTreeMap::new();
        input.list(|input| {
            let which = V::of_number(input.u8()?);
            let which = which.ok_or_else(|| input.wrong("a light has no such number"))?;
            let to = finite(input.f32()?).map_err(|refusal| input.wrong(refusal.to_string()))?;
            if values.insert(which, to).is_some() {
                return Err(input.wrong(format!("{which:?} was set twice")));
            }
            Ok(())
        })?;
        let (decided, on) = (Marks(input.u32()?), Marks(input.u32()?));
        if on.0 & !decided.0 != 0 {
            return Err(input.wrong("a mark is set that nobody has set"));
        }
        if decided.0 & !can.0 != 0 {
            return Err(input.wrong("a mark was set that nobody can set"));
        }
        Ok(Self {
            values,
            decided,
            on,
        })
    }
}

/// The same number, with one zero for the two that a float has. They are equal and have other bits, so a store that keeps
/// what is equal would differ from the same one after a load.
pub(crate) const fn one_zero(number: f32) -> f32 {
    number + 0.0
}

/// The number, when it is one that a light can have.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] for one that is not finite.
pub(crate) fn finite(number: f32) -> Result<f32, Refusal> {
    let refused = || Refusal::Impossible {
        reason: format!("{number} is no number of a light"),
    };
    number
        .is_finite()
        .then_some(one_zero(number))
        .ok_or_else(refused)
}

impl<V: Numbered> HashState for Changed<V> {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            values,
            decided,
            on,
        } = self;
        hash.len(values.len());
        for (which, to) in values {
            hash.put(&which.number());
            hash.put(to);
        }
        hash.put(decided);
        hash.put(on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_has_one_zero_and_what_is_no_number_is_refused() {
        let bits = |number: f32| finite(number).map(f32::to_bits);
        assert_eq!(bits(-0.0), Ok(0));
        assert_eq!(bits(0.0), Ok(0));
        assert_eq!(bits(-1.5), Ok((-1.5_f32).to_bits()));
        for number in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(finite(number).is_err(), "{number}");
        }
    }
}
