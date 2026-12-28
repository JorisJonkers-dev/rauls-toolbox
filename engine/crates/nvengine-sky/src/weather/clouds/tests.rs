// SPDX-License-Identifier: GPL-3.0-only

//! The clouds of made-up weathers, with every number worked out by hand.

use nvsim_testkit::id;

use super::*;
use nvsim_weather::forms::weather::{ColorKind, TimeOfDay};

const ONE: u32 = 0x10;
const OTHER: u32 = 0x11;

/// A weather whose first and third layer have a picture with this name, white by day and black at every other time.
fn weather(name: &str, speed: u8) -> Weather {
    let mut weather = Weather::default();
    for layer in [0, 2] {
        let clouds = &mut weather.clouds[layer];
        clouds.picture = Some(format!("made\\{name}{layer}.dds").into());
        clouds.speed = speed;
        clouds.colors[TimeOfDay::Day as usize] = [255; 3];
    }
    // The second one has a colour and no picture, and the last one an empty path.
    weather.clouds[1].colors = weather.clouds[0].colors;
    weather.clouds[3].picture = Some("".into());
    weather
}

/// The layers at these times of the day.
fn at(parts: &[(u32, TimeOfDay, f32)], known: &[(u32, &Weather)]) -> Vec<CloudState> {
    let parts = parts
        .iter()
        .map(|(weather, time, share)| (id(0, *weather), *time, *share));
    let of = |weather| {
        let found = known.iter().find(|(local, _)| id(0, *local) == weather);
        found.map(|(_, weather)| *weather)
    };
    layers(&WeatherNow(parts.collect()), of)
}

#[test]
fn a_layer_with_a_picture_is_there_with_its_speed_and_the_colour_of_the_hour() {
    let one = weather("one", 51);
    let shown = at(
        &[(ONE, TimeOfDay::Day, 0.5), (ONE, TimeOfDay::Sunset, 0.5)],
        &[(ONE, &one)],
    );
    let of: Vec<_> = shown
        .iter()
        .map(|state| (state.layer, &*state.picture, state.share))
        .collect();
    let expected = [
        (0, "textures\\made\\one0.dds", 1.0),
        (2, "textures\\made\\one2.dds", 1.0),
    ];
    assert_eq!(of, expected);
    for state in &shown {
        // 51 of 2550 is a fiftieth of the picture in a second.
        assert_eq!(state.speed, Vec2::new(0.02, 0.0));
        // Half of the way from white to black is the number 0.5, and not half of the light.
        let grey = Vec3::splat(0.5_f32.powf(2.2));
        assert!(state.colour.distance(grey) < 1e-6, "{state:?}");
    }
}

#[test]
fn while_a_weather_comes_both_have_their_clouds_and_the_shares_are_one() {
    let (one, other) = (weather("one", 51), weather("other", 0));
    let parts = [
        (OTHER, TimeOfDay::Day, 0.1),
        (OTHER, TimeOfDay::Noon, 0.15),
        (ONE, TimeOfDay::Day, 0.3),
        (ONE, TimeOfDay::Noon, 0.45),
    ];
    let shown = at(&parts, &[(ONE, &one), (OTHER, &other)]);
    let first: Vec<_> = shown.iter().filter(|state| state.layer == 0).collect();
    let [comes, goes] = first[..] else {
        panic!("{first:?}")
    };
    assert_eq!(&*comes.picture, "textures\\made\\other0.dds");
    assert_eq!(&*goes.picture, "textures\\made\\one0.dds");
    assert!((comes.share - 0.25).abs() < 1e-6 && (goes.share - 0.75).abs() < 1e-6);
    // The share of a weather does not make its clouds darker. Nobody filled its noon in, so there it is day.
    for state in [comes, goes] {
        assert!(state.colour.distance(Vec3::ONE) < 1e-5, "{state:?}");
    }
    // One that no plugin has is left out.
    let alone = at(&parts, &[(OTHER, &other)]);
    assert_eq!(alone.len(), 2);
}

#[test]
fn a_noon_that_is_filled_in_has_its_own_clouds() {
    let mut one = weather("one", 0);
    one.colors[ColorKind::Around as usize][TimeOfDay::Noon as usize] = [1; 3];
    let shown = at(&[(ONE, TimeOfDay::Noon, 1.0)], &[(ONE, &one)]);
    assert_eq!(shown[0].colour, Vec3::ZERO);
    assert_eq!(at(&[], &[(ONE, &one)]), Vec::new());
}

#[test]
fn the_sky_is_hidden_by_the_two_domes_and_not_by_what_stands_at_the_horizon() {
    let mut weather = Weather::default();
    for (layer, name) in ["Low.dds", "ring.dds", "ring.dds", "high.dds"]
        .iter()
        .enumerate()
    {
        weather.clouds[layer].picture = Some((*name).into());
    }
    let mut pictures = CloudPictures::default();
    assert_eq!(cover(&weather, &pictures), 0.0, "nobody has looked at them");
    let mut tell = |name: &str, thick: f32| {
        // As the state of a layer names it.
        let layers = layers(&WeatherNow(vec![(id(0, ONE), TimeOfDay::Day, 1.0)]), |_| {
            Some(&weather)
        });
        let known = layers.iter().find(|state| state.picture.ends_with(name));
        pictures
            .0
            .insert(Arc::clone(&known.unwrap().picture), thick);
        cover(&weather, &pictures)
    };
    assert_eq!(tell("ring.dds", 1.0), 0.0);
    assert_eq!(tell("Low.dds", 0.5), 0.5);
    // Of the half that the first one leaves the other one hides three quarters.
    assert_eq!(tell("high.dds", 0.75), 0.875);
    assert_eq!(cover(&Weather::default(), &pictures), 0.0);
}

#[test]
fn a_fine_weather_keeps_its_sun_under_clouds_and_a_grey_one_does_not() {
    let of = |classes: &[Class], cover: f32| {
        let weather = Weather {
            class: classes.iter().fold(0, |bits, class| bits | *class as u8),
            ..Weather::default()
        };
        spread(&weather, cover)
    };
    for class in [Class::Cloudy, Class::Rainy, Class::Snow] {
        assert_eq!(
            [0.0, 0.42, 0.82, 1.0].map(|cover| of(&[class], cover)),
            [0.0, 0.0, 1.0, 1.0]
        );
        assert_eq!(of(&[Class::Pleasant, class], 0.9), 1.0);
    }
    // Some weathers have no class.
    for fine in [&[Class::Pleasant][..], &[]] {
        assert_eq!(
            [0.0, 0.42, 0.82, 0.9].map(|cover| of(fine, cover)),
            [0.0, 0.0, FINE, FINE]
        );
        assert_eq!(of(fine, 1.0), 1.0, "nothing is seen of the sun");
    }
    let row = (0..=100_u8).map(|cover| of(&[Class::Pleasant], f32::from(cover) / 100.0));
    assert!(row.is_sorted());
}
