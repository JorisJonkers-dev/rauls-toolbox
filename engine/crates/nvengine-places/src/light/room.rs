// SPDX-License-Identifier: GPL-3.0-only

//! From the light that a room states to the light and the fog of the scene.

use std::f32::consts::PI;

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::Vec3;
use nvengine_render::place::{FogState, LampState};
use nvengine_render::{LightState, light_of_number};
use nvengine_world::axes::direction_to_bevy;
use nvsim_light::RoomLight;

/// How many units of a plugin file a metre has, as in `nvengine_world::axes`.
pub const UNITS: f32 = 70.0;

/// The three numbers of a colour of a record, with 1 for 255.
pub fn numbers(colour: [u8; 3]) -> Vec3 {
    Vec3::from_array(colour.map(f32::from)) / 255.0
}

/// A colour of a record as a screen shows it. That it is stored like the colours of a texture is a `[hypothesis]`, as with
/// those of the ground.
fn seen([red, green, blue]: [u8; 3]) -> Vec3 {
    LinearRgba::from(Srgba::rgb_u8(red, green, blue)).to_vec3()
}

/// The light of the room. White light around shows a white wall as white.
///
/// A wall that the directed light falls on straight shows the sum of the numbers of both: claim C33 of
/// `specs/light/rooms-and-lamps.md`. So that light is what is missing from the light around to the light of the sum, as with the sun
/// of a weather.
pub fn light(room: &RoomLight) -> LightState {
    let fade = room.directional_fade.unwrap_or(1.0).max(0.0);
    let around = numbers(room.ambient);
    let both = light_of_number(around + numbers(room.directional) * fade);
    let around = light_of_number(around);
    LightState {
        from: from(room.rotation_xy, room.rotation_z),
        // What comes from one side is spread over half a ball by a surface without gloss.
        direct: (both - around) * LampState::WHITE * PI,
        around: around * LampState::WHITE,
    }
}

/// Where the directed light comes from. The numbers say where it goes: XY degrees clockwise from north and Z degrees up, so 270
/// for Z is a light from straight above. That is a `[hypothesis]`, claim C3 of `specs/light/rooms-and-lamps.md`, and the request
/// `room-shadows` settles it.
#[expect(
    clippy::cast_precision_loss,
    reason = "an angle in degrees is a small number"
)]
fn from(xy: i32, z: i32) -> Vec3 {
    let [around, up] = [xy % 360, z % 360].map(|degrees| (degrees as f32).to_radians());
    let level = up.cos();
    let goes = [around.sin() * level, around.cos() * level, up.sin()];
    -direction_to_bevy(goes).normalize()
}

/// The fog of the room, and where drawing ends. Nothing when the room has neither.
///
/// A fog that ends where it begins or before is none, a room without a power has 1, and an end at 0 is no end. No page says
/// what the game does with such numbers, so these are choices.
pub fn fog(room: &RoomLight) -> Option<FogState> {
    let end = room.clip_distance.filter(|end| *end > 0.0);
    let is_real = room.fog_near.is_finite() && room.fog_far.is_finite();
    let has_fog = is_real && room.fog_far > room.fog_near && room.fog_far > 0.0;
    if !has_fog && end.is_none() {
        return None;
    }
    // In a room that only ends somewhere no fog is seen before that.
    let [near, far] = match end {
        Some(end) if !has_fog => [end, end],
        _ => [room.fog_near, room.fog_far],
    };
    Some(FogState {
        colour: seen(room.fog),
        near: near / UNITS,
        far: far / UNITS,
        power: room.fog_power.filter(|power| *power > 0.0).unwrap_or(1.0),
        end: end.map(|end| end / UNITS),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: RoomLight = RoomLight {
        ambient: [0, 255, 186],
        directional: [255, 0, 0],
        fog: [255, 255, 255],
        fog_near: 70.0,
        fog_far: 700.0,
        rotation_xy: 0,
        rotation_z: 0,
        directional_fade: Some(0.5),
        clip_distance: Some(1400.0),
        fog_power: Some(2.0),
    };

    #[test]
    fn the_light_has_the_colours_of_the_record_and_the_fade_of_the_directed_one() {
        let light = light(&ROOM);
        // 186 is half of the light of 255.
        let around = light.around / LampState::WHITE;
        assert!(
            (around - Vec3::new(0.0, 1.0, 0.5)).length() < 0.01,
            "{around}"
        );
        let direct = light.direct / LampState::WHITE / PI;
        let half = light_of_number(Vec3::X * 0.5);
        assert!((direct - half).length() < 1e-5, "{direct}");
        // What faces the directed light shows the sum of the two numbers, and not of their light.
        let grey = RoomLight {
            ambient: [51; 3],
            directional: [102; 3],
            directional_fade: None,
            ..ROOM
        };
        let grey = super::light(&grey);
        let both = (grey.around + grey.direct / PI) / LampState::WHITE;
        let expected = light_of_number(Vec3::splat(0.6));
        assert!((both - expected).length() < 1e-5, "{both}");
    }

    #[test]
    fn a_room_that_does_not_say_how_strong_has_all_of_it() {
        let room = RoomLight {
            directional_fade: None,
            ..ROOM
        };
        assert!((super::light(&room).direct.x / LampState::WHITE / PI - 1.0).abs() < 1e-5);
    }

    #[test]
    fn one_number_turns_the_light_around_and_the_other_one_lifts_it() {
        // North is -Z, east is X and up is Y. The numbers say where the light goes, and it comes from the other side.
        for (numbers, expected) in [
            ([0, 0], Vec3::Z),
            ([90, 0], Vec3::NEG_X),
            ([-90, 0], Vec3::X),
            ([450, 0], Vec3::NEG_X),
            ([0, 270], Vec3::Y),
            ([0, -90], Vec3::Y),
            ([90, 315], Vec3::new(-1.0, 1.0, 0.0).normalize()),
        ] {
            let from = from(numbers[0], numbers[1]);
            assert!(from.distance(expected) < 1e-5, "{numbers:?} {from}");
        }
    }

    #[test]
    fn the_fog_is_in_metres_and_only_there_when_the_room_has_one() {
        let expected = FogState {
            colour: Vec3::ONE,
            near: 1.0,
            far: 10.0,
            power: 2.0,
            end: Some(20.0),
        };
        assert_eq!(fog(&ROOM), Some(expected));
        let without = RoomLight {
            clip_distance: None,
            fog_power: None,
            ..ROOM
        };
        let expected = FogState {
            power: 1.0,
            end: None,
            ..expected
        };
        assert_eq!(fog(&without), Some(expected));
        let none = RoomLight {
            fog_near: 0.0,
            fog_far: 0.0,
            clip_distance: Some(0.0),
            ..ROOM
        };
        assert_eq!(fog(&none), None);
        let broken = RoomLight {
            fog_near: f32::NEG_INFINITY,
            fog_far: 700.0,
            ..none
        };
        assert_eq!(fog(&broken), None);
        // Nothing is seen past its end, and no fog before.
        let ends = RoomLight {
            clip_distance: Some(70.0),
            ..none
        };
        let ends = fog(&ends).unwrap();
        assert_eq!((ends.near, ends.far, ends.end), (1.0, 1.0, Some(1.0)));
    }
}
