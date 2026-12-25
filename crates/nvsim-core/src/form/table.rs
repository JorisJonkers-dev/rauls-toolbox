// SPDX-License-Identifier: GPL-3.0-only

//! [`FormTable`]: the forms of all plugins, by id.

use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read, Seek};

use nvdata_records::Schema;
use nvdata_records::table::{BodyReader, LoadedTable, RecordPlace};
use nvdata_resolve::{FormId, FormKey, LoadOrder, MasterMap, PluginKey, PluginSlot, RecordVersion};

use super::overrides::Codec;
use super::{
    Form, FormError, FormFault, FormKind, FormKinds, FormProblem, FormRecord, KindTwice, KnownKind,
};

/// The most problems told of one plugin one by one; the ones after that are counted. A plugin of a stranger can hold
/// millions of records that are all wrong.
const MOST_TOLD: usize = 100;

/// The forms of one kind.
pub(super) struct Column {
    /// The type of the forms in the code.
    name: &'static str,
    /// In the order of the ids.
    ids: Vec<FormId>,
    /// A `Vec` of the forms, in the order of `ids`.
    forms: Box<dyn Any + Send + Sync>,
}

/// Collects the forms of one kind while a table is built, without its type being known.
pub(super) trait Converter {
    fn convert(&mut self, record: &FormRecord<'_>) -> Result<(), FormError>;
    fn finish(self: Box<Self>) -> Column;
}

pub(super) fn converter<F: Form>() -> Box<dyn Converter> {
    Box::new(Vec::<(FormId, F)>::new())
}

impl<F: Form> Converter for Vec<(FormId, F)> {
    fn convert(&mut self, record: &FormRecord<'_>) -> Result<(), FormError> {
        self.push((record.id(), F::from_record(record)?));
        Ok(())
    }

    fn finish(mut self: Box<Self>) -> Column {
        self.sort_unstable_by_key(|(id, _)| *id);
        let (ids, forms): (_, Vec<F>) = self.into_iter().unzip();
        Column {
            name: std::any::type_name::<F>(),
            ids,
            forms: Box::new(forms),
        }
    }
}

/// The form of every record in play. It is built once, when the game starts, and nothing can change it after that.
///
/// The forms of one kind lie together in the order of their ids. A lookup is a binary search, and a form takes 24
/// bytes besides its own size. A record of which no form is made takes 16.
#[derive(Default)]
pub struct FormTable {
    columns: BTreeMap<FormKind, Column>,
    /// The type of every record in play, by id. Not every one has a form.
    records: Vec<(FormId, FormKind)>,
    /// The kinds of which play can change a form.
    changeable: BTreeMap<FormKind, Codec>,
}

impl fmt::Debug for FormTable {
    /// The kinds and how many forms each has.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let counts = self
            .columns
            .iter()
            .map(|(kind, column)| (kind, column.ids.len()));
        f.debug_map().entries(counts).finish()
    }
}

impl FormTable {
    /// Makes a form from every record in play that has a kind in `kinds`. `loaded` is the record table of the plugins
    /// in `order`, `schema` holds the layouts of their game, and `open` gives the file of a plugin.
    ///
    /// A record in play is one whose last version is not marked deleted ([`RecordTable::objects`]). A type of record
    /// that has no kind is skipped. So are the records with the id 0, which nothing can ask for
    /// ([`LoadedTable::nameless`]).
    ///
    /// The files are opened one at a time in load order, and only those with a record that counts. A record that
    /// cannot be converted is a [`FormProblem`], and the rest of the table is built without it. The problems come in
    /// load order, and for one plugin in the order of its file.
    ///
    /// [`RecordTable::objects`]: nvdata_resolve::RecordTable::objects
    ///
    /// # Errors
    ///
    /// Returns [`KindTwice`] when two kinds are made from one type of record.
    ///
    /// # Panics
    ///
    /// Panics when `loaded` was made with a longer load order than `order`. That is a fault in the code that puts the
    /// two together; no plugin can cause it.
    pub fn build<R: Read + Seek>(
        kinds: &FormKinds,
        order: &LoadOrder,
        loaded: &LoadedTable,
        schema: &Schema,
        mut open: impl FnMut(&PluginKey) -> io::Result<R>,
    ) -> Result<(Self, Vec<FormProblem>), KindTwice> {
        if let Some(twice) = kinds.twice {
            return Err(twice);
        }
        let start = |(kind, known): (&FormKind, &KnownKind)| (*kind, (known.converter)());
        let mut building = Building {
            order,
            schema,
            converters: kinds.by_kind.iter().map(start).collect(),
            problems: Vec::new(),
        };
        let mut wanted: Vec<_> = loaded
            .table
            .objects()
            .filter(|version| kinds.by_kind.contains_key(&version.kind))
            .collect();
        // One file after the other, and each from its start to its end.
        wanted.sort_unstable_by_key(|version| (version.plugin, version.handle.offset));
        for versions in wanted.chunk_by(|a, b| a.plugin == b.plugin) {
            let slot = versions[0].plugin;
            let plugin = plugin_at(order, slot);
            let masters = loaded
                .masters(slot)
                .expect("the header of a plugin with records was read");
            match open(plugin) {
                Ok(file) => building.plugin(plugin, masters, BodyReader::new(file), versions),
                Err(error) => building.problems.push(FormProblem {
                    plugin: plugin.clone(),
                    fault: FormFault::NotOpened {
                        error: error.kind(),
                        records: versions.len(),
                    },
                }),
            }
        }
        let converters = building.converters.into_iter();
        let columns = converters.map(|(kind, converter)| (kind, converter.finish()));
        let records = loaded.table.objects();
        let changeable = kinds.by_kind.iter();
        let mut table = Self {
            changeable: changeable
                .filter_map(|(kind, known)| Some((*kind, known.codec?)))
                .collect(),
            columns: columns.collect(),
            records: records.map(|version| (version.id, version.kind)).collect(),
        };
        table.records.shrink_to_fit();
        Ok((table, building.problems))
    }

    /// The form with this id, or nothing when there is none or it is of another kind.
    ///
    /// # Panics
    ///
    /// Panics when the table was built with another type for the records of this kind, which is a fault in the code:
    /// one of the two is not in the [`FormKinds`].
    #[must_use]
    pub fn get<F: Form>(&self, id: FormId) -> Option<&F> {
        let column = self.columns.get(&F::KIND)?;
        let forms: &Vec<F> = column.forms.downcast_ref().unwrap_or_else(|| {
            panic!(
                "the forms made from {} records are `{}` and not `{}`",
                F::KIND,
                column.name,
                std::any::type_name::<F>()
            )
        });
        let at = column.ids.binary_search(&id).ok()?;
        forms.get(at)
    }

    /// The kind of the form with this id, when there is one.
    #[must_use]
    pub fn kind(&self, id: FormId) -> Option<FormKind> {
        let kind = self.record_kind(id)?;
        self.ids(kind).binary_search(&id).is_ok().then_some(kind)
    }

    /// Whether play can change a form of this kind.
    pub(crate) fn can_change(&self, kind: FormKind) -> bool {
        self.changeable.contains_key(&kind)
    }

    /// How a form of this kind goes into a save, when play can change it.
    pub(super) fn codec(&self, kind: FormKind) -> Option<Codec> {
        self.changeable.get(&kind).copied()
    }

    /// The type of the record with this id, when it is in play.
    pub(super) fn record_kind(&self, id: FormId) -> Option<FormKind> {
        let at = self.records.binary_search_by_key(&id, |(id, _)| *id).ok()?;
        Some(self.records[at].1)
    }

    /// The ids of all forms of a kind, in the order of the ids.
    pub fn ids_of(&self, kind: FormKind) -> impl ExactSizeIterator<Item = FormId> + use<'_> {
        self.ids(kind).iter().copied()
    }

    fn ids(&self, kind: FormKind) -> &[FormId] {
        let column = self.columns.get(&kind);
        column.map_or(&[], |column| &column.ids)
    }

    /// The ids of a kind up to `id`, and those after it.
    pub(super) fn ids_around(&self, kind: FormKind, id: FormId) -> (&[FormId], &[FormId]) {
        let ids = self.ids(kind);
        ids.split_at(ids.partition_point(|other| *other <= id))
    }
}

fn plugin_at(order: &LoadOrder, slot: PluginSlot) -> &PluginKey {
    order.key_of(slot).unwrap_or_else(|| {
        panic!("the record table has a plugin at {slot} and the load order has none")
    })
}

/// A table that is being built.
struct Building<'a> {
    order: &'a LoadOrder,
    schema: &'a Schema,
    converters: BTreeMap<FormKind, Box<dyn Converter>>,
    problems: Vec<FormProblem>,
}

impl Building<'_> {
    /// Converts the records of one plugin.
    fn plugin<R: Read + Seek>(
        &mut self,
        plugin: &PluginKey,
        masters: &MasterMap,
        mut bodies: BodyReader<R>,
        versions: &[&RecordVersion<RecordPlace>],
    ) {
        let mut wrong = 0;
        for version in versions {
            let Err(error) = self.record(masters, &mut bodies, version) else {
                continue;
            };
            wrong += 1;
            if wrong <= MOST_TOLD {
                let owner = plugin_at(self.order, version.id.slot());
                self.problems.push(FormProblem {
                    plugin: plugin.clone(),
                    fault: FormFault::Record {
                        kind: version.kind,
                        record: FormKey::new(owner.clone(), version.id.local()),
                        error,
                    },
                });
            }
        }
        if wrong > MOST_TOLD {
            self.problems.push(FormProblem {
                plugin: plugin.clone(),
                fault: FormFault::More {
                    records: wrong - MOST_TOLD,
                },
            });
        }
    }

    fn record<R: Read + Seek>(
        &mut self,
        masters: &MasterMap,
        bodies: &mut BodyReader<R>,
        version: &RecordVersion<RecordPlace>,
    ) -> Result<(), FormError> {
        let record = bodies.record(version).map_err(FormError::Body)?;
        let record = FormRecord::new(version.id, &record, self.schema, masters)?;
        self.converters
            .get_mut(&version.kind)
            .expect("only records with a kind are read")
            .convert(&record)
    }
}

#[cfg(test)]
mod tests;
