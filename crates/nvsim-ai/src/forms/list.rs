// SPDX-License-Identifier: GPL-3.0-only

//! A list of records, by which a condition names several of them at once.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

const ENTRY: [u8; 4] = *b"LNAM";

/// The records of a list (`FLST`), in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List(Vec<FormId>);

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<List>();
}

impl Form for List {
    const KIND: FormKind = FormKind::new(*b"FLST");

    /// An entry that names nothing, or something of a plugin that is not there, is left out.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut all = Vec::new();
        for entry in record.subrecords().iter().filter(|sub| sub.sig == ENTRY) {
            let value = record.decode(entry)?;
            all.extend(record.form_id(ENTRY, &value).ok().flatten());
        }
        Ok(Self(all))
    }
}

/// Whether a condition that names `named` means the record `one`: it is that record, or a list that has it.
#[must_use]
pub fn means(forms: Forms<'_>, named: FormId, one: FormId) -> bool {
    let list = forms.get::<List>(named);
    named == one || list.is_some_and(|list| list.0.contains(&one))
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::id;

    use super::*;
    use crate::made::cells::{plugins, table};

    #[test]
    fn a_list_means_what_is_in_it_and_a_record_means_itself() {
        let entry = |spec: RecordSpec, number: u32| spec.sub(b"LNAM", &number.to_le_bytes());
        let list = RecordSpec::new(b"FLST", 0x20).sub(b"EDID", b"Made\0");
        let list = [0x30, 0, 0x31].into_iter().fold(list, entry);
        let table = table(&plugins(Vec::new(), &[list]), register);
        let means = |named, one| means(Forms::new(&table), id(0, named), id(0, one));
        assert!(means(0x20, 0x30) && means(0x20, 0x31) && means(0x30, 0x30));
        assert!(!means(0x20, 0x32) && !means(0x30, 0x31) && !means(0x31, 0x20));
    }
}
