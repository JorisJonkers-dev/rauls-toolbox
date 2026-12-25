// SPDX-License-Identifier: GPL-3.0-only

//! What the mods keep, in play.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Origin, Refusal, Start, Store, StoreKey, Stores};

use crate::problem::DataProblem;
use crate::{ModData, ModDataCommand, ModDataEvent};

/// The data of all mods. It belongs to no form, so the store has one value, under [`HOME`].
pub const KEPT: StoreKey<ModData> = StoreKey::new("mod-data.kept");

/// The id under which the one value stands. No form has it.
pub const HOME: FormId = FormId::MAX;

/// Adds the store of this file. The build calls it. A game starts without data.
pub fn register(start: &mut Start<'_>) {
    start.store(KEPT, [(HOME, ModData::default())]);
}

/// What the mods keep, as the game is now.
///
/// # Panics
///
/// Panics when [`register`] did not fill these stores, which is a fault in the code.
#[must_use]
pub fn kept(stores: &Stores) -> &ModData {
    all(stores.get(KEPT))
}

fn all(store: &Store<ModData>) -> &ModData {
    store.get(HOME).expect("a game starts with it")
}

/// Does what a command asks, and says so with one event. Nothing else changes the data of a mod.
///
/// What is as it was asked for already is done, and nothing is said.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the [`DataProblem`] in words. Nothing is changed then.
pub fn change_data<E: From<ModDataEvent>>(
    change: &mut Change<'_, E>,
    command: &ModDataCommand,
) -> Result<(), Refusal> {
    let step = match change.origin() {
        Origin::Command { source, .. } => {
            command.step(source, all(change.read(KEPT)), change.forms())
        }
        Origin::Script(_) | Origin::System(_) => Err(DataProblem::NoMod),
    };
    let step = step.map_err(|problem| Refusal::Impossible {
        reason: problem.to_string(),
    })?;
    if step == crate::mods::Step::Nothing {
        return Ok(());
    }
    let mut store = change.write(KEPT);
    let event = store.get_mut(HOME).and_then(|mods| mods.make(step));
    if let Some(event) = event {
        change.emit(event.into());
    }
    Ok(())
}
