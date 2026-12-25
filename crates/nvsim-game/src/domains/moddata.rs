// SPDX-License-Identifier: GPL-3.0-only

//! What code mods keep.

pub use nvsim_moddata::{ModDataCommand as Command, ModDataEvent as Event};

use crate::Parts;
use crate::parts::Kept;

/// Hands the parts of this domain over. The build calls it.
///
/// Its section is not one of [`Kept::of`]: a damaged part of it costs one mod its data and not all of them, and what
/// sleeps is in the store.
pub fn register(parts: &mut Parts) {
    parts.stores.push(nvsim_moddata::stores::register);
    parts.sections.push(Kept {
        id: nvsim_moddata::SECTION,
        version: nvsim_moddata::SECTION_VERSION,
        can_start_empty: true,
        save: nvsim_moddata::save,
        load: |file, stores, keys, met| {
            nvsim_moddata::load(file, stores, keys, &mut met.named, &mut met.asleep)
        },
        comes_last: false,
        on_load: None,
    });
}
