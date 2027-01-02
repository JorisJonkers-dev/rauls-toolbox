// SPDX-License-Identifier: GPL-3.0-only

//! The sky of a made-up game of each kind. Its plugins have the names of the real ones, by which a game is known, and
//! nothing in them but the hour at which it begins. One test has a plugin of a made-up name, and whoever starts it
//! hands over the day on which its world begins.

use std::time::Duration;

use bevy::app::App;
use bevy::time::TimeUpdateStrategy;
use nvengine_loop::LoopPlugins;
use nvengine_render::{CameraState, Sky};
use nvengine_settings::{Settings, SettingsPlugins};
use nvplay_contract::describe::SettingValue;
use nvplay_contract::game::{PLAYED, Played};
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::script::a_global;
use nvsim_testkit::{Plugins, id, schema};
use nvsim_time::FirstDay;
use nvsim_time::commands::{pass, set_hour, set_scale};

use super::*;
use crate::{PLACE, PLACES, SkyPlugins, SkyTime};

/// The hour at which each of these games begins.
const HOUR: f32 = 10.0;
/// A mod that is the last plugin of each game.
const MOD: &str = "Lamps.esp";

/// The plugins of what is played, with the mod.
fn plugins_of(played: &Played) -> Vec<&'static str> {
    let main_files = played.games.iter().map(|game| game.own().main_file);
    main_files.chain(played.known_by).chain([MOD]).collect()
}

/// The parts with which a simulation starts from these plugins.
fn setup(plugins: &Plugins) -> Setup<'_> {
    Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    }
}

/// A new game of this kind.
fn game(played: &Played) -> RunningGame {
    let hour = [a_global(0x30, b'f', HOUR).sub(b"EDID", b"GameHour\0")];
    let names = plugins_of(played);
    let all: Vec<_> = (0..)
        .zip(&names)
        .map(|(number, &name)| (name, &[][..], if number == 0 { &hour[..] } else { &[] }))
        .collect();
    let plugins = Plugins::new(&all);
    let day = played.first_day;
    let first_day = FirstDay::new(day.year, day.month, day.day).unwrap();
    let started = Simulation::start_on(first_day, setup(&plugins), |plugin| plugins.open(plugin));
    RunningGame::new(started.unwrap().0)
}

/// A world of one made-up plugin, on a day that whoever starts it hands over: 4 May 2281, whose midnight has a full
/// moon over Las Vegas, the place of the first game of the table. Its globals name only the hour.
fn made_up() -> RunningGame {
    let hour = [a_global(0x30, b'f', HOUR).sub(b"EDID", b"GameHour\0")];
    let all = [("MadeUp.esm", &[][..], &hour[..])];
    let plugins = Plugins::new(&all);
    let first_day = FirstDay::new(2281, 5, 4).unwrap();
    let started = Simulation::start_on(first_day, setup(&plugins), |plugin| plugins.open(plugin));
    RunningGame::new(started.unwrap().0)
}

/// An app in which this game runs, seen from here.
fn app(game: RunningGame, space: Option<Space>) -> App {
    let mut app = App::new();
    app.add_plugins((SettingsPlugins, LoopPlugins, SkyPlugins))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .init_resource::<CameraState>()
        .insert_resource(CameraSpace(space))
        .insert_resource(game);
    app.update();
    app
}

/// Where the sky of the picture is seen from when it is that of this time.
fn seen_from(app: &App, civil: Civil) -> Place {
    let shown = app.world().resource::<Sky>().0.clone().unwrap();
    let is_that_of = |place: Place| {
        let real = nvsim_almanac::Sky::at(civil, place);
        [
            (shown.sun.direction, real.sun),
            (shown.moon.direction, real.moon.body),
        ]
        .into_iter()
        .all(|(drawn, body)| {
            let real = nvsim_almanac::refracted(body.direction);
            drawn.as_dvec3().distance(real.into()) < 1e-6
        })
    };
    let mut fitting = PLACES
        .into_iter()
        .filter(|(_, place)| is_that_of(*place))
        .map(|(_, place)| place);
    let place = fitting.next();
    assert_eq!(fitting.next(), None, "the two places have different skies");
    place.expect("the sky is that of this time in one of the places")
}

fn civil(year: i32, month: u8, day: u8, hour: f64) -> Civil {
    Civil::new(year, month, day, hour * 3600.0).unwrap()
}

/// Goes to this space and shows a frame.
fn go(app: &mut App, space: Space) {
    app.insert_resource(CameraSpace(Some(space)));
    app.update();
}

fn choose(app: &mut App, place: &str) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let place = SettingValue::Text(place.to_owned());
    settings.set(PLACE.name(), place).unwrap();
}

/// The day on which each game of the table begins, at the hour of its plugins.
fn begins() -> [Civil; 3] {
    let hour = f64::from(HOUR);
    [
        civil(2281, 10, 13, hour),
        civil(2277, 8, 17, hour),
        civil(2277, 8, 17, hour),
    ]
}

#[test]
fn every_game_of_the_table_has_a_place_with_a_name() {
    for game in Game::ALL {
        assert!(Place::named(game.own().sky_place).is_some());
    }
}

#[test]
fn a_new_game_of_each_kind_has_the_sun_and_the_moon_of_its_day_and_its_place() {
    let places = [Place::LAS_VEGAS, Place::WASHINGTON, Place::LAS_VEGAS];
    for ((played, begins), place) in PLAYED.iter().zip(begins()).zip(places) {
        // Nobody says yet where the camera is, or it is in the worldspace of the main file or of a mod.
        let of_a_mod = u32::try_from(plugins_of(played).len() - 1).unwrap();
        let world = |slot| Some(Space::World(id(slot, 0x20)));
        for space in [None, world(0), world(of_a_mod)] {
            let app = app(game(played), space);
            assert_eq!(
                seen_from(&app, begins),
                place,
                "{} in {space:?}",
                played.name
            );
        }
    }
}

#[test]
fn with_both_games_in_one_the_place_follows_the_worldspace_and_a_room_keeps_it() {
    let [_, _, both] = &PLAYED;
    let [_, _, begins] = begins();
    let [first, second, of_a_mod] = [0, 1, 3].map(|slot| id(slot, 0x20));
    let mut app = app(game(both), Some(Space::World(first)));
    let mut seen = |space| {
        go(&mut app, space);
        seen_from(&app, begins)
    };
    assert_eq!(seen(Space::World(second)), Place::WASHINGTON);
    assert_eq!(seen(Space::Inside(first)), Place::WASHINGTON);
    assert_eq!(seen(Space::Inside(of_a_mod)), Place::WASHINGTON);
    assert_eq!(seen(Space::World(of_a_mod)), Place::LAS_VEGAS);
    assert_eq!(seen(Space::Inside(second)), Place::LAS_VEGAS);
    // One that no plugin has counts to the game that runs, like that of a mod.
    assert_eq!(seen(Space::World(second)), Place::WASHINGTON);
    assert_eq!(seen(Space::World(id(9, 0x20))), Place::LAS_VEGAS);
}

#[test]
fn a_game_that_is_loaded_in_a_room_has_the_sky_of_the_game_that_brought_it() {
    let [_, _, both] = &PLAYED;
    let [_, _, begins] = begins();
    let room = Space::Inside(id(1, 0x20));
    for camera_comes_late in [false, true] {
        let mut app = app(game(both), Some(Space::World(id(0, 0x20))));
        app.update();
        let mut running = app.world_mut().resource_mut::<RunningGame>();
        let save = running.save().unwrap();
        running.load(save).unwrap();
        if camera_comes_late {
            app.update();
            assert_eq!(seen_from(&app, begins), Place::LAS_VEGAS);
        }
        go(&mut app, room);
        assert_eq!(seen_from(&app, begins), Place::WASHINGTON);
    }
}

#[test]
fn the_sky_turns_with_the_clock_of_the_game() {
    let [new_vegas, ..] = &PLAYED;
    let mut app = app(game(new_vegas), None);
    let mut running = app.world_mut().resource_mut::<RunningGame>();
    let night = nvsim_time::TimeCommand::from(pass::Command {
        hours: 14.0 + 18.5 * 24.0,
    });
    running.send(CommandSource::Lab, night).unwrap();
    // Two ticks, so half a minute of the game after the night has begun.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        34,
    )));
    app.update();
    let sky = *app.world().resource::<GameSky>();
    let time = sky.time.unwrap();
    assert_eq!((time.year(), time.month(), time.day()), (2281, 11, 1));
    let expected = 12.0 * 3600.0 + 1.0;
    assert!((time.seconds() - expected).abs() < 0.1, "{time:?}");
    seen_from(&app, time);
}

#[test]
fn a_program_can_show_another_time_and_a_player_can_choose_another_place() {
    let [new_vegas, ..] = &PLAYED;
    let [begins, ..] = begins();
    let mut app = app(game(new_vegas), None);
    choose(&mut app, "washington");
    app.update();
    assert_eq!(seen_from(&app, begins), Place::WASHINGTON);
    let other = civil(2290, 5, 1, 3.0);
    app.insert_resource(SkyTime(Some(other)));
    app.update();
    assert_eq!(seen_from(&app, other), Place::WASHINGTON);
    app.insert_resource(SkyTime(None));
    choose(&mut app, "game");
    app.update();
    assert_eq!(seen_from(&app, begins), Place::LAS_VEGAS);
}

#[test]
fn without_a_game_or_in_a_year_that_the_almanac_does_not_know_the_sky_is_the_plain_one() {
    let [_, fallout3, _] = &PLAYED;
    let mut app = app(game(fallout3), None);
    assert!(app.world().resource::<Sky>().0.is_some());
    let place = |app: &App| app.world().resource::<GameSky>().place;
    assert_eq!(place(&app), Place::WASHINGTON);
    let mut running = app.world_mut().resource_mut::<RunningGame>();
    let far = nvsim_time::TimeCommand::from(pass::Command {
        hours: 750.0 * 365.0 * 24.0,
    });
    running.send(CommandSource::Lab, far).unwrap();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        17,
    )));
    app.update();
    assert!(app.world().resource::<Sky>().0.is_none());

    app.world_mut().remove_resource::<RunningGame>();
    app.update();
    assert!(app.world().resource::<Sky>().0.is_none());
    assert_eq!(*app.world().resource::<GameSky>(), GameSky::default());
}

#[test]
fn a_world_that_begins_on_the_day_of_a_full_moon_has_one_in_its_sky_at_midnight() {
    let mut app = app(made_up(), None);
    // Whoever starts the world hands over the day, so the clock of the game shows it from the first frame on.
    let sky = *app.world().resource::<GameSky>();
    let begun = sky.time.map(|time| (time.year(), time.month(), time.day()));
    assert_eq!(begun, Some((2281, 5, 4)));
    // Midnight of that day, with the clock standing still.
    let mut running = app.world_mut().resource_mut::<RunningGame>();
    let still = nvsim_time::TimeCommand::from(set_scale::Command { scale: 0.0 });
    running.send(CommandSource::Lab, still).unwrap();
    let midnight = nvsim_time::TimeCommand::from(set_hour::Command { hour: 0.0 });
    running.send(CommandSource::Lab, midnight).unwrap();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        34,
    )));
    app.update();
    app.update();
    let sky = *app.world().resource::<GameSky>();
    let time = sky.time.unwrap();
    assert_eq!((time.year(), time.month(), time.day()), (2281, 5, 4));
    assert_eq!(time.seconds(), 0.0);
    // The almanac has a full moon above the horizon at that midnight, and the sky that is drawn is its sky.
    let real = nvsim_almanac::Sky::at(time, sky.place);
    assert_eq!(real.moon.phase, nvsim_almanac::Phase::Full);
    assert!(nvsim_almanac::altitude(real.moon.body.direction) > 0.0);
    assert_eq!(seen_from(&app, time), Place::LAS_VEGAS);
}
