// SPDX-License-Identifier: GPL-3.0-only

//! Forms that are made while the game runs, and the numbers that their ids have.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use nvdata_resolve::{FormId, LocalId};

use super::{Form, FormKind};
use crate::command::CommandSource;
use crate::hash::{HashState, StateHash};

/// The highest number.
pub(crate) const LAST: u32 = LocalId::MAX.get();

/// Who made a form in play.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Creator {
    /// Whoever sent the command that made it.
    Source(CommandSource),
    /// The game itself, in a system or a script.
    Game,
}

impl HashState for Creator {
    fn hash_state(&self, hash: &mut StateHash) {
        match self {
            Self::Source(source) => {
                hash.put(&true);
                hash.put(source);
            }
            Self::Game => hash.put(&false),
        }
    }
}

/// Which numbers were given, and to whom.
///
/// The next form gets the lowest number that is not spent. In a new game the numbers rise one by one. Only a load
/// frees numbers, and those are given first after it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Numbers {
    /// The first and the last number of every run of spent numbers. Between two runs a number is free, so the same
    /// numbers always give the same runs.
    pub(crate) runs: BTreeMap<u32, u32>,
    pub(crate) creators: BTreeMap<u32, Creator>,
}

impl Numbers {
    fn next(&self) -> Option<u32> {
        match self.runs.first_key_value() {
            Some((0, &LAST)) => None,
            Some((0, last)) => Some(last + 1),
            _ => Some(0),
        }
    }

    pub(crate) fn spend(&mut self, number: u32) {
        let (mut first, mut last) = (number, number);
        if let Some((from, to)) = self.runs.range(..=number).next_back() {
            if *to >= number {
                return;
            }
            if to + 1 == number {
                first = *from;
            }
        }
        if let Some(to) = self.runs.remove(&(number + 1)) {
            last = to;
        }
        self.runs.insert(first, last);
    }

    pub(crate) fn is_spent(&self, number: u32) -> bool {
        let run = self.runs.range(..=number).next_back();
        run.is_some_and(|(_, last)| number <= *last)
    }

    /// Frees every number that is not among these. A number that was free stays free, also when it is among them: a
    /// command can name a form before it is made.
    pub(crate) fn free_all_but(&mut self, named: &BTreeSet<LocalId>) {
        let before = Self {
            runs: std::mem::take(&mut self.runs),
            creators: BTreeMap::new(),
        };
        let named = named.iter().map(|number| number.get());
        named
            .filter(|number| before.is_spent(*number))
            .for_each(|number| self.spend(number));
        let creators = std::mem::take(&mut self.creators).into_iter();
        self.creators = creators
            .filter(|(number, _)| self.is_spent(*number))
            .collect();
    }
}

/// A form whose type is not known.
trait Made: Any + Send + Sync {
    fn kind(&self) -> FormKind;
    fn hash_state(&self, hash: &mut StateHash);
}

impl<F: Form + HashState> Made for F {
    fn kind(&self) -> FormKind {
        F::KIND
    }

    fn hash_state(&self, hash: &mut StateHash) {
        HashState::hash_state(self, hash);
    }
}

/// Whether this form is an `F`.
fn is<F: Form>(form: &dyn Made) -> bool {
    let form: &dyn Any = form;
    form.is::<F>()
}

/// The forms that were made in play, which are state: they are hashed, and the domain of each kind saves its own.
#[derive(Clone, Default)]
pub(crate) struct RunTimeForms {
    pub(crate) numbers: Numbers,
    /// Shared with a copy of the state, because a form is replaced as a whole.
    forms: BTreeMap<FormId, Arc<dyn Made>>,
    /// The forms that were written since the end of the tick before the last one. It is no state.
    written: Vec<FormId>,
    /// How many of them were written before the end of the last tick.
    told: usize,
}

/// A form that was made or replaced in play, for a copy of the state.
#[derive(Clone)]
pub(crate) struct WrittenForm {
    id: FormId,
    form: Arc<dyn Made>,
    creator: Option<Creator>,
}

/// What is there before the first form is made.
pub(super) static NONE: RunTimeForms = RunTimeForms {
    numbers: Numbers {
        runs: BTreeMap::new(),
        creators: BTreeMap::new(),
    },
    forms: BTreeMap::new(),
    written: Vec::new(),
    told: 0,
};

impl RunTimeForms {
    /// Adds a form under the next number, or gives nothing when every number is spent.
    pub(crate) fn make<F: Form + HashState>(&mut self, form: F, by: Creator) -> Option<FormId> {
        let number = self.numbers.next()?;
        self.numbers.spend(number);
        self.numbers.creators.insert(number, by);
        let id = FormId::run_time(LocalId::new(number).ok()?);
        self.write(id, Arc::new(form));
        Some(id)
    }

    /// Adds a form of a save under the id that it had.
    pub(crate) fn put_back<F: Form + HashState>(&mut self, id: FormId, form: F) {
        assert!(id.is_run_time(), "{id} was not made in play");
        self.numbers.spend(id.local().get());
        self.write(id, Arc::new(form));
    }

    /// Puts a form in the place of the one with this id. Returns whether there is one of its type.
    pub(crate) fn replace<F: Form + HashState>(&mut self, id: FormId, form: F) -> bool {
        let is_there = self.forms.get(&id).is_some_and(|made| is::<F>(&**made));
        if is_there {
            self.write(id, Arc::new(form));
        }
        is_there
    }

    fn write(&mut self, id: FormId, form: Arc<dyn Made>) {
        self.forms.insert(id, form);
        self.written.push(id);
    }

    /// Forgets what was written up to the end of the last tick, because another one begins.
    pub(crate) fn begin(&mut self) {
        self.written.drain(..self.told);
        self.told = 0;
    }

    /// Ends a tick.
    pub(crate) const fn end(&mut self) {
        self.told = self.written.len();
    }

    /// The forms that were written in the last tick, or between it and the one before.
    pub(crate) fn written(&self) -> Vec<WrittenForm> {
        let written = self.written[..self.told].iter();
        let written = written.collect::<BTreeSet<_>>().into_iter();
        let written = written.filter_map(|id| {
            Some(WrittenForm {
                id: *id,
                form: Arc::clone(self.forms.get(id)?),
                creator: self.creator(*id).cloned(),
            })
        });
        written.collect()
    }

    /// Writes the same as another state, of which this is a copy.
    pub(crate) fn write_again(&mut self, written: &[WrittenForm]) {
        for WrittenForm { id, form, creator } in written {
            let number = id.local().get();
            self.numbers.spend(number);
            if let Some(creator) = creator {
                self.numbers.creators.insert(number, creator.clone());
            }
            self.write(*id, Arc::clone(form));
        }
    }

    /// Goes on with the numbers of a save. Those of the forms that are here are spent, whatever the save says.
    pub(crate) fn go_on_with(&mut self, numbers: Numbers) {
        self.numbers = numbers;
        for id in self.forms.keys() {
            self.numbers.spend(id.local().get());
        }
    }

    pub(super) fn get<F: Form>(&self, id: FormId) -> Option<&F> {
        let form: &dyn Any = &**self.forms.get(&id)?;
        form.downcast_ref()
    }

    pub(super) fn kind(&self, id: FormId) -> Option<FormKind> {
        self.forms.get(&id).map(|form| form.kind())
    }

    pub(super) fn ids_of<F: Form>(&self) -> impl Iterator<Item = FormId> + use<'_, F> {
        let of_type = self.forms.iter().filter(|(_, form)| is::<F>(&***form));
        of_type.map(|(id, _)| *id)
    }

    pub(super) fn creator(&self, id: FormId) -> Option<&Creator> {
        let number = id.is_run_time().then(|| id.local().get())?;
        self.numbers.creators.get(&number)
    }
}

impl HashState for RunTimeForms {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.numbers.runs.len());
        for (first, last) in &self.numbers.runs {
            hash.put(first);
            hash.put(last);
        }
        hash.len(self.numbers.creators.len());
        for (number, creator) in &self.numbers.creators {
            hash.put(number);
            hash.put(creator);
        }
        hash.len(self.forms.len());
        for (id, form) in &self.forms {
            hash.put(id);
            hash.put(form.kind().signature().as_slice());
            form.hash_state(hash);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::collection::{btree_set, vec};
    use proptest::prelude::*;

    fn numbers(spent: &[u32]) -> Numbers {
        let mut numbers = Numbers::default();
        for number in spent {
            numbers.spend(*number);
            numbers.creators.insert(*number, Creator::Game);
        }
        numbers
    }

    fn named(numbers: impl IntoIterator<Item = u32>) -> BTreeSet<LocalId> {
        let numbers = numbers.into_iter();
        numbers
            .map(|number| LocalId::new(number).unwrap())
            .collect()
    }

    #[test]
    fn the_last_number_is_given_and_then_none() {
        let mut numbers = Numbers {
            runs: BTreeMap::from([(0, LAST - 1)]),
            creators: BTreeMap::new(),
        };
        assert_eq!(numbers.next(), Some(LAST));
        numbers.spend(LAST);
        assert_eq!(numbers.runs, BTreeMap::from([(0, LAST)]));
        assert_eq!(numbers.next(), None);
        numbers.free_all_but(&named([0, LAST]));
        assert_eq!(numbers.next(), Some(1));
    }

    #[test]
    fn a_number_that_was_never_given_is_not_spent_because_something_names_it() {
        let mut numbers = numbers(&[0, 1, 2]);
        numbers.free_all_but(&named([1, 2, 7]));
        assert_eq!(numbers.runs, BTreeMap::from([(1, 2)]));
        assert_eq!(numbers.creators.keys().copied().collect::<Vec<_>>(), [1, 2]);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]

        /// Compared with a plain set of numbers.
        #[test]
        fn the_runs_hold_the_numbers_that_were_spent(
            spent in vec(0_u32..40, 0..60),
            kept in btree_set(0_u32..40, 0..20),
        ) {
            let mut numbers = numbers(&spent);
            let mut plain: BTreeSet<u32> = spent.into_iter().collect();
            for free in [false, true] {
                if free {
                    numbers.free_all_but(&named(kept.clone()));
                    plain.retain(|number| kept.contains(number));
                }
                for number in 0..42 {
                    prop_assert_eq!(numbers.is_spent(number), plain.contains(&number));
                }
                let next = (0..42).find(|number| !plain.contains(number));
                prop_assert_eq!(numbers.next(), next);
                let runs: Vec<_> = numbers.runs.iter().map(|(first, last)| (*first, *last)).collect();
                prop_assert!(runs.windows(2).all(|two| two[0].1 + 1 < two[1].0), "{:?}", runs);
                prop_assert!(numbers.creators.keys().eq(&plain));
            }
        }
    }
}
