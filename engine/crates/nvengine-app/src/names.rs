// SPDX-License-Identifier: GPL-3.0-only

//! What things and people are called.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use nvdata_resolve::FormId;
use nvengine_loop::{Described, GameWorld, PluginFiles, Records};
use nvsim_world::forms::reference::find;

use crate::Play;

/// The names of the game that runs, by the object and by the reference. The simulation has no names, because nothing in it
/// depends on one, so whoever starts the game gives them. What is not in it has none, and the menus say so in their words.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct Names(pub BTreeMap<FormId, String>);

/// What the plugins of the game that runs say about its things for the player. Nothing for a made-up world, which has only
/// [`Names`].
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct Said {
    /// All of it, by the object.
    pub records: Option<Arc<Records>>,
    /// The number of each for which the name in the editor counts.
    by_id: BTreeMap<Box<str>, FormId>,
}

impl Said {
    /// What the plugins say about what the editor calls so, and its number.
    #[must_use]
    pub fn called(&self, id: &str) -> Option<(FormId, &Described)> {
        let object = *self.by_id.get(id)?;
        Some((object, self.records.as_ref()?.get(&object)?))
    }
}

/// Takes what the plugins say as soon as a game has started, and with it the names that whoever starts the game did not give.
pub fn learn(
    play: Option<Res<'_, Play>>,
    mut said: ResMut<'_, Said>,
    mut names: ResMut<'_, Names>,
) {
    if said.records.is_some() {
        return;
    }
    let plugins = play.and_then(|play| play.into_inner().plugins.as_ref());
    let Some(records) = plugins.and_then(PluginFiles::said) else {
        return;
    };
    let new = records.iter().filter(|(_, says)| !says.name.is_empty());
    for (object, says) in new {
        let name = names.0.entry(*object);
        name.or_insert_with(|| says.name.to_string());
    }
    let ids = records
        .iter()
        .filter_map(|(object, says)| Some((says.id.clone()?, *object)));
    said.by_id = ids.collect();
    said.records = Some(records);
}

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
