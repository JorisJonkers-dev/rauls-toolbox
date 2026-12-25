// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

use nvdata_script::unit::VarDecl;
use nvsim_core::{DomainSection, Stores};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use crate::forms::global::GlobalForm;
use crate::forms::script::{Script, ScriptForm};
use crate::stores::at_start;
use crate::stores::globals::GLOBALS;
use crate::stores::next::{NEXT, Next};
use crate::stores::stops::{STOPS, Stops};
use crate::stores::variables::{self, VARIABLES};
use crate::vm::{Held, rules};
use crate::{Around, script_of};

/// The section `script`: the variables of the scripts, the globals, and how the scripts of a tick go on.
///
/// It is a copy, so it can be written while the game goes on. A variable is known by its name, so a script of a newer
/// plugin keeps those that it still has, whatever numbers they have now.
///
/// `A` says which reference has which script. A game restores this section after the one with its references.
#[derive(Debug, Clone)]
pub struct ScriptSection<A> {
    /// The variables that are not 0, by the reference and its script.
    variables: BTreeMap<(StableKey, StableKey), BTreeMap<Name, Saved>>,
    /// The number of every global. A save has them all, because what the plugin says is only their start:
    /// `[documented]`, claim C17 of `specs/script/language-variables-and-values.md`.
    globals: BTreeMap<StableKey, f32>,
    /// How often each script stopped, by the number of the statement.
    stops: BTreeMap<StableKey, BTreeMap<u32, u64>>,
    /// The reference with which the next tick begins, when it is not the first.
    next: Option<StableKey>,
    around: PhantomData<fn() -> A>,
}

impl<A> Default for ScriptSection<A> {
    fn default() -> Self {
        Self {
            variables: BTreeMap::new(),
            globals: BTreeMap::new(),
            stops: BTreeMap::new(),
            next: None,
            around: PhantomData,
        }
    }
}

impl<A> ScriptSection<A> {
    /// Whether it says nothing, so that a save can do without it.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.variables.is_empty()
            && self.globals.is_empty()
            && self.stops.is_empty()
            && self.next.is_none()
    }
}

/// How a save names a variable.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Name {
    /// Its name in lower case, because the language does not tell the two apart: `[documented]`, claim C1 of
    /// `specs/script/language-expressions-and-calls.md`.
    Text(String),
    /// The number of one that has no name, or that of another variable before it.
    Number(u32),
}

/// The variables of a script with their names in a save. No two have one name, also when a plugin has made that mistake:
/// a script cannot have it by claim C3 of `specs/script/language-variables-and-values.md`.
fn named(script: &Script) -> Vec<(Name, &VarDecl)> {
    let mut taken = BTreeSet::new();
    let named = script.variables.iter().map(|variable| {
        let name = variable.name.to_lowercase();
        let name = if name.is_empty() || !taken.insert(name.clone()) {
            Name::Number(variable.index)
        } else {
            Name::Text(name)
        };
        (name, variable)
    });
    named.collect()
}

/// What a variable holds, in a save.
#[derive(Debug, Clone, PartialEq)]
enum Saved {
    Number(f64),
    Form(StableKey),
}

impl<A: Around> DomainSection for ScriptSection<A> {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let forms = stores.forms();
        let mut section = asleep;
        for (id, all) in stores.get(VARIABLES).iter() {
            let Some(form) = forms.get::<ScriptForm>(all.script) else {
                continue;
            };
            let key = (keys.to_stable(id)?, keys.to_stable(all.script)?);
            let there = section.variables.entry(key).or_default();
            for (name, variable) in named(form.script()) {
                let held = match all.get(variable.index) {
                    Held::NOTHING => continue,
                    Held::Number(number) => Saved::Number(number),
                    Held::Form(form) => Saved::Form(keys.to_stable(form)?),
                };
                there.insert(name, held);
            }
        }
        for (id, number) in stores.get(GLOBALS).iter() {
            section.globals.insert(keys.to_stable(id)?, *number);
        }
        for (id, stops) in stores.get(STOPS).iter() {
            section.stops.insert(keys.to_stable(id)?, stops.0.clone());
        }
        let next = stores.get(NEXT).iter().next();
        section.next = next.map(|(id, _)| keys.to_stable(id)).transpose()?;
        Ok(section)
    }

    /// Everything of the save comes back that still has a place. The rest stays asleep: the variables of a reference
    /// that is gone or has another script now, one that the script no longer has or that cannot hold the value any more,
    /// one that holds a form of a plugin that is gone, and a global that is gone.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        self.variables.retain(|(reference, script), values| {
            let ids = (keys.from_stable(reference), keys.from_stable(script));
            let (Some(reference), Some(script)) = ids else {
                return true;
            };
            let forms = stores.forms();
            let form = forms.get::<ScriptForm>(script);
            let form = form.filter(|_| script_of::<A>(forms, reference) == Some(script));
            let Some(form) = form else { return true };
            let mut back = Vec::new();
            for (name, variable) in named(form.script()) {
                let held = match values.get(&name) {
                    Some(Saved::Number(number)) => Held::number(*number).ok(),
                    Some(Saved::Form(form)) => keys.from_stable(form).map(Held::Form),
                    None => None,
                };
                if let Some(held) = held.and_then(|held| rules::stored(variable.ty, held).ok()) {
                    values.remove(&name);
                    back.push((variable.index, held));
                }
            }
            variables::put_back(stores, reference, script, back);
            !values.is_empty()
        });
        self.globals.retain(|key, number| {
            let id = keys.from_stable(key);
            let form = id.and_then(|id| Some((id, stores.forms().get::<GlobalForm>(id)?.is_whole)));
            let number = form.and_then(|(id, is_whole)| {
                Some((
                    id,
                    rules::stored_in_global(is_whole, (*number).into()).ok()?,
                ))
            });
            let Some((id, number)) = number else {
                return true;
            };
            at_start(stores, GLOBALS).insert(id, number);
            false
        });
        self.stops.retain(|key, stops| {
            let id = keys.from_stable(key);
            let id = id.filter(|id| stores.forms().get::<ScriptForm>(*id).is_some());
            let Some(id) = id else { return true };
            at_start(stores, STOPS).insert(id, Stops(std::mem::take(stops)));
            false
        });
        // The tick begins with the first reference when this one is gone, and nothing waits for it.
        if let Some(id) = self.next.take().and_then(|key| keys.from_stable(&key)) {
            at_start(stores, NEXT).insert(id, Next);
        }
        self
    }
}

/// Version 1 is three lists and an option. An item of the first is a reference, its script and a list of variables: the
/// name, or a number, and a number or a form. An item of the second is a global and its number as `f32`. An item of the
/// third is a script and a list of places with how often it stopped there. Last comes the reference that is next.
impl<A: Around> SaveSection for ScriptSection<A> {
    type State = Self;
    const ID: SectionId = SectionId::new("script");
    const VERSION: u32 = 1;
    // Yes would mean: when this section is damaged, the player may go on, and every script starts again with its
    // variables at 0 and the globals of the plugins, in a world that is played already.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.variables, |out, ((reference, script), values)| {
            out.form(reference)?;
            out.form(script)?;
            out.list(values, |out, (name, held)| {
                match name {
                    Name::Text(name) => {
                        out.bool(true);
                        out.text(name)?;
                    }
                    Name::Number(number) => {
                        out.bool(false);
                        out.u32(*number);
                    }
                }
                match held {
                    Saved::Number(number) => {
                        out.bool(false);
                        out.f64(*number);
                    }
                    Saved::Form(form) => {
                        out.bool(true);
                        out.form(form)?;
                    }
                }
                Ok(())
            })
        })?;
        out.list(&state.globals, |out, (global, number)| {
            out.form(global)?;
            out.f32(*number);
            Ok(())
        })?;
        out.list(&state.stops, |out, (script, places)| {
            out.form(script)?;
            out.list(places, |out, (place, times)| {
                out.u32(*place);
                out.u64(*times);
                Ok(())
            })
        })?;
        out.bool(state.next.is_some());
        state.next.as_ref().map_or(Ok(()), |next| out.form(next))
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut section = Self::default();
        input.list(|input| {
            let key = (input.form()?, input.form()?);
            let mut values = BTreeMap::new();
            input.list(|input| {
                let name = if input.bool()? {
                    Name::Text(input.text()?.to_owned())
                } else {
                    Name::Number(input.u32()?)
                };
                let held = if input.bool()? {
                    Saved::Form(input.form()?)
                } else {
                    let number = input.f64()?;
                    let held = Held::number(number);
                    held.map_err(|why| input.wrong(why.to_string()))?;
                    Saved::Number(number)
                };
                once(input, values.insert(name, held).is_none(), "a variable")
            })?;
            once(
                input,
                section.variables.insert(key, values).is_none(),
                "a script",
            )
        })?;
        input.list(|input| {
            let (global, number) = (input.form()?, input.f32()?);
            if !number.is_finite() {
                return Err(input.wrong(format!("{global} holds no number")));
            }
            once(
                input,
                section.globals.insert(global, number).is_none(),
                "a global",
            )
        })?;
        input.list(|input| {
            let script = input.form()?;
            let mut places = BTreeMap::new();
            input.list(|input| {
                let (place, times) = (input.u32()?, input.u64()?);
                once(input, places.insert(place, times).is_none(), "a place")
            })?;
            once(
                input,
                section.stops.insert(script, places).is_none(),
                "a script that stopped",
            )
        })?;
        section.next = input.bool()?.then(|| input.form()).transpose()?;
        Ok(section)
    }
}

fn once(input: &SectionReader<'_>, is_first: bool, what: &str) -> Result<(), SaveError> {
    if is_first {
        Ok(())
    } else {
        Err(input.wrong(format!("{what} is there twice")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stores::next::{begin_at, next};
    use crate::stores::stops::note;
    use crate::stores::variables::set_variable;
    use crate::stores::{globals::set_global, globals::take_constants_back};
    use crate::testing::{Game, Places, change};
    use crate::vm::{Stop, Why};
    use nvdata_resolve::FormId;
    use nvsim_core::Precision;
    use nvsim_save::{SaveFile, SaveHeader, Section};
    use nvsim_testkit::script::{Script, a_global, constant, scripted};
    use nvsim_testkit::{id, placed};

    type Kept = ScriptSection<Places>;

    fn empty_save() -> SaveFile {
        SaveFile::new(SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: Vec::new(),
            tick: 0,
        })
    }

    /// The bytes of the section for this state.
    fn saved(game: &Game, stores: &Stores, asleep: &Kept) -> Vec<u8> {
        let section = Kept::of(stores, &game.keys(), asleep.clone()).unwrap();
        let mut save = empty_save();
        save.put::<Kept>(&section, &game.keys()).unwrap();
        save.section(&Kept::ID).unwrap().body().to_vec()
    }

    fn read(game: &Game, bytes: &[u8]) -> Result<Kept, SaveError> {
        let mut save = empty_save();
        save.insert(Section::new(Kept::ID, 1, bytes.to_vec()));
        save.get::<Kept>(&game.keys()).map(Option::unwrap)
    }

    /// The state with which the game goes on from these bytes, and what is asleep.
    fn loaded(game: &Game, bytes: &[u8]) -> (Stores, Kept) {
        let mut stores = game.stores();
        let asleep = read(game, bytes).unwrap();
        let asleep = asleep.restore(&mut stores, &game.keys());
        (stores, asleep)
    }

    /// What the variables 1, 2 and 3 of a reference hold.
    fn held(stores: &Stores, reference: FormId) -> [Held; 3] {
        let all = stores.get(VARIABLES).get(reference);
        [1, 2, 3].map(|index| all.map_or(Held::NOTHING, |all| all.get(index)))
    }

    const NUMBER: fn(f64) -> Held = Held::Number;

    /// Two references with a script, two globals and a constant one.
    fn first() -> Game {
        let script = Script::new().int("Count").float("speed").float("target");
        let records = [
            script.record(0x20),
            scripted(7, 0x20),
            placed(0x10, 7, [1.0; 3]),
            placed(0x11, 7, [2.0; 3]),
            a_global(0x30, b'f', 0.5),
            a_global(0x31, b's', 3.0),
            constant(a_global(0x32, b'f', 9.0)),
        ];
        Game::new(&[("Base.esm", &[], &records)])
    }

    /// The first game after some play.
    fn played(game: &Game) -> Stores {
        let mut stores = game.stores();
        change(&mut stores, |change| {
            for (reference, index, value) in [
                (0x10, 1, NUMBER(4.9)),
                (0x10, 2, NUMBER(1.5)),
                (0x10, 3, Held::Form(id(0, 0x11))),
                (0x11, 1, NUMBER(7.0)),
                (0x11, 1, NUMBER(0.0)),
            ] {
                let script = id(0, 0x20);
                set_variable(change, id(0, reference), script, index, value).unwrap();
            }
            for (global, number) in [(0x30, 2.25), (0x31, 8.9), (0x32, 1.0)] {
                set_global(change, id(0, global), number).unwrap();
            }
            let stop = |place| Stop {
                place,
                why: Why::Damaged,
            };
            for place in [2, 2, 5] {
                note(change, id(0, 0x20), stop(place));
            }
            begin_at(change, Some(id(0, 0x11)));
        });
        stores
    }

    #[test]
    fn a_saved_state_comes_back_whole() {
        let game = first();
        let stores = played(&game);
        assert_eq!(
            held(&stores, id(0, 0x10)),
            [NUMBER(4.0), NUMBER(1.5), Held::Form(id(0, 0x11))]
        );
        // A reference whose variables are all 0 again is like one that never set any.
        assert_eq!(stores.get(VARIABLES).len(), 1);
        let bytes = saved(&game, &stores, &Kept::default());
        let (back, asleep) = loaded(&game, &bytes);
        let digest = |stores: &Stores| stores.digest(Precision::Exact);
        assert_eq!(digest(&back), digest(&stores));
        assert_ne!(digest(&back), digest(&game.stores()));
        assert_eq!(saved(&game, &back, &asleep), bytes);
        assert!(asleep.is_empty());

        // A player who loads has the constant global of the plugin, and the other ones of the save.
        let mut back = back;
        take_constants_back(&mut back);
        let globals: Vec<_> = back.get(GLOBALS).iter().map(|(_, it)| *it).collect();
        assert_eq!(globals, [2.25, 8.0, 9.0]);
        assert_eq!(
            change(&mut back, |change| next(change)).0,
            Some(id(0, 0x11))
        );
    }

    #[test]
    fn variables_without_a_name_of_their_own_are_known_by_their_number() {
        let script = Script::new().int("n").float("N").float("");
        let records = [
            script.record(0x20),
            scripted(7, 0x20),
            placed(0x10, 7, [1.0; 3]),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut stores = game.stores();
        change(&mut stores, |change| {
            for (index, number) in [(1, 4.0), (2, 1.5), (3, 0.25)] {
                let (reference, script) = (id(0, 0x10), id(0, 0x20));
                set_variable(change, reference, script, index, NUMBER(number)).unwrap();
            }
        });
        let (back, _) = loaded(&game, &saved(&game, &stores, &Kept::default()));
        assert_eq!(held(&back, id(0, 0x10)), [4.0, 1.5, 0.25].map(NUMBER));
    }

    #[test]
    fn a_new_version_of_the_script_keeps_the_variables_with_the_same_name() {
        let old = first();
        let bytes = saved(&old, &played(&old), &Kept::default());
        // Another plugin comes first, the variables have other numbers and types, and one is gone.
        let script = Script::new().float("added").int("speed").float("COUNT");
        let records = [
            script.record(0x0100_0020),
            scripted(0x0100_0007, 0x0100_0020),
            placed(0x0100_0010, 0x0100_0007, [1.0; 3]),
            a_global(0x0100_0030, b's', 1.0),
        ];
        let new = Game::new(&[("New.esm", &[], &[]), ("Base.esm", &["New.esm"], &records)]);
        let (stores, asleep) = loaded(&new, &bytes);
        assert_eq!(
            held(&stores, id(1, 0x10)),
            [NUMBER(0.0), NUMBER(1.0), NUMBER(4.0)]
        );
        // The number of the save wins, in the type of the new version.
        let globals: Vec<_> = stores.get(GLOBALS).iter().map(|(_, it)| *it).collect();
        assert_eq!(globals, [2.0]);

        // What had no place comes back with the old version, under what was played since.
        let bytes = saved(&new, &stores, &asleep);
        let (stores, asleep) = loaded(&old, &bytes);
        assert_eq!(
            held(&stores, id(0, 0x10)),
            [NUMBER(4.0), NUMBER(1.0), Held::Form(id(0, 0x11))]
        );
        let globals: Vec<_> = stores.get(GLOBALS).iter().map(|(_, it)| *it).collect();
        assert_eq!(globals, [2.0, 8.0, 1.0]);
        assert!(asleep.variables.is_empty() && asleep.globals.is_empty());
    }

    #[test]
    fn variables_of_a_script_that_the_reference_no_longer_has_stay_in_the_save() {
        let old = first();
        let bytes = saved(&old, &played(&old), &Kept::default());
        let other = Script::new().int("count");
        let records = [
            Script::new().int("count").record(0x20),
            other.record(0x21),
            scripted(7, 0x21),
            placed(0x10, 7, [1.0; 3]),
        ];
        let new = Game::new(&[("Base.esm", &[], &records)]);
        let (stores, asleep) = loaded(&new, &bytes);
        assert!(stores.get(VARIABLES).is_empty());
        assert_eq!(asleep.variables.len(), 1);
        let (stores, _) = loaded(&old, &saved(&new, &stores, &asleep));
        assert_eq!(held(&stores, id(0, 0x10))[0], NUMBER(4.0));
    }

    #[test]
    fn a_section_that_cannot_be_true_is_refused() {
        // A form that was made in play needs no name of a plugin.
        const NINE: &[u8] = &[0, 0, 0, 0, 9, 0, 0, 0];
        const NONE: &[u8] = &[0; 4];
        let game = first();
        let list = |items: &[&[u8]]| {
            let count = u32::try_from(items.len()).unwrap().to_le_bytes();
            [&count[..], &items.concat()].concat()
        };
        let variable = |number: f64| [&[0, 5, 0, 0, 0, 0][..], &number.to_le_bytes()].concat();
        let of_nine = |values: &[&[u8]]| [NINE, NINE, &list(values)].concat();
        let global = |number: f32| [NINE, &number.to_le_bytes()].concat();
        let place = [[1_u8; 4].as_slice(), &[2; 8]].concat();
        let stops = |places: &[&[u8]]| [NINE, &list(places)].concat();
        let twice = |item: &[u8]| list(&[item, item]);
        let (one, none) = (variable(1.0), NONE.to_vec());
        for (variables, globals, stopped, told) in [
            (
                list(&[&of_nine(&[&one, &one])]),
                &none,
                &none,
                "a variable is there twice",
            ),
            (
                twice(&of_nine(&[])),
                &none,
                &none,
                "a script is there twice",
            ),
            (
                list(&[&of_nine(&[&variable(f64::NAN)])]),
                &none,
                &none,
                "gave no number",
            ),
            (
                none.clone(),
                &twice(&global(1.0)),
                &none,
                "a global is there twice",
            ),
            (
                none.clone(),
                &list(&[&global(f32::INFINITY)]),
                &none,
                "holds no number",
            ),
            (
                none.clone(),
                &none,
                &list(&[&stops(&[&place, &place])]),
                "a place is there twice",
            ),
            (
                none.clone(),
                &none,
                &twice(&stops(&[])),
                "that stopped is there twice",
            ),
        ] {
            let bytes = [&variables[..], globals, stopped, &[0]].concat();
            let error = read(&game, &bytes).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
        assert!(read(&game, &[NONE, NONE, NONE, &[0]].concat()).is_ok());
    }
}
