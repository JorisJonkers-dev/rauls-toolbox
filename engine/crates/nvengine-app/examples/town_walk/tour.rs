// SPDX-License-Identifier: GPL-3.0-only

//! Goes from view to view with two keys, and flies along all of them with a third one.
//!
//! The flight goes through one day: it begins at the view with the earliest hour and ends at that with the latest one, and the
//! clock goes on while it is on its way. Between two views of one space the camera rises over the roofs and comes down again.
//! Into a room and out of it there is a cut. It counts the ticks of the game, so it waits while the game does.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Plugin, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut, SystemParam};
use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;
use nvengine_actors::{FreeCamera, OwnBody};
use nvengine_app::Notes;
use nvengine_input::{
    Act, ActionChange, ActionDef, ActionId, Acts, InputContext, declare_actions, send,
};
use nvengine_loop::{Frame, RunningGame, Stage, TICKS_PER_SECOND};
use nvengine_settings::Settings;
use nvengine_world::CameraSystems;
use nvsim_core::Tick;
use nvsim_time::TimeCommand;
use nvsim_time::commands::set_hour;
use nvsim_weather::WeatherCommand;
use nvsim_weather::commands::order::{self, Order};

use crate::guide::{Guide, Stop, go, moves};

/// How long the flight along all views takes, in seconds.
const TOUR: f32 = 90.0;
/// How far the camera goes on towards what it looks at while it stays at a view, in metres, and at most as a part of the way.
const GOES_ON: f32 = 0.7;
const PART: f32 = 0.06;
/// How high the camera rises for each metre of its way, and the most.
const RISES: f32 = 0.16;
const HIGHEST: f32 = 13.0;

const NEXT: &str = "town.next-view";
const LAST: &str = "town.last-view";
const FLY: &str = "town.tour";

/// A view with its name, for whoever goes there.
#[derive(Debug, Clone, PartialEq)]
pub struct Sight {
    pub name: String,
    pub shows: String,
    pub stop: Stop,
}

/// The views of the town, at which of them the player is, and the flight.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Round {
    sights: Vec<Sight>,
    at: Option<usize>,
    flight: Option<Flight>,
}

impl Round {
    pub const fn new(sights: Vec<Sight>) -> Self {
        let (at, flight) = (None, None);
        Self { sights, at, flight }
    }

    /// The player is at this view now.
    pub fn is_at(&mut self, number: usize) {
        self.at = Some(number);
    }

    /// What is said at a view.
    fn text(&self, number: usize) -> String {
        let Sight { name, shows, .. } = &self.sights[number];
        let (number, all) = (number + 1, self.sights.len());
        if shows.is_empty() {
            format!("{name} ({number} of {all})")
        } else {
            format!("{name}: {shows} ({number} of {all})")
        }
    }
}

/// A flight that goes on.
#[derive(Debug, Clone)]
struct Flight {
    route: Route,
    /// The first tick. There is none until the player is at the first view.
    begins: Option<Tick>,
    /// The part in which it is, and the tick for which the hour was set last.
    part: Option<usize>,
    set: Tick,
}

/// The way of the camera along some places.
#[derive(Debug, Clone, PartialEq)]
struct Route {
    /// The places, each with its number in the round.
    stops: Vec<(usize, Stop)>,
    parts: Vec<Part>,
}

/// One part of the way. Where it begins and ends at the same place the camera stays there.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Part {
    /// Numbers in [`Route::stops`].
    from: usize,
    to: usize,
    begins: f32,
    seconds: f32,
}

/// What is seen on the way.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    part: usize,
    eye: Vec3,
    rotation: Quat,
    /// The hour, while the camera is between two places.
    hour: Option<f32>,
}

/// From 0 to 1, slowly at both ends.
fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * share * (share * (share * 6.0 - 15.0) + 10.0)
}

/// Where the camera is after a part of its stay: it goes on slowly to what it looks at.
fn stays(stop: &Stop, share: f32) -> Vec3 {
    let way = stop.looks_at - stop.eye;
    let far = (way.length() * PART).min(GOES_ON);
    stop.eye + way.normalize_or_zero() * far * smooth(share)
}

impl Route {
    /// Along all of these in the order of their hours, in so many seconds.
    fn through(sights: &[Sight], seconds: f32) -> Self {
        let stops = sights.iter().map(|sight| sight.stop).enumerate();
        let mut stops: Vec<_> = stops.collect();
        stops.sort_by(|(_, one), (_, other)| one.hour.total_cmp(&other.hour));
        // Each stay and each way has its share of the time.
        let mut parts = Vec::new();
        let mut all = 0.0;
        let mut add = |from, to, share: f32| {
            parts.push(Part {
                from,
                to,
                begins: all,
                seconds: share,
            });
            all += share;
        };
        for (number, (_, stop)) in stops.iter().enumerate() {
            add(number, number, 1.0);
            let next = stops.get(number + 1);
            if let Some((_, next)) = next.filter(|(_, next)| next.space == stop.space) {
                let far = stop.eye.distance(next.eye);
                add(number, number + 1, 1.0 + far.sqrt() / 8.0);
            }
        }
        for part in &mut parts {
            part.begins *= seconds / all;
            part.seconds *= seconds / all;
        }
        Self { stops, parts }
    }

    /// What is seen after so many seconds. There is nothing after the end.
    fn after(&self, seconds: f32) -> Option<Seen> {
        let part = self.parts.partition_point(|part| part.begins <= seconds);
        let number = part.saturating_sub(1);
        let part = self.parts.get(number)?;
        let share = (seconds - part.begins) / part.seconds;
        if share > 1.0 {
            return None;
        }
        let (from, to) = (&self.stops[part.from].1, &self.stops[part.to].1);
        if part.from == part.to {
            return Some(Seen {
                part: number,
                eye: stays(from, share),
                rotation: from.rotation(),
                hour: None,
            });
        }
        let begins = stays(from, 1.0);
        let gone = smooth(share);
        // Up at once and down at last, so that the camera is over the roofs while it is on its way.
        let rises = (begins.distance(to.eye) * RISES).min(HIGHEST);
        let above = smooth(share / 0.4).min(smooth((1.0 - share) / 0.4));
        let eye = begins.lerp(to.eye, gone) + Vec3::Y * rises * above;
        // On its way it looks down to where it goes, and turns there from the one view and on to the other.
        let ahead = (to.eye - begins)
            .with_y(0.0)
            .normalize_or(from.rotation() * Vec3::NEG_Z);
        let middle = Transform::default()
            .looking_to(ahead - Vec3::Y * 0.35, Vec3::Y)
            .rotation;
        let first = from.rotation().slerp(middle, gone);
        let second = middle.slerp(to.rotation(), gone);
        Some(Seen {
            part: number,
            eye,
            rotation: first.slerp(second, gone),
            hour: Some(from.hour + (to.hour - from.hour) * gone),
        })
    }
}

/// Adds the keys and the flight. The views are in [`Round`].
#[derive(Debug, Clone, Copy)]
pub struct TourPlugin;

impl Plugin for TourPlugin {
    fn build(&self, app: &mut App) {
        let action = |name, label, about, key| {
            let id = ActionId::new(name);
            ActionDef::button(id, InputContext::Play, label, about, key).told()
        };
        let actions = [
            action(
                NEXT,
                "Next view",
                "Goes to the next view of the town.",
                "key:PageDown",
            ),
            action(
                LAST,
                "Previous view",
                "Goes to the view before this one.",
                "key:PageUp",
            ),
            action(
                FLY,
                "Tour",
                "Flies along all views of the town. Again, or when you walk, it ends.",
                "key:KeyT",
            ),
        ];
        declare_actions(app, actions);
        let keys = keys.after(Stage::Input).before(go);
        let fly = fly.after(moves).before(CameraSystems);
        app.init_resource::<Round>()
            .add_systems(Update, (keys, fly));
    }
}

/// Hears the three keys.
fn keys(
    acts: Res<'_, Acts>,
    mut round: ResMut<'_, Round>,
    mut guide: ResMut<'_, Guide>,
    mut notes: ResMut<'_, Notes>,
) {
    for act in &acts.0 {
        let Act::Change(action, ActionChange::Pressed) = act else {
            continue;
        };
        let is = |name| *action == ActionId::new(name);
        let count = round.sights.len();
        let to = match round.at {
            _ if count == 0 => None,
            None if is(NEXT) => Some(0),
            None if is(LAST) => Some(count - 1),
            Some(at) if is(NEXT) => Some((at + 1) % count),
            Some(at) if is(LAST) => Some((at + count - 1) % count),
            _ => None,
        };
        if let Some(to) = to {
            round.flight = None;
            round.at = Some(to);
            guide.goes_to(round.sights[to].stop);
            notes.tell(round.text(to));
        } else if is(FLY) && count > 0 && round.flight.is_none() {
            let route = Route::through(&round.sights, TOUR);
            guide.goes_to(route.stops[0].1);
            guide.is_shown_around = true;
            round.flight = Some(Flight {
                route,
                begins: None,
                part: None,
                set: Tick(0),
            });
        } else if is(FLY) && count > 0 {
            ends(&mut round, &mut guide);
        } else if [NEXT, LAST, FLY].into_iter().any(is) {
            notes.tell("There are no views here.");
        }
    }
}

/// The flight ends, and the player stands at the view that he saw last.
fn ends(round: &mut Round, guide: &mut Guide) {
    let at = round.at.unwrap_or(0);
    round.flight = None;
    guide.goes_to(round.sights[at].stop);
}

/// How things are in this frame.
#[derive(SystemParam)]
struct Now<'w> {
    own: Res<'w, OwnBody>,
    frame: Res<'w, Frame>,
    settings: Res<'w, Settings>,
}

/// Takes the camera along the route.
fn fly(
    mut round: ResMut<'_, Round>,
    mut guide: ResMut<'_, Guide>,
    mut free: ResMut<'_, FreeCamera>,
    mut notes: ResMut<'_, Notes>,
    now: Now<'_>,
    game: Option<ResMut<'_, RunningGame>>,
) {
    let round = &mut *round;
    let (Some(flight), Some(mut game)) = (&mut round.flight, game) else {
        return;
    };
    if guide.has_left() {
        ends(round, &mut guide);
        return;
    }
    let tick = game.next_tick();
    if flight.begins.is_none() && guide.is_there() {
        flight.begins = Some(tick);
    }
    let Some(begins) = flight.begins else {
        return;
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "a flight has a few thousand ticks"
    )]
    let seconds = (tick.0.saturating_sub(begins.0) as f32 + now.frame.fraction)
        / now.settings.get(TICKS_PER_SECOND) as f32;
    let Some(seen) = flight.route.after(seconds) else {
        ends(round, &mut guide);
        return;
    };
    let part = flight.route.parts[seen.part];
    let (number, stop) = flight.route.stops[part.to];
    let mut tell = |command| {
        let _ = send(&mut game, tick, command);
    };
    if let Some(hour) = seen.hour.filter(|_| flight.set != tick) {
        flight.set = tick;
        tell(TimeCommand::from(set_hour::Command { hour }).into());
    }
    if flight.part.replace(seen.part) != Some(seen.part) {
        if part.from == part.to {
            // Into another space there is no way, so the player goes there at once.
            let is_cut = seen.part > 0 && flight.route.parts[seen.part - 1].to != part.to;
            if is_cut {
                guide.goes_to(stop);
                guide.is_shown_around = true;
            }
            round.at = Some(number);
            let text = round.text(number);
            notes.tell(text);
        } else if let (Some(weather), Some(player)) = (stop.weather, now.own.id()) {
            // Whoever flies there sees how it changes.
            let order = Order::Weather(weather);
            tell(WeatherCommand::from(order::Command { player, order }).into());
        }
    }
    let mut camera = stop.camera(&now.settings);
    camera.place = seen.eye;
    camera.rotation = seen.rotation;
    free.0 = Some((camera, stop.space));
}

#[cfg(test)]
mod tests {
    use nvdata_resolve::FormId;
    use nvsim_world::Space;

    use super::*;

    fn sight(name: &str, hour: f32, space: u32, x: f32) -> Sight {
        let eye = Vec3::new(x, 1.7, 0.0);
        let stop = Stop {
            eye,
            looks_at: eye + Vec3::NEG_Z * 10.0,
            lens: None,
            space: Space::World(FormId::from_parts(0, space).unwrap()),
            hour,
            weather: None,
        };
        let shows = String::new();
        Sight {
            name: name.to_owned(),
            shows,
            stop,
        }
    }

    #[test]
    fn a_flight_goes_through_one_day_over_the_roofs_and_is_as_long_as_it_should_be() {
        let sights = [
            sight("evening", 19.0, 1, 0.0),
            sight("morning", 7.0, 1, 100.0),
            sight("room", 12.0, 2, 0.0),
            sight("forenoon", 9.0, 1, 0.0),
        ];
        let route = Route::through(&sights, TOUR);
        let order: Vec<_> = route.stops.iter().map(|(number, _)| *number).collect();
        assert_eq!(order, [1, 3, 2, 0]);
        // It stays four times, and flies once: the room is another space.
        let flights: Vec<_> = route
            .parts
            .iter()
            .filter(|part| part.from != part.to)
            .collect();
        assert_eq!((route.parts.len(), flights.len()), (5, 1));
        assert!(route.after(TOUR - 0.01).is_some() && route.after(TOUR + 0.01).is_none());

        let flight = flights[0];
        let seen = |share: f32| route.after(flight.begins + flight.seconds * share).unwrap();
        let (first, middle, last) = (seen(0.0), seen(0.5), seen(1.0 - 1e-4));
        assert!(first.eye.distance(stays(&sights[1].stop, 1.0)) < 0.01);
        assert!(last.eye.distance(sights[3].stop.eye) < 0.01);
        assert!((middle.eye.x - 50.0).abs() < 1.0 && middle.eye.y > 12.0);
        assert!((middle.hour.unwrap() - 8.0).abs() < 0.01);
        assert!(last.rotation.angle_between(sights[3].stop.rotation()) < 0.01);

        // Nothing jumps: in a sixtieth of a second the camera never goes farther than a car.
        let mut before = route.after(0.0).unwrap();
        for number in 1..u16::MAX {
            let now = route.after(f32::from(number) / 60.0).unwrap();
            if now.part == 2 {
                break;
            }
            assert!(now.eye.distance(before.eye) < 0.9, "{number}");
            assert!(
                now.rotation.angle_between(before.rotation) < 0.05,
                "{number}"
            );
            before = now;
        }
    }
}
