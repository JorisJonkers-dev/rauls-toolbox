// SPDX-License-Identifier: GPL-3.0-only

//! Layout text for the tests of this crate.

use crate::schema::Schema;

pub(crate) const ORIGIN: &str =
    r#""origin": [{"source": "synthetic", "basis": "xedit", "confidence": "documented"}]"#;

/// A subrecord definition as the data files write it.
pub(crate) fn sub(ty: &str) -> String {
    format!(r#"{{"name": "Made up", "type": {ty}, "confidence": "documented", {ORIGIN}}}"#)
}

/// A whole layout file with one record type and the given subrecords as `(signature, type)`.
pub(crate) fn file(record: &str, subs: &[(&str, &str)]) -> String {
    let subs: Vec<String> = subs
        .iter()
        .map(|(sig, ty)| format!("{sig:?}: {}", sub(ty)))
        .collect();
    format!(
        r#"{{"format": "nvdata.records/1", "record": "{record}", "name": "Made up", "subrecords": {{{}}}}}"#,
        subs.join(", ")
    )
}

/// A schema of one record type, validated.
pub(crate) fn schema(record: &str, subs: &[(&str, &str)]) -> Schema {
    let mut schema = Schema::new();
    schema
        .merge_str(&file(record, subs), "fixture")
        .expect("a valid file");
    schema.validate().expect("valid");
    schema
}
