// SPDX-License-Identifier: GPL-3.0-only

//! What things and people are called.

use std::collections::BTreeMap;

use bevy::ecs::resource::Resource;
use nvdata_resolve::FormId;
use nvengine_loop::GameWorld;
use nvsim_world::forms::reference::find;

/// The names of the game that runs, by the object and by the reference. The simulation has no names, because nothing in it
/// depends on one, so whoever starts the game gives them. What is not in it has none, and the menus say so in their words.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct Names(pub BTreeMap<FormId, String>);

impl Names {
    /// What this object is called, or nothing.
    #[must_use]
    pub fn of(&self, object: FormId) -> &str {
        self.0.get(&object).map_or("", String::as_str)
    }

    /// What this reference is called: by its own name, or by that of its object.
    #[must_use]
    pub fn of_reference(&self, world: &GameWorld, reference: FormId) -> &str {
        let form = find(world.stores().forms(), reference);
        let object = form.map_or("", |form| self.of(form.base));
        Some(self.of(reference))
            .filter(|own| !own.is_empty())
            .unwrap_or(object)
    }
}
