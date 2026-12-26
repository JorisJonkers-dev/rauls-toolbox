// SPDX-License-Identifier: GPL-3.0-only

//! The light of the rooms and the lamps.

pub use nvsim_light::{LightCommand as Command, LightEvent as Event};

use nvsim_light::{LightSection, NearLight};

use crate::Parts;
use crate::parts::{Kept, Phase};

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_light::functions::register(&mut parts.functions);
    nvsim_light::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_light::stores::register);
    // It shows what everything before it has moved, switched or set in this tick.
    parts.systems_from.push((Phase::End, |given| {
        Some(Box::new(NearLight::new(given.forms)))
    }));
    parts.sections.push(Kept {
        // A load works out which lamps are near a player, so everything has to be in its place first.
        comes_last: true,
        ..Kept::of::<LightSection>()
    });
}
