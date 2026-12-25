// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of the things that lie in the world.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::stores::lying::{LYING, Lying};

/// What a reference stands for besides one plain thing. The row of `nvsim-world` says where it is and what its base form
/// is. There is no row here for one plain thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LyingRow(pub Lying);

impl Projection for LyingRow {
    type Value = Lying;
    type Row = Self;
    const STORE: StoreKey<Lying> = LYING;

    fn row(_: FormId, lying: &Lying, _: Forms<'_>) -> Self {
        Self(*lying)
    }
}
