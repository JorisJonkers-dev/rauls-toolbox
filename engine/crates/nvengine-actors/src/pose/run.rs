// SPDX-License-Identifier: GPL-3.0-only

//! What has to be remembered of how somebody moves, and the system that takes everybody through the ticks of a frame and
//! gives the pose that is seen in it.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::Has;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Local, Query, Res, SystemParam};
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_assets::Pose;
use nvengine_loop::{Deltas, Frame, Stage, follow};
use nvengine_mirror::RowHistory;
use nvengine_render::{CameraState, RunningPictures, Sky};
use nvengine_settings::Settings;
use nvsim_actors::Velocity;
use nvsim_actors::rows::person::PersonRow;
use nvsim_core::ProjectionDelta;
use nvsim_game::SeatRow;

use super::does::{Does, Doing, Takes, Went};
use super::files::{FilesOfPeople, PersonFiles};
use super::head::Head;
use super::load::{Rigs, ask, put_together};
use super::often::{Seen, Turns};
use super::playing::Playing;
use super::rests::{Rests, sit};
use super::rig::Rig;
use crate::bystander::Bystanders;
use crate::eyes::leaps;
use crate::limp::{FallenBodies, Limp};
use crate::own::{Me, see};
use crate::person::{Person, PersonMirror, PlayedBy};
use crate::settings::seconds_of_a_tick;

/// How a person moves: everything that has to be remembered of it from one tick to the next.
///
/// The player whose picture this is has none, because nobody sees their own body yet.
#[derive(Component, Debug, Clone)]
// state: presentation
pub struct Moving {
    row: PersonRow,
    doing: Doing,
    /// How far they are in a movement that repeats when they come into view, from 0 to 1. Everybody has another number, or
    /// all of them would breathe and step at the same moment.
    along: f64,
    /// Somebody without files has none, and neither has one whose files are being loaded.
    figure: Option<Figured>,
    /// When the pose was worked out that is seen, by the clock of [`go_on`].
    posed: f64,
}

/// What somebody plays, and on what.
#[derive(Debug, Clone)]
struct Figured {
    rig: Arc<Rig>,
    playing: Playing,
    head: Head,
}

/// The pose of a person in this frame, for whoever draws them.
///
/// `rig.skeleton().places(&pose)` gives the place of each bone in the space of the figure, and the `Transform` beside this
/// component is the place of the figure. Somebody who is not in the picture keeps the last pose that was seen, and somebody who is
/// small in it has a new one only every few frames, in a window.
#[derive(Component, Debug, Clone)]
// state: presentation
pub struct Posed {
    /// The files that the person has: the models that the skeleton moves.
    pub files: Arc<PersonFiles>,
    /// The skeleton, with the names of its files.
    pub rig: Arc<Rig>,
    /// One place for each bone of the skeleton, beside the bone above it.
    pub pose: Pose,
}

impl Figured {
    /// Somebody who is in the middle of what they do.
    fn first(rig: &Arc<Rig>, does: Does, row: &PersonRow, along: f64) -> Self {
        Self {
            rig: Arc::clone(rig),
            playing: Playing::first(rig, does, along),
            head: Head::first(row.look),
        }
    }

    fn pose(&self, fraction: f32) -> Pose {
        let mut pose = self.playing.pose(&self.rig, fraction);
        if let Some(head) = self.rig.head() {
            let skeleton = self.rig.skeleton();
            self.head.turn(skeleton, head, &mut pose, fraction);
        }
        pose
    }
}

impl Moving {
    /// Somebody who has just come into view. They are in the middle of their movement.
    fn first(person: FormId, row: &PersonRow, rig: Option<&Arc<Rig>>) -> Self {
        let mut first = Self {
            row: *row,
            doing: Doing::first(&Went::of(row, row)),
            along: along(person),
            figure: None,
            posed: f64::NEG_INFINITY,
        };
        first.has(rig);
        first
    }

    /// What the person does since the last tick.
    #[must_use]
    pub const fn does(&self) -> Does {
        self.doing.does()
    }

    /// This moves them from now on. When it is something else than before, they are in the middle of what they do.
    fn has(&mut self, rig: Option<&Arc<Rig>>) {
        let before = self.figure.as_ref().map(|figure| Arc::as_ptr(&figure.rig));
        if before != rig.map(Arc::as_ptr) {
            let first = |rig| Figured::first(rig, self.does(), &self.row, self.along);
            self.figure = rig.map(first);
            self.posed = f64::NEG_INFINITY;
        }
    }

    /// A tick of so many seconds went by. It gives the row when that is another one. Without one the body is at rest.
    fn tick(&mut self, changed: Option<&PersonRow>, seconds: f32) {
        let mut row = self.row;
        row.velocity = Velocity::default();
        let row = changed.copied().unwrap_or(row);
        let before = std::mem::replace(&mut self.row, row);
        let went = Went::of(&before, &row);
        if leaps(&before, &row) {
            // They were put elsewhere, and nothing goes over from there to here.
            self.doing = Doing::first(&went);
            let rig = self.figure.take().map(|figure| figure.rig);
            self.has(rig.as_ref());
            return;
        }
        let rig = self.figure.as_ref().map(|figure| &figure.rig);
        let takes = rig.map_or_else(Takes::default, |rig| rig.takes());
        let begins = self.doing.tick(&went, takes, seconds).is_some();
        let does = self.does();
        if let Some(Figured { rig, playing, head }) = &mut self.figure {
            playing.tick(rig, does, begins, &went, seconds);
            head.tick(row.look, seconds);
        }
    }
}

/// A number from 0 to 1 that is another one for people beside each other in a list.
fn along(person: FormId) -> f64 {
    let [.., a, b, c, d] = person
        .as_u64()
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .to_le_bytes();
    f64::from(u32::from_le_bytes([a, b, c, d])) / f64::from(u32::MAX)
}

/// What moves everybody.
#[derive(SystemParam)]
pub struct Movers<'w> {
    files: Res<'w, FilesOfPeople>,
    rests: Res<'w, Rests>,
    rigs: Res<'w, Rigs>,
    fallen: Res<'w, FallenBodies>,
}

impl Movers<'_> {
    /// The files of a person and what moves them, as soon as that is there. Whoever rests in a pose whose file is not there
    /// is moved as if he stood.
    fn of(&self, person: FormId) -> Option<(&Arc<PersonFiles>, &Arc<Rig>)> {
        let files = self.files.of(person)?;
        let rests = self.rests.of(person);
        let rests = rests.and_then(|moves| self.rigs.ready(moves));
        let rests = rests.filter(|rig| rig.played(Does::Stands).is_some());
        Some((files, rests.or_else(|| self.rigs.ready(&files.moves))?))
    }
}

/// What the picture of this frame is like.
#[derive(SystemParam)]
pub struct Picture<'w, 's> {
    me: Res<'w, Me>,
    frame: Res<'w, Frame>,
    camera: Res<'w, CameraState>,
    sky: Res<'w, Sky>,
    running: Res<'w, RunningPictures>,
    settings: Res<'w, Settings>,
    clock: Local<'s, Clock>,
}

/// What a tick says of a person: the row, and whether they are new.
type Said<'a> = HashMap<FormId, (&'a PersonRow, bool)>;

fn said(delta: &ProjectionDelta<PersonRow>) -> Said<'_> {
    let changed = delta.changed.iter().map(|(id, row)| (*id, (row, false)));
    let added = delta.added.iter().map(|(id, row)| (*id, (row, true)));
    changed.chain(added).collect()
}

/// Counts the frames, and the time of the game up to the moment that a frame shows.
#[derive(Debug, Default)]
pub struct Clock {
    frames: u32,
    /// The seconds of all ticks.
    ticks: f64,
}

impl Clock {
    /// The number of this frame, and its moment in seconds.
    fn frame(&mut self, frame: &Frame, seconds: f32) -> (u32, f64) {
        self.frames = self.frames.wrapping_add(1);
        self.ticks += f64::from(frame.ticks) * f64::from(seconds);
        (
            self.frames,
            self.ticks + f64::from(frame.fraction * seconds),
        )
    }
}

/// A person as [`go_on`] sees them.
type One<'a> = (
    Entity,
    &'a Person,
    &'a PlayedBy,
    &'a Transform,
    Option<&'a mut Moving>,
    Option<&'a mut Posed>,
    Has<Limp>,
);

/// Takes everybody through the ticks of this frame, in their order, and works out how they stand between the last two.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn go_on(
    mut commands: Commands<'_, '_>,
    deltas: Res<'_, Deltas<PersonRow>>,
    rows: Res<'_, RowHistory<PersonMirror>>,
    bystanders: Res<'_, Bystanders>,
    movers: Movers<'_>,
    mut picture: Picture<'_, '_>,
    mut people: Query<'_, '_, One<'static>>,
) {
    let seconds = seconds_of_a_tick(&picture.settings);
    let (frame, now) = picture.clock.frame(&picture.frame, seconds);
    let light = picture.sky.0.as_ref().map(|sky| &sky.light);
    let seen = Seen::new(&picture.camera, light, picture.running.0);
    let mut turns = Turns::of(frame);
    // Later rows of a game that begins are no tick. Whoever comes with them begins with the row that they have now.
    let ticks: Vec<_> = deltas.start.iter().chain(&deltas.ticks).map(said).collect();
    for (entity, person, player, feet, moving, posed, is_limp) in &mut people {
        if player.0 == Some(picture.me.0) {
            if moving.is_some() {
                commands.entity(entity).remove::<(Moving, Posed)>();
            }
            continue;
        }
        let moved = movers.of(person.0);
        let rig = moved.map(|(_, rig)| rig);
        let ticks = ticks.iter().map(|tick| tick.get(&person.0).copied());
        let mut new = None;
        let moving = if let Some(moving) = moving {
            let moving = moving.into_inner();
            moving.has(rig);
            // Who is new in this frame has an entity that is new.
            ticks.for_each(|said| moving.tick(said.map(|(row, _)| row), seconds));
            moving
        } else {
            let bystander = bystanders.row(person.0);
            let now = rows.current(person.0).or(bystander.as_ref());
            let Some(begun) = begin(person.0, ticks, now, rig, seconds) else {
                continue;
            };
            new.insert(begun)
        };
        match (moved.zip(moving.figure.as_ref()), posed) {
            (Some(((files, rig), figure)), posed) => {
                // Somebody who has other clothes now needs them at once.
                let same = |posed: &Posed| Arc::ptr_eq(&posed.files, files);
                let stays = posed.as_deref().is_some_and(same);
                let every = seen.every(feet.translation, rig.tall() * files.size);
                let late = now - moving.posed;
                // Whoever fell down limp has their pose from there, and the fall begins with the last one that was seen. Who falls
                // off a chair has lost his seat in the same tick, and would stand for a frame.
                let is_limp = is_limp || movers.fallen.has(person.0);
                let is_due = !is_limp && every.is_some_and(|every| turns.next(every, late));
                if is_due || !stays {
                    moving.posed = now;
                    let now = Posed {
                        files: Arc::clone(files),
                        rig: Arc::clone(rig),
                        pose: figure.pose(picture.frame.fraction),
                    };
                    match posed {
                        Some(mut posed) => *posed = now,
                        None => drop(commands.entity(entity).insert(now)),
                    }
                }
            }
            (None, Some(_)) => {
                commands.entity(entity).remove::<Posed>();
            }
            (None, None) => {}
        }
        if let Some(new) = new {
            commands.entity(entity).insert(new);
        }
    }
}

/// Somebody who came in one of these ticks, after the last of them. Whoever was there before begins with the row that they
/// have `now`.
fn begin<'a>(
    person: FormId,
    ticks: impl Iterator<Item = Option<(&'a PersonRow, bool)>>,
    now: Option<&PersonRow>,
    rig: Option<&Arc<Rig>>,
    seconds: f32,
) -> Option<Moving> {
    let mut came: Option<Moving> = None;
    for said in ticks {
        match (said, &mut came) {
            (Some((row, true)), _) => came = Some(Moving::first(person, row, rig)),
            (said, Some(moving)) => moving.tick(said.map(|(row, _)| row), seconds),
            (_, None) => {}
        }
    }
    came.or_else(|| now.map(|row| Moving::first(person, row, rig)))
}

/// Keeps a [`Moving`] for every person, loads the files that move them, and gives everybody who has them a [`Posed`]. Who
/// has a [`SeatRow`] rests in the animation that it names.
///
/// `AssetPlugins` of `nvengine-assets` has to be in the app.
#[derive(Debug, Clone, Copy, Default)]
pub struct PosePlugin;

impl Plugin for PosePlugin {
    fn build(&self, app: &mut App) {
        follow::<PersonRow>(app);
        follow::<SeatRow>(app);
        let systems = (sit, ask, put_together, go_on.after(see)).chain();
        app.init_resource::<Me>()
            .init_resource::<Bystanders>()
            .init_resource::<CameraState>()
            .init_resource::<RunningPictures>()
            .init_resource::<Sky>()
            .init_resource::<FallenBodies>()
            .init_resource::<FilesOfPeople>()
            .init_resource::<Rests>()
            .init_resource::<Rigs>()
            .add_systems(Update, systems.after(Stage::Mirror).before(Stage::Present));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use bevy::math::Vec3;
    use nvsim_actors::Look;
    use nvsim_world::Position;

    use super::super::Does::{Runs, Stands, Walks};
    use super::super::Way::Ahead;
    use super::super::made;
    use super::*;

    #[test]
    fn everybody_is_somewhere_else_in_a_movement_that_repeats() {
        let people = (0..100).map(|local| FormId::from_parts(0, 0x100 + local).unwrap());
        let mut all: Vec<_> = people.map(along).collect();
        all.sort_by(f64::total_cmp);
        assert!(all[0] >= 0.0 && all[99] <= 1.0);
        let gaps = all.windows(2).map(|pair| pair[1] - pair[0]);
        assert!(gaps.fold(1.0, f64::min) > 1e-3 && all[99] - all[0] > 0.9);
    }

    /// 40 people of 100 bones, each with 30 keys for its turn and its way, and the places of all bones in the figure.
    #[test]
    #[ignore = "a measurement: cargo test -p nvengine-actors --lib -- --ignored --nocapture people"]
    fn the_poses_of_forty_people_fit_into_a_frame() {
        const PEOPLE: u32 = 40;
        const FRAMES: u16 = 300;
        let files = [Stands, Walks(Ahead), Runs(Ahead)].map(|does| (does, made::busy(99, 30)));
        let rig = Arc::new(made::rig_on(made::chain(99), &files));
        let person = |local| FormId::from_parts(0, local).unwrap();
        let row = |speed: f32| {
            let mut row = PersonRow::standing(Position::new([0.0; 3]).unwrap(), Look::default());
            row.velocity = Velocity::new([0.0, speed * 70.0, 0.0]).unwrap();
            row
        };
        let walks = row(2.0);
        // Nobody changes what they do; everybody is always on the way from a walk to a run or back.
        for (what, every) in [("one animation", u16::MAX), ("two that go over", 11)] {
            let first = |local| Moving::first(person(local), &walks, Some(&rig));
            let mut people: Vec<_> = (0..PEOPLE).map(first).collect();
            let (mut sum, begin) = (Vec3::ZERO, Instant::now());
            for frame in 0..FRAMES {
                let row = row(if frame / every % 2 == 0 { 2.0 } else { 5.0 });
                for moving in &mut people {
                    moving.tick(Some(&row), 1.0 / 60.0);
                    let pose = moving.figure.as_ref().unwrap().pose(0.4);
                    let places = rig.skeleton().places(&pose);
                    sum += places.last().unwrap().translation;
                }
            }
            let frame = begin.elapsed().as_secs_f64() * 1000.0 / f64::from(FRAMES);
            println!("{PEOPLE} people, {what}: {frame:.2} ms in a frame ({sum})");
            // The README has the numbers. A frame of 60 in a second has 16.7 ms.
            assert!(frame < 16.7);
        }
    }
}
