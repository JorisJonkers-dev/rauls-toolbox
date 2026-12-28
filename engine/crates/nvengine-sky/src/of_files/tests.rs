// SPDX-License-Identifier: GPL-3.0-only

//! The sky of a made-up weather and climate. What it has to be is worked out by hand from their numbers.

use nvengine_render::light_of_number;
use nvengine_render::place::LampState;
use nvsim_weather::forms::weather::{Color, TimeOfDay, Weather};

use super::*;

/// Six to eight and six to eight again.
const TIMES: Times = Times([360.0, 480.0, 1080.0, 1200.0]);

fn climate() -> Climate {
    Climate {
        sun: Some("sky\\made-sun.dds".into()),
        glare: Some("sky\\made-glare.dds".into()),
        night_sky: Some("sky\\made-stars.nif".into()),
        sun_times: [360, 480, 1080, 1200],
        moons: 2,
        days_of_a_phase: 3,
        ..Climate::default()
    }
}

/// Each kind has one grey by day and another one at night.
fn weather() -> Colours {
    let mut weather = Weather {
        sun_glare: 51,
        ..Weather::default()
    };
    for (kind, day, night) in [
        (ColorKind::SkyAbove, 153, 51),
        (ColorKind::SkyBelow, 102, 34),
        (ColorKind::Horizon, 204, 17),
        (ColorKind::Sun, 255, 0),
        (ColorKind::Stars, 255, 204),
        (ColorKind::Sunlight, 128, 64),
        (ColorKind::Around, 64, 32),
    ] {
        let mut colours: [Color; 6] = [[day; 3]; 6];
        for time in [TimeOfDay::Night, TimeOfDay::Midnight] {
            colours[time as usize] = [night; 3];
        }
        weather.colors[kind as usize] = colours;
    }
    Colours::of(&weather)
}

fn at(hour: f32) -> (DomeState, LightState) {
    dome(&weather(), Some(&climate()), hour * 60.0, 2)
}

fn grey(number: u8) -> Vec3 {
    light_on_screen(Vec3::splat(f32::from(number) / 255.0))
}

#[test]
fn the_times_of_the_climate_choose_between_the_colours() {
    use TimeOfDay::{Day, Midnight, Night, Noon, Sunrise, Sunset};
    for (hour, one, share, other) in [
        // It is night until the sun begins to rise. The sunrise is in the middle of that, and the day at its end.
        (6.0, Night, 1.0, Sunrise),
        (6.5, Sunrise, 0.5, Night),
        (7.0, Sunrise, 1.0, Day),
        (7.5, Day, 0.5, Sunrise),
        (8.0, Day, 1.0, Sunrise),
        // Noon is in the middle of the day.
        (10.5, Noon, 0.5, Day),
        (13.0, Noon, 1.0, Day),
        (18.0, Day, 1.0, Sunset),
        (19.0, Sunset, 1.0, Day),
        (19.5, Sunset, 0.5, Night),
        (20.0, Night, 1.0, Sunset),
        // So is midnight in that of the night, which is an hour after twelve here.
        (22.5, Midnight, 0.5, Night),
        (1.0, Midnight, 1.0, Night),
        (3.5, Midnight, 0.5, Night),
    ] {
        let times = TIMES.sun(hour * 60.0).times_with_the_night();
        let share_of = |wanted: TimeOfDay| -> f32 {
            let same = times.iter().filter(|(time, _)| *time == wanted);
            same.map(|(_, share)| share).sum()
        };
        let found = [share_of(one), share_of(other)];
        assert!(
            (found[0] - share).abs() < 1e-3 && (found[1] - (1.0 - share)).abs() < 1e-3,
            "{hour}: {times:?}"
        );
    }
}

#[test]
fn a_climate_without_times_has_the_usual_ones() {
    assert_eq!(Times::of(None), TIMES);
    let of = |sun_times| {
        Times::of(Some(&Climate {
            sun_times,
            ..Climate::default()
        }))
    };
    assert_eq!(of([0; 4]), TIMES);
    assert_eq!(of([480, 360, 1080, 1200]), TIMES);
    assert_eq!(of([300, 540, 960, 1200]).0, [300.0, 540.0, 960.0, 1200.0]);
}

#[test]
fn the_sun_goes_from_the_east_over_the_south_to_the_west() {
    let sun = |hour: f32| {
        let (state, light) = at(hour);
        let disc = state.discs.into_iter().find(|disc| disc.adds).unwrap();
        assert_eq!(disc.direction, light.from);
        assert!((disc.direction.length() - 1.0).abs() < 1e-6);
        disc.direction
    };
    // It is 7.1 degrees below the horizon when it begins to rise, and as far to the south of straight up at noon.
    let seven = 0.124_035;
    for (hour, expected) in [
        (6.001, Vec3::new(0.992_278, -0.123_077, -0.015_385)),
        (13.0, Vec3::new(0.0, 0.992_278, seven)),
        (19.999, Vec3::new(-0.992_278, -0.123_077, -0.015_385)),
    ] {
        assert!(sun(hour).distance(expected) < 1e-3, "{hour}: {}", sun(hour));
    }
    assert!(sun(9.0).x > 0.0 && sun(9.0).y > 0.0 && sun(17.0).x < 0.0);
}

#[test]
fn by_day_there_are_the_sun_and_its_glare_and_no_night() {
    let (state, light) = at(13.0);
    assert_eq!(
        [state.above, state.low, state.horizon],
        [153, 102, 204].map(grey)
    );
    assert_eq!((&state.night, state.by_moon), (&None, false));
    let [sun, glare] = &state.discs[..] else {
        panic!("{:?}", state.discs);
    };
    assert_eq!(&*sun.picture, "textures\\sky\\made-sun.dds");
    assert_eq!(&*glare.picture, "textures\\sky\\made-glare.dds");
    // 51 of 255 are a fifth.
    assert_eq!([sun.share, glare.share], [1.0, 0.2]);
    assert!(sun.adds && glare.adds && glare.radius > sun.radius);
    // The glare is there as long as the bright disc of the sun is seen, and the picture of the sun itself does not hang on it.
    assert_eq!(sun.glare_of, None);
    let itself = glare.glare_of.unwrap().to_degrees();
    assert!((itself - 0.64).abs() < 0.02, "{itself}");
    assert!((sun.radius.tan() - 375.0 / 800.0).abs() < 1e-6);
    assert_eq!([sun.colour, glare.colour], [Vec3::ONE; 2]);
    // A white surface shows the number of the light around, 64, and with the sun straight on it that of both together, 192.
    let of = |number: f32| light_of_number(Vec3::splat(number / 255.0)) * LampState::WHITE;
    assert!(light.around.distance(of(64.0)) < 1e-3 * light.around.x);
    let both = light.around + light.direct / PI;
    assert!(both.distance(of(192.0)) < 1e-3 * both.x, "{both}");
}

#[test]
fn at_night_the_moon_has_the_picture_of_its_phase_and_hides_the_stars() {
    let (state, light) = at(1.0);
    let [moon] = &state.discs[..] else {
        panic!("{:?}", state.discs);
    };
    // The third of the eight phases is the last half.
    assert_eq!(&*moon.picture, "textures\\sky\\masser_half_wan.dds");
    assert_eq!((moon.share, moon.adds), (1.0, false));
    assert!(moon.direction.y > 0.99 && state.by_moon);
    let night = state.night.unwrap();
    assert_eq!(&*night.model, "meshes\\sky\\made-stars.nif");
    assert!(night.colour.distance(grey(204)) < 1e-6);
    let mask = night.moon.unwrap();
    assert_eq!(mask.direction, moon.direction);
    assert!((mask.radius - 0.3 * moon.radius).abs() < 1e-6);
    assert_eq!(light.from, moon.direction);
    // The numbers of the night are 32 and 64.
    let of = |number: f32| light_of_number(Vec3::splat(number / 255.0)) * LampState::WHITE;
    assert!(light.around.distance(of(32.0)) < 1e-3 * light.around.x);
    let both = light.around + light.direct / PI;
    assert!(both.distance(of(96.0)) < 1e-3 * both.x, "{both}");

    // It comes between 20 and 35 degrees above the horizon. In this night of ten hours it is there after 1.4 to 2.2 hours.
    let share = |hour: f32| {
        let (state, _) = at(hour);
        state
            .discs
            .iter()
            .find(|disc| !disc.adds)
            .map(|disc| disc.share)
    };
    assert_eq!([share(21.3), share(22.3)], [None, Some(1.0)]);
    assert!(share(21.8).is_some_and(|share| share > 0.1 && share < 0.9));

    // A climate without a moon has none, and one without files has no night and no sun.
    let without = Climate {
        moons: 0,
        ..climate()
    };
    let (state, _) = dome(&weather(), Some(&without), 60.0, 0);
    assert!(state.discs.is_empty() && state.night.unwrap().moon.is_none());
    for hour in [1.0, 13.0] {
        let (state, _) = dome(&weather(), None, hour * 60.0, 0);
        assert!(state.discs.is_empty() && state.night.is_none());
    }
}

#[test]
fn nothing_of_the_light_jumps_in_a_day() {
    let mut before = at(0.0);
    for minute in 1..=1440 {
        #[expect(clippy::cast_precision_loss, reason = "a day has few minutes")]
        let now = at(minute as f32 / 60.0);
        let light = |state: &LightState| state.direct * state.from.y.max(0.0);
        let step = light(&now.1).distance(light(&before.1));
        assert!(step < 25.0, "{minute}: {step}");
        assert!(now.0.above.distance(before.0.above) < 0.02, "{minute}");
        let share = |state: &DomeState| state.discs.iter().map(|disc| disc.share).sum::<f32>();
        assert!((share(&now.0) - share(&before.0)).abs() < 0.05, "{minute}");
        before = now;
    }
}
