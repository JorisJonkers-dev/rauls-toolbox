// SPDX-License-Identifier: GPL-3.0-only

//! The rain and the lightning of made-up weathers, with every number worked out by hand.

use nvsim_testkit::id;

use super::*;

const RAIN: u32 = 0x10;
const SNOW: u32 = 0x11;
const FINE: u32 = 0x12;

/// A weather of this class. What falls is there from a fifth of its coming to three fifths of its going, and lightning from two
/// fifths to four fifths, half as often as a record can say, and of this colour.
fn weather(class: u8, colour: [u8; 3]) -> Weather {
    Weather {
        class,
        falling: Fades {
            begins: 51,
            ends: 153,
        },
        lightning: Fades {
            begins: 102,
            ends: 204,
        },
        lightning_often: 153,
        lightning_color: colour,
        ..Weather::default()
    }
}

fn storm(on: Option<u32>, from: Option<u32>, share: f32) -> WeatherStorm {
    let known = [
        (RAIN, weather(Class::Rainy as u8, [255, 0, 0])),
        (SNOW, weather(Class::Snow as u8, [255; 3])),
        (FINE, weather(Class::Cloudy as u8, [255; 3])),
    ];
    let of = |local: Option<u32>| local.map(|local| id(0, local));
    let row = WeatherRow {
        is_outside: true,
        space: id(0, 1),
        cell: None,
        climate: None,
        source: None,
        on: of(on),
        from: of(from),
        share,
        wind: 0.0,
    };
    WeatherStorm::of(&row, |weather| {
        let found = known.iter().find(|(local, _)| id(0, *local) == weather);
        found.map(|(_, weather)| weather)
    })
}

#[track_caller]
fn has(storm: WeatherStorm, rain: f32, snow: f32, often: f32) {
    let lightning = storm.lightning.map_or(0.0, |lightning| lightning.often);
    let differs = [storm.rain - rain, storm.snow - snow, lightning - often];
    assert!(differs.iter().all(|by| by.abs() < 1e-5), "{storm:?}");
    assert_eq!(storm.lightning.is_some(), often > 0.0, "{storm:?}");
}

#[test]
fn it_rains_in_a_rainy_weather_and_snows_in_one_with_snow() {
    has(storm(Some(RAIN), None, 1.0), 1.0, 0.0, 0.6);
    has(storm(Some(SNOW), None, 1.0), 0.0, 1.0, 0.0);
    has(storm(Some(FINE), None, 1.0), 0.0, 0.0, 0.0);
    has(storm(None, None, 0.0), 0.0, 0.0, 0.0);
    // One that no plugin has brings nothing.
    has(storm(Some(0x99), None, 1.0), 0.0, 0.0, 0.0);
    // The rows of a weather that is on alone, or goes alone, need no share.
    has(storm(Some(RAIN), None, 0.0), 1.0, 0.0, 0.6);
    has(storm(None, Some(RAIN), 0.0), 1.0, 0.0, 0.6);
}

#[test]
fn what_falls_comes_and_goes_when_the_record_says() {
    // The rain comes from a fifth on, and the lightning from two fifths on.
    for (share, rain, often) in [
        (0.0, 0.0, 0.0),
        (0.2, 0.0, 0.0),
        (0.4, 0.25, 0.0),
        (0.7, 0.625, 0.3),
        (1.0, 1.0, 0.6),
    ] {
        has(storm(Some(RAIN), Some(FINE), share), rain, 0.0, often);
    }
    // It is gone at three fifths of the next weather, and the lightning at four fifths.
    for (share, rain, often) in [
        (0.0, 1.0, 0.6),
        (0.3, 0.5, 0.375),
        (0.6, 0.0, 0.15),
        (0.8, 0.0, 0.0),
        (1.0, 0.0, 0.0),
    ] {
        has(storm(Some(FINE), Some(RAIN), share), rain, 0.0, often);
    }
}

#[test]
fn between_two_weathers_both_fall_and_one_shower_is_never_more_than_whole() {
    has(storm(Some(SNOW), Some(RAIN), 0.4), 1.0 / 3.0, 0.25, 0.3);
    let both = storm(Some(RAIN), Some(RAIN), 0.5);
    assert!(both.rain < 1.0, "{both:?}");
    // The colour is that of the weather, and does not get darker while it comes.
    for share in [0.5, 0.9] {
        let lightning = storm(Some(RAIN), Some(FINE), share).lightning.unwrap();
        assert!(lightning.colour.distance(Vec3::X) < 1e-6, "{lightning:?}");
    }
}

#[test]
fn a_record_whose_numbers_are_at_their_ends_has_no_number_that_is_none() {
    for (begins, ends) in [(0, 0), (255, 255), (255, 0), (0, 255)] {
        let fades = Fades { begins, ends };
        for share in [0.0, 0.5, 1.0] {
            for there in [comes(fades, share), goes(fades, share)] {
                assert!((0.0..=1.0).contains(&there), "{fades:?} at {share}");
            }
        }
        assert_eq!((comes(fades, 1.0), goes(fades, 0.0)), (1.0, 1.0));
        assert_eq!(goes(fades, 1.0), 0.0);
    }
}
