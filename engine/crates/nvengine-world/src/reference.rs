// SPDX-License-Identifier: GPL-3.0-only

//! The entity of a placed reference.

use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::math::Vec3;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_mirror::{Mirror, MirrorId, MirrorIndices, MirrorWriter, Writes};
use nvsim_world::rows::reference::ReferenceRow;

use crate::axes::{to_bevy, turn_to_bevy};

/// A placed reference of the simulation. [`Stands`] says where it is in this frame.
///
/// Nobody looks for them with a query: for some frames after a game has ended it still finds those of that game.
/// [`MirrorIndices`] has the entity of a reference and [`RowHistory`](nvengine_mirror::RowHistory) its row, both only of the game
/// that runs.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
// state: mirror
pub struct PlacedReference {
    /// Which one.
    pub id: FormId,
    /// Its base object: what kind of thing it is.
    pub base: FormId,
}

/// Where a placed reference stands in this frame, how it is turned and how large it is.
///
/// It is not the bare `Transform`, because Bevy looks through all of those in every frame to find what moved. A game has
/// several hundred thousand references and shows a few thousand of them, and nearly all never move.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: mirror
pub struct Stands(pub Transform);

/// Shows placed references.
#[derive(Debug)]
pub struct ReferenceMirror;

impl Writes<PlacedReference> for ReferenceMirror {}
impl Writes<Stands> for ReferenceMirror {}

impl Mirror for ReferenceMirror {
    type Rows = ReferenceRow;
    const ID: MirrorId = MirrorId("world.reference");
    /// Tale of Two Wastelands has a million.
    const IN_PARTS: bool = true;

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
    /// it stands and how it is turned is worked out for each frame.
    ///
    /// One that is switched off keeps its entity, which has nothing to see that could be hidden. Its row has no model, and
    /// what makes the scene in `nvengine-render` leaves out what has none.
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
        // From one space to another there is no way in between: whoever went through a door is there at once.
        let previous = if previous.space == current.space {
            previous
        } else {
            current
        };
        let [from, to] = [previous, current].map(|row| to_bevy(row.position.xyz()));
        let [before, after] = [previous, current].map(|row| turn_to_bevy(row.turn.radians()));
        // The short way round, also when an angle went over a whole turn.
        let place = Transform::from_translation(from.lerp(to, fraction))
            .with_rotation(before.slerp(after, fraction))
            .with_scale(Vec3::splat(current.size.times()));
        out.insert(entity, Stands(place));
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::{App, Update};
    use bevy::ecs::resource::Resource;
    use bevy::ecs::schedule::IntoScheduleConfigs;
    use bevy::ecs::system::{Local, ResMut};
    use bevy::math::Quat;
    use nvengine_loop::{Deltas, Frame, LoopPlugins, Stage};
    use nvengine_mirror::MirrorPlugins;
    use nvsim_core::{EventSeq, ProjectionDelta, Tick};
    use nvsim_world::{Position, Size, Space, Turn};

    use super::*;
    use crate::WorldPlugins;

    fn id(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    /// The one reference of the tests.
    fn row(x: f32, radians: [f32; 3]) -> (FormId, ReferenceRow) {
        let position = Position::new([x, 0.0, 0.0]).unwrap();
        (
            id(0x10),
            ReferenceRow {
                base: id(7),
                model: None,
                position,
                turn: Turn::new(radians).unwrap(),
                size: Size::ONE,
                space: None,
                is_disabled: false,
            },
        )
    }

    /// The next rows of the reference, at most one for each frame. After the last one it stands still.
    #[derive(Resource)]
    struct Next(Vec<(FormId, ReferenceRow)>);

    fn hand_in(
        mut next: ResMut<'_, Next>,
        mut is_there: Local<'_, bool>,
        mut deltas: ResMut<'_, Deltas<ReferenceRow>>,
        mut frame: ResMut<'_, Frame>,
    ) {
        let row = (!next.0.is_empty()).then(|| next.0.remove(0));
        let row: Vec<_> = row.into_iter().collect();
        let (added, changed) = if *is_there {
            (Vec::new(), row)
        } else {
            (row, Vec::new())
        };
        *is_there = true;
        deltas.ticks = vec![ProjectionDelta {
            tick: Tick(0),
            events: EventSeq(0),
            full: false,
            added,
            changed,
            removed: Vec::new(),
        }];
        frame.fraction = 0.25;
    }

    /// The entity in each of these frames: a quarter of the way between its last two rows.
    fn shown(rows: Vec<(FormId, ReferenceRow)>, frames: usize) -> Vec<Transform> {
        let mut app = App::new();
        app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins))
            .insert_resource(Next(rows))
            .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
        let frame = |_| {
            app.update();
            let index = app.world().resource::<MirrorIndices>();
            let entity = app.world().entity(index.entity(id(0x10)).unwrap());
            let shown = entity.get::<PlacedReference>().unwrap();
            let (id, base) = (id(0x10), id(7));
            assert_eq!(*shown, PlacedReference { id, base });
            entity.get::<Stands>().unwrap().0
        };
        (0..frames).map(frame).collect()
    }

    #[test]
    fn a_reference_stands_between_its_last_two_positions() {
        // It is there, it moves by two metres to the right, and it stands still.
        let rows = [70.0, 210.0].map(|x| row(x, [0.0; 3]));
        let places = shown(rows.to_vec(), 3);
        let expected = [1.0, 1.5, 3.0].map(|x| Transform::from_translation(Vec3::X * x));
        assert_eq!(places, expected);
    }

    #[test]
    fn a_reference_that_went_through_a_door_is_there_at_once() {
        let mut rows = [70.0, 210.0, 280.0].map(|x| row(x, [0.0, 0.0, x]));
        for (_, row) in &mut rows[1..] {
            row.space = Some(Space::Inside(id(3)));
        }
        let shown = shown(rows.to_vec(), 3);
        assert_eq!(shown[1].translation, Vec3::X * 3.0);
        let turned = turn_to_bevy([0.0, 0.0, 210.0]);
        assert!(shown[1].rotation.abs_diff_eq(turned, 1e-6));
        // Behind the door it moves as before.
        assert_eq!(shown[2].translation, Vec3::X * 3.25);
    }

    #[test]
    fn a_reference_is_turned_between_its_last_two_turns_and_the_short_way() {
        // From 170 degrees about the axis upwards to -170, which is 20 further.
        let rows = [170.0_f32, -170.0].map(|angle| row(0.0, [0.0, 0.0, angle.to_radians()]));
        let turns = shown(rows.to_vec(), 3);
        for (place, angle) in turns.iter().zip([170.0_f32, 175.0, 190.0]) {
            // Clockwise from above.
            let expected = Quat::from_rotation_y(-angle.to_radians());
            assert!(place.rotation.angle_between(expected) < 1e-3, "{place:?}");
        }
    }

    #[test]
    fn a_grown_reference_grows_around_its_place_and_is_turned_as_before() {
        let (id, small) = row(70.0, [0.0, 0.0, 0.5]);
        let size = Size::new(3.0).unwrap();
        let shown = shown(vec![(id, ReferenceRow { size, ..small })], 1)[0];
        assert_eq!(
            (shown.translation, shown.scale),
            (Vec3::X, Vec3::splat(3.0))
        );
        // What is a metre before a model is three metres before a thing that is three times as large.
        let ahead = turn_to_bevy([0.0, 0.0, 0.5]) * to_bevy([0.0, 70.0, 0.0]);
        let there = shown.transform_point(to_bevy([0.0, 70.0, 0.0]));
        assert!(there.abs_diff_eq(Vec3::X + ahead * 3.0, 1e-6), "{there}");
    }

    /// A box of 2 by 4 by 6 metres, looked at by its corners. A right angle about one axis has one side that points where
    /// another one was, so what is expected can be said in words: its right side, its front and its top in the picture, in
    /// which the east is to the right (X), the north away from the viewer (-Z) and up is up (Y).
    #[test]
    fn a_turned_box_stands_as_the_claims_say() {
        const EAST: Vec3 = Vec3::X;
        const NORTH: Vec3 = Vec3::NEG_Z;
        const UP: Vec3 = Vec3::Y;
        let quarter = std::f32::consts::FRAC_PI_2;
        for (what, radians, [right, front, top]) in [
            ("not turned", [0.0; 3], [EAST, NORTH, UP]),
            // C6: clockwise from above, so the front looks to the east.
            ("about Z", [0.0, 0.0, quarter], [-NORTH, EAST, UP]),
            // C7: the front goes down.
            ("about X", [quarter, 0.0, 0.0], [EAST, -UP, NORTH]),
            // C8: the top goes to its left.
            ("about Y", [0.0, quarter, 0.0], [UP, NORTH, -EAST]),
            // C10: first about Z, and then about the axis of the world that points to the east, where the front is.
            ("about X and Z", [quarter, 0.0, quarter], [UP, EAST, NORTH]),
            // First about Z, then about the axis of the world that points to the north, where its left side is.
            (
                "about Y and Z",
                [0.0, quarter, quarter],
                [-NORTH, UP, -EAST],
            ),
            // First about Y, then about the axis to the east, which the box has below it.
            (
                "about X and Y",
                [quarter, quarter, 0.0],
                [NORTH, -UP, -EAST],
            ),
        ] {
            let place = shown(vec![row(70.0, radians)], 1)[0];
            for corner in 0..8 {
                let side = |bit: u8, half: f32| if corner & bit == 0 { half } else { -half };
                let [x, y, z] = [side(1, 1.0), side(2, 2.0), side(4, 3.0)];
                let shown = place.transform_point(to_bevy([x, y, z].map(|metres| metres * 70.0)));
                let expected = EAST + right * x + front * y + top * z;
                assert!(
                    shown.distance(expected) < 1e-5,
                    "{what}: {shown}, not {expected}"
                );
            }
        }
    }
}
