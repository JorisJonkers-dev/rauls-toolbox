// SPDX-License-Identifier: GPL-3.0-only

//! The light of made-up weathers. What it has to be is worked out by hand from the numbers of the weather.

use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_loop::{LoopPlugins, Stage};
use nvengine_render::{CameraState, Sky, SkyState};
use nvengine_settings::{SettingValue, Settings, SettingsPlugins};
use nvsim_almanac::{Civil, Place, refracted};
use nvsim_core::{EventSeq, Grants, Tick};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{Plugins, id, schema};

use super::*;
use crate::state::sun_place;
use crate::tests::without_stars;
use crate::{SkyPlugins, SkyTime, WeatherNow};

/// Two weathers of the made-up game: one with a strong sun, and one with none.
const CLEAR: u32 = 0x10;
const DARK: u32 = 0x11;
/// A worldspace, and one without a weather.
const WORLD: u32 = 0x20;
const OTHER: u32 = 0x21;
/// A region that is clear three times of four, one that is dark as often, and one that says nothing of a weather.
const CLEAR_REGION: u32 = 0x30;
const DARK_REGION: u32 = 0x31;
const BARE: u32 = 0x32;

/// Grey colours, all of them black but for the light around and that of the sun at these times of the day.
fn grey(numbers: impl Fn(TimeOfDay) -> [f32; 2]) -> Colours {
    use TimeOfDay::{Day, Midnight, Night, Noon, Sunrise, Sunset};
    let mut colours = Colours {
        kinds: [[Vec3::ZERO; TIMES]; KINDS],
        fog: [None; 2],
        cover: 0.0,
        spread: 0.0,
        glare: 0.0,
    };
    for time in [Sunrise, Day, Sunset, Night, Noon, Midnight] {
        let [around, sun] = numbers(time).map(Vec3::splat);
        colours.kinds[ColorKind::Around as usize][time as usize] = around;
        colours.kinds[ColorKind::Sunlight as usize][time as usize] = sun;
    }
    colours
}

/// The numbers that a white surface shows on a screen: in the shade, and when it faces what gives the light.
fn shows(around: Vec3, direct: Vec3) -> [Vec3; 2] {
    let shade = around * LightState::OF_A_SKY / LampState::WHITE;
    let in_the_light = shade + direct / PI / LampState::WHITE;
    [shade, in_the_light].map(|light| light.powf(1.0 / 2.2))
}

/// The same by the sun of a weather.
fn by_day(light: &WeatherLight) -> [Vec3; 2] {
    shows(light.around, light.sun)
}

#[track_caller]
fn is(shown: Vec3, expected: Vec3) {
    assert!(shown.distance(expected) < 1e-4, "{shown} for {expected}");
}

const fn sun(height: f32, highest: f32, rises: bool) -> SunPlace {
    SunPlace {
        height,
        highest,
        lowest: -40.0,
        rises,
    }
}

#[test]
fn a_white_surface_shows_the_numbers_of_the_weather_added_up() {
    let light = grey(|_| [0.25, 0.5]).light(sun(30.0, 50.0, true));
    // 0.25 to the power of 2.2 is 0.047366, and 0.75 to that power 0.53105. White is 998.0957 candela per square metre.
    is(light.around / 100.0, Vec3::splat(1.0450));
    is(light.sun / 1000.0, Vec3::splat(1.516_66));
    let [shade, in_the_sun] = by_day(&light);
    is(shade, Vec3::splat(0.25));
    is(in_the_sun, Vec3::splat(0.75));
    // More than white stays more than white, so a dark texture shows it.
    let bright = grey(|_| [0.6, 0.8]).light(sun(30.0, 50.0, true));
    is(by_day(&bright)[1], Vec3::splat(1.4));
}

#[test]
fn each_colour_has_its_own_number() {
    let mut colours = grey(|_| [0.0; 2]);
    let (around, of_the_sun) = (Vec3::new(0.2, 0.4, 0.6), Vec3::new(0.7, 0.3, 0.1));
    colours.kinds[ColorKind::Around as usize] = [around; TIMES];
    colours.kinds[ColorKind::Sunlight as usize] = [of_the_sun; TIMES];
    let [shade, in_the_sun] = by_day(&colours.light(sun(5.0, 50.0, false)));
    is(shade, around);
    is(in_the_sun, around + of_the_sun);
}

#[test]
fn the_height_of_the_sun_chooses_between_the_times_of_the_day() {
    use TimeOfDay::{Day, Midnight, Night, Noon, Sunrise, Sunset};
    let colours = grey(|time| {
        let around = match time {
            Sunrise => 0.1,
            Day => 0.5,
            Sunset => 0.3,
            Noon => 0.7,
            Night => 0.9,
            Midnight => 1.1,
        };
        [around, 0.0]
    });
    for (height, highest, rises, expected) in [
        // Just above the horizon are the colours of the rising and of the setting sun.
        (2.0, 60.0, true, 0.1),
        (2.0, 60.0, false, 0.3),
        // Half of the way to 14 degrees, and there.
        (8.0, 60.0, true, 0.3),
        (8.0, 60.0, false, 0.4),
        (14.0, 60.0, true, 0.5),
        (14.0, 60.0, false, 0.5),
        // Half of the way to the highest place of the day, and there.
        (37.0, 60.0, true, 0.6),
        (60.0, 60.0, false, 0.7),
        // In a winter in the north the day never gets to its noon, and the colours of its rising and of its
        // setting sun meet at its highest point.
        (8.0, 9.0, true, 0.4778),
        (8.0, 9.0, false, 0.4889),
        (9.0, 9.0, true, 0.5),
        (9.0, 9.0, false, 0.5),
        (14.5, 14.5, true, 0.6),
        // Half of the way from there to the night, at its beginning, half of the way to its middle, and there.
        (-3.0, 60.0, true, 0.5),
        (-3.0, 60.0, false, 0.6),
        (-8.0, 60.0, false, 0.9),
        (-24.0, 60.0, true, 1.0),
        (-40.0, 60.0, true, 1.1),
    ] {
        let light = colours.light(sun(height, highest, rises));
        let [shade, _] = by_day(&light);
        assert!(
            (shade.x - expected).abs() < 1e-4,
            "{shade} for {expected} at {height}"
        );
    }
}

#[test]
fn the_night_and_its_middle_are_among_the_times_of_what_counts_at_night() {
    use TimeOfDay::{Day, Midnight, Night, Noon, Sunrise, Sunset};
    for (height, rises, expected) in [
        (50.0, false, [(Noon, 1.0), (Day, 0.0)]),
        (8.0, true, [(Day, 0.5), (Sunrise, 0.5)]),
        (2.0, true, [(Day, 0.0), (Sunrise, 1.0)]),
        // Half of the way from 2 degrees above the horizon to 8 below it.
        (-3.0, true, [(Sunrise, 0.5), (Night, 0.5)]),
        (-3.0, false, [(Sunset, 0.5), (Night, 0.5)]),
        // Half of the way to the lowest place of the night, and there.
        (-24.0, false, [(Midnight, 0.5), (Night, 0.5)]),
        (-40.0, true, [(Midnight, 1.0), (Night, 0.0)]),
    ] {
        let times = sun(height, 50.0, rises).times_with_the_night();
        for ((time, share), (expected, of_it)) in times.into_iter().zip(expected) {
            assert_eq!(time, expected, "at {height}");
            assert!((share - of_it).abs() < 1e-6, "{times:?} at {height}");
        }
    }
}

#[test]
fn on_a_day_whose_sun_stays_low_the_light_does_not_jump_at_noon() {
    // The colours of the rising and of the setting sun are not alike, so a jump between them would be seen.
    let colours = grey(|time| match time {
        TimeOfDay::Sunrise => [0.1, 0.2],
        TimeOfDay::Day => [0.5, 0.6],
        TimeOfDay::Sunset => [0.3, 0.4],
        _ => [0.0, 0.0],
    });
    // A winter day on which the sun gets no higher than these degrees, and days whose sun stays at or
    // below the horizon. At the highest point the two sides of the noon give the same light, and just
    // below it nearly the same.
    for highest in [3.0, 7.0, 9.0, 13.0, 0.0, -6.0] {
        for below in [0.0, 0.01] {
            let height = highest - below;
            let [before, after] =
                [true, false].map(|rises| by_day(&colours.light(sun(height, highest, rises))));
            for (one, other) in before.iter().zip(after.iter()) {
                assert!(
                    (one - other).abs().max_element() < 0.01,
                    "{before:?} for {after:?} at {height} of {highest}"
                );
            }
        }
    }
}

#[test]
fn no_time_of_the_day_comes_or_goes_at_once() {
    for (place, month) in [
        (Place::LAS_VEGAS, 10),
        (Place::WASHINGTON, 6),
        (Place::WASHINGTON, 12),
    ] {
        let shares = (0..24 * 60).map(|minute| {
            let civil = Civil::new(2281, month, 13, f64::from(minute) * 60.0).unwrap();
            let mut shares = [0.0_f32; TIMES];
            for (time, share) in crate::state::sun_at(civil, place).times_with_the_night() {
                shares[time as usize] += share;
            }
            assert!((shares.iter().sum::<f32>() - 1.0).abs() < 1e-5);
            shares
        });
        let shares: Vec<_> = shares.collect();
        for (minute, two) in (0..).zip(shares.windows(2)) {
            let far = two[0].iter().zip(two[1]).map(|(one, two)| one - two);
            let most = far.fold(0.0, |most: f32, far| most.max(far.abs()));
            // At noon and at midnight the sun changes its side, and then none of the two counts.
            assert!(most < 0.03, "{month}: {two:?} at minute {minute}");
        }
        let most = |time: TimeOfDay| {
            let of_it = shares.iter().map(|shares| shares[time as usize]);
            of_it.fold(0.0, f32::max)
        };
        assert!(most(TimeOfDay::Noon) > 0.99 && most(TimeOfDay::Midnight) > 0.99);
        assert!(most(TimeOfDay::Sunrise) > 0.95 && most(TimeOfDay::Sunset) > 0.95);
    }
}

#[test]
fn the_sun_gets_as_high_on_a_day_as_it_says_all_day() {
    for (place, month, day) in [
        (Place::LAS_VEGAS, 10, 13),
        (Place::WASHINGTON, 8, 17),
        (Place::WASHINGTON, 12, 21),
        (Place::LAS_VEGAS, 6, 21),
    ] {
        let day = (0..24 * 12_u32).map(|step| {
            let civil = Civil::new(2281, month, day, f64::from(step) * 300.0).unwrap();
            let sky = nvsim_almanac::Sky::at(civil, place);
            let seen = Vec3::from_array(refracted(sky.sun.direction).map(|part| {
                #[allow(clippy::cast_possible_truncation, reason = "a part from -1 to 1")]
                let part = part as f32;
                part
            }));
            sun_place(seen, place)
        });
        let day: Vec<SunPlace> = day.collect();
        let top = day
            .iter()
            .max_by(|one, other| one.height.total_cmp(&other.height))
            .unwrap();
        for now in day.iter().filter(|now| now.height > 1.0) {
            assert!((now.highest - top.height).abs() < 0.5, "{now:?} of {top:?}");
        }
        let lowest = day.iter().map(|now| now.height).fold(0.0, f32::min);
        for now in day.iter().filter(|now| now.height < -2.0) {
            assert!((now.lowest - lowest).abs() < 0.5, "{now:?} of {lowest}");
        }
        // It rises until then, and not after it.
        let ups = day.iter().filter(|now| now.height > 1.0 && now.rises);
        let ways: Vec<f32> = ups.map(|now| now.height).collect();
        assert!(ways.is_sorted() && ways.len() > 30, "{ways:?}");
    }
}

fn civil(minute: u32) -> Civil {
    Civil::new(2281, 10, 13, f64::from(minute) * 60.0).unwrap()
}

#[test]
fn a_weather_changes_the_light_and_nothing_of_the_sky() {
    let weather = grey(|_| [0.4, 0.7]);
    for hour in [0, 4, 7, 13, 16, 22] {
        let [without, with] =
            [None, Some(&weather)].map(|weather| without_stars(civil(hour * 60), weather));
        assert_ne!(with.light, without.light, "{hour}");
        let of_the_other = SkyState {
            light: without.light,
            is_of_weather: false,
            ..with.clone()
        };
        assert_eq!(of_the_other, without, "only the light is another one");
    }
}

#[test]
fn thick_clouds_make_the_air_that_of_the_weather_and_hide_the_sun() {
    let mut weather = grey(|_| [0.4, 0.7]);
    let (above, horizon) = (Vec3::new(0.3, 0.4, 0.5), Vec3::new(0.6, 0.5, 0.4));
    weather.kinds[ColorKind::SkyAbove as usize] = [above; TIMES];
    weather.kinds[ColorKind::Horizon as usize] = [horizon; TIMES];
    let shown = |light: Vec3| light.powf(1.0 / 2.2);
    for hour in [2, 7, 13] {
        let at = |cover: f32| {
            let weather = Colours { cover, ..weather };
            without_stars(civil(hour * 60), Some(&weather))
        };
        // The thickest clouds of a clear weather in both games, and the thinnest of the others.
        let [clear, grey] = [at(0.42), at(1.0)];
        assert_eq!(clear, at(0.0), "{hour}");
        assert_eq!(clear.clear, 1.0);
        assert_eq!(grey.clear, 0.0);
        assert!(shown(grey.air.overhead).distance(above) < 0.01, "{grey:?}");
        assert!(shown(grey.air.horizon).distance(horizon) < 0.01, "{grey:?}");
        assert_eq!((grey.air.glow_strength, grey.air.halo), (0.0, Vec3::ZERO));
        assert_eq!(grey.moon.glow, Vec3::ZERO);
        // The land has the light that the file says, and it comes from where it came from.
        assert_eq!(grey.light, clear.light);
        // Half of the way is between the two.
        let half = at(0.625);
        assert!((half.clear - 0.5).abs() < 1e-3, "{}", half.clear);
        let middle = clear.air.overhead.midpoint(grey.air.overhead);
        assert!(half.air.overhead.distance(middle) < 1e-3, "{half:?}");
    }
    // A weather that comes brings its clouds slowly, and they spread the light more and more.
    let thick = Colours {
        cover: 1.0,
        spread: 1.0,
        ..weather
    };
    let half = weather.toward(&thick, 0.5);
    let sky = without_stars(civil(13 * 60), Some(&half));
    assert_eq!((half.spread(), sky.spread), (0.5, 0.5));
    assert_eq!(without_stars(civil(13 * 60), None).spread, 0.0);
    let shares = [0.0, 0.25, 0.5, 0.75, 1.0].map(|share| weather.toward(&thick, share).clear());
    assert_eq!([shares[0], shares[4]], [1.0, 0.0]);
    assert!(shares.is_sorted_by(|one, next| one >= next), "{shares:?}");
}

#[test]
fn a_night_has_the_light_of_its_weather_and_the_moon_as_far_as_it_is_there() {
    let weather = grey(|time| match time {
        TimeOfDay::Night | TimeOfDay::Midnight => [0.2, 0.3],
        _ => [0.9, 0.9],
    });
    let at = |month: u8, day: u8| {
        let midnight = Civil::new(2281, month, day, 0.0).unwrap();
        let sky = without_stars(midnight, Some(&weather));
        assert!(sky.is_of_weather);
        (
            sky.moon.direction.y,
            shows(sky.light.around, sky.light.direct),
        )
    };
    let nights = (1..=30).map(|day| at(10, day));
    let nights: Vec<(f32, [Vec3; 2])> = nights.collect();
    for (_, [shade, _]) in &nights {
        is(*shade, Vec3::splat(0.2));
    }
    let brightest = nights
        .iter()
        .max_by(|one, other| one.1[1].x.total_cmp(&other.1[1].x));
    let (height, [_, in_the_light]) = brightest.unwrap();
    // A full moon that is high gives all of it.
    assert!(*height > 0.5, "{height}");
    assert!((in_the_light.x - 0.5).abs() < 0.01, "{in_the_light} of 0.5");
    // Without a moon the light around is all there is.
    let dark = nights.iter().filter(|(height, _)| *height < -0.05);
    let dark: Vec<_> = dark.collect();
    assert!(dark.len() > 5);
    for (_, [shade, in_the_light]) in dark {
        assert_eq!(shade, in_the_light);
    }
}

#[test]
fn a_time_without_a_light_around_is_that_of_its_neighbour() {
    let mut bytes = [[[0_u8; 3]; TIMES]; KINDS];
    let [around, horizon] = [ColorKind::Around, ColorKind::Horizon].map(|kind| kind as usize);
    for (number, time) in (1..).zip([
        TimeOfDay::Sunrise,
        TimeOfDay::Day,
        TimeOfDay::Sunset,
        TimeOfDay::Night,
    ]) {
        bytes[around][time as usize] = [number * 51; 3];
        bytes[horizon][time as usize] = [number * 25; 3];
    }
    // What nobody filled in can still have a colour in another row.
    bytes[horizon][TimeOfDay::Midnight as usize] = [255; 3];
    let shown = |bytes| {
        let weather = Weather {
            colors: bytes,
            ..Weather::default()
        };
        let colours = Colours::of(&weather);
        let of = |time: TimeOfDay| {
            [around, horizon].map(|kind| colours.kinds[kind][time as usize].x * 255.0)
        };
        [TimeOfDay::Noon, TimeOfDay::Midnight].map(of)
    };
    assert_eq!(shown(bytes), [[102.0, 50.0], [204.0, 100.0]]);
    bytes[around][TimeOfDay::Midnight as usize] = [9; 3];
    assert_eq!(shown(bytes)[1], [9.0, 255.0]);
}

#[test]
fn a_weather_has_the_fog_of_the_day_and_of_the_night_and_goes_from_one_to_the_other() {
    let fog = |near, far, power| Fog { near, far, power };
    let mut weather = Weather {
        fog_by_day: fog(-70.0, 7000.0, 0.5),
        fog_by_night: fog(700.0, 2100.0, 1.0),
        ..Weather::default()
    };
    let colours = &mut weather.colors[ColorKind::Fog as usize];
    colours[TimeOfDay::Day as usize] = [255, 188, 0];
    colours[TimeOfDay::Sunset as usize] = [255; 3];
    colours[TimeOfDay::Night as usize] = [0, 0, 188];
    let seen = |weather: &Weather, height| Colours::of(weather).fog(sun(height, 60.0, false));
    let of = |fog: FogState| [fog.near, fog.far, fog.power];
    let day = seen(&weather, HIGH).unwrap();
    assert_eq!(of(day), [-1.0, 100.0, 0.5]);
    // 188 is half of the light of 255.
    assert!(
        day.colour.distance(Vec3::new(1.0, 0.5, 0.0)) < 0.01,
        "{day:?}"
    );
    assert_eq!(day.end, None);
    let night = seen(&weather, NIGHT).unwrap();
    assert_eq!(of(night), [10.0, 30.0, 1.0]);
    assert!(night.colour.distance(Vec3::Z * 0.5) < 0.01, "{night:?}");
    // The evening has the fog of the day, and goes over into that of the night.
    assert_eq!(of(seen(&weather, LOW).unwrap()), of(day));
    let between = seen(&weather, f32::midpoint(LOW, NIGHT)).unwrap();
    assert_eq!(of(between), [4.5, 65.0, 0.75]);

    // A night without fog: it gets thinner and is gone.
    weather.fog_by_night = fog(0.0, 0.0, 0.5);
    let between = seen(&weather, f32::midpoint(LOW, NIGHT)).unwrap();
    assert_eq!(of(between), [-1.0, 201.0, 0.5]);
    assert_eq!(seen(&weather, NIGHT), None);
    // The same between two weathers.
    let [with, without] = [weather, Weather::default()].map(|weather| Colours::of(&weather));
    let half = with.toward(&without, 0.5).fog(sun(HIGH, 60.0, false));
    assert_eq!(of(half.unwrap()), [-1.0, 201.0, 0.5]);
    let back = without.toward(&with, 0.5).fog(sun(HIGH, 60.0, false));
    assert_eq!(of(back.unwrap()), [-1.0, 201.0, 0.5]);
    assert_eq!(with.toward(&without, 1.0).fog(sun(HIGH, 60.0, false)), None);
}

#[test]
fn the_light_of_a_weather_comes_and_goes_without_a_jump() {
    // The times have nothing in common, so that a jump between two of them would be seen.
    let weather = grey(|time| {
        let one = f32::from(u8::try_from(time as usize).unwrap());
        [0.2 + one * 0.05, 0.9 - one * 0.1]
    });
    let lights = (0..24 * 60).map(|minute| without_stars(civil(minute), Some(&weather)).light);
    let lights: Vec<LightState> = lights.collect();
    let most = |of: fn(&LightState) -> f32| lights.iter().map(of).fold(0.0, f32::max);
    let (direct, around) = (most(|light| light.direct.x), most(|light| light.around.x));
    for two in lights.windows(2) {
        assert!((two[0].direct - two[1].direct).abs().max_element() < 0.1 * direct);
        assert!((two[0].around - two[1].around).abs().max_element() < 0.03 * around);
        // One light goes out before another one comes from somewhere else.
        if two[0].from.distance(two[1].from) > 0.1 {
            assert!(two[0].direct.min(two[1].direct) == Vec3::ZERO, "{two:?}");
        }
    }
}

/// A weather with six times of the day, all alike: the light around and that of the sun are grey with these bytes.
fn record(local: u32, around: u8, sun: u8) -> RecordSpec {
    let kinds = (0..KINDS).flat_map(|kind| {
        let grey = match kind {
            kind if kind == ColorKind::Around as usize => around,
            kind if kind == ColorKind::Sunlight as usize => sun,
            _ => 0,
        };
        [[grey, grey, grey, 0]; TIMES].concat()
    });
    let colours: Vec<u8> = kinds.collect();
    // The fog and the other numbers count for nothing here, and a weather has to have them.
    RecordSpec::new(b"WTHR", local)
        .sub(b"NAM0", &colours)
        .sub(b"FNAM", &[0; 24])
        .sub(b"DATA", &[0; 15])
}

fn game() -> RunningGame {
    let region = |local, [clear, dark]: [u32; 2]| {
        let chances = [CLEAR, clear, 0, DARK, dark, 0].map(u32::to_le_bytes);
        RecordSpec::new(b"REGN", local)
            .sub(b"RDAT", &[3, 0, 0, 0, 0, 0, 0, 0])
            .sub(b"RDWT", &chances.concat())
    };
    let records = [
        record(CLEAR, 51, 153),
        record(DARK, 51, 0),
        region(CLEAR_REGION, [75, 25]),
        region(DARK_REGION, [25, 75]),
        RecordSpec::new(b"REGN", BARE),
    ];
    let plugins = Plugins::new(&[("Made.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let (simulation, problems) = started.unwrap();
    assert!(problems.is_empty(), "{problems:?}");
    RunningGame::new(simulation)
}

/// What the next frame gets in the place of what the simulation says.
#[derive(Resource, Default)]
// state: presentation
struct Next(Vec<ProjectionDelta<WeatherRow>>);

fn hand_in(mut next: ResMut<'_, Next>, mut rows: ResMut<'_, Deltas<WeatherRow>>) {
    (rows.start, rows.ticks) = (None, std::mem::take(&mut next.0));
}

/// An app at noon in which this game runs, seen from the worldspace with a weather.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((SettingsPlugins, LoopPlugins, SkyPlugins))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .init_resource::<CameraState>()
        .init_resource::<Next>()
        .insert_resource(CameraSpace(Some(Space::World(id(0, WORLD)))))
        .insert_resource(SkyTime(Some(civil(12 * 60))))
        .insert_resource(game())
        .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
    app
}

/// What a player in this worldspace has over them.
fn row(space: u32, on: u32, from: Option<u32>, share: f32) -> WeatherRow {
    WeatherRow {
        is_outside: true,
        space: id(0, space),
        cell: None,
        climate: None,
        source: None,
        on: Some(id(0, on)),
        from: from.map(|local| id(0, local)),
        share,
        wind: 0.0,
    }
}

fn delta(full: bool, rows: &[(u32, WeatherRow)], removed: &[u32]) -> ProjectionDelta<WeatherRow> {
    ProjectionDelta {
        tick: Tick(1),
        events: EventSeq(0),
        full,
        added: Vec::new(),
        changed: rows
            .iter()
            .map(|(player, row)| (id(0, *player), *row))
            .collect(),
        removed: removed.iter().map(|player| id(0, *player)).collect(),
    }
}

/// What a white surface shows in the shade and in the sun after a frame with these changes, or nothing when the light is
/// none of a weather.
fn after(app: &mut App, deltas: Vec<ProjectionDelta<WeatherRow>>) -> Option<[f32; 2]> {
    app.world_mut().resource_mut::<Next>().0 = deltas;
    app.update();
    let sky = app.world().resource::<Sky>().0.clone().unwrap();
    let LightState { around, direct, .. } = sky.light;
    let shown = shows(around, direct).map(|shown| shown.x);
    sky.is_of_weather.then_some(shown)
}

#[track_caller]
fn shown_is(shown: Option<[f32; 2]>, expected: [f32; 2]) {
    let shown = shown.expect("there is a weather");
    let is_near = |(one, other): (&f32, f32)| (one - other).abs() < 1e-3;
    assert!(
        shown.iter().zip(expected).all(is_near),
        "{shown:?} for {expected:?}"
    );
}

#[test]
fn the_light_is_that_of_the_weather_where_the_camera_is() {
    const ANN: u32 = 0x800;
    const BOB: u32 = 0x801;
    let mut app = app();
    assert_eq!(after(&mut app, vec![]), None, "nobody has a weather yet");
    let clear = delta(true, &[(ANN, row(WORLD, CLEAR, None, 1.0))], &[]);
    shown_is(after(&mut app, vec![clear]), [0.2, 0.8]);
    // It stays until it changes, and half of the way the numbers are half of both.
    shown_is(after(&mut app, vec![]), [0.2, 0.8]);
    let change = |share| {
        let row = row(WORLD, DARK, Some(CLEAR), share);
        vec![delta(false, &[(ANN, row)], &[])]
    };
    shown_is(after(&mut app, change(0.0)), [0.2, 0.8]);
    shown_is(after(&mut app, change(0.5)), [0.2, 0.5]);
    shown_is(after(&mut app, change(1.0)), [0.2, 0.2]);
    // Somebody in another worldspace has another weather, and nobody in a room has one.
    let apart = row(OTHER, CLEAR, None, 1.0);
    shown_is(
        after(&mut app, vec![delta(false, &[(BOB, apart)], &[])]),
        [0.2, 0.2],
    );
    let inside = WeatherRow {
        is_outside: false,
        ..row(WORLD, CLEAR, None, 1.0)
    };
    assert_eq!(
        after(&mut app, vec![delta(false, &[(ANN, inside)], &[])]),
        None
    );
    let space = CameraSpace(Some(Space::World(id(0, OTHER))));
    app.insert_resource(space);
    shown_is(after(&mut app, vec![]), [0.2, 0.8]);
    // A weather that no plugin has gives no light, and neither does a player who left.
    let unknown = row(OTHER, 0x999, None, 1.0);
    assert_eq!(
        after(&mut app, vec![delta(false, &[(BOB, unknown)], &[])]),
        None
    );
    shown_is(
        after(&mut app, vec![delta(false, &[(BOB, apart)], &[])]),
        [0.2, 0.8],
    );
    assert_eq!(after(&mut app, vec![delta(false, &[], &[BOB])]), None);
}

#[test]
fn the_weathers_that_count_are_told_with_their_time_also_when_the_sky_is_not_the_real_one() {
    const ANN: u32 = 0x800;
    let mut app = app();
    let mut told = |rows: Vec<ProjectionDelta<WeatherRow>>, at: Option<Civil>| {
        app.insert_resource(SkyTime(at));
        app.world_mut().resource_mut::<Next>().0 = rows;
        app.update();
        app.world().resource::<WeatherNow>().0.clone()
    };
    let noon = civil(12 * 60 - 20);
    assert_eq!(told(vec![], Some(noon)), [], "nobody has a weather yet");
    let clear = delta(true, &[(ANN, row(WORLD, CLEAR, None, 0.3))], &[]);
    let [(weather, time, share), (_, other, rest)] = told(vec![clear], Some(noon))[..] else {
        panic!("the noon and the day");
    };
    assert_eq!((weather, time), (id(0, CLEAR), TimeOfDay::Noon));
    assert!(share > 0.95 && other == TimeOfDay::Day && (share + rest - 1.0).abs() < 1e-6);

    // Two weathers at two times of the day are four parts, and together they are 1.
    let change = delta(false, &[(ANN, row(WORLD, DARK, Some(CLEAR), 0.25))], &[]);
    let parts = told(vec![change], Some(civil(7 * 60)));
    let of = |local: u32| -> f32 {
        let of_it = parts
            .iter()
            .filter(|(weather, ..)| *weather == id(0, local));
        of_it.map(|(.., share)| share).sum()
    };
    assert_eq!(parts.len(), 4, "{parts:?}");
    assert!((of(DARK) - 0.25).abs() < 1e-6 && (of(CLEAR) - 0.75).abs() < 1e-6);

    // Without a time there is no sun, and then it is day.
    let WeatherNow(parts) = WeatherNow::of(&row(WORLD, CLEAR, None, 1.0), None);
    assert_eq!(parts, [(id(0, CLEAR), TimeOfDay::Day, 1.0)]);

    let night = Some(civil(0));
    let settings = &mut app.world_mut().resource_mut::<Settings>();
    settings
        .set(crate::REAL.name(), SettingValue::Bool(false))
        .unwrap();
    app.insert_resource(SkyTime(night));
    app.update();
    assert_eq!(app.world().resource::<Sky>().0, None);
    let WeatherNow(parts) = app.world().resource();
    assert_eq!(parts[0].1, TimeOfDay::Midnight, "{parts:?}");
    app.insert_resource(CameraSpace(Some(Space::Inside(id(0, 0x30)))));
    app.update();
    assert_eq!(app.world().resource::<WeatherNow>().0, []);
}

#[test]
fn the_sun_over_a_region_is_that_of_its_likeliest_weather() {
    let game = game();
    let forms = game.world().stores().forms();
    let over = |region: u32, sun: Option<SunPlace>| {
        let light = TheSun(sun).over(id(0, region), forms);
        light.map(|light| (light.x * 255.0).round())
    };
    let day = Some(sun(HIGH, 60.0, false));
    // 153 is the sun of the clear weather, and the dark one has none.
    assert_eq!(over(CLEAR_REGION, day), Some(153.0));
    assert_eq!(
        over(CLEAR_REGION, None),
        Some(153.0),
        "without a sun it is day"
    );
    assert_eq!(over(DARK_REGION, day), Some(0.0));
    assert_eq!(over(BARE, day), None);
    assert_eq!(over(CLEAR, day), None, "no region");
}
