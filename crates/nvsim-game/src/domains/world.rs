// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins place in the world, and which cells are near a player.

pub use nvsim_world::{WorldCommand as Command, WorldEvent as Event};

use nvsim_actors::stores::players::PLAYERS;
use nvsim_core::{Access, Change};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};
use nvsim_world::{Around, Attend, Body, WorldSection};

use crate::Parts;
use crate::parts::{Kept, Phase};

/// Where the players are, which `nvsim-world` does not know itself.
struct Players;

impl Around<crate::Event> for Players {
    fn access(&self, access: Access) -> Access {
        access.reads(PLAYERS).reads(POSITIONS).reads(SPACES)
    }

    fn players(&self, change: &Change<'_, crate::Event>) -> Vec<Body> {
        let (forms, spaces) = (change.forms(), change.read(SPACES));
        let positions = change.read(POSITIONS);
        let characters = change.read(PLAYERS).iter();
        let played = characters.filter(|(_, character)| character.player().is_some());
        let bodies = played.filter_map(|(id, _)| {
            let space = space_of(forms, spaces, id)?;
            let at = *positions.get(id)?;
            Some(Body { id, space, at })
        });
        bodies.collect()
    }
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_world::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_world::stores::register);
    parts.systems_from.push((Phase::Near, |given| {
        Some(Box::new(Attend::new(Players, given.forms)))
    }));
    parts.sections.push(Kept::of::<WorldSection>());
}
