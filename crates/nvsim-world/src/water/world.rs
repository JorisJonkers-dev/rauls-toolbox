// SPDX-License-Identifier: GPL-3.0-only

//! What a worldspace says of the water in its cells and of the water far away.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormRecord, Forms};

use super::{Height, flags, named, picture};
use crate::forms::worldspace::WorldspaceForm;

const PARENT: [u8; 4] = *b"WNAM";
const TAKEN: [u8; 4] = *b"PNAM";
const MARKS: [u8; 4] = *b"DATA";
const KIND: [u8; 4] = *b"NAM2";
const FAR_KIND: [u8; 4] = *b"NAM3";
const FAR_HEIGHT: [u8; 4] = *b"NAM4";
const NOISE: [u8; 4] = *b"XNAM";

/// The bit of `PNAM` for the water: claim C6.
const TAKES_WATER: u64 = 0x08;
/// The bit of `DATA` of a worldspace that has no water far away: claim C10.
const NO_FAR_WATER: u64 = 0x10;

/// What a plugin says of the water of a worldspace, besides the usual height, which is in [`WorldspaceForm`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorldWaterForm {
    /// The worldspace whose water it has, when it takes that of its parent.
    pub of_parent: Option<FormId>,
    /// The kind of the water in a cell that names none. It is not checked that there is one.
    pub kind: Option<FormId>,
    /// The kind of the water far away.
    pub far_kind: Option<FormId>,
    /// How high the water far away stands.
    pub far_height: Height,
    /// Whether there is no water far away.
    pub has_no_far: bool,
    /// The file with the picture of the waves.
    pub noise: Option<Arc<str>>,
}

impl Form for WorldWaterForm {
    const KIND: FormKind = FormKind::new(*b"WRLD");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let takes_water = flags(record, TAKEN)? & TAKES_WATER != 0;
        Ok(Self {
            of_parent: named(record, PARENT)?.filter(|_| takes_water),
            kind: named(record, KIND)?,
            far_kind: named(record, FAR_KIND)?,
            far_height: Height::read(record, FAR_HEIGHT)?,
            has_no_far: flags(record, MARKS)? & NO_FAR_WATER != 0,
            noise: picture(record, NOISE)?,
        })
    }
}

/// The worldspace that says what the water in this one is: itself, or the one above it from which it takes that, and so on
/// upwards. Nothing when one of them is not there or is above itself.
pub(super) fn source(forms: Forms<'_>, world: FormId) -> Option<&WorldWaterForm> {
    let above = |form: &WorldWaterForm| form.of_parent;
    climb(world, |id| forms.get::<WorldWaterForm>(id), above)
}

/// How high the water stands in a cell of this worldspace that says no height: claims C24 and C26 of
/// `specs/records/cell-world-land.md`.
pub(super) fn usual_height(forms: Forms<'_>, world: FormId) -> Option<f32> {
    let above = |form: &WorldspaceForm| form.parent.filter(|_| form.heights_of_parent);
    let form = climb(world, |id| forms.get::<WorldspaceForm>(id), above)?;
    match Height::of(form.water_height) {
        Height::At(height) => Some(height),
        Height::NotSaid | Height::Nowhere => None,
    }
}

/// Goes up from one worldspace to the first that takes nothing from the one above it.
fn climb<'a, F: 'a>(
    world: FormId,
    form: impl Fn(FormId) -> Option<&'a F>,
    above: impl Fn(&F) -> Option<FormId>,
) -> Option<&'a F> {
    let mut passed = vec![world];
    let mut found = form(world)?;
    while let Some(id) = above(found) {
        if passed.contains(&id) {
            return None;
        }
        passed.push(id);
        found = form(id)?;
    }
    Some(found)
}
