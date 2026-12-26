// SPDX-License-Identifier: GPL-3.0-only

//! A person whom a plugin puts in the world.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

const BASE: [u8; 4] = *b"NAME";

/// What a plugin says about one person in the world (`ACHR`). Where they stand is in the reference that `nvsim-world` makes
/// from the same record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Placed {
    /// Who it is, which several in the world can share.
    pub(crate) base: FormId,
}

impl Form for Placed {
    const KIND: FormKind = FormKind::new(*b"ACHR");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let base = record.form_id(BASE, &record.need(BASE)?)?;
        let base = base.ok_or_else(|| FormError::Value {
            subrecord: BASE,
            reason: "names nobody".to_owned(),
        })?;
        Ok(Self { base })
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Placed>();
}
