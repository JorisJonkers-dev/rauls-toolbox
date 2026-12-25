// SPDX-License-Identifier: GPL-3.0-only

//! The changed forms in a save.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::{FormKey, LocalId};
use nvsim_save::{
    Packed, SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use super::{Overrides, same};
use crate::form::{FormKind, FormTable};
use crate::ids::Tick;
use crate::start::Start;
use crate::stores::Stores;

/// The section `overrides`: every form of a plugin that play changed.
///
/// Each has the whole new value and the one that its plugin had, as bytes that stand alone. So a change whose plugin is
/// missing, or whose kind no part of this program knows, goes into the next save as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OverridesSection {
    pub(super) changes: BTreeMap<FormKey, Change>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Change {
    kind: FormKind,
    pub(super) new: Packed,
    /// What the plugin said when the save was made.
    pub(super) of_plugin: Packed,
}

/// What a load gets from an [`OverridesSection`].
#[derive(Debug, Default)]
pub struct RestoredOverrides {
    /// The changes that are in force.
    pub overrides: Overrides,
    /// The changes that have no place now: hand them to [`OverridesSection::of`] with every save.
    pub asleep: OverridesSection,
    /// The forms of which the plugin says something else than when the save was made. Their changes are in force.
    pub outdated: Vec<FormKey>,
    /// The forms of plugins that are missing and that a sleeping change is about, or names.
    pub missing: BTreeSet<FormKey>,
    /// The numbers of the forms made in play that a change names.
    pub made_in_play: BTreeSet<LocalId>,
    /// The kinds of which there is a change that nobody here can read. It could name any form that was made in play.
    pub unread: BTreeSet<FormKind>,
}

impl OverridesSection {
    /// What a save of these stores holds, with what sleeps.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError::UnknownForm`] when a changed form is not of the session of `keys`, and
    /// [`SaveError::TooLarge`] when one has too many bytes.
    ///
    /// # Panics
    ///
    /// Never: only a form of the table is changed, and the table never changes.
    pub fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let (table, overrides) = (stores.table(), stores.overrides());
        let mut section = asleep;
        for (id, form) in overrides.forms.iter() {
            let StableKey::Plugin(key) = keys.to_stable(id)? else {
                return Err(SaveError::UnknownForm { id });
            };
            let kind = form.kind();
            let codec = table.codec(kind).expect("the kind can be changed");
            let of_plugin = (codec.of_plugin)(table, id).expect("the form is in the table");
            let change = Change {
                kind,
                new: form.packed(*keys)?,
                of_plugin: of_plugin.packed(*keys)?,
            };
            section.changes.insert(key, change);
        }
        Ok(section)
    }

    /// Whether nothing was changed. Then a save does without this section.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// Puts the changes in force for the forms of `table`.
    ///
    /// A change sleeps when its form is not there now, because the plugin is missing or no longer has it, when it names
    /// a form of a plugin that is missing, and when nobody here knows its kind. A change of a form of which the plugin
    /// says something else now is in force all the same.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError::Damaged`] when a change cannot be read, and [`SaveError::Version`] when a newer program
    /// wrote it.
    pub fn restore(
        self,
        table: &FormTable,
        keys: &SessionKeys<'_>,
    ) -> Result<RestoredOverrides, SaveError> {
        let mut restored = RestoredOverrides::default();
        let mut forms = restored.overrides.forms.at(Tick(0), &Start::ORIGIN);
        for (key, change) in self.changes {
            let id = keys.from_stable(&StableKey::Plugin(key.clone()));
            if id.is_none() {
                restored.missing.insert(key.clone());
            }
            let Some(codec) = table.codec(change.kind) else {
                restored.unread.insert(change.kind);
                restored.asleep.changes.insert(key, change);
                continue;
            };
            let mut new = (codec.open)(&change.new, *keys)?;
            let mut before = (codec.open)(&change.of_plugin, *keys)?;
            restored.made_in_play.append(&mut new.made_in_play);
            restored.made_in_play.append(&mut before.made_in_play);
            let there = id.and_then(|id| Some((id, (codec.of_plugin)(table, id)?)));
            match there {
                Some((id, now)) if new.missing.is_empty() => {
                    if !before.missing.is_empty() || !same(&*before.value, now) {
                        restored.outdated.push(key);
                    }
                    forms.insert(id, new.value);
                }
                _ => {
                    restored.missing.append(&mut new.missing);
                    restored.asleep.changes.insert(key, change);
                }
            }
        }
        Ok(restored)
    }
}

/// Version 1 is a list, in the order of the forms. An item is a form of a plugin, the four bytes of its kind, and two
/// packed values: the new form, and the one that the plugin had.
impl SaveSection for OverridesSection {
    type State = Self;
    const ID: SectionId = SectionId::new("overrides");
    const VERSION: u32 = 1;
    /// Then every form is what its plugin says. That is a game that can be played, with the state of everything else.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.changes, |out, (form, change)| {
            out.form(&StableKey::Plugin(form.clone()))?;
            out.u32(u32::from_le_bytes(change.kind.signature()));
            out.packed(&change.new)?;
            out.packed(&change.of_plugin)
        })
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut section = Self::default();
        input.list(|input| {
            let form = match input.form()? {
                StableKey::Plugin(form) => form,
                made @ StableKey::RunTime { .. } => {
                    return Err(input.wrong(format!("{made} is no form of a plugin")));
                }
            };
            if section
                .changes
                .last_key_value()
                .is_some_and(|(last, _)| *last >= form)
            {
                return Err(input.wrong(format!("the change of {form} is not in its place")));
            }
            let change = Change {
                kind: FormKind::new(input.u32()?.to_le_bytes()),
                new: input.packed()?,
                of_plugin: input.packed()?,
            };
            section.changes.insert(form, change);
            Ok(())
        })?;
        Ok(section)
    }
}
