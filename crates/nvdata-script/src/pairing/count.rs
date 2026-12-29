// SPDX-License-Identifier: GPL-3.0-only

//! Which name belongs to which number, and how many mods call each function.

use std::collections::{BTreeMap, BTreeSet};

use super::calls::{Calls, Scripts, key_of};
use super::known::Known;
use crate::decode::op;
use crate::names::State;

/// A call of which less is compared, inside the arguments of another or with more words behind it, has to be seen with its
/// name in so many different scripts before the two are paired.
const SEEN_INSIDE: usize = 2;

/// How often something is called.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Uses {
    /// By how many different mods.
    pub mods: u64,
    /// How often the mods call it.
    pub calls: u64,
    /// How often the game's own files call it.
    pub in_the_game: u64,
}

/// A function that is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Called {
    /// Its name.
    pub name: String,
    /// The number by which a compiled script calls it, when that is certain.
    pub number: Option<u16>,
    /// In how many different scripts the two were seen together. It is 0 when only a row has the number. A text in which
    /// only this name was changed fits too, so a pair that was seen in one or two scripts says less.
    pub seen: u64,
    /// How often it is called.
    pub uses: Uses,
    /// The id of its family, when it is on the list of functions.
    pub family: Option<String>,
    /// How far it is.
    pub state: State,
}

/// A number that is called, and no one name for it is certain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unnamed {
    /// The number.
    pub number: u16,
    /// A condition has it, and not a compiled script.
    pub of_a_condition: bool,
    /// The origin whose range it is in.
    pub owner: Option<&'static str>,
    /// How often it is called where no text says the name.
    pub uses: Uses,
}

/// Why a name was paired with no number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Doubt {
    /// It stands where the bytes have one number, and elsewhere another.
    TwoNumbers,
    /// Another name stands at the same number. They can be two names of one function.
    TwoNames,
    /// A page gives the number to another origin than that of the function.
    AnotherOrigin,
    /// It was seen in one script only, at a call of which less is compared.
    SeenOnce,
}

/// A name that was seen with a number and is not paired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unpaired {
    /// The name.
    pub name: String,
    /// The numbers, with how many different scripts have each. A number of a row that no script has is there with 0.
    pub numbers: Vec<(u16, u64)>,
    /// Why.
    pub doubt: Doubt,
}

/// What the files of a game and of its mods call.
#[derive(Debug, Clone, Default)]
pub struct Tally {
    game: Calls,
    mods: Vec<Calls>,
}

/// The result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count {
    /// Every function that is called, the one that most mods call first.
    pub functions: Vec<Called>,
    /// The numbers without a name, in the same order.
    pub unnamed: Vec<Unnamed>,
    /// The names without a number for which there was one.
    pub unpaired: Vec<Unpaired>,
    /// How many mods were read.
    pub mods: u64,
    /// The scripts of the game.
    pub of_the_game: Scripts,
    /// The scripts of the mods.
    pub of_the_mods: Scripts,
    /// The conditions and the text files, of the game and of the mods together.
    pub others: [u64; 2],
    /// How many statements of which less is compared contradict what is certain. None of their calls is paired.
    pub contradicting: u64,
    /// How many functions that a condition can name have a number that is 0x1000 more in a compiled script, and how many
    /// have another. No page that was read says how the two belong together.
    pub like_in_conditions: [u64; 2],
}

/// The pairs that are certain, both ways.
#[derive(Default)]
struct Settled {
    /// With how many scripts they were seen together in.
    numbers: BTreeMap<String, (u16, u64)>,
    names: BTreeMap<u16, String>,
    unpaired: Vec<Unpaired>,
    contradicting: u64,
}

/// The numbers of each name with the scripts that they were seen together in, and the names of each number.
#[derive(Default)]
struct Evidence {
    numbers: BTreeMap<String, BTreeMap<u16, BTreeSet<u64>>>,
    names: BTreeMap<u16, BTreeSet<String>>,
}

impl Evidence {
    fn add(&mut self, name: &str, number: u16, scripts: impl IntoIterator<Item = u64>) {
        let numbers = self.numbers.entry(name.to_owned()).or_default();
        numbers.entry(number).or_default().extend(scripts);
        self.names
            .entry(number)
            .or_default()
            .insert(name.to_owned());
    }

    /// Whether nothing here speaks against the pair.
    fn allows(&self, name: &str, number: u16) -> bool {
        let numbers = self.numbers.get(name);
        let names = self.names.get(&number);
        numbers.is_none_or(|all| all.keys().eq([&number]))
            && names.is_none_or(|all| all.iter().eq([name]))
    }

    fn doubt(&self, name: &str, known: &Known) -> Option<Doubt> {
        let numbers = self.numbers.get(name)?;
        let (number, _) = numbers.first_key_value()?;
        if numbers.len() > 1 {
            Some(Doubt::TwoNumbers)
        } else if !known.can_have(name, *number) {
            Some(Doubt::AnotherOrigin)
        } else if self.names.get(number).is_some_and(|names| names.len() > 1) {
            Some(Doubt::TwoNames)
        } else {
            None
        }
    }
}

impl Tally {
    /// Adds files of the game itself.
    pub fn add_game(&mut self, calls: Calls) {
        self.game.merge(calls);
    }

    /// Adds a mod, whole.
    pub fn add_mod(&mut self, calls: Calls) {
        self.mods.push(calls);
    }

    fn all(&self) -> impl Iterator<Item = &Calls> {
        std::iter::once(&self.game).chain(&self.mods)
    }

    /// Pairs the names with the numbers, and counts.
    #[must_use]
    pub fn count(&self, known: &Known) -> Count {
        let settled = self.settle(known);
        let mut functions: BTreeMap<String, Uses> = BTreeMap::new();
        let mut unnamed: BTreeMap<(bool, u16), Uses> = BTreeMap::new();
        for (at, calls) in self.all().enumerate() {
            let (its, others) = resolve(calls, known, &settled);
            let add = |uses: &mut Uses, times: u64| {
                if at == 0 {
                    uses.in_the_game += times;
                } else {
                    uses.mods += 1;
                    uses.calls += times;
                }
            };
            for (name, times) in its {
                add(functions.entry(name).or_default(), times);
            }
            for (number, times) in others {
                add(unnamed.entry(number).or_default(), times);
            }
        }
        let functions = functions.into_iter().map(|(key, uses)| {
            let function = known.get(&key);
            let (number, seen) = settled.numbers.get(&key).copied().unzip();
            Called {
                name: self.written(&key, known),
                number,
                seen: seen.unwrap_or_default(),
                uses,
                family: function.and_then(|function| function.family.clone()),
                state: function.map_or(State::NoRow, |function| function.state),
            }
        });
        let mut functions: Vec<Called> = functions.collect();
        functions.sort_by(|a, b| b.uses.cmp(&a.uses).then_with(|| a.name.cmp(&b.name)));
        let unnamed = unnamed
            .into_iter()
            .map(|((of_a_condition, number), uses)| Unnamed {
                number,
                of_a_condition,
                owner: known.owner(number).filter(|_| !of_a_condition),
                uses,
            });
        let mut unnamed: Vec<Unnamed> = unnamed.collect();
        unnamed.sort_by(|a, b| b.uses.cmp(&a.uses).then_with(|| a.number.cmp(&b.number)));
        let mut of_the_mods = Scripts::default();
        for calls in &self.mods {
            of_the_mods.add(&calls.scripts);
        }
        let mut like_in_conditions = [0, 0];
        for (name, (number, _)) in &settled.numbers {
            if let Some(own) = known.number_in_conditions(name) {
                like_in_conditions[usize::from(*number != op::FIRST_FUNCTION + own)] += 1;
            }
        }
        let conditions = self.all().flat_map(|calls| calls.conditions.values());
        Count {
            functions,
            unnamed,
            mods: self.mods.len() as u64,
            of_the_game: self.game.scripts.clone(),
            of_the_mods,
            others: [conditions.sum(), self.all().map(|calls| calls.texts).sum()],
            contradicting: settled.contradicting,
            unpaired: settled.unpaired,
            like_in_conditions,
        }
    }

    /// How a name is written: by its page, or else as the scripts have it.
    fn written(&self, key: &str, known: &Known) -> String {
        if let Some(function) = known.get(key) {
            return function.name.clone();
        }
        let spellings = self.all().filter_map(|calls| calls.spelling.get(key));
        spellings
            .min()
            .map_or_else(|| key.to_owned(), String::clone)
    }

    /// First the calls whose whole statement was compared. Those of which less was compared are then only believed where
    /// they contradict none of them.
    fn settle(&self, known: &Known) -> Settled {
        let mut sure = Evidence::default();
        for (number, name) in known.numbered() {
            sure.add(&name.to_ascii_lowercase(), number, []);
        }
        for calls in self.all() {
            for ((name, number), scripts) in &calls.seen_in {
                sure.add(name, *number, scripts.iter().copied());
            }
        }
        let mut settled = Settled::default();
        let mut scripts: BTreeMap<u64, BTreeSet<&[(String, u16)]>> = BTreeMap::new();
        for calls in self.all() {
            for (key, lists) in &calls.inside {
                let lists = lists.iter().map(Vec::as_slice);
                scripts.entry(*key).or_default().extend(lists);
            }
        }
        let mut inside = Evidence::default();
        for (script, lists) in scripts {
            let mut of_the_script = BTreeSet::new();
            for list in lists {
                let fits = |(name, number): &(String, u16)| {
                    let mut others = list.iter().filter(|(own, _)| own == name);
                    sure.allows(name, *number)
                        && known.can_have(name, *number)
                        && others.all(|(_, other)| other == number)
                };
                if list.iter().all(fits) {
                    of_the_script.extend(list);
                } else {
                    settled.contradicting += 1;
                }
            }
            for (name, number) in of_the_script {
                if !sure.numbers.contains_key(name) {
                    inside.add(name, *number, [script]);
                }
            }
        }
        for (evidence, least) in [(&sure, 0), (&inside, SEEN_INSIDE)] {
            for (name, numbers) in &evidence.numbers {
                let few = numbers.values().any(|scripts| scripts.len() < least);
                let doubt = evidence
                    .doubt(name, known)
                    .or(few.then_some(Doubt::SeenOnce));
                if let Some(doubt) = doubt {
                    settled.unpaired.push(Unpaired {
                        name: self.written(name, known),
                        numbers: numbers
                            .iter()
                            .map(|(number, scripts)| (*number, scripts.len() as u64))
                            .collect(),
                        doubt,
                    });
                } else if let Some((number, scripts)) = numbers.first_key_value() {
                    let seen = scripts.len() as u64;
                    settled.numbers.insert(name.clone(), (*number, seen));
                    settled.names.insert(*number, name.clone());
                }
            }
        }
        settled
            .unpaired
            .sort_by(|a, b| (a.doubt, &a.name).cmp(&(b.doubt, &b.name)));
        settled
    }
}

type Named = BTreeMap<String, u64>;
/// By the number, and whether it is that of a condition.
type Numbered = BTreeMap<(bool, u16), u64>;

/// What a mod calls, by the names that are certain. A word that is no function of the list and was never seen at a call is
/// left out here: it can be anything.
fn resolve(calls: &Calls, known: &Known, settled: &Settled) -> (Named, Numbered) {
    let (mut named, mut unnamed) = (Named::new(), Numbered::new());
    for ((name, _), times) in &calls.pairs {
        *named.entry(name.clone()).or_default() += times;
    }
    for (word, times) in &calls.words {
        if known.get(word).is_some() || settled.numbers.contains_key(word) {
            *named.entry(word.clone()).or_default() += times;
        }
    }
    for (number, times) in &calls.numbers {
        match settled.names.get(number) {
            Some(name) => *named.entry(name.clone()).or_default() += times,
            None => *unnamed.entry((false, *number)).or_default() += times,
        }
    }
    for (number, times) in &calls.conditions {
        match known.condition(*number) {
            Some(name) => *named.entry(key_of(name, known)).or_default() += times,
            None => *unnamed.entry((true, *number)).or_default() += times,
        }
    }
    (named, unnamed)
}
