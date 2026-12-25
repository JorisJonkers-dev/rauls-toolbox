// SPDX-License-Identifier: GPL-3.0-only

//! The form that 32 bits of a record name, where the layout does not say that they are a form id.

use nvdata_records::Schema;
use nvdata_records::decode::decode_type;
use nvdata_records::schema::{Prim, TypeDef};
use nvdata_resolve::FormId;
use nvsim_core::{FormError, FormRecord};

/// The form with these bytes as its id in the file of `record`, which stand in the subrecord `name`. Nothing for 0.
///
/// # Errors
///
/// Returns [`FormError::Reference`] when it is a form of a plugin that is not there.
pub fn form(
    record: &FormRecord<'_>,
    name: [u8; 4],
    bytes: [u8; 4],
) -> Result<Option<FormId>, FormError> {
    let form_id = TypeDef::Prim(Prim::FormId);
    let read = decode_type(&Schema::new(), &form_id, &bytes, None);
    let (value, _) = read.map_err(|error| FormError::Decode {
        subrecord: name,
        error,
    })?;
    record.form_id(name, &value)
}
