// SPDX-License-Identifier: GPL-3.0-only

//! [`FormTable`]: the forms of all plugins, by id.

use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read, Seek};
use std::num::NonZeroUsize;
use std::sync::mpsc;
use std::thread;

use nvdata_records::Schema;
use nvdata_records::table::{BodyReader, LoadedTable, RecordPlace};
use nvdata_resolve::{FormId, FormKey, LoadOrder, MasterMap, PluginKey, PluginSlot, RecordVersion};

use super::overrides::Codec;
use super::record::Parents;
use super::{
    Form, FormError, FormFault, FormKind, FormKinds, FormProblem, FormRecord, KindTwice, KnownForm,
};

/// The most records of one plugin whose problems are told one by one; the ones after that are counted. A plugin of a
/// stranger can hold millions of records that are all wrong.
const MOST_TOLD: usize = 100;

/// So many records are read by one thread in one go. A large game has more than a million. With fewer records each file would be
/// opened more often, and with more the last thread would keep the others waiting for longer.
const PIECE: usize = 16_000;

/// All forms of one type in the code.
pub(super) struct Column {
    /// The type of the forms in the code.
    name: &'static str,
    /// In the order of the ids.
    ids: Vec<FormId>,
    /// A `Vec` of the forms, in the order of `ids`.
    forms: Box<dyn Any + Send + Sync>,
}

/// Collects the forms of one type while a table is built, without that type being known.
pub(super) trait Converter: Any + Send {
    fn convert(&mut self, record: &FormRecord<'_>) -> Result<(), FormError>;
    /// Takes in what another one of the same type has collected.
    fn append(&mut self, other: Box<dyn Converter>);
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

    fn append(&mut self, other: Box<dyn Converter>) {
        let other: Box<dyn Any> = other;
        let other = other.downcast::<Self>();
        self.append(&mut other.expect("both are for the same form of the same kind"));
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
/// The forms of one type lie together in the order of their ids. A lookup is a binary search. A record takes 16 bytes,
/// and each form that is made from it 8 besides its own size.
#[derive(Default)]
pub struct FormTable {
    /// The columns of each type of record, one for each form.
    columns: BTreeMap<FormKind, Vec<Column>>,
    /// The type of every record in play, by id. Not every one has a form.
    records: Vec<(FormId, FormKind)>,
    /// The types of record with a form that play can change.
    changeable: BTreeMap<FormKind, Codec>,
}

impl fmt::Debug for FormTable {
    /// The types of record, each once for each form with how many there are.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let counts = self
            .columns
            .iter()
            .flat_map(|(kind, columns)| columns.iter().map(move |column| (kind, column.ids.len())));
        f.debug_map().entries(counts).finish()
    }
}

impl FormTable {
    /// Makes the forms in `kinds` from every record in play. `loaded` is the record table of the plugins
    /// in `order`, `schema` holds the layouts of their game, and `open` gives the file of a plugin.
    ///
    /// A record in play is one whose last version is not marked deleted ([`RecordTable::objects`]). A type of record
    /// that has no kind is skipped. So are the records with the id 0, which nothing can ask for
    /// ([`LoadedTable::nameless`]).
    ///
    /// Only files with a record that counts are opened. A record that
    /// cannot be converted is a [`FormProblem`], and the rest of the table is built without it. When only one of
    /// several forms refuses a record, the others are made, and what several say alike is told once. The problems come
    /// in load order, and for one plugin in the order of its file.
    ///
    /// In a large game several threads read the records, half as many as the processor has at most. Each of them opens a file
    /// for itself, so `open` is called for the same plugin more than once, and by all of them. Neither the table nor the
    /// problems depend on how many there are or on who is faster.
    ///
    /// [`RecordTable::objects`]: nvdata_resolve::RecordTable::objects
    ///
    /// # Errors
    ///
    /// Returns [`KindTwice`] when a form was added twice, or two for one type of record that play can change.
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
        open: impl Fn(&PluginKey) -> io::Result<R> + Sync,
    ) -> Result<(Self, Vec<FormProblem>), KindTwice> {
        // The others are for whoever draws the loading screen meanwhile, and for the rest of the computer.
        let threads = thread::available_parallelism().map_or(1, NonZeroUsize::get) / 2;
        Self::build_with([threads.max(1), PIECE], kinds, order, loaded, schema, open)
    }

    /// [`FormTable::build`] with so many threads, and with so many records in one piece.
    fn build_with<R: Read + Seek>(
        [threads, piece]: [usize; 2],
        kinds: &FormKinds,
        order: &LoadOrder,
        loaded: &LoadedTable,
        schema: &Schema,
        open: impl Fn(&PluginKey) -> io::Result<R> + Sync,
    ) -> Result<(Self, Vec<FormProblem>), KindTwice> {
        if let Some(twice) = kinds.twice {
            return Err(twice);
        }
        let reads = Reads {
            kinds,
            order,
            loaded,
            schema,
            open,
        };
        let mut wanted: Vec<_> = loaded
            .table
            .objects()
            .filter(|version| kinds.by_kind.contains_key(&version.kind))
            .collect();
        // One file after the other, and each from its start to its end.
        wanted.sort_unstable_by_key(|version| (version.plugin, version.handle.offset));
        let pieces: Vec<_> = wanted.chunks(piece).collect();
        let Piece { converters, wrong } = reads.all(&pieces, threads);
        let problems = wrong.into_iter().flat_map(|wrong| wrong.tell(order));
        let problems = problems.collect();
        let converters = converters.into_iter();
        let columns = converters.map(|(kind, converters)| {
            let columns = converters.into_iter().map(Converter::finish);
            (kind, columns.collect())
        });
        let records = loaded.table.objects();
        let changeable = kinds.by_kind.iter();
        let mut table = Self {
            changeable: changeable
                .filter_map(|(kind, forms)| {
                    Some((*kind, forms.iter().find_map(|known| known.codec)?))
                })
                .collect(),
            columns: columns.collect(),
            records: records.map(|version| (version.id, version.kind)).collect(),
        };
        table.records.shrink_to_fit();
        Ok((table, problems))
    }

    /// The form with this id, or nothing when there is none or it is of another kind.
    ///
    /// # Panics
    ///
    /// Panics when the table was built with other forms for the records of this kind and without this one. That is a
    /// fault in the code: it is not in the [`FormKinds`].
    #[must_use]
    pub fn get<F: Form>(&self, id: FormId) -> Option<&F> {
        let (ids, forms) = self.column()?;
        forms.get(ids.binary_search(&id).ok()?)
    }

    /// The ids of these forms and the forms, or nothing when the table was built without a form for their records.
    fn column<F: Form>(&self) -> Option<(&[FormId], &[F])> {
        let columns = self.columns.get(&F::KIND)?;
        let mut same = columns
            .iter()
            .filter_map(|column| Some((&*column.ids, &**column.forms.downcast_ref::<Vec<F>>()?)));
        Some(same.next().unwrap_or_else(|| {
            let names: Vec<_> = columns.iter().map(|column| column.name).collect();
            panic!(
                "the forms made from {} records are `{}` and not `{}`",
                F::KIND,
                names.join("`, `"),
                std::any::type_name::<F>()
            )
        }))
    }

    /// The kind of the form with this id, when a domain has one: [`FormTable::get`] says whether it is the one asked for.
    #[must_use]
    pub fn kind(&self, id: FormId) -> Option<FormKind> {
        let kind = self.record_kind(id)?;
        let mut columns = self.columns.get(&kind)?.iter();
        let is_there = columns.any(|column| column.ids.binary_search(&id).is_ok());
        is_there.then_some(kind)
    }

    /// Whether play can change this form.
    pub(crate) fn can_change<F: Form>(&self) -> bool {
        self.codec(F::KIND).is_some_and(|codec| codec.is_for::<F>())
    }

    /// How the form of this kind that play can change goes into a save, when there is one.
    pub(super) fn codec(&self, kind: FormKind) -> Option<Codec> {
        self.changeable.get(&kind).copied()
    }

    /// The type of the record with this id, when it is in play.
    pub(super) fn record_kind(&self, id: FormId) -> Option<FormKind> {
        let at = self.records.binary_search_by_key(&id, |(id, _)| *id).ok()?;
        Some(self.records[at].1)
    }

    /// The ids of all of these forms, in the order of the ids.
    ///
    /// # Panics
    ///
    /// Panics like [`FormTable::get`].
    pub fn ids_of<F: Form>(&self) -> impl ExactSizeIterator<Item = FormId> + use<'_, F> {
        self.ids::<F>().iter().copied()
    }

    fn ids<F: Form>(&self) -> &[FormId] {
        self.column::<F>().map_or(&[], |(ids, _)| ids)
    }

    /// The ids of these forms up to `id`, and those after it.
    pub(super) fn ids_around<F: Form>(&self, id: FormId) -> (&[FormId], &[FormId]) {
        let ids = self.ids::<F>();
        ids.split_at(ids.partition_point(|other| *other <= id))
    }
}

fn plugin_at(order: &LoadOrder, slot: PluginSlot) -> &PluginKey {
    order.key_of(slot).unwrap_or_else(|| {
        panic!("the record table has a plugin at {slot} and the load order has none")
    })
}

/// The versions of the records in play, in the order of their plugins and of their places in the file.
type Wanted<'a> = [&'a RecordVersion<RecordPlace>];

/// The forms of some records that follow each other in that order, and what is wrong with these records.
struct Piece {
    converters: BTreeMap<FormKind, Vec<Box<dyn Converter>>>,
    /// In load order, each plugin once.
    wrong: Vec<Wrong>,
}

impl Piece {
    fn new(kinds: &FormKinds) -> Self {
        let start = |(kind, forms): (&FormKind, &Vec<KnownForm>)| {
            let converters = forms.iter().map(|known| (known.converter)());
            (*kind, converters.collect())
        };
        Self {
            converters: kinds.by_kind.iter().map(start).collect(),
            wrong: Vec::new(),
        }
    }

    /// Takes in the piece that follows this one.
    fn append(&mut self, next: Self) {
        let both = self
            .converters
            .values_mut()
            .zip(next.converters.into_values());
        for (converters, next) in both {
            for (converter, next) in converters.iter_mut().zip(next) {
                converter.append(next);
            }
        }
        for wrong in next.wrong {
            match self.wrong.last_mut() {
                // The pieces were cut in the middle of this plugin.
                Some(last) if last.slot == wrong.slot => last.append(wrong),
                _ => self.wrong.push(wrong),
            }
        }
    }
}

/// What is wrong with the records of one plugin.
struct Wrong {
    slot: PluginSlot,
    /// Why the file did not open, and how many records are left out because of it.
    unread: Option<(io::ErrorKind, usize)>,
    /// What is wrong with the first records that are wrong, for each of them.
    told: Vec<Vec<FormProblem>>,
    /// How many records are wrong, those that are told and all others.
    records: usize,
}

impl Wrong {
    /// Takes in what is wrong with the records of the same plugin that follow.
    fn append(&mut self, next: Self) {
        self.unread = match (self.unread, next.unread) {
            (Some((error, some)), Some((_, more))) => Some((error, some + more)),
            (some, more) => some.or(more),
        };
        self.told.extend(next.told);
        self.told.truncate(MOST_TOLD);
        self.records += next.records;
    }

    fn tell(self, order: &LoadOrder) -> impl Iterator<Item = FormProblem> + use<> {
        let plugin = plugin_at(order, self.slot).clone();
        let unread = self.unread;
        let unread = unread.map(|(error, records)| FormFault::NotOpened { error, records });
        let more = Some(self.records - self.told.len()).filter(|records| *records > 0);
        let more = more.map(|records| FormFault::More { records });
        let [unread, more] = [unread, more].map(|fault| {
            let plugin = plugin.clone();
            fault.map(|fault| FormProblem { plugin, fault })
        });
        let told = self.told.into_iter().flatten();
        unread.into_iter().chain(told).chain(more)
    }
}

/// Makes forms of records, on any thread.
struct Reads<'a, O> {
    kinds: &'a FormKinds,
    order: &'a LoadOrder,
    loaded: &'a LoadedTable,
    schema: &'a Schema,
    open: O,
}

impl<R: Read + Seek, O: Fn(&PluginKey) -> io::Result<R> + Sync> Reads<'_, O> {
    /// All these pieces as one, read by so many threads.
    ///
    /// Each thread takes its turn: the first one reads the first piece, the second one the second, and so on. This thread puts
    /// them together in their order. Two finished pieces of each thread wait for that at most, however slow one of them is.
    fn all(&self, pieces: &[&Wanted<'_>], threads: usize) -> Piece {
        let threads = threads.clamp(1, pieces.len().max(1));
        let mut whole = Piece::new(self.kinds);
        thread::scope(|scope| {
            let others = (0..threads).map(|turn| {
                if threads == 1 {
                    return None;
                }
                let (gives, takes) = mpsc::sync_channel(1);
                let read = move || {
                    let mut own = pieces.iter().skip(turn).step_by(threads);
                    // Nobody takes them any more when another thread broke off.
                    own.all(|piece| gives.send(self.piece(piece)).is_ok());
                };
                let thread = thread::Builder::new().name("forms".to_owned());
                thread.spawn_scoped(scope, read).ok()?;
                Some(takes)
            });
            let others: Vec<_> = others.collect();
            for (piece, other) in pieces.iter().zip(others.iter().cycle()) {
                let piece = match other {
                    Some(takes) => takes.recv(),
                    // There is only this thread, or the system gave no other one for this turn.
                    None => Ok(self.piece(piece)),
                };
                // A thread that broke off with a fault in the code gives nothing. The scope goes on with that fault.
                let Ok(piece) = piece else { break };
                whole.append(piece);
            }
        });
        whole
    }

    /// The forms of these records.
    fn piece(&self, versions: &Wanted<'_>) -> Piece {
        let mut piece = Piece::new(self.kinds);
        // One file after the other.
        for versions in versions.chunk_by(|a, b| a.plugin == b.plugin) {
            let wrong = self.plugin(versions, &mut piece.converters);
            piece.wrong.extend(wrong);
        }
        piece
    }

    /// Converts records of one plugin.
    fn plugin(
        &self,
        versions: &Wanted<'_>,
        converters: &mut BTreeMap<FormKind, Vec<Box<dyn Converter>>>,
    ) -> Option<Wrong> {
        let slot = versions[0].plugin;
        let plugin = plugin_at(self.order, slot);
        let masters = self.loaded.masters(slot);
        let masters = masters.expect("the header of a plugin with records was read");
        let mut wrong = Wrong {
            slot,
            unread: None,
            told: Vec::new(),
            records: 0,
        };
        let mut bodies = match (self.open)(plugin) {
            Ok(file) => BodyReader::new(file),
            Err(error) => {
                wrong.unread = Some((error.kind(), versions.len()));
                return Some(wrong);
            }
        };
        for version in versions {
            let converters = converters.get_mut(&version.kind);
            let converters = converters.expect("only records with a kind are read");
            let (in_part, errors) = self.record(masters, &mut bodies, version, converters);
            if errors.is_empty() {
                continue;
            }
            wrong.records += 1;
            if wrong.records <= MOST_TOLD {
                let owner = plugin_at(self.order, version.id.slot());
                let told = errors.into_iter().map(|error| FormProblem {
                    plugin: plugin.clone(),
                    fault: FormFault::Record {
                        kind: version.kind,
                        record: FormKey::new(owner.clone(), version.id.local()),
                        in_part,
                        error,
                    },
                });
                wrong.told.push(told.collect());
            }
        }
        (wrong.records > 0).then_some(wrong)
    }

    /// Makes every form of one record. Returns whether one was made, and what is wrong with the record, each thing once.
    fn record(
        &self,
        masters: &MasterMap,
        bodies: &mut BodyReader<R>,
        version: &RecordVersion<RecordPlace>,
        converters: &mut [Box<dyn Converter>],
    ) -> (bool, Vec<FormError>) {
        let body = match bodies.record(version) {
            Ok(body) => body,
            Err(error) => return (false, vec![FormError::Body(error)]),
        };
        let parents = Parents {
            cell: self.loaded.cell_of(version),
            world: self.loaded.world_of(version),
            topic: self.loaded.topic_of(version),
        };
        let record = match FormRecord::new(version.id, &body, self.schema, masters, parents) {
            Ok(record) => record,
            Err(error) => return (false, vec![error]),
        };
        let (mut in_part, mut errors) = (false, Vec::new());
        for converter in converters {
            match converter.convert(&record) {
                Ok(()) => in_part = true,
                Err(error) if errors.contains(&error) => {}
                Err(error) => errors.push(error),
            }
        }
        (in_part, errors)
    }
}

#[cfg(test)]
mod tests;
