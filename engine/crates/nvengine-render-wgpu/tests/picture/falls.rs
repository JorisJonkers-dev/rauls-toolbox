// SPDX-License-Identifier: GPL-3.0-only

//! The steps with rain and snow, before a black fog that hides the sky, and with what gets wet.

use std::f32::consts::PI;
use std::time::Duration;

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::{Quat, Vec2, Vec3};
use nvengine_render::place::{FallsState, FogState, LampState, RoofsState, Shared, WindState};
use nvengine_render::{CameraState, LightState, light_of_number};
use nvengine_render_wgpu::{Picture, RAIN_AND_SNOW, WET_SURFACES};
use nvplay_contract::describe::SettingValue;
use nvsim_world::Space;

use super::Shown;
use super::light::{in_the_dark, place};
use super::shapes::{self, LAMP, gives_back, on_strip};
use super::sky::looks;
use super::surfaces;

/// The number that a white surface shows in the light around.
const AROUND: f32 = 0.6;
/// A pixel with a larger number than this has something on it. The fog is black, and a screen has 255 steps.
const SEEN: f32 = 2.5 / 255.0;

/// The number of each pixel, from the left to the right and from the top to the bottom.
fn numbers(picture: &Picture) -> Vec<f32> {
    let number = |[r, g, b, _]: [u8; 4]| {
        let number = Srgba::from(LinearRgba::from(Srgba::rgb_u8(r, g, b))).to_vec3();
        let differs = number.max_element() - number.min_element();
        assert!(differs < 0.01, "grey light on white drops is grey");
        number.x
    };
    picture.pixels().map(|(_, colour)| number(colour)).collect()
}

fn with(shown: &mut Shown, rain: f32, snow: f32) -> Vec<f32> {
    place(shown).falls = Some(FallsState {
        rain,
        snow,
        ..FallsState::default()
    });
    numbers(&shown.picture())
}

/// Roofs that are so high over the west of a place, and over all of it when they are over the east too.
fn roofs(at: Vec3, [west, east]: [f32; 2]) -> Shared<RoofsState> {
    let side = usize::from(RoofsState::SIDE);
    let half = f32::from(RoofsState::SIDE) * RoofsState::STEP / 2.0;
    let points = 0..side * side;
    let heights = points.map(|point| if point % side < side / 2 { west } else { east });
    let roofs = RoofsState {
        corner: Vec2::new(at.x, at.z) - half,
        heights: heights.collect(),
    };
    Shared(roofs.into())
}

/// How many pixels have something on them.
fn count(numbers: &[f32]) -> usize {
    numbers.iter().filter(|number| **number > SEEN).count()
}

pub fn from_the_sky(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let time = place(shown).time;
    shown.app.insert_resource(looks(Vec3::NEG_Z, 1.0));
    shown.keeps_what_is_bright(true);
    {
        let mut place = place(shown);
        place.time = Duration::from_secs(100);
        // The sky is behind this fog, and the drops are before it.
        place.fog = Some(FogState {
            colour: Vec3::ZERO,
            near: 40.0,
            far: 40.001,
            power: 1.0,
            end: None,
        });
        place.light = Some(LightState {
            from: Vec3::Y,
            direct: Vec3::ZERO,
            around: light_of_number(Vec3::splat(AROUND)) * LampState::WHITE,
        });
        place.dome = Some(super::dome::black());
    }
    let nothing = numbers(&shown.picture());
    assert_eq!(count(&nothing), 0, "the picture is black without rain");

    // The option is off at first.
    assert_eq!(with(shown, 1.0, 1.0), nothing);
    shown.set(RAIN_AND_SNOW.name(), SettingValue::Bool(true));
    assert_eq!(with(shown, 0.0, 0.0), nothing);

    let rain = with(shown, 1.0, 0.0);
    let all = rain.len();
    let wet = count(&rain);
    assert!(wet > all / 100 && wet < all / 2, "{wet} of {all}");
    // No drop is brighter than something white in this light.
    let brightest = rain.iter().copied().fold(0.0, f32::max);
    assert!(brightest < AROUND + 0.01 && brightest > 0.05, "{brightest}");
    assert_eq!(with(shown, 1.0, 0.0), rain, "the same moment is the same");
    // Half a shower has half of the drops, and each is where it was.
    let half = with(shown, 0.5, 0.0);
    let there = count(&half);
    assert!(there * 3 > wet && there * 3 < wet * 2, "{there} of {wet}");
    let is_part = half
        .iter()
        .zip(&rain)
        .all(|(half, all)| half <= &(all + 0.01));
    assert!(is_part, "a drop is there that is not in the whole shower");

    // A moment later every drop is somewhere else, and there are as many.
    place(shown).time += Duration::from_millis(50);
    let later = with(shown, 1.0, 0.0);
    let stay = rain.iter().zip(&later);
    let stay = stay.filter(|(one, other)| **one > SEEN && **other > SEEN);
    assert!(stay.count() * 3 < wet, "they have to fall");
    let now = count(&later);
    assert!(now * 4 > wet * 3 && now * 3 < wet * 4, "{now} and {wet}");

    leans(shown);
    ends_at_a_roof(shown);

    // Flakes are larger and slower.
    let snow = with(shown, 0.0, 1.0);
    let white = count(&snow);
    assert!(white > all / 50 && white < all / 2, "{white} of {all}");
    has_the_sun(shown, &snow);
    let both = count(&with(shown, 1.0, 1.0));
    assert!(both > white.max(now), "{both} of {white} and {now}");

    // Nothing falls in a room.
    let dome = place(shown).dome.take();
    let room = with(shown, 1.0, 1.0);
    assert_eq!(count(&room), 0, "it rains in a room");
    place(shown).dome = dome;

    shown.set(RAIN_AND_SNOW.name(), SettingValue::Bool(false));
    assert_eq!(with(shown, 1.0, 1.0), nothing);
    // The camera keeps what is bright, as the scene has it everywhere: whoever comes later mixes by the numbers.
    let mut place = place(shown);
    (place.falls, place.fog, place.light, place.dome) = (None, None, None, None);
    place.time = time;
    shown.app.insert_resource(before);
}

/// The camera looks to the north, so the west is on the left.
fn ends_at_a_roof(shown: &mut Shown) {
    let at = shown.app.world().resource::<CameraState>().place;
    let width = usize::try_from(super::WIDTH).unwrap();
    let mut sides = |heights: [f32; 2]| {
        place(shown).falls = Some(FallsState {
            rain: 1.0,
            roofs: Some(roofs(at, heights)),
            ..FallsState::default()
        });
        let rain = numbers(&shown.picture());
        let rows = rain.chunks(width).map(|row| row.split_at(width / 2));
        rows.fold([0, 0], |[left, right], (west, east)| {
            [left + count(west), right + count(east)]
        })
    };
    let open = RoofsState::OPEN;
    let [left, right] = sides([open; 2]);
    assert!(left.min(right) > 100, "{left} and {right}");
    // A streak that falls at the edge can be a pixel wide.
    let [under, beside] = sides([1000.0, open]);
    assert!(under * 20 < left, "{under} of {left} are under the roof");
    assert!(beside * 20 > right * 19, "{beside} of {right}");
    assert_eq!(sides([1000.0; 2]), [0, 0]);
    // Rain falls on the roof.
    assert_eq!(sides([at.y - 100.0; 2]), [left, right]);
}

/// Stone gets darker in the rain and shines, on the ground and on a thing, and not under a roof.
pub fn wet(shown: &mut Shown) {
    let ground = [on_strip(0, 0, false), on_strip(1, 3, true)];
    for (space, tiles) in [(shapes::space(), ground), surfaces::white_and_black()] {
        in_the_dark(shown, space, CameraState::default(), |shown| {
            // It is not a room.
            place(shown).dome = Some(super::dome::black());
            // What the white one shows beside where it mirrors the lamp, and what the black one shows there.
            let seen = |shown: &mut Shown, wet: f32, height: f32| {
                let asides = tiles.into_iter().zip([1.5, 0.0]);
                asides
                    .map(|(at, aside)| {
                        place(shown).falls = Some(FallsState {
                            wet,
                            roofs: Some(roofs(at, [at.y + height; 2])),
                            ..FallsState::default()
                        });
                        gives_back(shown, space, at, aside, LAMP).x
                    })
                    .collect::<Vec<_>>()
            };
            let open = RoofsState::OPEN;
            let dry = seen(shown, 1.0, open);
            assert!(dry[0] > 0.1 && dry[1] == 0.0, "{dry:?} without the option");
            shown.set(WET_SURFACES.name(), SettingValue::Bool(true));
            assert_eq!(seen(shown, 0.0, open), dry);
            let wet = seen(shown, 1.0, open);
            // Of its number it keeps 55 in 100.
            assert!(wet[0] > dry[0] * 0.2 && wet[0] < dry[0] * 0.35, "{wet:?}");
            assert!(wet[1] > 0.005, "{wet:?} has no shine");
            let damp = seen(shown, 0.5, open);
            assert!(damp[0] < dry[0] * 0.9 && damp[0] > wet[0], "{damp:?}");
            // The solid shape of a thing can be a little higher than what is drawn of it.
            assert_eq!(seen(shown, 1.0, 0.2), wet);
            assert_eq!(seen(shown, 1.0, 3.0), dry);
            mirrors_as_water(shown, space, tiles);
            if space == shapes::space() {
                gets_darker(shown);
            }
            // A room has no weather.
            place(shown).dome = None;
            assert_eq!(seen(shown, 1.0, open), dry);
            shown.set(WET_SURFACES.name(), SettingValue::Bool(false));
        });
    }
}

/// The light of a screen that shows a grey of this number.
fn light_of_screen(number: f32) -> Vec3 {
    LinearRgba::from(Srgba::from_vec3(Vec3::splat(number))).to_vec3()
}

/// A road of the number 0.4 in a light of 0.6 is as bright as this white ground in the product of the two. One stands on it and looks
/// along it, up to where it is 5 degrees below the eye. Most of it gets darker by the rain, under a dark sky, under a bright one, and in a
/// fog that is brighter than the sky.
fn gets_darker(shown: &mut Shown) {
    let light = place(shown).light;
    let around = light_of_number(Vec3::splat(0.24)) * LampState::WHITE;
    place(shown).light = light.map(|light| LightState { around, ..light });
    let camera = CameraState {
        place: on_strip(0, 4, false) * Vec3::X + Vec3::Y * 1.7,
        rotation: Quat::from_rotation_x(-0.2),
        field_of_view: 0.7,
    };
    shown.go(shapes::space(), camera);
    for [sky, fog] in [[0.3; 2], [0.6; 2], [0.6, 0.9]] {
        let [dry, wet] = [0.0, 1.0].map(|wet| {
            let mut place = place(shown);
            (place.dome, place.fog) = (Some(super::dome::grey(sky)), Some(far_fog(fog)));
            place.falls = Some(FallsState {
                wet,
                ..FallsState::default()
            });
            let picture = shown.picture();
            let colours = picture.pixels().map(|(_, [r, g, b, _])| [r, g, b]);
            colours.collect::<Vec<_>>()
        });
        // The ground is all that has this one grey. Beside it are the sky and what has other colours.
        let is_ground = |colour: &[u8; 3]| colour.iter().all(|part| part.abs_diff(61) <= 2);
        let ground = dry.iter().zip(&wet).filter(|(dry, _)| is_ground(dry));
        let mut ground: Vec<_> = ground.map(|(_, wet)| wet[1]).collect();
        assert!(ground.len() > dry.len() / 8, "{} pixels", ground.len());
        ground.sort_unstable();
        let median = ground[ground.len() / 2];
        println!(
            "of 61 are {median} left, sky {sky}, fog {fog}, {} pixels",
            ground.len()
        );
        assert!(median < 58, "{median}, sky {sky}, fog {fog}");
    }
    let mut place = place(shown);
    (place.light, place.fog) = (light, None);
    place.dome = Some(super::dome::black());
}

/// A fog that is only before the sky.
fn far_fog(number: f32) -> FogState {
    FogState {
        colour: light_of_screen(number),
        near: 1000.0,
        far: 2000.0,
        power: 1.0,
        end: None,
    }
}

/// On level ground water mirrors the sky at the horizon, which has the colour of the fog: the flatter one looks along it the more, as
/// the formula of Schlick says. So nothing in it is brighter than that sky, however light it is around, and before a dark sky a bright
/// fog makes no milk of it.
fn mirrors_as_water(shown: &mut Shown, space: Space, [white, black]: [Vec3; 2]) {
    let light = place(shown).light;
    let around = light_of_number(Vec3::splat(AROUND)) * LampState::WHITE;
    place(shown).light = light.map(|light| LightState { around, ..light });
    let mut seen = |at: Vec3, degrees: f32, wet: f32, [sky, fog]: [f32; 2]| {
        let mut place = place(shown);
        place.dome = Some(super::dome::grey(sky));
        place.fog = Some(far_fog(fog));
        place.falls = Some(FallsState {
            wet,
            ..FallsState::default()
        });
        // One sees it from where it would mirror this lamp, which gives no light.
        let (aside, up) = degrees.to_radians().sin_cos();
        let lamp = LampState {
            place: at + Vec3::new(aside, up, 0.0) * 30.0,
            colour: Vec3::ZERO,
            ..LAMP
        };
        let light = gives_back(shown, space, at, 0.0, lamp);
        Srgba::from(LinearRgba::from_vec3(light)).red
    };
    for degrees in [30.0, 60.0, 80.0, 86.0] {
        for fog in [0.2, 0.9] {
            let [dry, wet] = [0.0, 1.0].map(|wet| seen(white, degrees, wet, [0.2, fog]));
            let most = (dry * 0.55).max(0.2) + 0.005;
            assert!(
                wet <= most,
                "{wet} at {degrees} degrees, dry {dry}, fog {fog}"
            );
            let dark = seen(black, degrees, 1.0, [0.2, fog]);
            assert!(dark <= 0.205, "{dark} at {degrees} degrees, fog {fog}");
        }
    }
    let power = |number: f32| number.powf(2.2);
    let [steep, flat] = [72.0_f32, 80.0].map(|degrees| {
        let up = degrees.to_radians().cos();
        let mirrored = 0.02 + 0.98 * (1.0 - up).powi(5);
        // Straight up is this sky, and at the horizon are things of the number 0.45 in the light around.
        let there = power(0.45 * AROUND) * (1.0 - up) + power(0.6) * up;
        let seen = power(seen(black, degrees, 1.0, [0.6; 2])) / there;
        // What a ridge would hide of it, and what a hollow would.
        (seen, 0.3 * mirrored.min(0.3), mirrored.min(0.6))
    });
    // How much of a hollow is there follows from the one angle, and so does what is seen at the other.
    let hollow = (steep.0 - steep.1) / (steep.2 - steep.1);
    assert!((-0.05..1.05).contains(&hollow), "{steep:?}");
    let expected = flat.1 + (flat.2 - flat.1) * hollow;
    assert!((flat.0 / expected - 1.0).abs() < 0.1, "{flat:?}, {hollow}");
    let mut place = place(shown);
    (place.light, place.fog) = (light, None);
    place.dome = Some(super::dome::black());
}

/// A flake is white, and the sun lights half of it. What a surface shows that faces this sun has the number 1.
fn has_the_sun(shown: &mut Shown, before: &[f32]) {
    let light = place(shown).light;
    let [shade, full] = [AROUND, 1.0].map(|number| light_of_number(Vec3::splat(number)));
    let direct = (full - shade) * LampState::WHITE * PI;
    place(shown).light = light.map(|light| LightState { direct, ..light });
    let snow = with(shown, 0.0, 1.0);
    let most = |numbers: &[f32]| numbers.iter().copied().fold(0.0, f32::max);
    let ratio = most(&snow) / most(before);
    let expected = f32::midpoint(AROUND, 1.0) / AROUND;
    assert!((ratio - expected).abs() < 0.03, "{ratio} for {expected}");
    place(shown).light = light;
}

/// Rain falls straight down, and in the wind it goes with it. What of a streak is right below a pixel says how it leans.
fn leans(shown: &mut Shown) {
    let width = usize::try_from(super::WIDTH).unwrap();
    // How well the picture goes with itself when it is moved by so many pixels to the right for eight down.
    let goes_along = |rain: &[f32], aside: isize| {
        let below = |at: usize| {
            let there = (at + 8 * width).checked_add_signed(aside)?;
            rain.get(there)
        };
        let pairs = rain.iter().enumerate();
        let both = pairs.filter_map(|(at, number)| Some(number.min(*below(at)?)));
        both.sum::<f32>()
    };
    let blows = |shown: &mut Shown, wind: Option<Vec2>| {
        place(shown).wind = wind.map(|direction| WindState {
            direction,
            strength: 0.7,
        });
        with(shown, 1.0, 0.0)
    };
    // The wind goes as fast as the rain falls: 8.4 metres a second and 8.5.
    for (wind, best) in [(None, 0), (Some(Vec2::X), 8), (Some(Vec2::NEG_X), -8)] {
        let rain = blows(shown, wind);
        let [left, down, right] = [-8, 0, 8].map(|aside| goes_along(&rain, aside));
        let most = match best {
            0 => down > left * 1.5 && down > right * 1.5,
            8 => right > down * 1.2 && right > left * 1.5,
            _ => left > down * 1.2 && left > right * 1.5,
        };
        assert!(most, "{wind:?}: {left}, {down}, {right}");
    }
    place(shown).wind = None;
}
