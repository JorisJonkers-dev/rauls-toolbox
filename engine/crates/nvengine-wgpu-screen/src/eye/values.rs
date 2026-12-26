// SPDX-License-Identifier: GPL-3.0-only

//! Every number of the eye, and what a place makes of them.
//!
//! All numbers of ours are at the top. They are a choice of this engine and say nothing about the original games.

use bevy::curve::cubic_splines::LinearSpline;
use bevy::math::Vec2;
use bevy::post_process::auto_exposure::{AutoExposure, AutoExposureCompensationCurve};
use nvengine_render::place::EyeState;

/// How much of the difference to [`REST`] the eye makes up for. With all of it a night would be as bright as a day.
const SHARE: f32 = 0.35;
/// The brightness of a picture, as a power of two, for which the eye changes nothing.
const REST: f32 = -2.5;
/// The most that the eye takes away from a bright picture and adds to a dark one, in stops. One stop is twice the light, so a
/// night gets half as bright again and no more.
const MOST: f32 = 0.6;
/// How many stops the eye goes in a second into the light, and into the dark.
const SPEED: [f32; 2] = [1.2, 0.5];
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
    /// That of a place, or ours when it says nothing.
    ///
    /// The numbers of a place are taken by what they are called: stops in a second, the brightness at which the eye is at
    /// rest, and the most that counts. `[hypothesis]` until `image-space-curve` of docs/design/original-places.md is
    /// measured.
    pub fn of(place: Option<&EyeState>) -> Self {
        let [darkest, brightest] = MEASURED;
        let ours = Self {
            speed: SPEED,
            share: SHARE,
            rest: REST,
            most: MOST,
            brightest,
        };
        let Some(EyeState { speed, goal, most }) = place else {
            return ours;
        };
        if [speed, goal, most].iter().any(|one| !is_a_strength(**one)) {
            return ours;
        }
        Self {
            speed: [*speed; 2],
            share: 1.0,
            rest: goal.log2().clamp(darkest, brightest),
            most: brightest - darkest,
            brightest: most.log2().clamp(darkest + 1.0, brightest),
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

/// Whether a number of a place is one that can be worked with. A file can have any.
fn is_a_strength(number: f32) -> bool {
    number.is_finite() && number > 0.0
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
    fn a_place_has_its_own_eye_and_one_without_sense_has_that_of_the_engine() {
        let ours = Adapting::of(None);
        let own = Adapting::of(Some(&place(2.0, 0.25, 1.0)));
        assert_ne!(own, ours);
        for light in [-9.0, -4.0, 0.0] {
            assert!((light + own.adds(light) + 2.0).abs() < 1e-6, "{light}");
        }
        for wrong in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            for eye in [
                place(wrong, 0.25, 1.0),
                place(2.0, wrong, 1.0),
                place(2.0, 0.25, wrong),
            ] {
                assert_eq!(Adapting::of(Some(&eye)), ours, "{eye:?}");
            }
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
}
