// SPDX-License-Identifier: GPL-3.0-only

//! From a lamp that hangs somewhere to one of the scene.

use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_render::light_of_number;
use nvengine_render::place::{LampState, SpotState};
use nvengine_world::axes::{direction_to_bevy, to_bevy, turn_to_bevy};
use nvsim_light::stores::near::HangingLamp;
use nvsim_light::{Lamp, LampMark};

use super::flicker;
use super::room::{UNITS, numbers};

/// Where a spot shines that is not turned, with the axes of a plugin file: straight down. That is a `[hypothesis]`, which the
/// request `lamp-falloff` settles, and so is that its angle is the whole width of the cone.
const SPOT: [f32; 3] = [0.0, 0.0, -1.0];
/// The cone of a spot whose record has none, in degrees. A choice of this engine.
const CONE: f32 = 90.0;

/// The light of a lamp that shines to all sides, in the middle of the scene and so many seconds after the start of the game. Nothing
/// for one that gives no light, or whose radius or strength is no number: a damaged file must not spoil the rest of the picture.
pub fn light(id: FormId, shines: &Lamp, seconds: f64) -> Option<LampState> {
    if !shines.radius.is_finite() || shines.radius <= 0.0 {
        return None;
    }
    // Claim C15 of `specs/light/rooms-and-lamps.md` for the fade, which multiplies the numbers of the colour and not its light, and
    // C16 for a lamp that takes light away.
    let left = flicker::share(id, shines.marks, seconds);
    let sign = if LampMark::Negative.is_in(shines.marks) {
        -1.0
    } else {
        1.0
    };
    let colour = light_of_number(numbers(shines.colour) * shines.fade.max(0.0)) * left * sign;
    if colour == Vec3::ZERO || !colour.is_finite() {
        return None;
    }
    // With an exponent of 0 the curve of the backend gives no light at all. No page says what the game does then.
    let exponent =
        Some(shines.falloff_exponent).filter(|exponent| exponent.is_finite() && *exponent > 0.0);
    Some(LampState {
        place: Vec3::ZERO,
        colour,
        radius: shines.radius / UNITS,
        exponent: exponent.unwrap_or(1.0),
        shadow: false,
        spot: None,
        walls: None,
    })
}

/// The lamp between its last two ticks. Nothing for one that is off or gives no light.
///
/// Its model says how far the light is from the place of the lamp, before the lamp is turned.
pub fn state(
    id: FormId,
    [previous, current]: [&HangingLamp; 2],
    off: Vec3,
    fraction: f32,
    seconds: f64,
) -> Option<LampState> {
    let shines = &current.shines;
    let light = current.is_on.then(|| light(id, shines, seconds))??;
    // From one space to another there is no way in between.
    let previous = if previous.space == current.space {
        previous
    } else {
        current
    };
    let [from, to] = [previous, current].map(|lamp| to_bevy(lamp.position.xyz()));
    let shadow = LampMark::SpotShadow.is_in(shines.marks);
    let is_spot = shadow || LampMark::Spot.is_in(shines.marks);
    // Most lamps are a place and no more, so nobody works out how those are turned.
    let turn = (is_spot || off != Vec3::ZERO).then(|| {
        let [before, after] = [previous, current].map(|lamp| turn_to_bevy(lamp.turn.radians()));
        before.slerp(after, fraction)
    });
    let turn = turn.unwrap_or_default();
    let spot = is_spot.then(|| {
        let cone = Some(shines.field_of_view).filter(|angle| *angle > 0.0);
        SpotState {
            direction: turn * direction_to_bevy(SPOT),
            angle: cone.unwrap_or(CONE).min(360.0).to_radians(),
        }
    });
    Some(LampState {
        place: from.lerp(to, fraction) + turn * off,
        shadow,
        spot,
        ..light
    })
}

#[cfg(test)]
mod tests {
    use nvsim_light::Marks;
    use nvsim_testkit::id;
    use nvsim_world::{Position, Space, Turn};

    use super::super::tests::{half, hangs};
    use super::*;

    /// The lamp with these marks as the scene gets it.
    fn with(marks: &[LampMark]) -> LampState {
        let mut lamp = hangs([70.0, 140.0, 210.0]);
        lamp.shines.marks = marks
            .iter()
            .fold(Marks::default(), |all, mark| all.with(*mark as u8, true));
        state(id(0, 1), [&lamp, &lamp], Vec3::ZERO, 0.0, 0.0).unwrap()
    }

    #[test]
    fn every_value_of_a_lamp_is_in_the_scene() {
        let expected = LampState {
            place: Vec3::new(1.0, 3.0, -2.0),
            // The colour of the record is white, with the fade 0.5. That is half of its number.
            colour: Vec3::splat(half()),
            radius: 4.0,
            exponent: 1.5,
            shadow: false,
            spot: None,
            walls: None,
        };
        assert_eq!(with(&[]), expected);
        let negative = LampState {
            colour: Vec3::splat(-half()),
            ..expected
        };
        assert_eq!(with(&[LampMark::Negative]), negative);
    }

    #[test]
    fn a_lamp_without_an_exponent_has_1() {
        let mut lamp = hangs([0.0; 3]);
        for none in [0.0, f32::NAN, f32::INFINITY] {
            lamp.shines.falloff_exponent = none;
            let shown = state(id(0, 1), [&lamp, &lamp], Vec3::ZERO, 0.0, 0.0).unwrap();
            assert_eq!(shown.exponent, 1.0);
        }
    }

    #[test]
    fn a_lamp_that_gives_no_light_is_not_in_the_scene() {
        let change: [fn(&mut HangingLamp); 7] = [
            |lamp| lamp.is_on = false,
            |lamp| lamp.shines.radius = 0.0,
            |lamp| lamp.shines.radius = f32::NAN,
            |lamp| lamp.shines.radius = f32::INFINITY,
            |lamp| lamp.shines.fade = f32::INFINITY,
            |lamp| lamp.shines.fade = 0.0,
            |lamp| lamp.shines.colour = [0; 3],
        ];
        for change in change {
            let mut lamp = hangs([0.0; 3]);
            change(&mut lamp);
            assert_eq!(state(id(0, 1), [&lamp, &lamp], Vec3::ZERO, 0.0, 0.0), None);
        }
    }

    #[test]
    fn a_spot_shines_down_in_a_cone_and_turns_with_its_lamp() {
        let spot = with(&[LampMark::Spot]);
        assert!(!spot.shadow);
        let cone = spot.spot.unwrap();
        assert!(cone.direction.distance(Vec3::NEG_Y) < 1e-5);
        assert!((cone.angle.to_degrees() - 60.0).abs() < 1e-3);
        let shadow = with(&[LampMark::SpotShadow]);
        assert!(shadow.shadow && shadow.spot.is_some());

        let mut lamp = hangs([0.0; 3]);
        lamp.shines.marks = Marks::default().with(LampMark::Spot as u8, true);
        lamp.shines.field_of_view = 0.0;
        let before = lamp;
        // A quarter about X, clockwise from its positive end, turns what points down to the south.
        lamp.turn = Turn::new([std::f32::consts::FRAC_PI_2, 0.0, 0.0]).unwrap();
        let shown = |fraction| {
            let shown = state(id(0, 1), [&before, &lamp], Vec3::ZERO, fraction, 0.0).unwrap();
            shown.spot.unwrap()
        };
        assert!((shown(1.0).angle.to_degrees() - CONE).abs() < 1e-3);
        let south = shown(1.0).direction;
        assert!(south.y.abs() < 1e-5 && south.z.abs() > 0.999, "{south}");
        let half = shown(0.5).direction;
        assert!(half.distance((south + Vec3::NEG_Y).normalize()) < 1e-3);
    }

    #[test]
    fn a_lamp_that_is_carried_glides_and_one_that_went_through_a_door_does_not() {
        let mut lamp = hangs([0.0; 3]);
        let before = lamp;
        lamp.position = Position::new([140.0, 0.0, 0.0]).unwrap();
        let place = |lamp: &HangingLamp| {
            let shown = state(id(0, 1), [&before, lamp], Vec3::ZERO, 0.25, 0.0);
            shown.unwrap().place
        };
        assert_eq!(place(&lamp), Vec3::X * 0.5);
        lamp.space = Space::Inside(id(0, 0x99));
        assert_eq!(place(&lamp), Vec3::X * 2.0);
    }
}
