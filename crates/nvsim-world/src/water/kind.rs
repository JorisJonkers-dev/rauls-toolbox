// SPDX-License-Identifier: GPL-3.0-only

//! A kind of water.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormRecord, Forms};

use super::plain;

/// That a plugin has this kind of water. What it does to a body that is in it comes with the rule that asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterKindForm;

impl Form for WaterKindForm {
    const KIND: FormKind = FormKind::new(*b"WATR");

    fn from_record(_: &FormRecord<'_>) -> Result<Self, FormError> {
        Ok(Self)
    }
}

/// The first of these kinds that a plugin has, and the plain one when none is there: claim C7.
pub(super) fn first_there(
    forms: Forms<'_>,
    named: impl IntoIterator<Item = Option<FormId>>,
) -> Option<FormId> {
    let mut named = named.into_iter().flatten().chain(plain());
    named.find(|kind| forms.get::<WaterKindForm>(*kind).is_some())
}
