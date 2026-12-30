// SPDX-License-Identifier: GPL-3.0-only

//! The light of a room, the fog of a room or of the weather, and the lamps around the camera.
//!
//! The rows of `nvsim-light` say what is there. Here they become [`Place::light`], [`Place::fog`] and [`Place::lamps`], in the
//! axes and the units of the scene and as they are at the moment of the frame. How the light of a lamp falls off on its way
//! and how the fog grows is for whoever draws.
//!
//! | File | Holds |
//! | --- | --- |
//! | `room.rs` | The light and the fog of a room |
//! | `lamp.rs` | One lamp: its light, its place and its cone |
//! | `model.rs` | Where the light is in the model of a lamp |
//! | [`flicker`] | How a lamp flickers and pulses: the request `lamp-flicker` |
//! | [`settings`] | How far away lamps still give light |
//! | [`walls`] | Where the light of a lamp ends |
//!
//! **Which lamps.** Those of the space of the camera that are on. In a worldspace those of the cells that are shown and of one
//! more all around, because light goes over a border. No lamp is ever left out because there are too many.
//!
//! **In which room.** That of [`CameraSpace`]. A room that states no light and one that behaves like the outside write
//! nothing, and then the light of the sky and the fog of the weather count: claim C6 of `specs/light/rooms-and-lamps.md`, a `[hypothesis]`.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

pub mod flicker;
mod lamp;
mod model;
mod room;
pub mod settings;
#[cfg(test)]
mod tests;
pub mod walls;

use std::collections::{BTreeMap, BTreeSet};

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec3;
use bevy::time::{Real, Time};
use nvdata_resolve::FormId;
use nvengine_assets::Loads;
use nvengine_loop::{Deltas, Frame, RunningGame, Stage, follow as follow_rows};
use nvengine_render::place::{LampState, SourceId};
use nvengine_render::{CameraState, Place, Scene};
use nvengine_settings::{Settings, declare};
use nvengine_sky::{WeatherDome, WeatherFog, WeatherSystems};
use nvengine_world::axes::to_plugin;
use nvengine_world::{CELLS_AROUND, CameraSpace, CameraSystems, Spot};
use nvsim_core::{Forms, ProjectionDelta};
use nvsim_light::Lamp;
use nvsim_light::rows::lamp::LampRow;
use nvsim_light::rows::room::RoomRow;
use nvsim_light::stores::near::{HangingLamp, LitRoom};
use nvsim_world::Space;
use walls::Shadows;

/// What the rows say, and what of it is in the scene.
#[derive(Resource, Debug, Default)]
// state: presentation
struct Lights {
    rooms: BTreeMap<FormId, LitRoom>,
    lamps: BTreeMap<FormId, Kept>,
    models: model::Models,
    /// The lamps whose row the last tick changed. All others have two equal rows.
    moving: Vec<FormId>,
    /// The lamps that have to be worked out again.
    due: BTreeSet<FormId>,
    /// From where the scene was seen in the last frame.
    seen_from: Option<View>,
    /// Where the light of the lamps ends, when the player wants to see that.
    shadows: Option<Shadows>,
    /// The light of the scene is that of a room or of the sky of the original.
    has_light: bool,
    /// The scene has the sky of the original.
    has_dome: bool,
    /// The fog of the scene is that of a room or of a weather.
    has_fog: bool,
}

/// The rows of a lamp after the last two ticks.
#[derive(Debug)]
struct Kept {
    previous: HangingLamp,
    current: HangingLamp,
}

/// From where lamps are seen, as far as it matters for which of them are in the scene.
#[derive(Debug, Clone, Copy, PartialEq)]
struct View {
    spot: Spot,
    /// How many cells around are shown.
    around: u32,
    /// [`settings::DISTANCE`].
    limit: f32,
}

impl View {
    /// Whether a lamp there is near enough.
    fn has(&self, lamp: &HangingLamp) -> bool {
        lamp.space == self.spot.space
            && Spot::of(lamp.space, lamp.position.xyz()).is_some_and(|spot| {
                let off = |axis: usize| spot.grid[axis].abs_diff(self.spot.grid[axis]);
                off(0).max(off(1)) <= self.around + 1
            })
    }
}

impl Lights {
    fn take_rooms(&mut self, delta: &ProjectionDelta<LitRoom>) {
        if delta.full {
            self.rooms.clear();
        }
        for id in &delta.removed {
            self.rooms.remove(id);
        }
        let rows = delta.added.iter().chain(&delta.changed);
        self.rooms.extend(rows.copied());
    }

    fn take_lamps(&mut self, delta: &ProjectionDelta<HangingLamp>) {
        // What the last tick changed is at rest, unless this one changes it again.
        for id in self.moving.drain(..) {
            if let Some(kept) = self.lamps.get_mut(&id) {
                kept.previous = kept.current;
                self.due.insert(id);
            }
        }
        if delta.full {
            self.due.extend(self.lamps.keys());
            self.models.due.extend(self.lamps.keys());
            self.lamps.clear();
        }
        for id in &delta.removed {
            self.lamps.remove(id);
            self.due.insert(*id);
            self.models.due.insert(*id);
        }
        for (id, row) in &delta.added {
            let [previous, current] = [*row; 2];
            self.lamps.insert(*id, Kept { previous, current });
            self.due.insert(*id);
            self.models.due.insert(*id);
        }
        for (id, row) in &delta.changed {
            if let Some(kept) = self.lamps.get_mut(id) {
                kept.current = *row;
                self.moving.push(*id);
            }
        }
    }
}

/// The light of this lamp when somebody carries it here: to all sides and without a shadow. Nothing for a form that is no lamp, and
/// for one that gives no light. The simulation does not know that it is carried, so whoever hangs it up takes it away too.
#[must_use]
pub fn carried(forms: Forms<'_>, lamp: FormId, at: Vec3) -> Option<LampState> {
    let light = lamp::light(lamp, forms.get::<Lamp>(lamp)?, 0.0)?;
    Some(LampState { place: at, ..light })
}

/// Reads what the ticks of this frame changed.
fn follow(
    rooms: Res<'_, Deltas<RoomRow>>,
    lamps: Res<'_, Deltas<LampRow>>,
    mut lights: ResMut<'_, Lights>,
) {
    for delta in rooms.start.iter().chain(&rooms.ticks) {
        lights.take_rooms(delta);
    }
    for delta in lamps.start.iter().chain(&lamps.ticks) {
        lights.take_lamps(delta);
    }
}

/// Writes the light and the fog of the room in which the camera is. Outside there is the fog of the weather, and its light comes
/// with the sky: the real one has it with it, and that of the original is written here. Where none of them says anything it writes
/// nothing.
fn show_room(
    space: Res<'_, CameraSpace>,
    weather: Option<Res<'_, WeatherFog>>,
    dome: Option<Res<'_, WeatherDome>>,
    mut lights: ResMut<'_, Lights>,
    mut place: ResMut<'_, Place>,
) {
    let room = match space.0 {
        Some(Space::Inside(cell)) => lights.rooms.get(&cell),
        _ => None,
    };
    let light = room
        .filter(|room| !room.is_like_outside)
        .and_then(|room| room.light);
    // Where there is no room and no weather a program can have a light and a fog of its own.
    let sky = dome.as_ref().and_then(|dome| dome.0.as_ref());
    let sky = sky.filter(|_| light.is_none());
    let shines = light.as_ref().map(room::light);
    let shines = shines.or_else(|| sky.map(|(_, light)| *light));
    if shines.is_some() || lights.has_light {
        place.light = shines;
    }
    let sky = sky.map(|(dome, _)| dome);
    if (sky.is_some() || lights.has_dome) && place.dome.as_ref() != sky {
        place.dome = sky.cloned();
    }
    let fog = match &light {
        Some(light) => room::fog(light),
        None => weather.and_then(|weather| weather.0),
    };
    if light.is_some() || fog.is_some() || lights.has_fog {
        place.fog = fog;
    }
    lights.has_light = shines.is_some();
    lights.has_dome = sky.is_some();
    lights.has_fog = fog.is_some();
}

/// How a lamp is called in the scene.
const fn source(lamp: FormId) -> SourceId {
    SourceId {
        form: lamp,
        number: 0,
    }
}

/// Writes the lamps that others are now than in the last frame.
fn show_lamps(
    game: Option<Res<'_, RunningGame>>,
    (frame, time): (Res<'_, Frame>, Res<'_, Time<Real>>),
    space: Res<'_, CameraSpace>,
    camera: Res<'_, CameraState>,
    settings: Res<'_, Settings>,
    mut lights: ResMut<'_, Lights>,
    mut place: ResMut<'_, Place>,
) {
    let lights = &mut *lights;
    #[expect(clippy::cast_precision_loss, reason = "it is at most 500")]
    let limit = settings.get(settings::DISTANCE) as f32;
    let spot = space
        .0
        .and_then(|space| Spot::of(space, to_plugin(camera.place)));
    let view = spot.map(|spot| View {
        spot,
        around: u32::try_from(settings.get(CELLS_AROUND)).unwrap_or(0),
        limit,
    });
    // With a limit the light of a lamp goes by the place of the camera.
    if view != lights.seen_from || limit > 0.0 {
        lights.due.extend(lights.lamps.keys());
        lights.seen_from = view;
    }
    lights.due.extend(&lights.moving);
    let now = time.elapsed();
    let has_shadows = walls::are_wanted(&settings);
    if has_shadows != lights.shadows.is_some() {
        lights.shadows = has_shadows.then(Shadows::default);
        lights.due.extend(lights.lamps.keys());
    }
    if let Some(shadows) = &mut lights.shadows {
        lights.due.extend(shadows.take(now));
    }
    let seconds = game.as_ref().map_or(0.0, |game| seconds(game, &frame));
    let mut due = std::mem::take(&mut lights.due);
    // Those whose shadows come in, and those that move.
    let mut again = Vec::new();
    for id in &due {
        let kept = lights
            .lamps
            .get(id)
            .filter(|kept| view.is_some_and(|view| view.has(&kept.current)));
        let state = kept.and_then(|Kept { previous, current }| {
            let off = lights.models.off(*id);
            let state = lamp::state(*id, [previous, current], off, frame.fraction, seconds)?;
            dim(state, &camera, limit)
        });
        let source = source(*id);
        match (state, &mut lights.shadows) {
            (Some(mut state), Some(shadows)) => {
                let before = place.lamps.get(&source);
                let rests = before.is_none_or(|before| before.place == state.place);
                state.walls = shadows.of(*id, &state, rests, now);
                if !rests || state.walls.as_ref().is_some_and(|walls| walls.share < 1.0) {
                    again.push(*id);
                }
                place.lamps.insert(source, state);
            }
            (Some(state), None) => {
                place.lamps.insert(source, state);
            }
            (None, shadows) => {
                place.lamps.remove(&source);
                if let Some(shadows) = shadows.as_mut().filter(|_| !lights.lamps.contains_key(id)) {
                    shadows.forget(*id);
                }
            }
        }
    }
    // Those that flicker are other ones in the next frame too.
    due.retain(|id| {
        let kept = lights.lamps.get(id);
        kept.is_some_and(|kept| kept.current.is_on && flicker::changes(kept.current.shines.marks))
    });
    due.extend(again);
    lights.due = due;
    if let (Some(shadows), Some(game), Some(view)) = (&mut lights.shadows, &game, view) {
        shadows.go_on(game, view.spot.space, camera.place, &place);
    }
}

/// Makes a lamp darker that is far away. Nothing when it is out.
fn dim(state: LampState, camera: &CameraState, limit: f32) -> Option<LampState> {
    let away = state.place.distance(camera.place) - state.radius;
    let share = settings::share(limit, away);
    (share > 0.0).then(|| LampState {
        colour: state.colour * share,
        ..state
    })
}

/// How many seconds of the game went by at the moment of this frame, which is between its last two ticks. While the world
/// rests there is no tick, so no lamp flickers then.
fn seconds(game: &RunningGame, frame: &Frame) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a game has fewer ticks than this can count"
    )]
    let ticks = game.world().tick().0 as f64 - 1.0 + f64::from(frame.fraction);
    ticks.max(0.0) / f64::from(game.ticks_per_second().get())
}

/// Adds the settings and the systems of the light. The build calls it.
pub fn register(app: &mut App) {
    declare(app, settings::defs());
    follow_rows::<RoomRow>(app);
    follow_rows::<LampRow>(app);
    app.add_plugins(model::ReadsModels);
    let models = (model::ask, model::take_in)
        .chain()
        .run_if(resource_exists::<Loads<model::Shines>>)
        .run_if(resource_exists::<Scene>);
    let show = (show_room, show_lamps)
        .run_if(resource_exists::<CameraSpace>)
        .run_if(resource_exists::<Place>);
    app.init_resource::<Lights>().add_systems(
        Update,
        (follow, models, show)
            .chain()
            .after(Stage::Mirror)
            .after(CameraSystems)
            .after(WeatherSystems)
            .before(Stage::Present),
    );
}
