// SPDX-License-Identifier: GPL-3.0-only

//! The sky of an app without a picture: what the scene gets, and when.

use bevy::app::App;
use bevy::math::Vec3;
use nvbase_digest::Sha256;
use nvengine_loop::LoopPlugins;
use nvengine_render::{LightState, SkyState};
use nvengine_settings::SettingsPlugins;
use nvplay_contract::describe::SettingValue;
use nvsim_almanac::{altitude, refracted, turn};

use super::*;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((SettingsPlugins, LoopPlugins, SkyPlugins))
        .init_resource::<CameraState>();
    app
}

fn at(seconds: f64) -> SkyTime {
    SkyTime(Some(Civil::new(2281, 10, 19, seconds).unwrap()))
}

fn switch(app: &mut App, on: bool) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    settings.set(REAL.name(), SettingValue::Bool(on)).unwrap();
}

/// The sky after one more frame.
fn sky(app: &mut App) -> Option<Arc<SkyState>> {
    app.update();
    app.world().resource::<Sky>().0.clone()
}

/// An app that shows the real sky at this second of the day.
fn real(seconds: f64) -> App {
    let mut app = app();
    app.insert_resource(at(seconds));
    app
}

/// The sky with this number for a setting.
fn with(app: &mut App, key: SettingKey<i64>, number: i64) -> SkyState {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let number = SettingValue::Integer(number);
    settings.set(key.name(), number).unwrap();
    SkyState::clone(&sky(app).unwrap())
}

#[test]
fn the_map_of_the_moon_is_the_file_that_nasa_publishes() {
    // The same number is in `notices/nasa-svs/NOTICE.md`.
    let published = "f7130a1822681fa7512d7dcfd40db8c10b9ba4f06777910348698260ed7a2170";
    assert_eq!(Sha256::of(MOON_MAP).to_hex(), published);
}

#[test]
fn the_sky_is_the_real_one_as_soon_as_there_is_a_date_and_until_it_is_switched_off() {
    let mut app = app();
    assert_eq!(sky(&mut app), None);
    app.insert_resource(at(0.0));
    assert!(sky(&mut app).is_some());
    app.insert_resource(SkyTime(None));
    assert_eq!(sky(&mut app), None);
    app.insert_resource(at(0.0));
    assert!(sky(&mut app).is_some());
    switch(&mut app, false);
    assert_eq!(sky(&mut app), None);
}

#[test]
fn a_sky_that_a_program_made_itself_stays_while_the_real_one_is_off() {
    let own = sky(&mut real(0.0));
    let mut app = app();
    switch(&mut app, false);
    app.insert_resource(Sky(own.clone()));
    assert_eq!(sky(&mut app), own);
    // The real one takes its place.
    app.insert_resource(at(40_000.0));
    switch(&mut app, true);
    assert_ne!(sky(&mut app), own);
    // One that the program shows in the frame in which the real one goes off stays too.
    app.insert_resource(Sky(own.clone()));
    switch(&mut app, false);
    assert_eq!(sky(&mut app), own);
    assert_eq!(sky(&mut app), own);
}

#[test]
fn a_player_reads_in_the_settings_whose_pictures_these_are() {
    let app = app();
    let settings = app.world().resource::<Settings>();
    let about = &settings.defs().get(REAL.name()).unwrap().about;
    assert!(about.contains(MOON_CREDIT));
    assert!(MOON_CREDIT.contains("NASA's Scientific Visualization Studio"));
}

#[test]
fn it_is_the_same_sky_until_it_turned_enough_to_be_seen() {
    let mut app = real(1000.0);
    let first = sky(&mut app).unwrap();
    let same = |app: &mut App| Arc::ptr_eq(&first, &sky(app).unwrap());
    assert!(same(&mut app));
    app.insert_resource(at(1001.0));
    assert!(same(&mut app));
    // Back is as far as on.
    app.insert_resource(at(999.0));
    assert!(same(&mut app));
    app.insert_resource(at(500.0));
    assert!(!same(&mut app));
    app.insert_resource(at(1000.0));
    let first = sky(&mut app).unwrap();
    app.insert_resource(at(1002.0));
    let second = sky(&mut app).unwrap();
    assert!(!Arc::ptr_eq(&first, &second));
    // The list of the stars goes with it as it is.
    assert!(Arc::ptr_eq(&first.stars, &second.stars));
    // Through a lens less of a turn is seen.
    let mut camera = app.world_mut().resource_mut::<CameraState>();
    camera.field_of_view /= 50.0;
    app.insert_resource(at(1002.1));
    assert!(!Arc::ptr_eq(&second, &sky(&mut app).unwrap()));
}

#[test]
fn another_place_and_another_year_have_another_sky() {
    let mut app = real(1000.0);
    let vegas = sky(&mut app).unwrap();
    let washington = PLACES[1].0.to_owned();
    let mut settings = app.world_mut().resource_mut::<Settings>();
    settings
        .set(PLACE.name(), SettingValue::Text(washington))
        .unwrap();
    let washington = sky(&mut app).unwrap();
    assert!(
        vegas
            .from_stars
            .y_axis
            .distance(washington.from_stars.y_axis)
            > 0.1
    );
    assert!(Arc::ptr_eq(&vegas.stars, &washington.stars));
    app.insert_resource(SkyTime(Civil::new(2282, 1, 1, 0.0).ok()));
    assert!(!Arc::ptr_eq(&vegas.stars, &sky(&mut app).unwrap().stars));
}

#[test]
fn everything_is_where_the_almanac_says_as_the_air_shows_it() {
    let civil = at(63_000.0).0.unwrap();
    let real = nvsim_almanac::Sky::at(civil, Place::LAS_VEGAS);
    let shown = sky(&mut real_at(civil)).unwrap();
    let single = |direction: [f64; 3]| bevy::math::DVec3::from_array(direction).as_vec3();
    for (is, says) in [
        (shown.sun.direction, real.sun),
        (shown.moon.direction, real.moon.body),
        (shown.planets[1].direction, real.planets[1].1),
    ] {
        assert!(is.distance(single(refracted(says.direction))) < 1e-6);
        assert!((is.length() - 1.0).abs() < 1e-6);
    }
    // A point of the map and a star go the same way as in the almanac, which has rows and not columns.
    let point = [0.36, 0.48, 0.8];
    let turned = |by| single(turn(by, point));
    let point = single(point);
    assert!((shown.moon.from_map * point).distance(turned(&real.moon.from_map)) < 1e-6);
    assert!((shown.from_stars * point).distance(turned(&real.from_stars)) < 1e-6);
    // The side of the moon that is seen has its longitude 0 near the middle.
    let middle = shown.moon.from_map.transpose() * -shown.moon.direction;
    assert!(middle.dot(Vec3::X) > 0.98, "{middle}");
}

#[test]
fn a_larger_sun_or_moon_is_only_drawn_larger() {
    let civil = at(63_000.0).0.unwrap();
    let almanac = nvsim_almanac::Sky::at(civil, Place::LAS_VEGAS);
    let mut app = real_at(civil);
    let before = with(&mut app, SUN_SIZE, 1);
    let real = with(&mut app, MOON_SIZE, 1);
    #[allow(clippy::cast_possible_truncation, reason = "it is a small angle")]
    let radius = |of: f64, is: f32| (is - of as f32).abs() < 1e-7;
    assert!(radius(almanac.sun.angular_radius, real.sun.radius));
    assert!(radius(almanac.moon.body.angular_radius, real.moon.radius));
    // What starts is larger, and the two have a setting each.
    assert!(before.moon.radius > 2.0 * real.moon.radius);
    let sun = with(&mut app, SUN_SIZE, 7);
    let moon = with(&mut app, MOON_SIZE, 3);
    assert!((sun.sun.radius / real.sun.radius - 7.0).abs() < 1e-4);
    assert!((moon.moon.radius / real.moon.radius - 3.0).abs() < 1e-4);
    // Nothing else is another one: not the light on the ground, nor the phase and the side that is seen.
    let mut same = moon;
    (same.sun.radius, same.moon.radius) = (real.sun.radius, real.moon.radius);
    assert_eq!(same, real);
}

#[test]
fn stronger_stars_make_the_bright_ones_larger_and_nothing_else() {
    let mut app = real(0.0);
    let [points, strong] = [100, 250].map(|percent| with(&mut app, STARS, percent));
    assert_eq!(points.starlight.growth, 0.0);
    assert!(strong.starlight.growth > 0.0);
    assert!(strong.starlight.strength > points.starlight.strength);
    assert_eq!(strong.starlight.faintest, points.starlight.faintest);
    assert_eq!(with(&mut app, STARS, 0).starlight.strength, 0.0);
    let same = SkyState {
        starlight: points.starlight,
        ..strong
    };
    assert_eq!(same, points);
}

fn real_at(civil: Civil) -> App {
    let mut app = real(0.0);
    app.insert_resource(SkyTime(Some(civil)));
    app
}

/// The sky over Las Vegas for a player who changed no setting.
fn without_stars(civil: Civil) -> SkyState {
    let settings = app();
    let taste = taste(settings.world().resource::<Settings>());
    state::sky(civil, Place::LAS_VEGAS, Arc::new([]), taste)
}

#[test]
fn the_light_goes_out_before_it_comes_from_somewhere_else() {
    let mut before: Option<LightState> = None;
    let mut changes = 0;
    // Two weeks around a full moon, every four minutes.
    for step in 0..14 * 24 * 15_u32 {
        let (day, second) = (20 + step / 360, step % 360 * 240);
        // The month has 31 days.
        let (month, day) = if day > 31 { (11, day - 31) } else { (10, day) };
        let day = u8::try_from(day).unwrap();
        let civil = Civil::new(2281, month, day, f64::from(second)).unwrap();
        let light = without_stars(civil).light;
        if let Some(before) = before.filter(|before| light.from.distance(before.from) > 0.1) {
            changes += 1;
            let most = light.direct.max(before.direct).max_element();
            // A hundredth of that at noon.
            assert!(most < 20.0, "{civil:?}: {most}");
        }
        before = Some(light);
    }
    assert!(changes >= 14, "{changes}");
}

#[test]
fn the_light_on_the_ground_comes_from_the_sun_by_day_and_from_the_moon_at_night() {
    let mut lights = [0, 0, 0];
    for hour in 0..24 * 30_u32 {
        let day = u8::try_from(1 + hour / 24).unwrap();
        let civil = Civil::new(2281, 10, day, f64::from(hour % 24) * 3600.0).unwrap();
        let sky = without_stars(civil);
        let light = sky.light;
        let up = |direction: Vec3| altitude(direction.as_dvec3().to_array()) > -0.02;
        if light.direct == Vec3::ZERO {
            lights[0] += 1;
        } else if light.from == sky.sun.direction {
            assert!(up(sky.sun.direction));
            lights[1] += 1;
        } else {
            assert_eq!(light.from, sky.moon.direction);
            assert!(up(sky.moon.direction) && !up(sky.sun.direction));
            lights[2] += 1;
        }
        assert!(light.around.min_element() > 0.0, "nobody can see anything");
    }
    // About half of the hours are day, and the moon is up in about half of the nights.
    assert!(lights.iter().all(|hours| *hours > 100), "{lights:?}");
}
