// SPDX-License-Identifier: GPL-3.0-only

//! What a cell says of its water.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormRecord};

use super::{Height, flags, named, picture};
use crate::forms::cell::CellForm;

const MARKS: [u8; 4] = *b"DATA";
const HEIGHT: [u8; 4] = *b"XCLW";
const KIND: [u8; 4] = *b"XCWT";
const NOISE: [u8; 4] = *b"XNAM";

/// The bit of `DATA` of a cell that has water: claim C1.
const HAS_WATER: u64 = 0x02;
/// The bit of one whose water is not seen from afar: claim C10.
const NO_FAR_WATER: u64 = 0x08;

/// What a plugin says of the water of a cell. What its worldspace says for it is not in here.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CellWaterForm {
    /// Whether it has water at all: claim C1. Of one without water nothing else is kept.
    pub is_marked: bool,
    /// Whether its water is seen only from near by: claim C10.
    pub has_no_far: bool,
    /// How high it stands: claims C2 to C5.
    pub height: Height,
    /// Its kind. It is not checked that there is one.
    pub kind: Option<FormId>,
    /// The file with the picture of its waves.
    pub noise: Option<Arc<str>>,
    /// The worldspace that says what the cell does not say. A room has none.
    pub world: Option<FormId>,
}

impl Form for CellWaterForm {
    const KIND: FormKind = FormKind::new(*b"CELL");

    /// A cell that is not in the world has no water either, so the report of the start says that all of it is left out.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        CellForm::from_record(record)?;
        let marks = flags(record, MARKS)?;
        if marks & HAS_WATER == 0 {
            return Ok(Self::default());
        }
        Ok(Self {
            is_marked: true,
            has_no_far: marks & NO_FAR_WATER != 0,
            height: Height::read(record, HEIGHT)?,
            kind: named(record, KIND)?,
            noise: picture(record, NOISE)?,
            world: record.world(),
        })
    }
}
