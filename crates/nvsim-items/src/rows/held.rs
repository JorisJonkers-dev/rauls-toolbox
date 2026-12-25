// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a container or a person.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::stores::held::HELD;
use crate::{Contents, Thing};

/// What one holds, for whoever shows it. There is no row for one that nobody has looked into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldRow {
    /// Every stack and how many are in it, in the order of the base forms and then of the details.
    pub stacks: Vec<(Thing, u32)>,
}

impl Projection for HeldRow {
    type Value = Contents;
    type Row = Self;
    const STORE: StoreKey<Contents> = HELD;

    fn row(_: FormId, contents: &Contents, _: Forms<'_>) -> Self {
        let stacks = contents.stacks().map(|(thing, count)| (*thing, count));
        Self {
            stacks: stacks.collect(),
        }
    }
}
