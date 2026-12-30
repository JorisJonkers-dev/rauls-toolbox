// SPDX-License-Identifier: GPL-3.0-only

//! Where the light of a lamp ends: on the walls, the floors and the large things around it.
//!
//! The solid things of the simulation say it. Another thread looks from each lamp to all sides, once, and again only when something
//! there was moved. So no frame waits. A lamp that nobody has looked at yet shines through everything, and then its shadows come in
//! softly.
//!
//! **Which lamps.** Those of the scene, the nearest first. Many of the lamps of the games are no lamps that one sees, but light that
//! somebody put into a room, and some of them are in a wall or under a floor. So a lamp that has something close by on more than half
//! of its sides goes on shining through everything. So does one that moves, until it rests.
//!
//! And so does a lamp that is behind a wall for everybody: when hardly any of its light gets to the floor where people walk, or none
//! is around it. `[hypothesis]`: whoever put it there meant the other side of that wall, because nothing else is lit by it.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::time::{Duration, Instant};

use bevy::math::Vec3;
use bevy::tasks::{AsyncComputeTaskPool, Task, TaskPool, block_on};
use nvdata_resolve::FormId;
use nvengine_loop::{RunningGame, UnreadModels, Walls};
use nvengine_render::Place;
use nvengine_render::place::{LampState, Shared, WallsState};
use nvengine_settings::{SettingValue, Settings};
use nvengine_world::axes::{direction_to_plugin, to_bevy, to_plugin};
use nvsim_world::Space;

use super::room::UNITS;
use super::source;

/// The setting for whether the light of lamps ends on walls. Whoever draws it declares it, and without one it goes through everything.
pub const LAMP_SHADOWS: &str = "graphics.lamp-shadows";

/// Something is close by when it is nearer than this, in metres. A choice of this engine, as every number here.
const CLOSE: f32 = 0.3;
/// Light on the floor counts so high over it, in metres: at the middle of a body.
const HEIGHT: f32 = 0.86;
/// A lamp that gives less than this part of its light there without a wall between is meant for the other side of the wall. In the
/// rooms of the games it makes no difference whether this is a fiftieth or a fifth.
const FLOOR_LIT: f32 = 0.1;
/// A place on the floor may be this much farther away than what is before it: in metres, and as a part of the way there.
const ROOM: [f32; 2] = [0.15, 0.03];
/// The thread looks from so many lamps in one go. In the rooms of the games most take one or two hundredths of a second.
const AT_ONCE: usize = 4;
/// A lamp that takes longer goes on shining through everything. In the games there is none, but a mod can have any model.
const LONGEST: Duration = Duration::from_secs(1);
/// After so many looks the thread sees how long it takes.
const ASKS_THE_TIME: usize = 64;
/// So long the shadows of a lamp take to come in.
const COMES_IN: Duration = Duration::from_millis(500);
/// So many lamps a frame looks after whether something was moved around them.
const LOOKED_AFTER: usize = 4;

/// Whether the player wants to see where the light of lamps ends.
#[must_use]
pub fn are_wanted(settings: &Settings) -> bool {
    settings.value(LAMP_SHADOWS) == Some(&SettingValue::Bool(true))
}

/// What was asked for a lamp: from where it looks, how far, and what is around it.
#[derive(Debug, Clone, PartialEq)]
struct Asked {
    place: Vec3,
    radius: f32,
    /// How its light gets less on the way.
    exponent: f32,
    walls: Walls,
}

/// The numbers of [`WallsState`], or nothing for a lamp that goes on shining through everything.
type Far = Option<Shared<[u32]>>;

#[derive(Debug)]
struct Seen {
    asked: Asked,
    far: Far,
    /// When its shadows began to come in.
    since: Duration,
}

/// What is known of the lamps of the scene.
#[derive(Debug, Default)]
pub struct Shadows {
    seen: BTreeMap<FormId, Seen>,
    /// The lamps from which nobody has looked yet, or around which something was moved.
    waiting: BTreeSet<FormId>,
    /// One answer at a time, so the thread never takes more than one core.
    looks: Option<Task<Vec<(FormId, Asked, Far)>>>,
    /// The last lamp that was looked after.
    last: Option<FormId>,
}

impl Shadows {
    /// Takes what the thread has seen, and gives the lamps that it was about.
    pub fn take(&mut self, now: Duration) -> Vec<FormId> {
        let Some(looks) = self.looks.take_if(|looks| looks.is_finished()) else {
            return Vec::new();
        };
        let mut lamps = Vec::new();
        for (lamp, asked, far) in block_on(looks) {
            // One whose shadows are there already goes over to the new ones at once.
            let before = self
                .seen
                .remove(&lamp)
                .filter(|before| before.far.is_some());
            let since = before.map_or(now, |before| before.since);
            self.seen.insert(lamp, Seen { asked, far, since });
            lamps.push(lamp);
        }
        lamps
    }

    /// Forgets a lamp that is gone.
    pub fn forget(&mut self, lamp: FormId) {
        self.seen.remove(&lamp);
        self.waiting.remove(&lamp);
    }

    /// The shadows of a lamp of the scene. Nothing when there are none or none yet. Then somebody looks, if it rests.
    pub fn of(
        &mut self,
        lamp: FormId,
        state: &LampState,
        rests: bool,
        now: Duration,
    ) -> Option<WallsState> {
        // The backend draws those of such a spot.
        if state.shadow {
            return None;
        }
        let is_there = |seen: &&Seen| {
            seen.asked.place == state.place && seen.asked.radius.to_bits() == state.radius.to_bits()
        };
        let Some(seen) = self.seen.get(&lamp).filter(is_there) else {
            self.seen.remove(&lamp);
            if rests {
                self.waiting.insert(lamp);
            }
            return None;
        };
        let share = now.saturating_sub(seen.since).div_duration_f32(COMES_IN);
        Some(WallsState {
            far: seen.far.clone()?,
            share: share.min(1.0),
        })
    }

    /// Looks after a few lamps, and lets the thread look from the nearest that wait when it has nothing to do.
    pub fn go_on(&mut self, game: &RunningGame, space: Space, eye: Vec3, place: &Place) {
        self.look_after(game, space);
        if self.waiting.is_empty() || self.looks.is_some() {
            return;
        }
        let lamps = std::mem::take(&mut self.waiting);
        let lamps = lamps.into_iter().filter_map(|lamp| {
            let state = place.lamps.get(&source(lamp))?;
            Some((state.place.distance(eye) - state.radius, lamp, state))
        });
        let mut lamps: Vec<_> = lamps.collect();
        lamps.sort_by(|one, other| one.0.total_cmp(&other.0));
        let later = lamps.split_off(lamps.len().min(AT_ONCE));
        self.waiting
            .extend(later.into_iter().map(|(_, lamp, _)| lamp));
        let (mut asked, mut unread) = (Vec::new(), Vec::new());
        for (_, lamp, state) in lamps {
            match game.walls_around(space, to_plugin(state.place)) {
                Ok(walls) => {
                    let asked_for = Asked {
                        place: state.place,
                        radius: state.radius,
                        exponent: state.exponent,
                        walls,
                    };
                    asked.push((lamp, asked_for));
                }
                // The thread reads the files, and then this lamp asks again.
                Err(models) => {
                    self.waiting.insert(lamp);
                    unread.push(models);
                }
            }
        }
        if asked.is_empty() && unread.is_empty() {
            return;
        }
        let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
        self.looks = Some(pool.spawn(async move {
            unread.iter().for_each(UnreadModels::read);
            let seen = asked.into_iter().map(|(lamp, asked)| {
                let far = look(lamp, &asked, LONGEST);
                (lamp, asked, far)
            });
            seen.collect()
        }));
    }

    /// Asks for the next few lamps whether something was moved around them.
    fn look_after(&mut self, game: &RunningGame, space: Space) {
        let after = self.last.map_or(Bound::Unbounded, Bound::Excluded);
        let next: Vec<_> = self
            .seen
            .range((after, Bound::Unbounded))
            .take(LOOKED_AFTER)
            .collect();
        let is_moved = |seen: &Seen| {
            let now = game.walls_around(space, to_plugin(seen.asked.place));
            now.map_or(true, |now| now != seen.asked.walls)
        };
        let moved = next
            .iter()
            .filter(|(_, seen)| is_moved(seen))
            .map(|(lamp, _)| **lamp);
        self.waiting.extend(moved);
        // After the last one it begins with the first one again.
        self.last = next.last().map(|(lamp, _)| **lamp);
    }
}

/// Looks from a lamp to all sides.
fn look(lamp: FormId, asked: &Asked, longest: Duration) -> Far {
    let start = Instant::now();
    let sight = asked
        .walls
        .sight(lamp, to_plugin(asked.place), asked.radius * UNITS);
    // How far the first thing is that way, and how far light comes, both at most the radius.
    let ends = |way: Vec3| {
        let light = Walls::light(&sight, direction_to_plugin(way));
        light.map_or([asked.radius; 2], |light| {
            light.map(|far| (far / UNITS).min(asked.radius))
        })
    };
    let is_late = || start.elapsed() > longest;
    let (mut far, mut close) = (Vec::new(), 0);
    for (number, way) in WallsState::ways().enumerate() {
        if number % ASKS_THE_TIME == 0 && is_late() {
            return too_much(lamp);
        }
        let [first, light] = ends(way);
        close += usize::from(first < CLOSE);
        far.push(light);
    }
    let is_free = far.iter().all(|far| *far >= asked.radius);
    if is_free || close * 2 > far.len() || !lights_the_floor(asked, &far) {
        return None;
    }
    let mut looks = 0;
    let mut is_enough = false;
    let map = WallsState::map(asked.radius, &far, |way| {
        looks += 1;
        is_enough = is_enough || (looks % ASKS_THE_TIME == 0 && is_late());
        if is_enough { 0.0 } else { ends(way)[1] }
    });
    if is_enough { too_much(lamp) } else { Some(map) }
}

/// What the log says of a lamp from which looking takes too long.
fn too_much(lamp: FormId) -> Far {
    tracing::warn!(%lamp, "the light of this lamp goes through walls, because what is around it is too much to look at");
    None
}

/// Whether enough of the light on the floor where people walk gets there when something is so far in each of [`WallsState::ways`].
fn lights_the_floor(asked: &Asked, all: &[f32]) -> bool {
    let floor = asked
        .walls
        .floor(to_plugin(asked.place), asked.radius * UNITS);
    // How much light there is, and how much of it has no wall before it.
    let [mut whole, mut free] = [0.0; 2];
    for piece in floor {
        let way = to_bevy(piece.at) + Vec3::Y * HEIGHT - asked.place;
        let far = way.length();
        if far >= asked.radius {
            continue;
        }
        let gets = piece.area * (1.0 - (far / asked.radius).powf(asked.exponent));
        whole += gets;
        let ends = all[WallsState::number(way)];
        if ends + ROOM[0] + ROOM[1] * far >= far {
            free += gets;
        }
    }
    free > FLOOR_LIT * whole
}

#[cfg(test)]
mod tests;
