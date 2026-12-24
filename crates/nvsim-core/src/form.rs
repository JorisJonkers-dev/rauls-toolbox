// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins say about the things of the game, as typed values that never change.
//!
//! A record of a plugin becomes a [`Form`] in one step, when the game starts. The [`FormTable`] holds them all, and
//! [`Forms`] is what the simulation asks. What play changes is state in a [`Store`](crate::Store), beside the form.

mod problem;
mod record;
mod table;
#[cfg(test)]
pub(crate) mod testing;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use nvdata_resolve::{FormId, RecordKind};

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
        let name = std::any::type_name::<F>();
        match self.by_kind.entry(F::KIND) {
            Entry::Vacant(place) => {
                place.insert(KnownKind {
                    name,
                    converter: converter::<F>,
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
/// It exists so that who asks does not know where a form comes from. Today every form comes from the [`FormTable`].
/// Forms that are made while the game runs join it here, and whoever asks stays as it is. Those can change with the
/// world, so `'a` is the borrow of the world ([`Stores::forms`](crate::Stores::forms)): a form that was asked for is
/// never held across a change.
#[derive(Debug, Clone, Copy)]
pub struct Forms<'a> {
    table: &'a FormTable,
}

impl<'a> Forms<'a> {
    /// The forms of the plugins.
    #[must_use]
    pub const fn new(table: &'a FormTable) -> Self {
        Self { table }
    }

    /// The form with this id, or nothing when there is none or it is of another kind.
    ///
    /// # Panics
    ///
    /// Panics like [`FormTable::get`].
    #[must_use]
    pub fn get<F: Form>(self, id: FormId) -> Option<&'a F> {
        self.table.get(id)
    }

    /// The kind of the form with this id, when there is one.
    #[must_use]
    pub fn kind(self, id: FormId) -> Option<FormKind> {
        self.table.kind(id)
    }

    /// The ids of all forms of a kind, in the order of the ids.
    pub fn ids_of(self, kind: FormKind) -> impl Iterator<Item = FormId> + use<'a> {
        self.table.ids_of(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Chest, Lid, chest, id, kinds, load};
    use super::*;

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
    fn the_kinds_name_the_types_in_the_code() {
        assert_eq!(
            format!("{:?}", kinds()),
            r#"{RecordKind(CHST): "nvsim_core::form::testing::Chest", RecordKind(LIDS): "nvsim_core::form::testing::Lid"}"#
        );
    }
}
