// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins say about the things of the game, as typed values that never change.
//!
//! A record of a plugin becomes a [`Form`] in one step, when the game starts. The [`FormTable`] holds them all, and
//! [`Forms`] is what the simulation asks. What play changes is state in a [`Store`](crate::Store), beside the form. A
//! change of the form itself is state too, in the [`Overrides`], which [`Forms`] reads first.

pub(crate) mod made;
mod overrides;
mod problem;
mod record;
mod table;
#[cfg(test)]
pub(crate) mod testing;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use nvdata_resolve::{FormId, LocalId, RecordKind};

pub use made::Creator;
use made::RunTimeForms;
use overrides::Codec;
pub use overrides::{ChangeableForm, Overrides, OverridesSection, RestoredOverrides};
pub use problem::{FormError, FormFault, FormProblem};
pub use record::FormRecord;
pub use table::FormTable;
use table::{Converter, converter};

/// The kind of a form: the type of the records it is made from, such as `WEAP`.
pub type FormKind = RecordKind;

/// What one type of record becomes: a struct with the values that the simulation needs.
///
/// A kind is one file in the crate of its domain, with the struct, this trait and their tests. The file has a
/// function `register`, which hands the kind to [`FormKinds::add`]. The build finds the files and calls each of
/// them, so nobody keeps a list.
pub trait Form: Send + Sync + Sized + 'static {
    /// The type of the records that become this form. No other form of the program has it.
    const KIND: FormKind;

    /// Reads the form from its record.
    ///
    /// # Errors
    ///
    /// Returns a [`FormError`] when the record does not say what the form needs. The game then goes on without this
    /// form, so a value that has a sensible default is no reason for an error.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError>;
}

/// The kinds of form that a table is built with. Every crate of a domain adds its own.
#[derive(Default)]
pub struct FormKinds {
    by_kind: BTreeMap<FormKind, KnownKind>,
    /// The first record type that two kinds want. [`FormTable::build`] refuses it.
    twice: Option<KindTwice>,
}

struct KnownKind {
    name: &'static str,
    converter: fn() -> Box<dyn Converter>,
    /// For a kind that play can change.
    codec: Option<Codec>,
}

impl fmt::Debug for FormKinds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kinds = self.by_kind.iter().map(|(kind, known)| (kind, known.name));
        f.debug_map().entries(kinds).finish()
    }
}

impl FormKinds {
    /// No kind yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a kind. A record gives one form, so two kinds for one record type are a fault in the code;
    /// [`FormTable::build`] finds it before it reads anything.
    pub fn add<F: Form>(&mut self) {
        self.insert::<F>(None);
    }

    /// Adds a kind like [`FormKinds::add`], of which play can change a form with
    /// [`Change::change_form`](crate::Change::change_form).
    pub fn add_changeable<F: ChangeableForm>(&mut self) {
        self.insert::<F>(Some(Codec::of::<F>()));
    }

    fn insert<F: Form>(&mut self, codec: Option<Codec>) {
        let name = std::any::type_name::<F>();
        match self.by_kind.entry(F::KIND) {
            Entry::Vacant(place) => {
                place.insert(KnownKind {
                    name,
                    converter: converter::<F>,
                    codec,
                });
            }
            Entry::Occupied(first) => {
                self.twice.get_or_insert(KindTwice {
                    kind: F::KIND,
                    first: first.get().name,
                    second: name,
                });
            }
        }
    }
}

/// Two kinds of form for one type of record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KindTwice {
    /// The type of record.
    pub kind: FormKind,
    /// The type in the code that was added first.
    pub first: &'static str,
    /// The type that was added after it.
    pub second: &'static str,
}

impl fmt::Display for KindTwice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "both `{}` and `{}` are made from {} records",
            self.first, self.second, self.kind
        )
    }
}

impl std::error::Error for KindTwice {}

/// Every form there is. Systems and scripts ask here.
///
/// It exists so that who asks does not know where a form comes from: a plugin, whose forms are in the [`FormTable`], or
/// a command or a script that made it while the game ran. Those can change with the world, so `'a` is the borrow of the
/// world ([`Stores::forms`](crate::Stores::forms)): a form that was asked for is never held across a change.
#[derive(Clone, Copy)]
pub struct Forms<'a> {
    table: &'a FormTable,
    made: &'a RunTimeForms,
    overrides: &'a Overrides,
}

impl fmt::Debug for Forms<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Forms")
            .field("table", self.table)
            .finish_non_exhaustive()
    }
}

impl<'a> Forms<'a> {
    /// The forms of the plugins, and nothing of what play did.
    #[must_use]
    pub const fn new(table: &'a FormTable) -> Self {
        Self {
            table,
            made: &made::NONE,
            overrides: &overrides::NONE,
        }
    }

    /// All forms of a world.
    pub(crate) const fn of(
        table: &'a FormTable,
        made: &'a RunTimeForms,
        overrides: &'a Overrides,
    ) -> Self {
        Self {
            table,
            made,
            overrides,
        }
    }

    /// The same without those that were made in play.
    pub(crate) const fn of_plugins(table: &'a FormTable, overrides: &'a Overrides) -> Self {
        Self::of(table, &made::NONE, overrides)
    }

    /// The form with this id, or nothing when there is none or it is of another kind. A form that play changed is as
    /// play left it.
    ///
    /// # Panics
    ///
    /// Panics like [`FormTable::get`].
    #[must_use]
    pub fn get<F: Form>(self, id: FormId) -> Option<&'a F> {
        if id.is_run_time() {
            self.made.get(id)
        } else {
            self.overrides.get(id).or_else(|| self.table.get(id))
        }
    }

    /// The kind of the form with this id, when there is one.
    #[must_use]
    pub fn kind(self, id: FormId) -> Option<FormKind> {
        if id.is_run_time() {
            self.made.kind(id)
        } else {
            self.table.kind(id)
        }
    }

    /// The type of the record with this id, also when no form was made from it because the simulation has no form for
    /// that type or the record is damaged. So this tells whether an object is there. A record that is marked deleted is
    /// not. For a form that was made in play it is the kind of that form.
    #[must_use]
    pub fn record_kind(self, id: FormId) -> Option<FormKind> {
        if id.is_run_time() {
            self.made.kind(id)
        } else {
            self.table.record_kind(id)
        }
    }

    /// Who made the form with this id in play. A form of a plugin was made by nobody.
    #[must_use]
    pub fn creator(self, id: FormId) -> Option<&'a Creator> {
        self.made.creator(id)
    }

    /// The ids of all forms of a kind, in the order of the ids.
    pub fn ids_of(self, kind: FormKind) -> impl Iterator<Item = FormId> + use<'a> {
        // The ids of the forms made in play stand between those of the first 255 plugins and those of the rest.
        let (before, after) = self.table.ids_around(kind, FormId::run_time(LocalId::MAX));
        let plugins = |ids: &'a [FormId]| ids.iter().copied();
        plugins(before)
            .chain(self.made.ids_of(kind))
            .chain(plugins(after))
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Chest, Lid, chest, id, kinds, load};
    use super::*;
    use nvdata_testkit::plugin_file::RecordSpec;

    #[test]
    fn a_table_that_is_asked_through_forms_answers_the_same() {
        let loaded = load(&[("Base.esm", &[], &[chest(0x12, 3), chest(0x11, 4)])]);
        let forms = Forms::new(&loaded.table);
        assert_eq!(forms.get::<Chest>(id(0, 0x12)).unwrap().count, 3);
        assert_eq!(forms.get::<Lid>(id(0, 0x12)), None);
        assert_eq!(forms.kind(id(0, 0x12)), Some(Chest::KIND));
        assert_eq!(forms.kind(id(0, 0x13)), None);
        let ids: Vec<FormId> = forms.ids_of(Chest::KIND).collect();
        assert_eq!(ids, [id(0, 0x11), id(0, 0x12)]);
    }

    #[test]
    fn a_form_made_in_play_is_asked_for_like_one_of_a_plugin() {
        let names: Vec<String> = (0..256).map(|at| format!("p{at}.esp")).collect();
        let records: &[RecordSpec] = &[chest(0x12, 3), RecordSpec::new(b"ROCK", 0x13)];
        let plugins: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(at, name)| {
                let records = if at % 255 == 0 { records } else { &[] };
                (name.as_str(), &[][..], records)
            })
            .collect();
        let loaded = load(&plugins);
        let mut made = RunTimeForms::default();
        let lid = made.make(Lid("tin".to_owned()), Creator::Game).unwrap();
        let count = 9;
        let own = made.make(Chest { count, lid: None }, Creator::Game);
        let own = own.unwrap();

        let forms = Forms::of(&loaded.table, &made, &overrides::NONE);
        assert_eq!(forms.get::<Chest>(own).unwrap().count, 9);
        assert_eq!(forms.get::<Lid>(own), None);
        assert_eq!(
            (forms.kind(own), forms.kind(lid)),
            (Some(Chest::KIND), Some(Lid::KIND))
        );
        assert_eq!(forms.record_kind(own), Some(Chest::KIND));
        // The plugin at position 255 has the place after that of the forms made in play.
        let ids: Vec<FormId> = forms.ids_of(Chest::KIND).collect();
        assert_eq!(ids, [id(0, 0x12), own, id(256, 0x12)]);
        assert!(ids.is_sorted());

        // A record of which no form is made is no form, and it is there.
        let rock = id(256, 0x13);
        assert_eq!(forms.record_kind(rock), Some(FormKind::new(*b"ROCK")));
        assert_eq!(forms.kind(rock), None);
        assert_eq!(forms.record_kind(id(256, 0x14)), None);
    }

    #[test]
    fn the_kinds_name_the_types_in_the_code() {
        assert_eq!(
            format!("{:?}", kinds()),
            r#"{RecordKind(CHST): "nvsim_core::form::testing::Chest", RecordKind(LIDS): "nvsim_core::form::testing::Lid"}"#
        );
    }
}
