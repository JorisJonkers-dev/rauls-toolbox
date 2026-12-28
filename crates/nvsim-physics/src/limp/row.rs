// SPDX-License-Identifier: GPL-3.0-only

//! [`FallenRow`]: what the picture gets of a limp body.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use super::fallen::{Fallen, Part};
use crate::stores::fallen::FALLEN;

/// Where every part of a limp body is after a tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FallenRow {
    /// See [`Fallen::origin`].
    pub origin: [f32; 3],
    /// In the order of [`Limbs::parts`](super::Limbs::parts). There are none before the first tick of a fall, and never any for a
    /// body whose skeleton has no bodies.
    pub parts: Arc<[Part]>,
    /// Whether it lies still.
    pub rests: bool,
}

impl Projection for FallenRow {
    type Value = Fallen;
    type Row = Self;
    const STORE: StoreKey<Fallen> = FALLEN;

    fn row(_: FormId, fallen: &Fallen, _: Forms<'_>) -> Self {
        Self {
            origin: fallen.origin,
            parts: fallen.parts.as_slice().into(),
            rests: fallen.rests,
        }
    }
}
