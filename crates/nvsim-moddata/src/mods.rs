// SPDX-License-Identifier: GPL-3.0-only

//! What every mod keeps.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{CommandSource, Forms, HashState, ModId, StateHash};

use crate::commands::clean_up;
use crate::data::{CameFrom, Data, Place, Used};
use crate::events::{changed, cleaned_up, opened};
use crate::problem::DataProblem;
use crate::problem::quoted;
use crate::value::DataValue;
use crate::{ModDataCommand, ModDataEvent};

/// The data of every mod, by the id of the mod.
///
/// A mod that is not there now keeps its data here: it sleeps, because nobody asks for it and nobody changes it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModData {
    /// A save copies all of it, and little of it changes.
    mods: BTreeMap<ModId, Arc<Data>>,
}

/// What there is of one mod, for whoever shows it to the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    /// The mod.
    pub id: ModId,
    /// The version of its data.
    pub schema: u32,
    /// Where it came from.
    pub came_from: CameFrom,
    /// How much it keeps.
    pub used: Used,
    /// The forms that it keeps something about, in the order of their ids.
    pub forms: Vec<FormId>,
    /// The forms that it keeps something about and that are not there now: their plugin is missing
    /// ([`Place::Gone`]), or has no such form any more.
    pub gone: Vec<Place>,
}

/// As text it is fit to be shown to the player before a clean-up.
impl fmt::Display for About {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let CameFrom { source, version } = &self.came_from;
        write!(
            f,
            "the mod `{}` from {}, version {}, keeps {} values in {} bytes; forms that this game has: {}, forms that are not \
             there now: {}",
            self.id,
            quoted(source),
            quoted(version),
            self.used.values,
            self.used.bytes,
            self.forms.len(),
            self.gone.len()
        )
    }
}

/// A change that was checked. It fits the data that it was checked against.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    /// Everything is as it was asked for already.
    Nothing,
    /// The mod gives a value.
    Put(ModId, Place, String, DataValue),
    /// The mod takes a value away.
    Take(ModId, Place, String),
    /// The mod has this data from now on.
    Open(ModId, Arc<Data>),
    /// The mod keeps nothing any more.
    CleanUp(ModId),
}

impl ModData {
    /// The data of a mod.
    #[must_use]
    pub fn of(&self, id: &ModId) -> Option<&Data> {
        self.mods.get(id).map(Arc::as_ref)
    }

    /// The data of every mod, in the order of the ids.
    pub(crate) fn all(&self) -> impl ExactSizeIterator<Item = (&ModId, &Arc<Data>)> {
        self.mods.iter()
    }

    /// Adds the data of a mod, unless there is some already. Says whether it was added.
    pub(crate) fn add(&mut self, id: ModId, data: Data) -> bool {
        let free = !self.mods.contains_key(&id);
        if free {
            self.mods.insert(id, Arc::new(data));
        }
        free
    }

    /// The data of a mod that wants to use it.
    pub(crate) fn needed(&self, id: &ModId) -> Result<&Data, DataProblem> {
        self.of(id).ok_or(DataProblem::NoData)
    }

    /// The value that the mod `id` keeps under a name: that of the game, or that of a form. `None` when there is none
    /// yet.
    ///
    /// Whoever runs the mods says which mod asks. A mod never does.
    ///
    /// # Errors
    ///
    /// Returns the [`DataProblem`] when the mod has no data, or did not declare the name like that.
    pub fn get(
        &self,
        id: &ModId,
        form: Option<FormId>,
        name: &str,
    ) -> Result<Option<&DataValue>, DataProblem> {
        self.needed(id)?.get(form, name)
    }

    /// What the mods keep once these commands are applied, which wait for the next tick, in the order in which that
    /// tick applies them. A save can hold such ones, and whoever gives a mod its data has to see what they change. One
    /// that will be refused changes nothing.
    #[must_use]
    pub fn after<'a>(
        &self,
        waiting: impl IntoIterator<Item = (&'a CommandSource, &'a ModDataCommand)>,
        forms: Forms<'_>,
    ) -> Self {
        let mut after = self.clone();
        for (source, command) in waiting {
            if let Ok(step) = command.step(source, &after, forms) {
                after.make(step);
            }
        }
        after
    }

    /// What there is of every mod, in the order of their ids. `forms_now` are all forms that the game has.
    pub fn about(&self, forms_now: Forms<'_>) -> impl Iterator<Item = About> {
        let mods = self.mods.iter();
        mods.map(move |(id, data)| about(id, data, forms_now))
    }

    /// The command that removes what a mod keeps for good, with what there is of it, for the player to see before. It
    /// is for a mod that does not run, and whoever runs the mods knows which ones do. `None` when nothing is kept for
    /// the mod.
    #[must_use]
    pub fn clean_up(&self, id: &ModId, forms_now: Forms<'_>) -> Option<(About, clean_up::Command)> {
        let data = self.of(id)?;
        let (id, of) = (id.clone(), data.digest());
        Some((about(&id, data, forms_now), clean_up::Command { id, of }))
    }

    /// Makes a change that was checked against this, and says what happened.
    pub(crate) fn make(&mut self, step: Step) -> Option<ModDataEvent> {
        match step {
            Step::Nothing => None,
            Step::Put(id, place, name, value) => {
                if let Some(data) = self.mods.get_mut(&id) {
                    Arc::make_mut(data).put(place.clone(), &name, value);
                }
                Some(changed::Event::new(id, &place, name).into())
            }
            Step::Take(id, place, name) => {
                if let Some(data) = self.mods.get_mut(&id) {
                    Arc::make_mut(data).take(&place, &name);
                }
                Some(changed::Event::new(id, &place, name).into())
            }
            Step::Open(id, data) => {
                let to = data.schema().version();
                let before = self.mods.insert(id.clone(), data);
                let from = before.map(|data| data.schema().version());
                Some(opened::Event { id, from, to }.into())
            }
            Step::CleanUp(id) => {
                self.mods.remove(&id);
                Some(cleaned_up::Event { id }.into())
            }
        }
    }
}

/// What there is of the data of this mod.
fn about(id: &ModId, data: &Data, forms_now: Forms<'_>) -> About {
    let (mut forms, mut gone) = (Vec::new(), Vec::new());
    for place in data.values().keys() {
        match place {
            Place::Game => {}
            Place::Form(form) if forms_now.record_kind(*form).is_some() => forms.push(*form),
            Place::Form(_) | Place::Gone(_) => gone.push(place.clone()),
        }
    }
    About {
        id: id.clone(),
        schema: data.schema().version(),
        came_from: data.came_from().clone(),
        used: data.used(),
        forms,
        gone,
    }
}

/// The mod that sent a command. Nobody else has data here, whatever they may do otherwise.
pub(crate) fn code_mod(by: &CommandSource) -> Result<&ModId, DataProblem> {
    match by {
        CommandSource::CodeMod(id) => Ok(id),
        _ => Err(DataProblem::NoMod),
    }
}

impl HashState for ModData {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.mods.len());
        for (id, data) in &self.mods {
            hash.put(id.as_str());
            hash.put(data.as_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::DataValue::{Float, Int, Text};
    use crate::ModDataCommand;
    use crate::commands::set;
    use crate::rows::kept::KeptRow;
    use crate::stores::kept::HOME;
    use crate::testing::{Play, id, limits, mod_id, source};
    use nvsim_core::{CommandSource, Projection};

    /// Mods that declare their data in this order, and then change it in this order.
    fn played(mods: [&str; 3]) -> Play {
        let mut play = Play::new();
        for id in mods {
            play.open(id, limits(10, 1000));
        }
        for id in mods {
            let words = Text(format!("of {id}"));
            play.set(id, None, "words", words).unwrap();
            play.set(id, Some(0x10), "weight", Float(0.5)).unwrap();
        }
        play
    }

    #[test]
    fn the_order_of_the_mods_changes_no_hash() {
        let digest_of = |play: &Play, id| play.data(id).unwrap().digest();
        let mut one = played(["a", "b", "c"]);
        let other = played(["c", "a", "b"]);
        assert_eq!(one.digest(), other.digest());
        assert_eq!(digest_of(&one, "b"), digest_of(&other, "b"));
        one.set("b", None, "visits", Int(0)).unwrap();
        assert_ne!(one.digest(), other.digest());
        assert_eq!(digest_of(&one, "a"), digest_of(&other, "a"));
        assert_ne!(digest_of(&one, "b"), digest_of(&other, "b"));
    }

    #[test]
    fn commands_that_wait_are_seen_in_their_order_and_a_refused_one_changes_nothing() {
        let mut play = played(["a", "b", "c"]);
        let set = |value| set::Command {
            form: None,
            name: "visits".to_owned(),
            value,
        };
        let waiting: Vec<(CommandSource, ModDataCommand)> = vec![
            (CommandSource::CodeMod(mod_id("a")), set(Int(1)).into()),
            (CommandSource::CodeMod(mod_id("a")), set(Int(2)).into()),
            (CommandSource::CodeMod(mod_id("a")), set(Float(0.5)).into()),
            (CommandSource::Input, set(Int(3)).into()),
        ];
        let before = play.kept().clone();
        let seen = waiting.iter().map(|(source, command)| (source, command));
        let after = before.after(seen, play.stores.forms());
        assert_eq!(play.kept(), &before);
        for (source, command) in waiting {
            let _ = play.from(source, command);
        }
        assert_eq!(&after, play.kept());
        assert_eq!(after.get(&mod_id("a"), None, "visits"), Ok(Some(&Int(2))));
    }

    #[test]
    fn a_reader_sees_what_there_is_and_no_value() {
        let play = played(["a", "b", "c"]);
        let row = KeptRow::row(HOME, play.kept(), play.stores.forms());
        let ids: Vec<&str> = row.mods.iter().map(|about| about.id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "c"]);
        let about = &row.mods[1];
        assert_eq!((about.schema, &about.came_from), (1, &source("a page")));
        assert_eq!((about.used.values, about.used.bytes), (2, 5 + 4 + 6 + 8));
        assert_eq!(about.forms, [id(0, 0x10)]);
        assert_eq!(about.gone, []);
    }
}
