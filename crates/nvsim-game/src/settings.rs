// SPDX-License-Identifier: GPL-3.0-only

//! The settings of the game (`GMST`), read from the plugins in one place for every domain.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read, Seek};

use nvdata_records::table::{BodyReader, LoadedTable, RecordPlace};
use nvdata_resolve::{LoadOrder, PluginKey, RecordVersion};
use nvsim_core::{FormError, FormFault, FormKind, FormProblem};

use crate::rules::{Used, used};

const KIND: FormKind = FormKind::new(*b"GMST");
const NAME: [u8; 4] = *b"EDID";
const VALUE: [u8; 4] = *b"DATA";

/// How many damaged settings of one plugin are told one by one. More than that is no mistake but a broken file.
const MOST_TOLD: usize = 100;

/// The value of a setting. The first letter of its name says which it is: an f is a number with a fraction, an s a text,
/// and every other letter a whole number, such as the i, and the b of a switch. `[documented]`:
/// <https://tes5edit.github.io/fopdoc/FalloutNV/Records/GMST.html>, read on 2026-12-26.
///
/// No rule follows from a text yet, so there is none here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SettingValue {
    /// A number with a fraction.
    Float(f32),
    /// A whole number.
    Int(i32),
}

impl SettingValue {
    /// The value of the setting `name` in the bytes of a record, or nothing when they hold none.
    fn read(name: &str, bytes: &[u8]) -> Option<Self> {
        let bytes = <[u8; 4]>::try_from(bytes).ok()?;
        match name.as_bytes().first()? {
            b'f' => Self::float(f32::from_le_bytes(bytes)),
            b's' => None,
            _ => Some(Self::Int(i32::from_le_bytes(bytes))),
        }
    }

    /// The value of the setting `name` that is this number, or nothing when it cannot be.
    fn of(name: &str, number: f32) -> Option<Self> {
        if name.starts_with('f') {
            return Self::float(number);
        }
        // All of these have every whole number up to 2^24, and no setting of a table is larger.
        let is_whole = number.fract() == 0.0 && number.abs() <= 16_777_216.0;
        #[allow(clippy::cast_possible_truncation)]
        is_whole.then_some(Self::Int(number as i32))
    }

    /// Adding 0 makes 0 of -0, so that one state has one hash.
    fn float(number: f32) -> Option<Self> {
        number.is_finite().then_some(Self::Float(number + 0.0))
    }
}

impl fmt::Display for SettingValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Float(number) => number.fmt(f),
            Self::Int(number) => number.fmt(f),
        }
    }
}

/// The value of every setting that a rule follows from, as far as it is known.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings(BTreeMap<&'static str, SettingValue>);

impl Settings {
    /// Those of the table of a game, for what no plugin holds. A name that no rule uses and a number that its rule cannot
    /// use count for nothing.
    pub fn of_table(table: &[(&'static str, f32)]) -> Self {
        let known = table.iter().filter_map(|&(name, number)| {
            let setting = used().find(|setting| setting.name == name)?;
            let value = SettingValue::of(name, number)?;
            (setting.can_be)(value).then_some((setting.name, value))
        });
        Self(known.collect())
    }

    /// Puts what the plugins say over it. What is wrong with their settings goes to `problems`, in load order.
    ///
    /// The name says which setting a record is, and capitals do not count. The id does not: by claim C12 of
    /// `specs/esm/form-ids.md` a page suspects of an older game that nothing uses it, and many of its settings have the
    /// id 0, which no other kind of record can have. So these records are read here, whatever their id is, and are no
    /// forms.
    ///
    /// Of several records with one name the one of the last plugin counts, and of several in one plugin the last one. One
    /// that is damaged is left out, and then the one before it counts. A record that its last plugin marks as deleted
    /// says nothing. All of that is a `[hypothesis]`: the request `actor-value-derived-formulas` reads the settings once
    /// in the game, and two plugins of its own that each have one setting would decide the rest.
    pub fn read<R: Read + Seek>(
        &mut self,
        order: &LoadOrder,
        loaded: &LoadedTable,
        mut open: impl FnMut(&PluginKey) -> io::Result<R>,
        problems: &mut Vec<FormProblem>,
    ) {
        let is_there =
            |version: &&RecordVersion<RecordPlace>| version.kind == KIND && !version.deleted;
        let in_play = loaded.table.records().filter(|versions| {
            let last = versions.last();
            last.is_some_and(|version| is_there(&version))
        });
        let mut records: Vec<_> = in_play.flatten().chain(&loaded.nameless).collect();
        records.retain(is_there);
        records.sort_by_key(|version| (version.plugin, version.handle.offset));
        for records in records.chunk_by(|a, b| a.plugin == b.plugin) {
            let plugin = order.key_of(records[0].plugin);
            let plugin = plugin.expect("the table was made with this load order");
            let mut bodies = match open(plugin) {
                Ok(file) => BodyReader::new(file),
                Err(error) => {
                    not_opened(plugin, error.kind(), records.len(), problems);
                    continue;
                }
            };
            let mut tell = |fault| {
                let plugin = plugin.clone();
                problems.push(FormProblem { plugin, fault });
            };
            let mut wrong = 0;
            for version in records {
                match one(&mut bodies, version) {
                    Ok(None) => {}
                    Ok(Some((name, value))) => {
                        self.0.insert(name, value);
                    }
                    Err(error) => {
                        wrong += 1;
                        if wrong <= MOST_TOLD {
                            let record = order.to_key(version.id);
                            tell(FormFault::Record {
                                kind: KIND,
                                record: record.expect("the table was made with this load order"),
                                in_part: false,
                                error,
                            });
                        }
                    }
                }
            }
            if wrong > MOST_TOLD {
                let records = wrong - MOST_TOLD;
                tell(FormFault::More { records });
            }
        }
    }

    /// The number of a setting whose name begins with an f.
    pub fn float(&self, name: &str) -> Option<f32> {
        match self.0.get(name)? {
            SettingValue::Float(number) => Some(*number),
            SettingValue::Int(_) => None,
        }
    }

    /// The number of a setting that is a whole one.
    pub fn int(&self, name: &str) -> Option<i32> {
        match self.0.get(name)? {
            SettingValue::Int(number) => Some(*number),
            SettingValue::Float(_) => None,
        }
    }
}

/// The file of a plugin does not open. When that was told of its forms already, its settings join them.
fn not_opened(
    plugin: &PluginKey,
    error: io::ErrorKind,
    settings: usize,
    problems: &mut Vec<FormProblem>,
) {
    for problem in problems.iter_mut().filter(|told| told.plugin == *plugin) {
        if let FormFault::NotOpened { records, .. } = &mut problem.fault {
            *records += settings;
            return;
        }
    }
    let records = settings;
    problems.push(FormProblem {
        plugin: plugin.clone(),
        fault: FormFault::NotOpened { error, records },
    });
}

/// What a record says, when a rule follows from its setting. One of any other setting costs no more than a look at its
/// name, whatever its value is.
fn one<R: Read + Seek>(
    bodies: &mut BodyReader<R>,
    version: &RecordVersion<RecordPlace>,
) -> Result<Option<(&'static str, SettingValue)>, FormError> {
    let record = bodies.record(version).map_err(FormError::Body)?;
    let subrecords = record.subrecords().map_err(FormError::Container)?;
    let bytes_of = |name| {
        let subrecord = subrecords.iter().find(|subrecord| subrecord.sig == name);
        subrecord.map(|subrecord| &*subrecord.data)
    };
    let name = bytes_of(NAME).unwrap_or_default();
    let name = name.split(|byte| *byte == 0).next().unwrap_or_default();
    let is_it = |setting: &Used| setting.name.as_bytes().eq_ignore_ascii_case(name);
    let Some(Used { name, can_be }) = used().find(is_it) else {
        return Ok(None);
    };
    let refused = |reason| FormError::Value {
        subrecord: VALUE,
        reason,
    };
    let value = bytes_of(VALUE).and_then(|bytes| SettingValue::read(name, bytes));
    let value = value.ok_or_else(|| refused(format!("is no number for the setting {name}")))?;
    if !can_be(value) {
        return Err(refused(format!(
            "has {value} for the setting {name}, and no rule can use that"
        )));
    }
    Ok(Some((name, value)))
}

#[cfg(test)]
mod tests;
