// SPDX-License-Identifier: GPL-3.0-only

//! Two made-up kinds of form for the tests of this module, and tables made from generated plugins that hold them.
//! Neither kind exists in the game, and nor do their layouts.

use std::io::Cursor;

use nvdata_records::table::{Limits, LoadedTable, TableLoader, scan_plugin};
use nvdata_records::{Schema, Value};
use nvdata_resolve::{FormId, LoadOrder, PluginKey};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys, Upgrade};

use crate::hash::{HashState, StateHash};

use super::{
    ChangeableForm, Form, FormError, FormKind, FormKinds, FormProblem, FormRecord, FormTable,
};
use crate::save::{read_named, write_named};

/// A chest: how many things are in it, and its lid when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chest {
    pub(crate) count: u32,
    pub(crate) lid: Option<FormId>,
}

impl HashState for Chest {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.count);
        hash.put(&self.lid);
    }
}

/// A lid with a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Lid(pub(crate) String);

/// What a file of a domain has besides its struct and its converter. Play can change a chest, and no lid.
pub(crate) fn register(kinds: &mut FormKinds) {
    kinds.add_changeable::<Chest>();
    kinds.add::<Lid>();
}

/// The two kinds.
pub(crate) fn kinds() -> FormKinds {
    let mut kinds = FormKinds::new();
    register(&mut kinds);
    kinds
}

impl Form for Chest {
    const KIND: FormKind = FormKind::new(*b"CHST");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let count = match record.need(*b"DATA")?.field("count") {
            Some(Value::Unsigned(count)) => u32::try_from(*count).ok(),
            _ => None,
        };
        let lid = record.value(*b"LIDF")?;
        let lid = lid.map(|lid| record.form_id(*b"LIDF", &lid)).transpose()?;
        Ok(Self {
            count: count.ok_or_else(|| FormError::Value {
                subrecord: *b"DATA",
                reason: "holds no count".to_owned(),
            })?,
            lid: lid.flatten(),
        })
    }
}

/// Version 1 had no lid.
impl ChangeableForm for Chest {
    const UPGRADES: &'static [Upgrade] = &[|input, _, out| {
        out.u32(input.u32()?);
        out.u32(0);
        Ok(())
    }];

    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u32(self.count);
        out.list(&self.lid, |out, lid| write_named(*lid, keys, out))
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let count = input.u32()?;
        let lid = input.list(|input| read_named(input, keys))?.pop();
        Ok(Self { count, lid })
    }
}

impl HashState for Lid {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.0);
    }
}

impl Form for Lid {
    const KIND: FormKind = FormKind::new(*b"LIDS");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        match record.need(*b"NAME")? {
            Value::Text(name) => Ok(Self(name)),
            _ => Err(FormError::Value {
                subrecord: *b"NAME",
                reason: "is no text".to_owned(),
            }),
        }
    }
}

/// What another domain makes of the records of a [`Chest`]: ten for each thing in it. An empty one has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Weight(pub(crate) u32);

impl HashState for Weight {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.0);
    }
}

impl Form for Weight {
    const KIND: FormKind = Chest::KIND;

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        match Chest::from_record(record)?.count {
            0 => Err(FormError::Value {
                subrecord: *b"DATA",
                reason: "weighs nothing".to_owned(),
            }),
            count => Ok(Self(count * 10)),
        }
    }
}

impl ChangeableForm for Weight {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u32(self.0);
        Ok(())
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
        Ok(Self(input.u32()?))
    }
}

/// The layouts of the two kinds.
pub(crate) fn schema() -> Schema {
    let layout = |record: &str, subrecords: &[(&str, &str)]| {
        let origin = r#"[{"source": "synthetic", "basis": "xedit", "confidence": "hypothesis"}]"#;
        let subrecords: Vec<String> = subrecords
            .iter()
            .map(|(name, ty)| {
                format!(
                    r#""{name}": {{"name": "Made up", "type": {ty}, "confidence": "hypothesis", "origin": {origin}}}"#
                )
            })
            .collect();
        format!(
            r#"{{"format": "nvdata.records/1", "record": "{record}", "name": "Made up", "subrecords": {{{}}}}}"#,
            subrecords.join(", ")
        )
    };
    let mut schema = Schema::new();
    let data = r#"{"struct": [{"name": "count", "type": "u32"}]}"#;
    for text in [
        layout("CHST", &[("DATA", data), ("LIDF", r#""formid""#)]),
        layout("LIDS", &[("NAME", r#""zstring""#)]),
    ] {
        schema.merge_str(&text, "made up").unwrap();
    }
    schema.validate().unwrap();
    schema
}

pub(crate) fn id(slot: u32, local: u32) -> FormId {
    FormId::from_parts(slot, local).unwrap()
}

/// A chest with `count` things in it. Like in every plugin, the top byte of `form_id` counts in its masters.
pub(crate) fn chest(form_id: u32, count: u32) -> RecordSpec {
    RecordSpec::new(b"CHST", form_id).sub(b"DATA", &count.to_le_bytes())
}

pub(crate) fn lid(form_id: u32, name: &str) -> RecordSpec {
    RecordSpec::new(b"LIDS", form_id).sub(b"NAME", format!("{name}\0").as_bytes())
}

pub(crate) fn deleted(mut record: RecordSpec) -> RecordSpec {
    record.flags = 0x20;
    record
}

/// The bytes of a plugin with these masters and records.
pub(crate) fn plugin(masters: &[&str], records: &[RecordSpec]) -> Vec<u8> {
    let file = masters
        .iter()
        .fold(PluginFile::new(), |file, name| file.master(name));
    let records = records.iter().cloned();
    file.group(records.fold(GroupSpec::top(b"CHST"), GroupSpec::record))
        .build()
}

/// Plugins as bytes in their load order, with their record table.
pub(crate) struct Plugins {
    pub(crate) order: LoadOrder,
    pub(crate) files: Vec<Vec<u8>>,
    pub(crate) loaded: LoadedTable,
}

impl Plugins {
    pub(crate) fn new(files: Vec<(&str, Vec<u8>)>) -> Self {
        let order = LoadOrder::from_names(files.iter().map(|(name, _)| name)).unwrap();
        let limits = Limits::DEFAULT;
        let mut loader = TableLoader::new(&order, limits);
        for (name, bytes) in &files {
            let key = PluginKey::new(name).unwrap();
            loader.add(scan_plugin(&order, &key, Cursor::new(bytes), &limits).unwrap());
        }
        Self {
            loaded: loader.finish(),
            files: files.into_iter().map(|(_, bytes)| bytes).collect(),
            order,
        }
    }

    /// The file of a plugin.
    pub(crate) fn file(&self, plugin: &PluginKey) -> Cursor<&[u8]> {
        let at = self.order.iter().position(|key| key == plugin).unwrap();
        Cursor::new(&self.files[at])
    }

    /// The forms of these kinds.
    pub(crate) fn forms(&self, kinds: &FormKinds) -> Built {
        let open = |plugin: &PluginKey| Ok(self.file(plugin));
        let (table, problems) =
            FormTable::build(kinds, &self.order, &self.loaded, &schema(), open).unwrap();
        Built { table, problems }
    }
}

pub(crate) struct Built {
    pub(crate) table: FormTable,
    pub(crate) problems: Vec<FormProblem>,
}

/// The forms of these plugins, each with its name, its masters and its records.
pub(crate) fn load(plugins: &[(&str, &[&str], &[RecordSpec])]) -> Built {
    let files = plugins
        .iter()
        .map(|(name, masters, records)| (*name, plugin(masters, records)));
    Plugins::new(files.collect()).forms(&kinds())
}
