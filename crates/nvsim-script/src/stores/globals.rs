// SPDX-License-Identifier: GPL-3.0-only

//! What every global holds.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Start, StoreKey, Stores};

use crate::forms::global::GlobalForm;
use crate::vm::{Why, rules};

/// The number of every global, also of those that nobody has set. It is of single precision: `[documented]`, claim C16
/// of `specs/script/language-variables-and-values.md`.
pub const GLOBALS: StoreKey<f32> = StoreKey::new("script.globals");

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    let forms = start.forms();
    let all = forms.ids_of::<GlobalForm>().filter_map(|id| {
        let form = forms.get::<GlobalForm>(id)?;
        Some((id, form.starts_at))
    });
    start.store(GLOBALS, all);
}

/// Stores a number in a global. Nothing else sets one in play: a command and a script both use this function.
///
/// A constant global can be set too, and the next load takes it back: `[documented]`, claim C18 of the same file.
/// Nothing is said when it changes; a reader has the row.
///
/// # Errors
///
/// Returns [`Why`] when the form is no global or cannot hold the number. Nothing is changed then.
pub fn set_global<E>(change: &mut Change<'_, E>, global: FormId, number: f64) -> Result<(), Why> {
    let form = change.forms().get::<GlobalForm>(global);
    let is_whole = form.ok_or(Why::NoGlobal(global))?.is_whole;
    let number = rules::stored_in_global(is_whole, number)?;
    let there = change.read(GLOBALS).get(global);
    if there.map(|there| there.to_bits()) != Some(number.to_bits()) {
        change.write(GLOBALS).insert(global, number);
    }
    Ok(())
}

/// Gives every constant global the number of its plugin again, for a player who loads a save: `[documented]`, claim C18
/// of `specs/script/language-variables-and-values.md`. A machine that joins a session does not do this, because it goes
/// on where the others are.
///
/// # Panics
///
/// Panics when these stores were changed in a tick already.
pub fn take_constants_back(stores: &mut Stores) {
    let forms = stores.forms();
    let constants = forms.ids_of::<GlobalForm>().filter_map(|id| {
        let form = forms.get::<GlobalForm>(id)?;
        form.is_constant.then_some((id, form.starts_at))
    });
    let constants: Vec<_> = constants.collect();
    let mut globals = super::at_start(stores, GLOBALS);
    for (id, number) in constants {
        globals.insert(id, number);
    }
}
