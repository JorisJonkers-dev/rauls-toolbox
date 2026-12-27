// SPDX-License-Identifier: GPL-3.0-only

//! Which look of the screen a worldspace names.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use crate::numbered::flags;

const IMAGE_SPACE: [u8; 4] = *b"INAM";
const PARENT: [u8; 4] = *b"WNAM";
const FROM_PARENT: [u8; 4] = *b"PNAM";
/// The bit of a worldspace that takes the image space of its parent: claim C23 of `specs/records/cell-world-land.md`.
const IMAGE_SPACE_OF_PARENT: u32 = 0x20;
/// How many worldspaces are asked, one the parent of the other. It is a bound of this project: with it two that are
/// parents of each other come to an end.
const MOST_PARENTS: usize = 8;

/// The image space of a worldspace.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WorldScreen {
    /// Its own one.
    pub own: Option<FormId>,
    /// The worldspace whose image space it takes, when it takes one from another.
    pub of: Option<FormId>,
}

impl WorldScreen {
    /// The image space that counts in this worldspace.
    #[must_use]
    pub fn image_space(forms: Forms<'_>, world: FormId) -> Option<FormId> {
        let up = std::iter::successors(forms.get::<Self>(world), |one| forms.get(one.of?));
        up.take(MOST_PARENTS).last()?.own
    }
}

impl Form for WorldScreen {
    const KIND: FormKind = FormKind::new(*b"WRLD");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let form = |name| -> Result<Option<FormId>, FormError> {
            let value: Option<Value> = record.value(name)?;
            Ok(value.and_then(|value| record.form_id(name, &value).ok().flatten()))
        };
        let takes = flags(record.value(FROM_PARENT)?.as_ref()) & IMAGE_SPACE_OF_PARENT != 0;
        Ok(Self {
            own: form(IMAGE_SPACE)?,
            of: form(PARENT)?.filter(|_| takes),
        })
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<WorldScreen>();
}
