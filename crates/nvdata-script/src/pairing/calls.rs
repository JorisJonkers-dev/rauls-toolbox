// SPDX-License-Identifier: GPL-3.0-only

//! What one mod calls: its compiled scripts, its conditions and its text files.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use super::fit::{FIRST_OF_THE_EXTENDER, Fitted, Misfit, calls, fit, steps, unread};
use super::known::Known;
use super::words::{Kind, Text};
use crate::decode::{decode, op};
use crate::unit::VarDecl;

/// A compiled script, as a record holds it.
#[derive(Clone, Copy)]
pub struct Script<'a> {
    /// The compiled bytes.
    pub bytes: &'a [u8],
    /// The text beside them.
    pub text: Option<&'a str>,
    /// The variables that the record declares.
    pub variables: &'a [VarDecl],
}

/// How many scripts there are, and how many texts fit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scripts {
    /// Those with compiled bytes.
    pub all: u64,
    /// Those whose bytes cannot be read to their end. Nothing else of them is counted.
    pub damaged: u64,
    /// Those without a text.
    pub without_text: u64,
    /// Those whose text says what the bytes say.
    pub fitting: u64,
    /// Those of them where more words stand behind the arguments of a call than the bytes have.
    pub fitting_with_more: u64,
    /// Those whose text does not, by the reason.
    pub misfits: BTreeMap<Misfit, u64>,
    /// Those that call a function of an extender or of a plugin of one.
    pub extended: u64,
    /// Those of them whose text fits.
    pub extended_fitting: u64,
}

impl Scripts {
    pub(super) fn add(&mut self, other: &Self) {
        self.all += other.all;
        self.damaged += other.damaged;
        self.without_text += other.without_text;
        self.fitting += other.fitting;
        self.fitting_with_more += other.fitting_with_more;
        self.extended += other.extended;
        self.extended_fitting += other.extended_fitting;
        for (why, times) in &other.misfits {
            *self.misfits.entry(*why).or_default() += times;
        }
    }
}

/// Everything that one mod calls, or the game itself. It holds words of scripts that may be no functions, so nothing of
/// it is given out before [`Tally::count`](super::Tally::count) has sorted them.
#[derive(Clone, Default)]
pub struct Calls {
    /// The compiled scripts.
    pub scripts: Scripts,
    /// How many text files were read.
    pub texts: u64,
    /// The calls whose name and number are both known, by the name in lower case.
    pub(super) pairs: BTreeMap<(String, u16), u64>,
    /// The scripts that have each of `pairs`. The key stands for the bytes of the script, so a copy of a script is no
    /// second one.
    pub(super) seen_in: BTreeMap<(String, u16), BTreeSet<u64>>,
    /// The calls of which less was compared, each with its name: those inside the arguments of a call, for every such
    /// statement of a script, and those behind whose arguments more words stand. By the same key as in `seen_in`.
    pub(super) inside: BTreeMap<u64, BTreeSet<Vec<(String, u16)>>>,
    /// Words of texts where a function can stand, in lower case.
    pub(super) words: BTreeMap<String, u64>,
    /// Calls of which only the number is known.
    pub(super) numbers: BTreeMap<u16, u64>,
    /// Conditions by the number of their function.
    pub(super) conditions: BTreeMap<u16, u64>,
    /// How the names of `pairs` are written.
    pub(super) spelling: BTreeMap<String, String>,
}

impl fmt::Debug for Calls {
    /// Counts only: the words are those of somebody's scripts.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Calls")
            .field("scripts", &self.scripts)
            .field("texts", &self.texts)
            .finish_non_exhaustive()
    }
}

impl Calls {
    /// Adds the calls of a compiled script. `inside` gives the numbers of the calls in the arguments of a call, in the
    /// order of the text, for arguments that only the extender can read.
    pub fn script(
        &mut self,
        script: &Script<'_>,
        known: &Known,
        inside: impl Fn(&[u8]) -> Vec<u16>,
    ) {
        let inside = |bytes: &[u8]| {
            let mut numbers = inside(bytes);
            numbers.retain(|number| *number >= op::FIRST_FUNCTION);
            numbers
        };
        self.scripts.all += 1;
        let decoded = decode(script.bytes, &known.table).ok();
        let Some(steps) = decoded.as_ref().and_then(steps) else {
            self.scripts.damaged += 1;
            return;
        };
        let all = calls(&steps);
        let extended = all.iter().any(|call| call.opcode >= FIRST_OF_THE_EXTENDER);
        self.scripts.extended += u64::from(extended);
        let is_empty = |text: &&str| text.chars().all(|one| one.is_whitespace() || one == '\0');
        if let Some(text) = script.text.filter(|text| !is_empty(text)) {
            let text = Text::read(text);
            match fit(&text, &steps, script.variables, &known.table) {
                Ok(calls) => {
                    self.scripts.fitting += 1;
                    let has_more = calls.iter().any(|call| call.has_more);
                    self.scripts.fitting_with_more += u64::from(has_more);
                    self.scripts.extended_fitting += u64::from(extended);
                    let mut key = DefaultHasher::new();
                    script.bytes.hash(&mut key);
                    let key = key.finish();
                    let lists = self.fitted(key, &text, &calls, known, inside);
                    if !lists.is_empty() {
                        self.inside.entry(key).or_default().extend(lists);
                    }
                    return;
                }
                Err(why) => *self.scripts.misfits.entry(why).or_default() += 1,
            }
        } else {
            self.scripts.without_text += 1;
        }
        for call in all {
            *self.numbers.entry(call.opcode).or_default() += 1;
            for number in unread(call).map_or_default(&inside) {
                *self.numbers.entry(number).or_default() += 1;
            }
        }
    }

    /// Adds the calls of a script whose text fits. Gives those of which less was compared, statement by statement.
    fn fitted(
        &mut self,
        script: u64,
        text: &Text<'_>,
        calls: &[Fitted<'_, '_>],
        known: &Known,
        inside: impl Fn(&[u8]) -> Vec<u16>,
    ) -> BTreeSet<Vec<(String, u16)>> {
        let mut lists = BTreeSet::new();
        for call in calls {
            if let Some(name) = call.name {
                let key = key_of(name, known);
                let spelling = self
                    .spelling
                    .entry(key.clone())
                    .or_insert_with(|| name.into());
                if name < spelling.as_str() {
                    name.clone_into(spelling);
                }
                if call.has_more {
                    *self.numbers.entry(call.number).or_default() += 1;
                    lists.insert(vec![(key, call.number)]);
                } else {
                    let pair = (key, call.number);
                    self.seen_in.entry(pair.clone()).or_default().insert(script);
                    *self.pairs.entry(pair).or_default() += 1;
                }
            } else {
                *self.numbers.entry(call.number).or_default() += 1;
            }
            let Some((bits, bytes)) = &call.inside else {
                continue;
            };
            let numbers = inside(bytes);
            let words = text.callable(bits);
            let functions = words.iter().filter(|word| known.get(word).is_some());
            let functions: Vec<String> = functions.map(|word| key_of(word, known)).collect();
            if numbers.len() > functions.len() {
                // The bytes have a call that no word on the list explains, so the numbers say more.
                for number in numbers {
                    *self.numbers.entry(number).or_default() += 1;
                }
                continue;
            }
            for word in words {
                *self.words.entry(key_of(word, known)).or_default() += 1;
            }
            if !numbers.is_empty() && numbers.len() == functions.len() {
                lists.insert(functions.into_iter().zip(numbers).collect::<Vec<_>>());
            }
        }
        lists
    }

    /// Adds a condition that asks the function with this number.
    pub fn condition(&mut self, number: u16) {
        *self.conditions.entry(number).or_default() += 1;
    }

    /// Adds the calls of a script that is only a text, by its words.
    pub fn text(&mut self, text: &str, known: &Known) {
        self.texts += 1;
        let text = Text::read(text);
        let lines = text.lines.iter();
        for line in lines.filter(|line| !matches!(line.kind, Kind::Begin | Kind::ScriptName)) {
            for word in text.callable(&line.bits) {
                *self.words.entry(key_of(word, known)).or_default() += 1;
            }
        }
    }

    /// Adds the calls of another part of the same mod.
    pub fn merge(&mut self, other: Self) {
        self.scripts.add(&other.scripts);
        self.texts += other.texts;
        add_all(&mut self.pairs, other.pairs);
        for (pair, scripts) in other.seen_in {
            self.seen_in.entry(pair).or_default().extend(scripts);
        }
        for (key, lists) in other.inside {
            self.inside.entry(key).or_default().extend(lists);
        }
        add_all(&mut self.words, other.words);
        add_all(&mut self.numbers, other.numbers);
        add_all(&mut self.conditions, other.conditions);
        for (key, name) in other.spelling {
            let own = self.spelling.entry(key).or_insert_with(|| name.clone());
            if name < *own {
                *own = name;
            }
        }
    }
}

fn add_all<K: Ord>(to: &mut BTreeMap<K, u64>, from: BTreeMap<K, u64>) {
    for (key, times) in from {
        *to.entry(key).or_default() += times;
    }
}

/// A name in lower case. One of several names of a row counts as the first of them.
pub(super) fn key_of(name: &str, known: &Known) -> String {
    let first = known.get(name).map_or(name, |function| &function.name);
    first.to_ascii_lowercase()
}
