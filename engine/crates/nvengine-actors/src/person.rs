// SPDX-License-Identifier: GPL-3.0-only

//! The entity of a person.

use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_mirror::{Mirror, MirrorId, MirrorIndices, MirrorWriter, Writes};
use nvengine_world::axes::to_bevy;
use nvsim_actors::rows::person::PersonRow;
use nvsim_core::PeerId;

use crate::eyes::{between, leaps};
use crate::view::View;

/// A person of the simulation, by the reference that is their body. That reference has an entity of its own, which
/// `nvengine-world` makes.
///
/// The `Transform` is where the middle of the feet is in this frame, and how the body is turned.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
// state: mirror
pub struct Person(pub FormId);

/// The number of the player who plays a [`Person`], or nobody.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
// state: mirror
pub struct PlayedBy(pub Option<PeerId>);

/// How far up a [`Person`] looks in this frame, in radians. Down is below zero.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: mirror
pub struct LooksUp(pub f32);

/// Shows every person in the world, from their row alone.
#[derive(Debug)]
pub struct PersonMirror;

impl Writes<Person> for PersonMirror {}
impl Writes<PlayedBy> for PersonMirror {}
impl Writes<LooksUp> for PersonMirror {}
impl Writes<Transform> for PersonMirror {}

impl Mirror for PersonMirror {
    type Rows = PersonRow;
    const ID: MirrorId = MirrorId("actors.person");
    /// The index has the entity of the reference.
    const IN_INDEX: bool = false;

    fn spawn(
        id: FormId,
        row: &PersonRow,
        _: &MirrorIndices,
        out: &mut MirrorWriter<'_, Self>,
    ) -> Entity {
        let entity = out.spawn();
        out.insert(entity, Person(id));
        out.insert(entity, PlayedBy(row.player));
        entity
    }

    fn update(
        entity: Entity,
        old: &PersonRow,
        new: &PersonRow,
        _: &MirrorIndices,
        out: &mut MirrorWriter<'_, Self>,
    ) {
        if old.player != new.player {
            out.insert(entity, PlayedBy(new.player));
        }
    }

    /// Somebody who was put elsewhere stands there at once, and looks where they look there.
    fn between(
        entity: Entity,
        previous: &PersonRow,
        current: &PersonRow,
        fraction: f32,
        out: &mut MirrorWriter<'_, Self>,
    ) {
        let part = if leaps(previous, current) {
            1.0
        } else {
            fraction
        };
        let view = View::between(previous.look, current.look, part);
        let feet = to_bevy(between(previous, current, fraction).into());
        let body = Transform::from_translation(feet).with_rotation(view.level().rotation());
        out.insert(entity, body);
        out.insert(entity, LooksUp(view.up_radians()));
    }
}
