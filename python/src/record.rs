// SPDX-License-Identifier: GPL-3.0-only

//! One record as a plugin has it, and the walk over many.

use std::fmt;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use nvdata_esm::container::{Record as Body, signature_text};
use nvdata_records::Value;
use nvdata_records::decode::{DecodedSub, SubStatus, decode_record};
use nvdata_records::table::BodyError;
use nvdata_resolve::{PluginSlot, RawFormId};

use crate::failure::{Failure, guarded};
use crate::loaded::{Loaded, Opened, Version};

/// One field of a record: what the format calls a subrecord.
#[derive(Debug)]
pub struct Field {
    /// The four letters.
    pub kind: String,
    /// The name that the layout gives.
    pub name: Option<String>,
    /// The value; nothing when the layout is not known or the bytes do not fit it.
    pub value: Option<Value>,
    /// The bytes in the file.
    pub data: Vec<u8>,
    /// Why there is no value, or what is odd about it.
    pub problem: Option<String>,
}

impl Field {
    fn new(decoded: DecodedSub, data: Vec<u8>) -> Self {
        let problem = match decoded.status {
            SubStatus::Ok => None,
            SubStatus::Unknown => Some("the layout of this field is not known".to_owned()),
            SubStatus::Trailing => Some(format!(
                "not understood at the end: {} of {} bytes",
                decoded.trailing.len(),
                data.len()
            )),
            SubStatus::Error => decoded.error.map(|error| error.to_string()),
        };
        Self {
            kind: signature_text(&decoded.sig),
            name: decoded.name,
            value: decoded.value,
            data,
            problem,
        }
    }
}

/// One record as one plugin has it. It holds its own bytes, so it stays when the file is gone.
#[derive(Debug)]
pub struct Record {
    from: Arc<Loaded>,
    version: Version,
    body: Body<'static>,
    /// Split and read when somebody asks for them.
    fields: OnceLock<Result<Vec<Field>, String>>,
}

impl Record {
    /// The record type, such as `WEAP`.
    #[must_use]
    pub fn kind(&self) -> String {
        self.version.kind.to_string()
    }

    /// The form id as text.
    #[must_use]
    pub fn form_id(&self) -> String {
        self.from.text_of(self.version.id)
    }

    /// The plugin that has this version.
    #[must_use]
    pub fn plugin(&self) -> &str {
        self.from.plugin(self.version.plugin)
    }

    /// The file that it was read from.
    fn path(&self) -> &Path {
        path_of(&self.from, self.version.plugin)
    }

    /// Whether this version is marked deleted.
    #[must_use]
    pub const fn deleted(&self) -> bool {
        self.version.deleted
    }

    /// The flags in the header of the record.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.body.header.flags
    }

    /// The names of the flags that are set and have one in the layouts.
    #[must_use]
    pub fn flag_names(&self) -> Vec<&str> {
        let layout = self.from.layouts.records.get(&self.body.header.sig);
        layout.map_or_else(Vec::new, |layout| layout.header_flag_names(self.flags()))
    }

    /// The fields in the order of the file.
    ///
    /// # Errors
    /// [`Failure::Damaged`] when the record does not split into fields.
    pub fn fields(&self) -> Result<&[Field], Failure> {
        let read = || {
            self.fields.get_or_init(|| {
                let split = self.body.subrecords().map_err(|error| error.to_string())?;
                let decoded = decode_record(self.from.layouts, &self.body, None);
                let both = decoded.subs.into_iter().zip(split);
                Ok(both
                    .map(|(decoded, raw)| Field::new(decoded, raw.data))
                    .collect())
            })
        };
        guarded(Some(self.path()), || match read() {
            Ok(fields) => Ok(fields.as_slice()),
            Err(reason) => Err(damaged(&self.from, &self.version, reason)),
        })
    }

    /// The text of the first field of this type, such as the editor id in `EDID`.
    ///
    /// # Errors
    /// As [`Record::fields`].
    pub fn text(&self, kind: &str) -> Result<Option<&str>, Failure> {
        let field = self.fields()?.iter().find(|field| field.kind == kind);
        Ok(match field.and_then(|field| field.value.as_ref()) {
            Some(Value::Text(text)) => Some(text),
            _ => None,
        })
    }

    /// An id in a field as text: nothing for 0, which names no record. An id that counts to a master that the plugin
    /// does not have is its eight digits alone.
    #[must_use]
    pub fn text_of(&self, raw: RawFormId) -> Option<String> {
        if raw.as_u32() == 0 {
            return None;
        }
        let masters = self.from.masters_of(self.version.plugin);
        let id = masters.and_then(|masters| masters.resolve(raw).ok());
        Some(id.map_or_else(
            || format!("{:08X}", raw.as_u32()),
            |id| self.from.text_of(id),
        ))
    }
}

fn path_of(from: &Loaded, slot: PluginSlot) -> &Path {
    from.file(slot).map_or(Path::new(""), |file| &file.path)
}

/// A damaged record in a plugin whose structure is whole.
fn damaged(from: &Loaded, version: &Version, reason: impl fmt::Display) -> Failure {
    let (kind, id) = (version.kind, from.text_of(version.id));
    Failure::damaged(
        path_of(from, version.plugin),
        format!("{kind} {id}: {reason}"),
    )
}

/// Reads one record after the other. A file is open only while its records are read.
#[derive(Debug)]
pub struct Walk {
    from: Arc<Loaded>,
    left: std::vec::IntoIter<Version>,
    open: Option<(PluginSlot, Opened)>,
}

impl Walk {
    pub(crate) fn new(from: Arc<Loaded>, versions: Vec<Version>) -> Self {
        Self {
            from,
            left: versions.into_iter(),
            open: None,
        }
    }

    fn read(&mut self, version: Version) -> Result<Record, Failure> {
        let slot = version.plugin;
        let (file, mut reader) = match self.open.take() {
            Some((open, opened)) if open == slot => opened,
            _ => self.from.reader(slot)?,
        };
        let body = reader.record(&version);
        self.from.file(slot)?.unchanged(&file)?;
        let body = body.map_err(|error| match error {
            BodyError::Read(kind) => Failure::system(path_of(&self.from, slot), kind),
            other => damaged(&self.from, &version, other),
        })?;
        let next = self.left.as_slice().first();
        if next.is_some_and(|next| next.plugin == slot) {
            self.open = Some((slot, (file, reader)));
        }
        Ok(Record {
            from: Arc::clone(&self.from),
            version,
            body,
            fields: OnceLock::new(),
        })
    }
}

impl Iterator for Walk {
    type Item = Result<Record, Failure>;

    fn next(&mut self) -> Option<Self::Item> {
        let version = self.left.next()?;
        let from = Arc::clone(&self.from);
        let path = path_of(&from, version.plugin);
        Some(guarded(Some(path), || self.read(version)))
    }
}
