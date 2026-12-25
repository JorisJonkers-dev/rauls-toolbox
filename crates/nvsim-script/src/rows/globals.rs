// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a global.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::stores::globals::GLOBALS;

/// The number of a global, for whoever shows or follows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalRow(pub f32);

impl Projection for GlobalRow {
    type Value = f32;
    type Row = Self;
    const STORE: StoreKey<f32> = GLOBALS;

    fn row(_: FormId, number: &f32, _: Forms<'_>) -> Self {
        Self(*number)
    }
}
