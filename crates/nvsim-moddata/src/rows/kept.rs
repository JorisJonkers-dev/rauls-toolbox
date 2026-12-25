// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of the data of mods.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::stores::kept::KEPT;
use crate::{About, ModData};

/// What there is of every mod, for a page that lists it. There is one row, and it holds no value of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptRow {
    /// The mods in the order of their ids.
    pub mods: Vec<About>,
}

impl Projection for KeptRow {
    type Value = ModData;
    type Row = Self;
    const STORE: StoreKey<ModData> = KEPT;

    fn row(_: FormId, kept: &ModData, forms: Forms<'_>) -> Self {
        let mods = kept.about(forms).collect();
        Self { mods }
    }
}
