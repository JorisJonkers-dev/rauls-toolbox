// SPDX-License-Identifier: GPL-3.0-only

//! When lightning comes, and how bright it is.
//!
//! The record of a weather says how often and in which colour. At which moments it comes, how long it lasts and how bright it is are a
//! choice of this engine, and the request `what-falls` asks the game: claim C52 of
//! `specs/weather/weather-climate-and-day.md`.

use std::time::Duration;

use bevy::math::Vec3;
use nvengine_render::light_of_number;
use nvengine_render::place::{CloudsState, LampState};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings};

use crate::chance::{mix, unit};

/// Whether there is lightning. It is an option for comfort, so it stands with the others of the interface, and nothing there shows a
/// flash.
pub const LIGHTNING: SettingKey<bool> = SettingKey::new("ui.lightning");
/// `LESS_MOTION` of `nvengine-ui-bevy`: who wants less motion gets no flash either.
const LESS_MOTION: &str = "ui.less-motion";

pub(super) fn def() -> SettingDef {
    let about = "Lightning lights up the land and the clouds in a storm, never more than twice in a second. Switch it off \
                 if flashing light harms you. Reduce motion switches it off too.";
    SettingDef::switch(LIGHTNING, "Lightning flashes", about, true)
}

/// Whether the player wants flashes.
pub(super) fn is_wanted(settings: &Settings) -> bool {
    settings.get(LIGHTNING) && settings.value(LESS_MOTION) != Some(&SettingValue::Bool(true))
}

/// In each of so many seconds one lightning comes at most. With the largest number of a record it comes in all of them.
const EVERY: u64 = 5;
/// It comes this late in them at the earliest, and so long before their end at the latest. So two are never close.
const EARLIEST: f32 = 0.7;
const LATEST: f32 = 1.0;
/// How long after the first flash of a lightning a second one comes, at least and at most, in seconds, and how many have one.
const AGAIN: [f32; 2] = [0.36, 0.55];
const TWICE: f32 = 0.6;
/// A flash is there in so many seconds, and then this long until a third of it is left.
const RISES: f32 = 0.03;
const FADES: f32 = 0.11;
/// Less than this is no step of a screen, and then it is over.
const DARK: f32 = 1.0 / 256.0;

/// How bright one flash is so many seconds after it began.
fn flash(since: f32) -> f32 {
    if since < 0.0 {
        0.0
    } else if since < RISES {
        since / RISES
    } else {
        ((RISES - since) / FADES).exp()
    }
}

/// How bright the lightning is at this moment, from 0 to 1, when it comes so often.
///
/// It is a function of the time alone, so it is the same on every machine that has the same time, and nothing has to be kept.
#[must_use]
pub fn level(often: f32, time: Duration) -> f32 {
    let number = time.as_secs() / EVERY;
    let chance = |of: u64| unit(mix(mix(number).wrapping_add(of)));
    if chance(0) >= often {
        return 0.0;
    }
    let along = Duration::new(time.as_secs() % EVERY, time.subsec_nanos()).as_secs_f32();
    let room = f32::from(u8::try_from(EVERY).unwrap_or(u8::MAX)) - EARLIEST - LATEST;
    let first = EARLIEST + chance(1) * room;
    let [least, most] = AGAIN;
    let second = first + least + chance(2) * (most - least);
    let again = if chance(3) < TWICE {
        flash(along - second)
    } else {
        0.0
    };
    let level = flash(along - first).max(again) * (0.6 + 0.4 * chance(4));
    if level < DARK { 0.0 } else { level }
}

/// These clouds in the light of a lightning of this colour and brightness, with its light on the land.
///
/// At its brightest it has the colour of the record as it is, so in a white one white ground is white, however dark the night is.
#[must_use]
pub fn lit(clouds: &CloudsState, colour: Vec3, level: f32) -> CloudsState {
    let mut clouds = clouds.clone();
    clouds.flash = light_of_number(colour * level) * LampState::WHITE;
    for layer in &mut clouds.layers {
        let number = layer.colour.powf(1.0 / 2.2) + colour * level;
        layer.colour = light_of_number(number);
    }
    clouds
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec2;
    use nvengine_render::place::CloudState;

    use super::*;

    /// Two hours in steps of a hundredth of a second, each with how bright it is.
    fn two_hours(often: f32) -> Vec<f32> {
        let steps = (0..720_000_u64).map(|step| Duration::from_millis(step * 10));
        steps.map(|time| level(often, time)).collect()
    }

    /// The steps in which a flash begins: it was darker and gets brighter.
    fn flashes(levels: &[f32]) -> Vec<usize> {
        let begins =
            |at: usize| levels[at] > levels[at - 1] && (at < 2 || levels[at - 1] <= levels[at - 2]);
        (1..levels.len()).filter(|at| begins(*at)).collect()
    }

    #[test]
    fn it_comes_as_often_as_the_weather_says_and_never_flashes_more_than_twice_in_a_second() {
        assert!(two_hours(0.0).iter().all(|level| *level == 0.0));
        for (often, least, most) in [(0.25, 320, 400), (1.0, 1400, 1440)] {
            let levels = two_hours(often);
            assert!(levels.iter().all(|level| (0.0..=1.0).contains(level)));
            let flashes = flashes(&levels);
            // Each second is looked at from every flash on.
            for pair in flashes.windows(3) {
                assert!(pair[2] - pair[0] > 100, "{pair:?}");
            }
            // A lightning with two flashes is one lightning.
            let is_new = |pair: &&[usize]| pair[1] - pair[0] > 60;
            let count = flashes.windows(2).filter(is_new).count();
            assert!((least..=most).contains(&count), "{count} for {often}");
            let twice = flashes.len() - count;
            assert!(twice > count / 3 && twice < count, "{twice} of {count}");
        }
    }

    #[test]
    fn a_flash_does_not_end_at_an_edge() {
        let levels = two_hours(1.0);
        for pair in levels.windows(2) {
            assert!(pair[0] - pair[1] < 0.12, "{pair:?}");
        }
        let dark = levels.iter().filter(|level| **level < 0.01).count();
        assert!(dark * 10 > levels.len() * 7, "{dark}");
    }

    #[test]
    fn it_lights_the_land_and_every_cloud_in_its_colour() {
        let cloud = |number: f32| CloudState {
            layer: 0,
            picture: "made".into(),
            speed: Vec2::ZERO,
            colour: light_of_number(Vec3::splat(number)),
            share: 0.5,
        };
        let before = CloudsState {
            layers: vec![cloud(0.2), cloud(0.4)],
            ..CloudsState::default()
        };
        let after = lit(&before, Vec3::new(1.0, 0.5, 0.0), 0.5);
        // White ground in no other light shows a half in red, half of that in green, and no blue.
        let shows = (after.flash / LampState::WHITE).powf(1.0 / 2.2);
        assert!(shows.distance(Vec3::new(0.5, 0.25, 0.0)) < 1e-5, "{shows}");
        for (cloud, number) in after.layers.iter().zip([0.2, 0.4]) {
            let shows = cloud.colour.powf(1.0 / 2.2);
            let expected = Vec3::new(0.5, 0.25, 0.0) + number;
            assert!(shows.distance(expected) < 1e-5, "{shows}");
            assert_eq!(cloud.share, 0.5);
        }
    }
}
