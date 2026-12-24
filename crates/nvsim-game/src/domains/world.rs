// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins place in the world.

pub use nvsim_world::{WorldCommand as Command, WorldEvent as Event};

use nvsim_world::WorldSection;

use crate::Parts;
use crate::parts::Kept;

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_world::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_world::stores::register);
    parts.sections.push(Kept::of::<WorldSection>());
}
