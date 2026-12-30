// SPDX-License-Identifier: GPL-3.0-only

//! The thing in front of the player, and the action that uses it.
//!
//! The simulation says what can be used and how far a player reaches. Which of the things there the player means is a
//! matter of the picture: the nearest one that the middle of the picture hits. Everything has the same rough size for
//! that, because the shapes of the things are not here yet, so one behind a wall can be meant too.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeSet;

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut, SystemParam};
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_actors::OwnBody;
use nvengine_input::{Act, ActionChange, ActionDef, ActionId, Acts, InputContext, send};
use nvengine_loop::{Deltas, RunningGame};
use nvengine_mirror::RowHistory;
use nvengine_render::CameraState;
use nvengine_ui::screens::in_front::{self, Using};
use nvengine_ui_bevy::Menus;
use nvengine_world::axes::to_bevy;
use nvengine_world::{ReferenceMirror, Spot, Things};
use nvsim_actors::commands::use_;
use nvsim_actors::{ActorCommand, REACH};
use nvsim_core::Forms;
use nvsim_items::CARRIED;
use nvsim_world::forms::reference;
use nvsim_world::rows::reference::ReferenceRow;

use crate::Names;

/// The name of the action that uses the thing in front of the player.
pub const USE: &str = "play.use";

/// The records of people.
const PERSON: [u8; 4] = *b"NPC_";
/// The records of doors.
const DOOR: [u8; 4] = *b"DOOR";

/// The action. Its keys are a choice of this engine.
pub fn action() -> ActionDef {
    let about = "Talks to who is in front of you, or takes what lies there.";
    let keys = "key:KeyE pad:West";
    ActionDef::button(ActionId::new(USE), InputContext::Play, "Use", about, keys).told()
}

/// The thing that the player can use now, with what the line about it says. There is none while a menu is open.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct InFront(pub Option<Front>);

/// A thing in front of the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Front {
    /// The reference.
    pub thing: FormId,
    /// What using it does.
    pub does: &'static str,
    /// What it is called. It can be empty.
    pub name: String,
    /// Whether using it is a crime.
    pub is_owned: bool,
}

/// Where everything is that a player can use.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Usable(Things);

/// What a player does with this reference of this object, or nothing.
///
/// A door that leads nowhere is none of them: the simulation cannot open it yet (#616).
fn using(forms: Forms<'_>, thing: FormId, base: FormId) -> Option<Using> {
    let kind = forms.record_kind(base)?.signature();
    if kind == PERSON {
        Some(Using::Talk)
    } else if CARRIED.contains(&kind) {
        Some(Using::Take)
    } else if kind == DOOR && reference::find(forms, thing)?.door.is_some() {
        Some(Using::Open)
    } else {
        None
    }
}

/// Finds out what of it is new or somewhere else, and what is gone.
pub fn keep(
    game: Option<Res<'_, RunningGame>>,
    deltas: Res<'_, Deltas<ReferenceRow>>,
    mut usable: ResMut<'_, Usable>,
) {
    if deltas.start.is_some() {
        *usable = Usable::default();
    }
    let Some(game) = game else {
        return;
    };
    let forms = game.world().stores().forms();
    for delta in deltas.start.iter().chain(&deltas.ticks) {
        for id in &delta.removed {
            usable.0.put(*id, None);
        }
        let there = delta.added.iter().chain(&delta.changed);
        for (id, row) in there.filter(|(id, row)| using(forms, *id, row.base).is_some()) {
            let spot = |space| Spot::of(space, row.position.xyz());
            let space = row.space.filter(|_| !row.is_disabled);
            usable.0.put(*id, space.and_then(spot));
        }
    }
}

/// What the picture knows of the things around the player.
#[derive(SystemParam)]
pub struct Around<'w> {
    game: Option<Res<'w, RunningGame>>,
    camera: Res<'w, CameraState>,
    body: Res<'w, OwnBody>,
    usable: Res<'w, Usable>,
    references: Res<'w, RowHistory<ReferenceMirror>>,
    names: Res<'w, Names>,
}

impl Around<'_> {
    /// The things that are this near, each with its place and what using it does. A cell is the most that it looks at on each
    /// side.
    fn in_reach(&self, reach: f32) -> Vec<(FormId, ReferenceRow, Using, f32)> {
        let own = self.body.id();
        let row = own.and_then(|own| self.references.current(own));
        let (Some(game), Some(row)) = (&self.game, row) else {
            return Vec::new();
        };
        let (feet, Some(space)) = (row.position.xyz(), row.space) else {
            return Vec::new();
        };
        let corner = |[east, north]: [f32; 2]| [feet[0] + east, feet[1] + north, feet[2]];
        let corners = [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]];
        let spots = corners.map(|side| Spot::of(space, corner(side.map(|side| side * reach))));
        let spots: BTreeSet<_> = spots.into_iter().flatten().collect();
        let forms = game.world().stores().forms();
        let ids = spots.into_iter().flat_map(|spot| self.usable.0.at(spot));
        let there = ids.filter(|id| Some(*id) != own).filter_map(|id| {
            let row = self.references.current(id)?;
            let far = Vec3::from(row.position.xyz()).distance(feet.into());
            // The cells around have many things, and only for the few in reach somebody looks for the record.
            let using = (far <= reach).then(|| using(forms, id, row.base))??;
            Some((id, row.clone(), using, far))
        });
        there.collect()
    }

    /// Where the player looks from, and which way.
    pub fn look(&self) -> (Vec3, Vec3) {
        (self.camera.place, self.camera.rotation * Vec3::NEG_Z)
    }

    /// The one that the player looks at: the first that the middle of the picture hits.
    pub fn looked_at(&self, reach: f32) -> Option<(FormId, ReferenceRow, Using, f32)> {
        let (eyes, ahead) = self.look();
        let hits = self.in_reach(reach).into_iter().filter_map(|found| {
            let (high, wide) = size_of(found.2);
            let foot = to_bevy(found.1.position.xyz());
            let (far, gap) = passes(eyes, ahead, foot, foot + Vec3::Y * high);
            (gap <= wide).then_some((far, found))
        });
        let first = hits.min_by(|(one, a), (other, b)| one.total_cmp(other).then(a.0.cmp(&b.0)));
        first.map(|(_, found)| found)
    }
}

/// How high a thing is of which this is done, and how far from its middle it is still hit, in metres. A rough size for
/// all of them. The place of a door can be at the edge on which it turns, so it is hit from farther away.
const fn size_of(using: Using) -> (f32, f32) {
    match using {
        Using::Talk => (1.7, 0.35),
        Using::Open => (2.0, 0.9),
        Using::Take | Using::Use => (0.2, 0.3),
    }
}

/// How far along a look, of which the direction has the length 1, it comes nearest to an upright line between two points,
/// and how near that is. What is behind the eyes is not near.
fn passes(eyes: Vec3, ahead: Vec3, low: Vec3, high: Vec3) -> (f32, f32) {
    let (up, back) = (high - low, eyes - low);
    let (long, lean) = (up.length_squared(), ahead.dot(up));
    let (behind, below) = (ahead.dot(back), up.dot(back));
    let across = long - lean * lean;
    // When both lie along each other, every place is as near, and the foot is one of them.
    let far = if across > f32::EPSILON {
        ((lean * below - behind * long) / across).max(0.0)
    } else {
        0.0
    };
    let at = ((lean * far + below) / long).clamp(0.0, 1.0);
    let far = lean * at - behind;
    if far < 0.0 {
        return (0.0, f32::INFINITY);
    }
    let gap = (eyes + ahead * far).distance(low + up * at);
    (far, gap)
}

/// Finds what the player can use now.
pub fn find(around: Around<'_>, menus: Res<'_, Menus>, mut front: ResMut<'_, InFront>) {
    let looked_at = Some(())
        .filter(|()| !menus.0.is_open())
        .and_then(|()| around.looked_at(REACH));
    let line = looked_at.and_then(|(thing, row, using, distance)| {
        let own_name = around.names.of(thing);
        let name = if own_name.is_empty() {
            around.names.of(row.base)
        } else {
            own_name
        };
        let looked_at = in_front::InFront {
            thing,
            name,
            using,
            // Nothing says yet whose a thing is.
            is_owned: false,
            distance,
            reach: REACH,
        };
        let before = front.0.as_ref().map(|front| front.thing);
        let (does, name) = in_front::using(menus.0.texts(), Some(&looked_at), before)?;
        Some(Front {
            thing,
            does,
            name,
            is_owned: looked_at.is_owned,
        })
    });
    if front.0 != line {
        front.0 = line;
    }
}

/// Uses what was in front of the player in the last picture that he saw.
pub fn use_it(acts: Res<'_, Acts>, front: Res<'_, InFront>, game: Option<ResMut<'_, RunningGame>>) {
    let is_use = |act: &Act| match act {
        Act::Change(action, ActionChange::Pressed) => *action == ActionId::new(USE),
        _ => false,
    };
    let (Some(mut game), Some(front)) = (game, &front.0) else {
        return;
    };
    if acts.0.iter().any(is_use) {
        let command = use_::Command { thing: front.thing };
        let next = game.next_tick();
        send(&mut game, next, ActorCommand::from(command).into());
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::Grants;
    use nvsim_game::{Setup, Simulation};
    use nvsim_testkit::{Plugins, id, placed, schema};

    use super::*;

    #[test]
    fn a_door_can_be_used_when_it_leads_somewhere() {
        // The other door, and where one comes out: a place, a turn and marks.
        let way = [&0x31_u32.to_le_bytes()[..], &[0; 28]].concat();
        let records = [
            RecordSpec::new(b"DOOR", 0x20),
            RecordSpec::new(b"STAT", 0x21),
            placed(0x30, 0x20, [0.0; 3]).sub(b"XTEL", &way),
            placed(0x31, 0x20, [0.0; 3]),
            placed(0x32, 0x21, [0.0; 3]).sub(b"XTEL", &way),
        ];
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let setup = Setup {
            order: plugins.order().clone(),
            records: plugins.records(),
            schema: schema(),
            mods: Vec::new(),
            grants: Grants::new(),
            systems: Vec::new(),
        };
        let started = Simulation::start(setup, |plugin| plugins.open(plugin));
        let game = RunningGame::new(started.unwrap().0);
        let forms = game.world().stores().forms();
        let using = |thing, base| using(forms, id(0, thing), id(0, base));
        assert_eq!(using(0x30, 0x20), Some(Using::Open));
        assert_eq!(using(0x31, 0x20), None);
        assert_eq!(using(0x32, 0x21), None);
    }

    #[test]
    fn a_look_passes_a_person_where_it_comes_nearest() {
        let foot = Vec3::new(0.0, 0.0, -2.0);
        let head = foot + Vec3::Y * 1.7;
        let look = |eyes: Vec3, to: Vec3| passes(eyes, (to - eyes).normalize(), foot, head);
        let eyes = Vec3::new(0.0, 1.6, 0.0);

        let (far, gap) = look(eyes, Vec3::new(0.0, 1.0, -2.0));
        assert!(
            (far - 4.36_f32.sqrt()).abs() < 1e-4 && gap < 1e-4,
            "{far} {gap}"
        );
        // Half a metre beside.
        let (far, gap) = look(eyes, Vec3::new(0.5, 1.6, -2.0));
        assert!(
            (far - 1.94).abs() < 0.01 && (gap - 0.485).abs() < 0.01,
            "{far} {gap}"
        );
        // Over the head, and away from them, also when they stand close behind.
        assert!((look(eyes, Vec3::new(0.0, 3.6, -2.0)).1 - 0.93).abs() < 0.5);
        for behind in [eyes, foot + Vec3::new(0.0, 1.6, 0.2)] {
            let (_, gap) = look(behind, behind + Vec3::Z);
            assert!(gap.is_infinite(), "{gap}");
        }
        // Straight down, along the line itself.
        let (_, gap) = passes(head + Vec3::Y, Vec3::NEG_Y, foot, head);
        assert!(gap <= 1.0, "{gap}");
    }
}
