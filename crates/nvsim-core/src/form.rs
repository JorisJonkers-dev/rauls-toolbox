// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins say about the things of the game, as typed values that never change.
//!
//! A record of a plugin becomes a [`Form`] in one step, when the game starts. The [`FormTable`] holds them all, and
//! [`Forms`] is what the simulation asks. What play changes is state in a [`Store`](crate::Store), beside the form. A
//! change of the form itself is state too, in the [`Overrides`], which [`Forms`] reads first.

#[cfg(feature = "counted")]
mod counted;
pub(crate) mod made;
pub(crate) mod overrides;
mod problem;
mod record;
mod table;
#[cfg(test)]
pub(crate) mod testing;

use std::any::TypeId;
use std::collections::BTreeMap;
use std::fmt;

use nvdata_resolve::{FormId, LocalId, RecordKind};

#[cfg(feature = "counted")]
pub use counted::forms_looked_at;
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

/// What one type of record becomes: a struct with the values that a domain of the simulation needs.
///
/// Several domains can each have a form for one type of record. A record is read once and gives a form to each, and a
/// domain asks for its own. Nobody sees the form of another domain unless that domain shows it.
///
/// A kind is one file in the crate of its domain, with the struct, this trait and their tests. The file has a
/// function `register`, which hands the kind to [`FormKinds::add`]. The build finds the files and calls each of
/// them, so nobody keeps a list.
pub trait Form: Send + Sync + Sized + 'static {
    /// The type of the records that become this form.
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
    /// The forms of each type of record, in the order in which they were added.
    by_kind: BTreeMap<FormKind, Vec<KnownForm>>,
    /// The first two that cannot be together. [`FormTable::build`] refuses them.
    twice: Option<KindTwice>,
}

struct KnownForm {
    type_id: TypeId,
    name: &'static str,
    converter: fn() -> Box<dyn Converter>,
    /// For a form that play can change.
    codec: Option<Codec>,
}

impl fmt::Debug for FormKinds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kinds = self.by_kind.iter().flat_map(|(kind, forms)| {
            let names = forms.iter().map(|known| known.name);
            names.map(move |name| (kind, name))
        });
        f.debug_map().entries(kinds).finish()
    }
}

impl FormKinds {
    /// No kind yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a form. Another domain can have added one for the same type of record. The same form twice is a fault in the
    /// code, which [`FormTable::build`] finds before it reads anything.
    pub fn add<F: Form>(&mut self) {
        self.insert::<F>(None);
    }

    /// Adds a form like [`FormKinds::add`], which play can change with
    /// [`Change::change_form`](crate::Change::change_form). A change is kept once for each id, so one type of record has
    /// at most one such form.
    pub fn add_changeable<F: ChangeableForm>(&mut self) {
        self.insert::<F>(Some(Codec::of::<F>()));
    }

    fn insert<F: Form>(&mut self, codec: Option<Codec>) {
        let added = KnownForm {
            type_id: TypeId::of::<F>(),
            name: std::any::type_name::<F>(),
            converter: converter::<F>,
            codec,
        };
        let forms = self.by_kind.entry(F::KIND).or_default();
        let clashes = |known: &&KnownForm| {
            known.type_id == added.type_id || (known.codec.is_some() && added.codec.is_some())
        };
        if let Some(first) = forms.iter().find(clashes) {
            self.twice.get_or_insert(KindTwice {
                kind: F::KIND,
                first: first.name,
                second: added.name,
            });
        }
        forms.push(added);
    }
}

/// Two forms for one type of record that cannot be together: one that was added twice, or two that play can change.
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
        let Self {
            kind,
            first,
            second,
        } = self;
        if first == second {
            write!(f, "`{first}` is added twice for {kind} records")
        } else {
            write!(
                f,
                "both `{first}` and `{second}` are made from {kind} records, and play can change only one of them"
            )
        }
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
    /// play left it. What play makes or changes is one form: another form for the same type of record is not there for a
    /// record that was made in play, and says what the plugin says for one that was changed.
    ///
    /// # Panics
    ///
    /// Panics like [`FormTable::get`].
    #[must_use]
    pub fn get<F: Form>(self, id: FormId) -> Option<&'a F> {
        #[cfg(feature = "counted")]
        counted::one();
        if id.is_run_time() {
            self.made.get(id)
        } else {
            self.overrides.get(id).or_else(|| self.table.get(id))
        }
    }

    /// The kind of the form with this id, when a domain has one. A record can be damaged for one domain only, so whether
    /// `F` is there is what [`Forms::get`] says.
    #[must_use]
    pub fn kind(self, id: FormId) -> Option<FormKind> {
        #[cfg(feature = "counted")]
        counted::one();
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
        #[cfg(feature = "counted")]
        counted::one();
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

    /// The ids of all of these forms, in the order of the ids.
    ///
    /// # Panics
    ///
    /// Panics like [`FormTable::get`].
    pub fn ids_of<F: Form>(self) -> impl Iterator<Item = FormId> + use<'a, F> {
        // The ids of the forms made in play stand between those of the first 255 plugins and those of the rest.
        let (before, after) = self.table.ids_around::<F>(FormId::run_time(LocalId::MAX));
        let plugins = |ids: &'a [FormId]| ids.iter().copied();
        let ids = plugins(before)
            .chain(self.made.ids_of::<F>())
            .chain(plugins(after));
        #[cfg(feature = "counted")]
        let ids = ids.inspect(|_| counted::one());
        ids
    }

    /// The ids of those that were made in play, in the order of the ids. It takes as long as there are forms that were made
    /// in play, however many the plugins have, so a system can ask in every tick.
    pub fn made_ids_of<F: Form>(self) -> impl Iterator<Item = FormId> + use<'a, F> {
        let ids = self.made.ids_of::<F>();
        #[cfg(feature = "counted")]
        let ids = ids.inspect(|_| counted::one());
        ids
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
        let ids: Vec<FormId> = forms.ids_of::<Chest>().collect();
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
        let ids: Vec<FormId> = forms.ids_of::<Chest>().collect();
        assert_eq!(ids, [id(0, 0x12), own, id(256, 0x12)]);
        assert_eq!(forms.made_ids_of::<Chest>().collect::<Vec<_>>(), [own]);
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
