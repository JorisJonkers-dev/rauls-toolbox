// SPDX-License-Identifier: GPL-3.0-only

//! [`FormRecord`]: a record as the converter of a form sees it.

use nvdata_esm::container::{Record, Subrecord};
use nvdata_records::decode::decode_type;
use nvdata_records::{Schema, Value};
use nvdata_resolve::{FormId, MasterMap};

use super::FormError;

/// The record that a [`Form`](super::Form) is made from: the version that counts, with the layouts to read it by and
/// the master list of the plugin that holds it.
///
/// It exists so that a converter names the subrecords it needs and gets values. Every error it returns names the
/// subrecord, and an id in the record becomes a [`FormId`] here, because in the file it counts in the masters of that
/// one plugin.
#[derive(Debug)]
pub struct FormRecord<'a> {
    id: FormId,
    kind: [u8; 4],
    flags: u32,
    subrecords: Vec<Subrecord>,
    schema: &'a Schema,
    masters: &'a MasterMap,
    parents: Parents,
}

/// Whose child a record is.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Parents {
    pub(super) cell: Option<FormId>,
    pub(super) world: Option<FormId>,
    pub(super) topic: Option<FormId>,
}

impl<'a> FormRecord<'a> {
    /// Splits the body of a record. `masters` belongs to the plugin the record was read from.
    pub(super) fn new(
        id: FormId,
        record: &Record<'_>,
        schema: &'a Schema,
        masters: &'a MasterMap,
        parents: Parents,
    ) -> Result<Self, FormError> {
        Ok(Self {
            id,
            kind: record.header.sig,
            flags: record.header.flags,
            subrecords: record.subrecords().map_err(FormError::Container)?,
            schema,
            masters,
            parents,
        })
    }

    /// The id of the form.
    #[must_use]
    pub const fn id(&self) -> FormId {
        self.id
    }

    /// The flags in the header of the record.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }

    /// The cell whose child the record is, such as the one that a reference or a land belongs to. It comes from the
    /// plugin whose version counts. Nothing for a record that is in no cell.
    ///
    /// A persistent reference of a worldspace gives the one cell that stands for the whole worldspace, so where such a
    /// reference is comes from its position and never from here: see [`LoadedTable::cell_of`].
    ///
    /// [`LoadedTable::cell_of`]: nvdata_records::table::LoadedTable::cell_of
    #[must_use]
    pub const fn cell(&self) -> Option<FormId> {
        self.parents.cell
    }

    /// The worldspace whose child the record is. Nothing for an inner cell and what is in one.
    #[must_use]
    pub const fn world(&self) -> Option<FormId> {
        self.parents.world
    }

    /// The topic whose child the record is, for a line of dialogue.
    #[must_use]
    pub const fn topic(&self) -> Option<FormId> {
        self.parents.topic
    }

    /// All subrecords in the order of the file, for a form whose subrecords belong together in groups.
    /// [`FormRecord::decode`] reads one of them. Pass over the ones the form does not know, because a plugin can hold
    /// some that have no layout.
    #[must_use]
    pub fn subrecords(&self) -> &[Subrecord] {
        &self.subrecords
    }

    /// The value of the subrecord with this name, or nothing when the record has none. Of several with one name it is
    /// the first. That the game takes the first too is a `[hypothesis]`.
    ///
    /// # Errors
    ///
    /// As [`FormRecord::decode`].
    pub fn value(&self, name: [u8; 4]) -> Result<Option<Value>, FormError> {
        let found = self.subrecords.iter().find(|sub| sub.sig == name);
        found.map(|sub| self.decode(sub)).transpose()
    }

    /// [`FormRecord::value`] of a subrecord that the form cannot do without.
    ///
    /// # Errors
    ///
    /// Returns [`FormError::Missing`] when the record has none, and the errors of [`FormRecord::decode`].
    pub fn need(&self, name: [u8; 4]) -> Result<Value, FormError> {
        self.value(name)?
            .ok_or(FormError::Missing { subrecord: name })
    }

    /// The value of one subrecord by its layout. Bytes after the last field of the layout are ignored.
    ///
    /// # Errors
    ///
    /// Returns [`FormError::Decode`] when the bytes do not fit the layout, and [`FormError::NoLayout`] when there is
    /// none for this subrecord.
    pub fn decode(&self, subrecord: &Subrecord) -> Result<Value, FormError> {
        let name = subrecord.sig;
        let layout = self
            .schema
            .lookup(self.kind, name)
            .ok_or(FormError::NoLayout { subrecord: name })?;
        decode_type(self.schema, &layout.ty, &subrecord.data, None)
            .map(|(value, _)| value)
            .map_err(|error| FormError::Decode {
                subrecord: name,
                error,
            })
    }

    /// The form that `value` names, which was read from the subrecord `name`. An id of 0 names no form and gives
    /// nothing. That the form exists is not checked: ask [`Forms`](super::Forms) in play.
    ///
    /// # Errors
    ///
    /// Returns [`FormError::Reference`] when the id counts to a master that is not there, and [`FormError::Value`]
    /// when `value` is no form id.
    pub fn form_id(&self, name: [u8; 4], value: &Value) -> Result<Option<FormId>, FormError> {
        let Value::FormId(stored) = value else {
            return Err(FormError::Value {
                subrecord: name,
                reason: "holds no form id where the form reads one".to_owned(),
            });
        };
        if stored.as_u32() == 0 {
            return Ok(None);
        }
        let resolved = self.masters.resolve(*stored);
        resolved.map(Some).map_err(|error| FormError::Reference {
            subrecord: name,
            error,
        })
    }
}

#[cfg(test)]
mod tests {
    use nvdata_esm::container::{Limits, Node, parse_nodes};
    use nvdata_records::decode::Fault;
    use nvdata_resolve::{Error, LoadOrder, PluginKey};
    use nvdata_testkit::plugin_file::RecordSpec;

    use super::super::testing::{chest, id, plugin, schema};
    use super::*;

    const DATA: [u8; 4] = *b"DATA";
    const LIDF: [u8; 4] = *b"LIDF";

    /// Hands `check` this record as a converter sees it. It is in the plugin at place 2, whose masters are the plugin
    /// at place 1 and one that is missing.
    fn with<T>(record: &RecordSpec, check: impl FnOnce(FormRecord<'_>) -> T) -> T {
        let order = LoadOrder::from_names(["Base.esm", "Lids.esm", "Mod.esp"]).unwrap();
        let key = PluginKey::new("Mod.esp").unwrap();
        let masters = ["Lids.esm", "Gone.esm"];
        let masters = MasterMap::with_missing(&order, &key, &masters).unwrap();
        let bytes = plugin(&[], std::slice::from_ref(record));
        let nodes = parse_nodes(&bytes, &Limits::DEFAULT).unwrap();
        let Node::Group(group) = &nodes[1] else {
            panic!("the header record, then one group")
        };
        let Node::Record(record) = &group.children[0] else {
            panic!("a group with one record")
        };
        let parents = Parents {
            cell: Some(id(1, 0x30)),
            world: None,
            topic: None,
        };
        check(FormRecord::new(id(2, 0x10), record, &schema(), &masters, parents).unwrap())
    }

    fn data(count: u32) -> Value {
        Value::Struct(vec![("count".to_owned(), Value::Unsigned(count.into()))])
    }

    #[test]
    fn a_subrecord_that_is_needed_and_not_there_is_named() {
        with(&chest(0x10, 5), |record| {
            assert_eq!(record.need(DATA), Ok(data(5)));
            assert_eq!(record.value(LIDF), Ok(None));
            let missing = record.need(LIDF).unwrap_err();
            assert_eq!(missing, FormError::Missing { subrecord: LIDF });
            assert_eq!(missing.to_string(), "it has no LIDF");
        });
    }

    #[test]
    fn a_subrecord_that_does_not_fit_its_layout_is_named() {
        with(
            &RecordSpec::new(b"CHST", 0x10).sub(b"DATA", &[1]),
            |record| {
                let error = record.value(DATA).unwrap_err();
                assert!(matches!(
                    &error,
                    FormError::Decode { subrecord: DATA, error }
                        if error.fault == Fault::Short { needed: 4, left: 1 }
                ));
                assert_eq!(record.need(DATA), Err(error));
            },
        );
    }

    #[test]
    fn a_subrecord_without_a_layout_is_named() {
        with(&chest(0x10, 1).sub(b"ROPE", &[1]), |record| {
            let error = record.value(*b"ROPE").unwrap_err();
            assert_eq!(error.to_string(), "there is no layout for ROPE");
        });
    }

    #[test]
    fn of_two_subrecords_with_one_name_the_first_is_the_value_and_a_form_can_read_both() {
        with(&chest(0x10, 1).sub(b"DATA", &[2, 0, 0, 0, 9]), |record| {
            assert_eq!(record.value(DATA), Ok(Some(data(1))));
            let all: Vec<_> = record
                .subrecords()
                .iter()
                .map(|subrecord| record.decode(subrecord))
                .collect();
            // The byte after the last field of the second one is ignored.
            assert_eq!(all, [Ok(data(1)), Ok(data(2))]);
        });
    }

    #[test]
    fn an_id_in_a_record_counts_in_the_masters_of_its_plugin() {
        let named = |raw: u32| {
            let record = chest(0x10, 1).sub(b"LIDF", &raw.to_le_bytes());
            with(&record, |record| {
                record.form_id(LIDF, &record.need(LIDF).unwrap())
            })
        };
        assert_eq!(named(0x0000_0020), Ok(Some(id(1, 0x20))));
        assert_eq!(named(0x0200_0020), Ok(Some(id(2, 0x20))));
        assert_eq!(named(0), Ok(None));
        let error = named(0x0100_0020).unwrap_err();
        assert_eq!(
            error,
            FormError::Reference {
                subrecord: LIDF,
                error: Error::MissingMaster {
                    plugin: "Mod.esp".to_owned(),
                    master: "Gone.esm".to_owned(),
                },
            }
        );
        assert!(
            error
                .to_string()
                .starts_with("LIDF: plugin `Mod.esp` needs the master `Gone.esm`")
        );
    }

    #[test]
    fn a_value_that_is_no_id_is_refused_as_one() {
        with(&chest(0x10, 1), |record| {
            let error = record.form_id(DATA, &data(1)).unwrap_err();
            assert_eq!(
                error.to_string(),
                "DATA holds no form id where the form reads one"
            );
        });
    }

    #[test]
    fn a_converter_gets_the_id_and_the_flags_of_the_record() {
        let mut spec = chest(0x10, 1);
        spec.flags = 0x400;
        with(&spec, |record| {
            assert_eq!((record.id(), record.flags()), (id(2, 0x10), 0x400));
            let names: Vec<_> = record.subrecords().iter().map(|sub| sub.sig).collect();
            assert_eq!(names, [DATA]);
        });
    }
}
