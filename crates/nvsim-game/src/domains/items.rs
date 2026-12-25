// SPDX-License-Identifier: GPL-3.0-only

//! What containers and people hold.

pub use nvsim_items::{ItemCommand as Command, ItemEvent as Event};

use nvsim_items::{CellOf, ItemsSection};

use crate::Parts;
use crate::parts::Kept;

/// No container is filled again until `nvsim-world` can say in which cell a reference stands.
const CELL_OF: CellOf = |_, _| None;

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_items::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_items::stores::register);
    parts.systems.extend(nvsim_items::systems(CELL_OF));
    parts.sections.push(Kept {
        // It takes references out of the world that somebody has taken, so the world has to be there first.
        comes_last: true,
        ..Kept::of::<ItemsSection>()
    });
}
