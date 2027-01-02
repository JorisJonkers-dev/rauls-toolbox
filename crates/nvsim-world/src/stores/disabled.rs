// SPDX-License-Identifier: GPL-3.0-only

//! Which placed references are switched off.

use nvdata_resolve::FormId;
use nvsim_core::{
    Change, Forms, HashState, Refusal, Start, StateHash, Store, StoreKey, Stores, Tick,
};

use crate::WorldEvent;
use crate::events::enabled;
use crate::family::{Families, Family};
use crate::forms::reference::{all, find};
use crate::stores::positions::{POSITIONS, not_there};

/// The mark of a reference that is switched off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disabled;

/// That it is there says it all.
impl HashState for Disabled {
    fn hash_state(&self, _: &mut StateHash) {}
}

/// Every reference that is switched off, by itself or by its enable parent. One that has no mark here is switched on.
///
/// A reference that is switched off stands where it stood. Nobody sees it, touches it or takes it, and somebody who is
/// switched off does nothing. That it is not drawn and that such an actor runs no AI is `[documented]`: claim C28 of
/// `specs/script/showoff-misc.md`. Its scripts still run: claim C12 of `specs/script/language-script-types-and-blocks.md`.
pub const DISABLED: StoreKey<Disabled> = StoreKey::new("world.disabled");

/// Who is switched on and off together. It follows from the plugins when the game starts, and nothing writes to it. It is a
/// store because whoever switches one needs its children at once, without a look at every reference.
pub const FAMILIES: StoreKey<Family> = StoreKey::new("world.families");

/// Adds the stores of this file. The build calls it.
///
/// A reference that nobody decides for is off when its record says so. The others start as that one says, and what their own
/// record says does not count: a `[hypothesis]`.
pub fn register(start: &mut Start<'_>) {
    let forms = start.forms();
    let mut families = Families::new(forms).of;
    for (id, form) in all(forms) {
        if form.is_disabled {
            // Also one alone, so that it is among those that start switched off.
            families.entry(id).or_insert(Family::Head(Vec::new()));
        }
    }
    let mut disabled = Vec::new();
    for (id, family) in &families {
        let is_on = !starts_disabled(forms, *id);
        let together = together(Some(family), *id, is_on).into_iter().flatten();
        disabled.extend(together.filter(|(_, is_on)| !is_on));
    }
    start.store(FAMILIES, families);
    start.store(DISABLED, disabled.into_iter().map(|(id, _)| (id, Disabled)));
}

/// Switches a reference on or off, with everything that has it as its enable parent, over one step or several. It says so
/// with one event for each that changed and is in the world. The cause of all the others is the event of `reference`, also
/// when the parent of one is another child: one switch did it all.
///
/// One that is not in the world, as somebody took it or it left, can be switched too, without an event of its own. Else
/// nobody could switch its children any more, because they are refused by themselves.
///
/// A command and a script both use this function. To switch one on that is on already changes nothing, and nothing is said.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such reference, or when it has an enable parent: then
/// that one decides, and switching the child by itself does not work. That is `[documented]`: claim C28 of
/// `specs/script/showoff-misc.md`. Nothing is changed then.
pub fn enable_reference<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    on: bool,
) -> Result<(), Refusal> {
    if find(change.forms(), reference).is_none() {
        return Err(not_there(reference));
    }
    let family = change.read(FAMILIES).get(reference);
    let together = together(family, reference, on).ok_or_else(|| {
        let parent = find(change.forms(), reference).and_then(|form| form.parent);
        let parent = parent.map_or_else(String::new, |parent| parent.reference.to_string());
        Refusal::Impossible {
            reason: format!("{reference} is not switched by itself: it follows {parent}"),
        }
    })?;
    let mut cause = None;
    for (id, on) in together {
        if change.read(DISABLED).get(id).is_none() == on {
            continue;
        }
        if on {
            change.write(DISABLED).remove(id);
        } else {
            change.write(DISABLED).insert(id, Disabled);
        }
        if change.read(POSITIONS).get(id).is_some() {
            let event = WorldEvent::from(enabled::Event { reference: id, on });
            let said = match cause {
                Some(cause) => change.emit_because(cause, event.into()),
                None => change.emit(event.into()),
            };
            if id == reference {
                cause = Some(said);
            }
        }
    }
    Ok(())
}

/// Whether the record of a reference says that it is switched off when the game starts.
fn starts_disabled(forms: Forms<'_>, reference: FormId) -> bool {
    find(forms, reference).is_some_and(|form| form.is_disabled)
}

/// Whether a reference is switched off when the game starts. One with an enable parent follows it: what the record of
/// the one that decides for it says, and what its own record says does not count, which is a `[hypothesis]`.
///
/// The families are given, so that they are built once for a start and not for every reference that is asked.
#[must_use]
pub(crate) fn is_start_disabled(forms: Forms<'_>, families: &Families, reference: FormId) -> bool {
    let own = starts_disabled(forms, reference);
    if let Some(Family::Member) = families.of.get(&reference) {
        for (head, family) in &families.of {
            let Family::Head(members) = family else {
                continue;
            };
            for (member, is_opposite) in members {
                if *member == reference {
                    return starts_disabled(forms, *head) != *is_opposite;
                }
            }
        }
    }
    own
}

/// Whether each is on when `reference` is switched: that one, and then those for which it decides. Nothing when another one
/// decides for it.
fn together(family: Option<&Family>, reference: FormId, on: bool) -> Option<Vec<(FormId, bool)>> {
    let members = match family {
        Some(Family::Member) => return None,
        Some(Family::Head(members)) => members.as_slice(),
        None => &[],
    };
    let members = members
        .iter()
        .map(|(id, is_opposite)| (*id, on != *is_opposite));
    Some([(reference, on)].into_iter().chain(members).collect())
}

/// The references that are switched otherwise than when the game started, and whether each is on. A child is not among them,
/// because it follows from its parent. It takes as long as there are references that play switched.
pub(crate) fn switched(stores: &Stores) -> impl Iterator<Item = (FormId, bool)> {
    let (forms, families) = (stores.forms(), stores.get(FAMILIES));
    let disabled = stores.get(DISABLED);
    let own = disabled
        .touched()
        .filter(move |id| families.get(*id) != Some(&Family::Member));
    own.map(move |id| (id, disabled.get(id).is_none()))
        .filter(move |(id, on)| *on == starts_disabled(forms, *id))
}

/// Switches a reference and its children as a save has it, and returns whether it could: no plugin may have it any more, or
/// another one may decide for it now.
pub(crate) fn put_back(stores: &mut Stores, reference: FormId, on: bool) -> bool {
    if find(stores.forms(), reference).is_none() {
        return false;
    }
    let family = stores.get(FAMILIES).get(reference);
    let Some(together) = together(family, reference, on) else {
        return false;
    };
    let mut disabled = stores.get_mut(DISABLED).at(Tick(0), &Start::ORIGIN);
    for (id, on) in together {
        if on {
            disabled.remove(id);
        } else {
            disabled.insert(id, Disabled);
        }
    }
    true
}

/// Whether a reference is switched on. It says nothing of whether it is in the world: what was taken is not, and is on.
#[must_use]
pub fn is_enabled(disabled: &Store<Disabled>, reference: FormId) -> bool {
    disabled.get(reference).is_none()
}
