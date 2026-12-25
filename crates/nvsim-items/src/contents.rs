// SPDX-License-Identifier: GPL-3.0-only

//! What one container or person holds.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{HashState, StateHash};

use crate::{Details, Thing};

/// Stacks of things, each with how many there are. A stack is never empty.
///
/// It holds at most [`Contents::MOST`] of one base form, all stacks together, so every count that a script asks for is
/// a number that it can hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contents<F = FormId> {
    stacks: BTreeMap<Thing<F>, u32>,
}

impl<F> Default for Contents<F> {
    fn default() -> Self {
        let stacks = BTreeMap::new();
        Self { stacks }
    }
}

/// There is no room for so many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Full;

/// There are only so many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Only(pub u32);

impl<F: Ord + Clone> Contents<F> {
    /// How many things of one base form there can be: the largest whole number of a script. `[hypothesis]`, claim C6 of
    /// `specs/inventory/stacks.md`.
    pub const MOST: u32 = i32::MAX.unsigned_abs();

    /// Every stack, in the order of the base forms and then of the details.
    pub fn stacks(&self) -> impl ExactSizeIterator<Item = (&Thing<F>, u32)> {
        self.stacks.iter().map(|(thing, count)| (thing, *count))
    }

    /// Whether there is nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stacks.is_empty()
    }

    /// How many there are of exactly this thing.
    #[must_use]
    pub fn count(&self, thing: &Thing<F>) -> u32 {
        self.stacks.get(thing).copied().unwrap_or_default()
    }

    /// The stacks of one base form.
    fn of(&self, base: &F) -> impl Iterator<Item = (&Thing<F>, u32)> {
        let first = Thing {
            base: base.clone(),
            details: Details::default(),
        };
        let from = self.stacks.range(first..);
        from.take_while(move |(thing, _)| thing.base == *base)
            .map(|(thing, count)| (thing, *count))
    }

    /// How many there are of one base form, whatever their details.
    #[must_use]
    pub fn count_of(&self, base: &F) -> u32 {
        // All stacks together are at most `MOST`.
        self.of(base).map(|(_, count)| count).sum()
    }

    /// The first stacks of a base form that make this count, or how many there are when there are not enough. In which
    /// order the game empties its stacks is not known: `[hypothesis]`, claim C7 of `specs/inventory/stacks.md`.
    pub(crate) fn pick(&self, base: &F, count: u32) -> Result<Vec<(Thing<F>, u32)>, Only> {
        let mut left = count;
        let mut picked = Vec::new();
        for (thing, there) in self.of(base) {
            if left == 0 {
                break;
            }
            let some = left.min(there);
            picked.push((thing.clone(), some));
            left -= some;
        }
        if left == 0 {
            Ok(picked)
        } else {
            Err(Only(count - left))
        }
    }

    /// Puts things in. When there is no room for all, none goes in.
    pub(crate) fn put(&mut self, thing: Thing<F>, count: u32) -> Result<(), Full> {
        if count > Self::MOST - self.count_of(&thing.base) {
            return Err(Full);
        }
        if count > 0 {
            *self.stacks.entry(thing).or_default() += count;
        }
        Ok(())
    }

    /// Takes things out. When there are not enough, none goes out.
    pub(crate) fn take(&mut self, thing: &Thing<F>, count: u32) -> Result<(), Only> {
        let there = self.count(thing);
        let left = there.checked_sub(count).ok_or(Only(there))?;
        if left == 0 {
            self.stacks.remove(thing);
        } else {
            self.stacks.insert(thing.clone(), left);
        }
        Ok(())
    }
}

impl HashState for Contents {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.stacks.len());
        for (thing, count) in &self.stacks {
            hash.put(thing);
            hash.put(count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Condition;

    const MOST: u32 = Contents::<u8>::MOST;

    fn worn(base: u8, part: f32) -> Thing<u8> {
        let mut thing = Thing::plain(base);
        thing.details.condition = Condition::new(part);
        thing
    }

    #[test]
    fn equal_things_are_one_stack_and_others_are_not() {
        let mut contents = Contents::default();
        for thing in [worn(1, 0.5), Thing::plain(1), worn(1, 0.5), worn(2, 0.5)] {
            contents.put(thing, 2).unwrap();
        }
        let stacks: Vec<_> = contents.stacks().collect();
        let expected = [
            (&Thing::plain(1), 2),
            (&worn(1, 0.5), 4),
            (&worn(2, 0.5), 2),
        ];
        assert_eq!(stacks, expected);
        assert_eq!((contents.count_of(&1), contents.count_of(&3)), (6, 0));
    }

    #[test]
    fn the_count_of_one_base_form_ends_at_the_most_over_all_stacks() {
        let mut contents = Contents::default();
        contents.put(Thing::plain(1), MOST - 1).unwrap();
        assert_eq!(contents.put(worn(1, 1.0), 2), Err(Full));
        assert_eq!(contents.put(worn(1, 1.0), u32::MAX), Err(Full));
        contents.put(worn(1, 1.0), 1).unwrap();
        assert_eq!(contents.put(Thing::plain(1), 1), Err(Full));
        contents.put(Thing::plain(2), MOST).unwrap();
        assert_eq!(contents.count_of(&1), MOST);
    }

    #[test]
    fn an_empty_stack_is_gone_and_nothing_is_taken_when_there_is_too_little() {
        let mut contents = Contents::default();
        contents.put(Thing::plain(1), 3).unwrap();
        contents.put(Thing::plain(1), 0).unwrap();
        contents.put(Thing::plain(9), 0).unwrap();
        assert_eq!(contents.take(&Thing::plain(1), 4), Err(Only(3)));
        assert_eq!(contents.take(&worn(1, 0.5), 1), Err(Only(0)));
        assert_eq!(contents.stacks().len(), 1);
        contents.take(&Thing::plain(1), 3).unwrap();
        assert!(contents.is_empty());
    }

    #[test]
    fn any_of_a_base_form_come_from_its_first_stacks() {
        let mut contents = Contents::default();
        for (thing, count) in [(Thing::plain(1), 2), (worn(1, 0.5), 2), (worn(2, 0.5), 9)] {
            contents.put(thing, count).unwrap();
        }
        let three = contents.pick(&1, 3).unwrap();
        assert_eq!(three, [(Thing::plain(1), 2), (worn(1, 0.5), 1)]);
        assert_eq!(contents.pick(&1, 5), Err(Only(4)));
    }
}
