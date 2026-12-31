// SPDX-License-Identifier: GPL-3.0-only

//! Entities that follow the simulation.
//!
//! The simulation owns every value that a script, a save, another player or a test can observe. An
//! entity only shows it. A crate that shows one kind of row writes one [`Mirror`] for it and adds
//! its [`MirrorPlugin`]; everything else is done here, in [`Stage::Mirror`]: the rows of every tick
//! of the frame are applied, the oldest first, [`MirrorIndices`] knows the entity of every form, and
//! [`RowHistory`] keeps the last two rows of each.
//!
//! [`MirrorPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod history;
mod run;
#[cfg(test)]
mod tests;
mod writer;

use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use nvdata_resolve::FormId;
use nvengine_loop::{Followed, Stage, drop_beside, follow};
use nvsim_core::Projection;

pub use history::RowHistory;
use run::Mirrors;
pub use writer::{MirrorWriter, Writes};

/// The name of a [`Mirror`]. It is fixed in the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MirrorId(pub &'static str);

impl fmt::Display for MirrorId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The row that a mirror gets for one form.
pub type Row<M> = <<M as Mirror>::Rows as Projection>::Row;

/// How one kind of row becomes entities.
///
/// It exists so that the engine follows the simulation in one way. A mirror gets rows, the entities
/// of other forms and a [`MirrorWriter`], and never the simulation, so it cannot change it. It says
/// with [`Writes`] which components it writes, and the writer takes no other.
pub trait Mirror: Sized + Send + Sync + 'static {
    /// The kind of row.
    type Rows: Followed<Row: Clone + Send + Sync>;
    /// Its name.
    const ID: MirrorId;
    /// The mirrors whose entities have to be there before one of this mirror is added, and that
    /// lose theirs after it. One that is not in the app is ignored.
    const PARENTS: &'static [MirrorId] = &[];
    /// Whether its entities are those that [`MirrorIndices`] gives for their forms. A form has one entity there, that of
    /// the mirror which shows that the form exists.
    ///
    /// A mirror says no when it shows something else about forms that another mirror shows already: its entities stand
    /// beside those, and nobody finds them by their form. That is right when the rows are of another store and only some
    /// of the forms have one, such as the people among all references. When every form of the other mirror has the value,
    /// or the value says how the thing itself is drawn, the row of that mirror gets one more field instead.
    const IN_INDEX: bool = true;
    /// Whether a large game has so many of its entities that a frame would be long in which all of them go.
    ///
    /// When a game ends or another one begins, the entities of the old one go at once. Those of a mirror that says yes go in
    /// parts, and a query still finds some of them for a while, also when the next game runs already. So nobody looks for
    /// them with a query. [`MirrorIndices`] and [`RowHistory`] have nothing of the old game from that frame on.
    const IN_PARTS: bool = false;

    /// Makes the entity of a form that is new.
    fn spawn(
        id: FormId,
        row: &Row<Self>,
        index: &MirrorIndices,
        out: &mut MirrorWriter<'_, Self>,
    ) -> Entity;

    /// Changes the entity after a tick that changed the row.
    fn update(
        entity: Entity,
        old: &Row<Self>,
        new: &Row<Self>,
        index: &MirrorIndices,
        out: &mut MirrorWriter<'_, Self>,
    );

    /// Shows what lies between the last two ticks, once per frame after all of its ticks. `fraction`
    /// says how far the frame is from `previous` to `current`.
    ///
    /// It is called for a row as long as the two differ, and once more when they are equal again.
    fn between(
        entity: Entity,
        previous: &Row<Self>,
        current: &Row<Self>,
        fraction: f32,
        out: &mut MirrorWriter<'_, Self>,
    ) {
        let _ = (entity, previous, current, fraction, out);
    }

    /// Takes the entity of a form away that is gone.
    fn remove(entity: Entity, out: &mut MirrorWriter<'_, Self>) {
        out.despawn(entity);
    }
}

/// The entity of every form that is shown, for all mirrors together that are [in it](Mirror::IN_INDEX). A form has one
/// entity here.
#[derive(Resource, Debug, Default)]
// state: mirror
pub struct MirrorIndices {
    /// Those of each mirror by themselves, because all of one go at once when a game ends. There are only a few mirrors.
    entities: Vec<(MirrorId, HashMap<FormId, Entity>)>,
}

impl MirrorIndices {
    /// The entity that shows this form, when there is one.
    #[must_use]
    pub fn entity(&self, id: FormId) -> Option<Entity> {
        let mut all = self.entities.iter();
        all.find_map(|(_, entities)| entities.get(&id)).copied()
    }

    /// Adds the entity of a form.
    ///
    /// # Panics
    ///
    /// Panics when the form has one already: two mirrors cannot show one form.
    fn add(&mut self, id: FormId, entity: Entity, mirror: MirrorId) {
        let mut all = self.entities.iter();
        if let Some((other, _)) = all.find(|(_, entities)| entities.contains_key(&id)) {
            panic!("the form {id} has an entity of `{other}`, so `{mirror}` cannot show it too");
        }
        self.of(mirror).insert(id, entity);
    }

    fn remove(&mut self, id: FormId, mirror: MirrorId) {
        self.of(mirror).remove(&id);
    }

    /// Forgets every entity of this mirror. A large game has a million of them, so the frame does not look at one of them, and
    /// their memory is given back beside it.
    fn clear(&mut self, mirror: MirrorId) {
        let entities = self.of(mirror);
        // The next game is often the same one. A map that grows moves all it has, in one frame.
        let next = HashMap::with_capacity(entities.len());
        drop_beside(std::mem::replace(entities, next));
    }

    fn of(&mut self, mirror: MirrorId) -> &mut HashMap<FormId, Entity> {
        let at = self.entities.iter().position(|(of, _)| *of == mirror);
        let at = at.unwrap_or_else(|| {
            self.entities.push((mirror, HashMap::default()));
            self.entities.len() - 1
        });
        &mut self.entities[at].1
    }
}

/// Runs one [`Mirror`]. The crate of the mirror has it in its plugin group.
pub struct MirrorPlugin<M>(PhantomData<fn() -> M>);

impl<M> Default for MirrorPlugin<M> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<M> fmt::Debug for MirrorPlugin<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MirrorPlugin")
    }
}

impl<M: Mirror> Plugin for MirrorPlugin<M> {
    fn build(&self, app: &mut App) {
        follow::<M::Rows>(app);
        app.init_resource::<RowHistory<M>>()
            .init_resource::<Mirrors>();
        app.world_mut().resource_mut::<Mirrors>().add::<M>();
    }
}

/// Applies the rows, in [`Stage::Mirror`]. It takes the whole world, so whoever else has to do with the game in that stage says
/// whether they come before it or after.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ApplySystems;

/// Applies the rows of a frame through every mirror, in [`Stage::Mirror`].
#[derive(Debug, Clone, Copy, Default)]
pub struct ApplyPlugin;

impl Plugin for ApplyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MirrorIndices>()
            .init_resource::<Mirrors>()
            .configure_sets(Update, ApplySystems.in_set(Stage::Mirror))
            .add_systems(Update, run::apply.in_set(ApplySystems));
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct MirrorPlugins;

impl PluginGroup for MirrorPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(ApplyPlugin)
    }
}
