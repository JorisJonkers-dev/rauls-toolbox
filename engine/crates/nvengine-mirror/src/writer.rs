// SPDX-License-Identifier: GPL-3.0-only

//! The hand with which a mirror writes.

use std::fmt;
use std::marker::PhantomData;

use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::world::World;

use crate::Mirror;

/// The mirror writes components of this type. Without it the [`MirrorWriter`] of the mirror does not
/// take them.
pub trait Writes<C: Component>: Mirror {}

/// Writes entities for one [`Mirror`], and only the components that the mirror [`Writes`]. An entity
/// that is gone, such as one that went with its parent, is left alone.
pub struct MirrorWriter<'w, M> {
    world: &'w mut World,
    mirror: PhantomData<fn() -> M>,
}

impl<M> fmt::Debug for MirrorWriter<'_, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MirrorWriter")
    }
}

impl<'w, M: Mirror> MirrorWriter<'w, M> {
    pub(crate) const fn new(world: &'w mut World) -> Self {
        Self {
            world,
            mirror: PhantomData,
        }
    }

    /// An entity with nothing on it yet.
    #[must_use]
    pub fn spawn(&mut self) -> Entity {
        self.world.spawn_empty().id()
    }

    /// Puts the component on the entity, in the place of the one it has.
    pub fn insert<C: Component>(&mut self, entity: Entity, component: C)
    where
        M: Writes<C>,
    {
        if let Ok(mut entity) = self.world.get_entity_mut(entity) {
            entity.insert(component);
        }
    }

    /// Takes the component off the entity.
    pub fn remove<C: Component>(&mut self, entity: Entity)
    where
        M: Writes<C>,
    {
        if let Ok(mut entity) = self.world.get_entity_mut(entity) {
            entity.remove::<C>();
        }
    }

    /// Takes the entity away.
    pub fn despawn(&mut self, entity: Entity) {
        // It is gone already when its parent took it along.
        let _ = self.world.try_despawn(entity);
    }
}
