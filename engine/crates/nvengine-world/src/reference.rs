// SPDX-License-Identifier: GPL-3.0-only

//! The entity of a placed reference.

use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_mirror::{Mirror, MirrorId, MirrorIndices, MirrorWriter, Writes};
use nvsim_world::rows::reference::ReferenceRow;

use crate::axes::to_bevy;

/// A placed reference of the simulation. Its `Transform` is where it stands in this frame.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
// state: mirror
pub struct PlacedReference {
    /// Which one.
    pub id: FormId,
    /// Its base object: what kind of thing it is.
    pub base: FormId,
}

/// Shows placed references.
#[derive(Debug)]
pub struct ReferenceMirror;

impl Writes<PlacedReference> for ReferenceMirror {}
impl Writes<Transform> for ReferenceMirror {}

impl Mirror for ReferenceMirror {
    type Rows = ReferenceRow;
    const ID: MirrorId = MirrorId("world.reference");

    fn spawn(
        id: FormId,
        row: &ReferenceRow,
        _: &MirrorIndices,
        out: &mut MirrorWriter<'_, Self>,
    ) -> Entity {
        let entity = out.spawn();
        out.insert(entity, PlacedReference { id, base: row.base });
        entity
    }

    /// Nothing changes at the tick itself: the base object of a reference never changes, and where
    /// it stands is worked out for each frame.
    fn update(
        _: Entity,
        _: &ReferenceRow,
        _: &ReferenceRow,
        _: &MirrorIndices,
        _: &mut MirrorWriter<'_, Self>,
    ) {
    }

    fn between(
        entity: Entity,
        previous: &ReferenceRow,
        current: &ReferenceRow,
        fraction: f32,
        out: &mut MirrorWriter<'_, Self>,
    ) {
        let [from, to] = [previous, current].map(|row| to_bevy(row.position.xyz()));
        out.insert(entity, Transform::from_translation(from.lerp(to, fraction)));
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::{App, Update};
    use bevy::ecs::schedule::IntoScheduleConfigs;
    use bevy::ecs::system::{Local, ResMut};
    use bevy::math::Vec3;
    use nvengine_loop::{Deltas, Frame, LoopPlugins, Stage};
    use nvengine_mirror::MirrorPlugins;
    use nvsim_core::{EventSeq, ProjectionDelta, Tick};
    use nvsim_world::Position;

    use super::*;
    use crate::WorldPlugins;

    fn id(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    fn row(x: f32) -> (FormId, ReferenceRow) {
        let position = Position::new([x, 0.0, 0.0]).unwrap();
        (
            id(0x10),
            ReferenceRow {
                base: id(7),
                model: None,
                position,
                space: None,
            },
        )
    }

    /// What the simulation gives in three frames: the reference is there, it moves by two metres to
    /// the right, and it stands still.
    fn frames(
        mut number: Local<'_, usize>,
        mut deltas: ResMut<'_, Deltas<ReferenceRow>>,
        mut frame: ResMut<'_, Frame>,
    ) {
        let (added, changed) = match *number {
            0 => (vec![row(70.0)], Vec::new()),
            1 => (Vec::new(), vec![row(210.0)]),
            _ => (Vec::new(), Vec::new()),
        };
        deltas.ticks = vec![ProjectionDelta {
            tick: Tick(0),
            events: EventSeq(0),
            full: false,
            added,
            changed,
            removed: Vec::new(),
        }];
        frame.fraction = 0.25;
        *number += 1;
    }

    #[test]
    fn a_reference_stands_between_its_last_two_positions() {
        let mut app = App::new();
        app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins))
            .add_systems(Update, frames.after(Stage::Step).before(Stage::Mirror));
        for x in [1.0, 1.5, 3.0] {
            app.update();
            let index = app.world().resource::<MirrorIndices>();
            let entity = app.world().entity(index.entity(id(0x10)).unwrap());
            let shown = entity.get::<PlacedReference>().unwrap();
            let (id, base) = (id(0x10), id(7));
            assert_eq!(*shown, PlacedReference { id, base });
            let place = entity.get::<Transform>().unwrap();
            assert_eq!(*place, Transform::from_translation(Vec3::X * x));
        }
    }
}
