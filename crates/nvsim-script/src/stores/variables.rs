// SPDX-License-Identifier: GPL-3.0-only

//! What the variables of every script hold.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, Start, StateHash, StoreKey, Stores};

use crate::forms::script::ScriptForm;
use crate::vm::{Held, Why, rules};

/// The variables of every reference whose script has set one, and of every quest.
///
/// One that is not here holds 0, like every variable does until it is set, so this has no entry for a reference that
/// still has all of its variables at their start. Then the same state has one form, however it came about.
pub const VARIABLES: StoreKey<Variables> = StoreKey::new("script.variables");

/// The variables of one reference: `[documented]` that each has its own, claim C10 of
/// `specs/script/language-script-types-and-blocks.md`.
#[derive(Debug, Clone, PartialEq)]
pub struct Variables {
    /// The script that declares them.
    pub script: FormId,
    /// What each holds, by its number in the script. One that is not here holds 0.
    pub(crate) values: BTreeMap<u32, Held>,
}

impl Variables {
    /// What the variable with this number holds.
    #[must_use]
    pub fn get(&self, index: u32) -> Held {
        self.values.get(&index).copied().unwrap_or(Held::NOTHING)
    }
}

impl HashState for Variables {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.script);
        hash.len(self.values.len());
        for (index, held) in &self.values {
            hash.put(index);
            hash.put(held);
        }
    }
}

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(VARIABLES, []);
}

/// What a variable of the script of a reference holds. The caller knows that the script is the one of the reference and
/// has the variable.
#[must_use]
pub fn variable<E>(change: &Change<'_, E>, reference: FormId, script: FormId, index: u32) -> Held {
    let all = change.read(VARIABLES).get(reference);
    all.filter(|all| all.script == script)
        .map_or(Held::NOTHING, |all| all.get(index))
}

/// Stores a value in a variable of the script of a reference. Nothing else sets one in play. `script` is the script of
/// the reference; what an earlier one has left there is dropped.
///
/// Nothing is said when it changes, because scripts set variables all the time. A reader has the row.
///
/// # Errors
///
/// Returns [`Why`] when the script has no such variable or the variable cannot hold the value. Nothing is changed then.
pub fn set_variable<E>(
    change: &mut Change<'_, E>,
    reference: FormId,
    script: FormId,
    index: u32,
    value: Held,
) -> Result<(), Why> {
    let form = change.forms().get::<ScriptForm>(script);
    let declared = form.and_then(|form| form.script().variable(index));
    let of = Some(reference);
    let ty = declared.ok_or(Why::NoVariable { of, index })?.ty;
    let value = rules::stored(ty, value)?;
    let there = change.read(VARIABLES).get(reference);
    let there = there.filter(|there| there.script == script);
    if there.map_or(Held::NOTHING, |there| there.get(index)) == value {
        return Ok(());
    }
    // The entry goes with its last value that is not 0.
    let is_last = there.is_some_and(|there| there.values.len() == 1);
    let is_there = there.is_some();
    let mut all = change.write(VARIABLES);
    if value == Held::NOTHING && is_last {
        all.remove(reference);
    } else if is_there && let Some(there) = all.get_mut(reference) {
        there.put(index, value);
    } else {
        let mut first = Variables {
            script,
            values: BTreeMap::new(),
        };
        first.put(index, value);
        all.insert(reference, first);
    }
    Ok(())
}

impl Variables {
    fn put(&mut self, index: u32, value: Held) {
        if value == Held::NOTHING {
            self.values.remove(&index);
        } else {
            self.values.insert(index, value);
        }
    }
}

/// Puts the values of a save back, for the present script. One that is 0 is left out.
pub(crate) fn put_back(
    stores: &mut Stores,
    reference: FormId,
    script: FormId,
    values: impl IntoIterator<Item = (u32, Held)>,
) {
    let values = values
        .into_iter()
        .filter(|(_, held)| *held != Held::NOTHING);
    let values: BTreeMap<u32, Held> = values.collect();
    if !values.is_empty() {
        let mut all = super::at_start(stores, VARIABLES);
        all.insert(reference, Variables { script, values });
    }
}
