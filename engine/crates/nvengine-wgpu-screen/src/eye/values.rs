// SPDX-License-Identifier: GPL-3.0-only

//! Every number of the eye, and what the settings and a place make of them.
//!
//! All numbers of ours are at the top. They are a choice of this engine and say nothing about the original games.

use bevy::curve::cubic_splines::LinearSpline;
use bevy::math::Vec2;
use bevy::post_process::auto_exposure::{AutoExposure, AutoExposureCompensationCurve};
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};
use nvengine_render::place::{BloomState, EyeState};

/// How much light the bloom `enhanced` spreads close to what is bright and far around it, at a strength of 100.
const NEAR_GLOW: f32 = 0.37;
const FAR_GLOW: f32 = 0.8;
/// The light of a glow of Bevy goes up with about the third power of its strength, as measured. With this power half the setting is
/// about half the light.
const EACH: f32 = 0.3;
/// From which brightness on something glows at night and by day, where 1 is the white of a screen, and how softly that begins.
/// By day only what is brighter than white does. With less the sky would, and everything dark before it would turn grey.
const BRIGHT: [f32; 2] = [0.3, 1.2];
const SOFT: f32 = 0.15;
/// With so much light from all sides it is night and day, in candela per square metre. The sky of the engine has 60 to 85 at
/// night, 120 when the sun goes down and 290 at noon, as it was measured.
const LIGHT: [f32; 2] = [90.0, 190.0];
/// How much of the difference to [`REST`] the eye makes up for. With all of it a night would be as bright as a day.
const SHARE: f32 = 0.35;
/// The brightness of a picture, as a power of two, for which the eye changes nothing.
const REST: f32 = -2.5;
/// The most that the eye takes away from a bright picture and adds to a dark one, in stops. One stop is twice the light, so a
/// night gets half as bright again and no more.
const MOST: f32 = 0.6;
/// How many stops the eye goes in a second into the light, and into the dark.
const SPEED: [f32; 2] = [1.2, 0.5];
/// What 100 is for the brightness in stops, for the contrast as a power of two, and for the colours over their strength.
const BRIGHTNESS: f32 = 1.0;
const CONTRAST: f32 = 0.5;
const SATURATION: f32 = 0.6;
/// How far 100 moves white, as x and y in the colours of the CIE of 1931. It is about from 6500 to 5000 kelvin, and at −100 to
/// 10000. Daylight goes along both, and with x alone warm is pink.
const TEMPERATURE: [f32; 2] = [0.034, 0.032];
/// The brightness that every contrast leaves as it is: middle grey.
const MIDDLE: f32 = 0.18;

/// What most places of both games say, counted over all image spaces. In such a place the eye and the glow are ours, and another
/// place moves them from there. What the numbers do in the original is not measured: the request `image-space-eye`.
const USUAL_EYE: EyeState = EyeState {
    speed: 0.9,
    goal: 1.0,
    most: 1.0,
};
const USUAL_GLOW: BloomState = BloomState {
    radius: 7.0,
    from: 0.35,
    strength: 1.5,
};
/// No place makes the glow more than so many times as strong or as weak, nor what counts as bright.
const FAR_FROM_USUAL: f32 = 1.5;
/// How bright the glow of a place is that says 1, as Bevy takes it. It is chosen by the picture.
const OF_THE_PLACE: f32 = 0.1;

/// The darkest and the brightest that is measured, as powers of two.
const MEASURED: [f32; 2] = [-10.0, 6.0];

/// How the eye adapts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Adapting {
    speed: [f32; 2],
    share: f32,
    rest: f32,
    most: f32,
    /// What is brighter counts as this, as a power of two.
    brightest: f32,
}

impl Adapting {
    /// Ours, moved by what a place says from what most places say: how fast it is, which brightness it makes of a picture, and how
    /// much it takes up. A number that is none counts as the usual one.
    pub fn of(place: Option<&EyeState>) -> Self {
        let EyeState { speed, goal, most } = place.unwrap_or(&USUAL_EYE);
        let over = |number: f32, usual: f32| {
            let is_sound = is_a_strength(number);
            if is_sound { number / usual } else { 1.0 }
        };
        let speed = over(*speed, USUAL_EYE.speed).clamp(0.25, 4.0);
        let brighter = over(*goal, USUAL_EYE.goal).log2().clamp(-1.0, 1.0);
        Self {
            speed: SPEED.map(|of_ours| of_ours * speed),
            // More than all of it does not go.
            share: SHARE * over(*most, USUAL_EYE.most).clamp(0.25, 1.0),
            // In steps that nobody sees, so that the camera does not change in every frame of a sunset.
            rest: REST + (brighter * 16.0).round() / 16.0,
            most: MOST,
            brightest: MEASURED[1],
        }
    }

    /// How many stops the eye adds to a picture of this brightness.
    fn adds(&self, brightness: f32) -> f32 {
        ((self.rest - brightness) * self.share).clamp(-self.most, self.most)
    }

    /// For each brightness of the picture the one that is seen, where the line between them turns.
    fn turns(&self) -> Vec<Vec2> {
        let [darkest, _] = MEASURED;
        let turns = [-1.0, 1.0].map(|side| self.rest + side * self.most / self.share);
        // Bevy compares the ends of two lines to the last bit, and numbers like these are added without rounding.
        let exact = |number: f32| (number * 64.0).round() / 64.0;
        let mut points: Vec<Vec2> = Vec::new();
        for at in [darkest, turns[0], turns[1], self.brightest] {
            let at = exact(at.clamp(darkest, self.brightest));
            if points.last().is_none_or(|last| last.x < at) {
                points.push(Vec2::new(at, exact(at + self.adds(at))));
            }
        }
        points
    }

    /// The same as Bevy takes it.
    pub fn curve(&self) -> AutoExposureCompensationCurve {
        AutoExposureCompensationCurve::from_curve(LinearSpline::new(self.turns()))
            .expect("each point is brighter than the one before")
    }

    /// How many stops it goes in a second into the light, and into the dark.
    pub const fn speed(&self) -> [f32; 2] {
        self.speed
    }

    /// The speed with which nine tenths of the way are gone in a frame that took so many seconds, and less than all of it, because
    /// more would swing.
    pub fn at_once(passed: f32) -> f32 {
        // As if the shortest frame were a tenth of a millisecond. Without time nothing moves.
        0.9 * AutoExposure::default().exponential_transition_distance / passed.max(1e-4)
    }

    /// What Bevy needs beside the curve.
    pub fn meter(&self) -> AutoExposure {
        let [brighten, darken] = self.speed;
        AutoExposure {
            range: MEASURED[0]..=self.brightest,
            speed_brighten: brighten,
            speed_darken: darken,
            ..AutoExposure::default()
        }
    }
}

/// How bright things glow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glow {
    /// As a place says: how wide, from which brightness on, and how much.
    OfThePlace([f32; 3]),
    /// Ours: how strong, where 1 is the most that the setting gives, and from which brightness on.
    Enhanced { strength: f32, from: f32 },
}

impl Glow {
    /// That of a place, when it says one.
    ///
    /// What the numbers do is a `[hypothesis]`: claim C15 of `specs/weather/image-spaces.md`.
    pub fn of(place: &BloomState) -> Option<Self> {
        let BloomState {
            radius,
            from,
            strength,
        } = *place;
        let is_there = is_a_strength(strength) && is_a_strength(radius) && from.is_finite();
        is_there.then_some(Self::OfThePlace([radius, from, strength]))
    }

    /// Ours with a strength from 0 to 100, or nothing at 0. `around` is the light from all sides, in candela per square metre. A
    /// place moves it from what most places say.
    ///
    /// By day a fire is not brighter than a wall in the sun, and at night it is by far the brightest that is seen. So what
    /// counts as bright goes with the light.
    pub fn enhanced(strength: i64, around: f32, place: Option<&BloomState>) -> Option<Self> {
        let place = place.unwrap_or(&USUAL_GLOW);
        let over = |number: f32, usual: f32| {
            let over = if is_a_strength(number) {
                (number / usual).clamp(FAR_FROM_USUAL.recip(), FAR_FROM_USUAL)
            } else {
                1.0
            };
            // As above.
            (over * 64.0).round() / 64.0
        };
        let [night, day] = BRIGHT;
        // In steps that nobody sees, so that the camera does not change in every frame of a sunset.
        let [dark, light] = LIGHT;
        // A place can have any number for it, and what is none counts as night.
        let of_the_day = if around > dark {
            ((around - dark) / (light - dark)).min(1.0)
        } else {
            0.0
        };
        let of_the_day = (of_the_day * 64.0).round() / 64.0;
        let from = (night + (day - night) * of_the_day) * over(place.from, USUAL_GLOW.from);
        let strength = part(strength) * over(place.strength, USUAL_GLOW.strength);
        (strength > 0.0).then_some(Self::Enhanced { strength, from })
    }

    /// The same as Bevy takes it.
    pub fn bloom(self) -> Bloom {
        match self {
            Self::OfThePlace([radius, from, strength]) => Bloom {
                intensity: (strength * OF_THE_PLACE).min(1.0),
                high_pass_frequency: (radius / USUAL_GLOW.radius).min(1.0),
                prefilter: BloomPrefilter {
                    // A file has the number of a screen, and Bevy wants light.
                    threshold: from.max(0.0).powf(2.2),
                    threshold_softness: 0.0,
                },
                composite_mode: BloomCompositeMode::Additive,
                ..Bloom::NATURAL
            },
            Self::Enhanced { strength, from } => Bloom {
                intensity: strength.powf(EACH) * NEAR_GLOW,
                low_frequency_boost: strength.powf(EACH) * FAR_GLOW,
                prefilter: BloomPrefilter {
                    threshold: from,
                    threshold_softness: SOFT,
                },
                // Only what is bright is spread, so it comes on top.
                composite_mode: BloomCompositeMode::Additive,
                ..Bloom::NATURAL
            },
        }
    }
}

/// The colours that the player set over whatever the place gives, each from −100 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Colours {
    pub brightness: i64,
    pub contrast: i64,
    pub saturation: i64,
    pub temperature: i64,
}

impl Colours {
    /// The same as Bevy takes it.
    pub fn grading(self) -> ColorGrading {
        if self == Self::default() {
            return ColorGrading::default();
        }
        // Bevy works out (colour · gain) ^ (1 / gamma), and this makes brightness · middle · (colour / middle) ^ power of it,
        // so that black stays black. Its own `contrast` goes around one half, and in the dark nothing is left of a picture.
        // The brightness is a factor, because the eye that adapts writes its own number into the exposure.
        let brightness = (part(self.brightness) * BRIGHTNESS).exp2();
        let gamma = (-part(self.contrast) * CONTRAST).exp2();
        let section = ColorGradingSection {
            gain: (brightness * MIDDLE).powf(gamma) / MIDDLE,
            gamma,
            ..ColorGradingSection::default()
        };
        let [x, y] = TEMPERATURE.map(|far| part(self.temperature) * far);
        let saturation = part(self.saturation);
        let global = ColorGradingGlobal {
            temperature: x,
            // To the other side than y: above 0 it is magenta.
            tint: -y,
            // At −100 all colour is gone.
            post_saturation: 1.0 + saturation.min(saturation * SATURATION),
            ..ColorGradingGlobal::default()
        };
        ColorGrading::with_identical_sections(global, section)
    }
}

/// Whether a number of a place is one that can be worked with. A file can have any.
fn is_a_strength(number: f32) -> bool {
    number.is_finite() && number > 0.0
}

/// A setting that goes to 100 as a part of 1.
#[allow(clippy::cast_precision_loss, reason = "it is at most 100")]
fn part(hundredths: i64) -> f32 {
    hundredths as f32 / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(speed: f32, goal: f32, most: f32) -> EyeState {
        EyeState { speed, goal, most }
    }

    #[test]
    fn a_night_gets_brighter_and_stays_darker_than_a_day() {
        let eye = Adapting::of(None);
        // Moonlight, a cloudy day and snow in the sun, as powers of two.
        let [night, day, snow] = [-6.0, REST, 0.0].map(|light| light + eye.adds(light));
        assert!(night > -6.0 && snow < 0.0, "{night} {snow}");
        assert!((day - REST).abs() < 1e-6, "nothing changes at rest");
        assert!(
            night + 2.0 < day && day + 1.0 < snow,
            "{night} {day} {snow}"
        );
        assert!(eye.adds(-30.0) <= MOST && eye.adds(30.0) >= -MOST);
        let meter = eye.meter();
        assert!(meter.speed_brighten > meter.speed_darken);
    }

    #[test]
    fn a_place_moves_the_eye_from_that_of_the_engine_and_a_number_without_sense_does_not() {
        let ours = Adapting::of(None);
        assert_eq!(Adapting::of(Some(&USUAL_EYE)), ours);
        let of = |speed, goal, most| Adapting::of(Some(&place(speed, goal, most)));
        // Twice the brightness is one stop, and the eye goes its share of that way.
        let bright = of(1.8, 2.0, 1.0);
        for light in [-3.0, REST, -2.0] {
            let more = bright.adds(light) - ours.adds(light);
            assert!((more - SHARE).abs() < 1e-6, "{more} at {light}");
        }
        assert_eq!(bright.speed, SPEED.map(|speed| 2.0 * speed));
        // One that takes up half as much does half as much.
        let half = of(0.9, 1.0, 0.5);
        assert!((half.adds(-3.0) - ours.adds(-3.0) / 2.0).abs() < 1e-6);
        for wrong in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            for eye in [
                of(wrong, 1.0, 1.0),
                of(0.9, wrong, 1.0),
                of(0.9, 1.0, wrong),
            ] {
                assert_eq!(eye, ours, "{wrong}");
            }
        }
        // No place can make the picture dark or white.
        for goal in [1e-20, 1e20] {
            assert!((of(0.9, goal, 1.0).rest - REST).abs() <= 1.0);
        }
    }

    #[test]
    fn every_eye_makes_a_curve_that_bevy_takes() {
        // It stops with an error when it does not.
        let _ = Adapting::of(None).curve();
        for goal in [1e-30, 0.001, 0.18, 1.0, 77.7, 1e30] {
            for most in [1e-30, 0.18, 0.3, 1.0, 1e30] {
                let eye = Adapting::of(Some(&place(1.0, goal, most)));
                let turns = eye.turns();
                assert!(turns.is_sorted_by(|one, next| one.x < next.x), "{turns:?}");
                let _ = eye.curve();
            }
        }
    }

    #[test]
    fn what_glows_goes_with_the_light_and_with_the_strength() {
        let from = |around: f32| match Glow::enhanced(50, around, None) {
            Some(Glow::Enhanced { from, .. }) => from,
            other => panic!("{other:?}"),
        };
        // By moonlight, and an hour before the sun goes down.
        assert!((from(85.0) - BRIGHT[0]).abs() < 1e-6);
        assert!((from(200.0) - BRIGHT[1]).abs() < 1e-6);
        let evening = from(120.0);
        assert!(evening > from(0.0) && evening < from(f32::MAX));
        assert!(
            (evening - from(120.1)).abs() < 1e-6,
            "it does not change all the time"
        );
        // A file can have any number.
        assert!(from(f32::NAN).is_finite() && from(f32::INFINITY).is_finite());
        assert_eq!(Glow::enhanced(0, 0.0, None), None);
        let bloom = |strength| Glow::enhanced(strength, 0.0, None).unwrap().bloom();
        assert!(bloom(100).intensity > bloom(50).intensity);
        assert!(bloom(50).intensity > bloom(1).intensity);
    }

    #[test]
    fn a_place_moves_the_glow_of_the_engine_and_not_by_much() {
        let of = |from, strength| {
            let place = BloomState {
                from,
                strength,
                ..USUAL_GLOW
            };
            match Glow::enhanced(50, 0.0, Some(&place)) {
                Some(Glow::Enhanced { strength, from }) => [strength / 0.5, from / BRIGHT[0]],
                other => panic!("{other:?}"),
            }
        };
        let ours = [1.0, 1.0];
        assert_eq!(of(USUAL_GLOW.from, USUAL_GLOW.strength), ours);
        let [strength, from] = of(0.28, 1.875);
        assert!((strength - 1.25).abs() < 0.01 && (from - 0.8).abs() < 0.01);
        assert_eq!(of(0.0, f32::NAN), ours);
        let [strength, from] = of(1e9, 1e9);
        assert!((strength - 1.5).abs() < 0.01 && (from - 1.5).abs() < 0.01);
    }

    #[test]
    fn a_place_glows_as_it_says_and_not_without_sense() {
        let glow = |radius, from, strength| {
            Glow::of(&BloomState {
                radius,
                from,
                strength,
            })
        };
        let bloom = glow(3.5, 0.5, 2.0).unwrap().bloom();
        assert!((bloom.high_pass_frequency - 0.5).abs() < 1e-6);
        // The light of the number 0.5 of a screen.
        assert!((bloom.prefilter.threshold - 0.2176).abs() < 1e-3);
        assert!((bloom.intensity - 0.2).abs() < 1e-6);
        assert!(glow(9.0, 0.0, 99.0).unwrap().bloom().intensity <= 1.0);
        for wrong in [f32::NAN, f32::INFINITY] {
            assert_eq!(glow(wrong, 0.7, 0.2), None);
            assert_eq!(glow(0.5, wrong, 0.2), None);
            assert_eq!(glow(0.5, 0.7, wrong), None);
        }
        assert_eq!(glow(0.5, 0.7, 0.0), None);
        assert_eq!(glow(0.0, 0.7, 0.2), None);
    }

    #[test]
    fn colours_at_0_are_those_of_bevy_without_any() {
        assert_eq!(Colours::default().grading(), ColorGrading::default());
    }
}
