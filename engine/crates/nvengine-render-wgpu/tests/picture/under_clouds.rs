// SPDX-License-Identifier: GPL-3.0-only

//! The step with the light that comes down from a covered sky.
//!
//! A white floor lies in the open but for a roof over its western part. Two white cards face the sun in the south, one under the
//! middle of the roof and one high in the open, and a small plate throws a shadow on the open floor.

use std::sync::Arc;

use bevy::math::Vec3;
use bevy::transform::components::Transform;
use nvdata_nif::model::ModelPart;
use nvengine_render::{CameraState, Sky, SkyState};
use nvengine_render_wgpu::SOFT_UNDER_CLOUDS;
use nvplay_contract::describe::SettingValue;
use nvsim_world::Space;

use super::Shown;
use super::light::{in_the_dark, is_lit, light_at, of_number, place, square, sunny};

/// Where all of it is. It is far away from the other things of the room, so nothing else throws a shadow here.
pub const SHED: Vec3 = Vec3::new(0.0, 0.0, 400.0);
/// The middle of the roof, and how far it goes to each side.
const ROOF: Vec3 = Vec3::new(-6.0, 3.0, 0.0);
const HALF_A_ROOF: f32 = 4.0;
/// The middles of the cards.
const CARDS: [Vec3; 2] = [Vec3::new(-6.0, 0.8, 0.0), Vec3::new(6.0, 3.0, 0.0)];
/// The plate. The sun shines from the south so that a shadow lies three quarters of its height to the north.
const PLATE: Vec3 = Vec3::new(2.0, 1.5, 3.0);
const SUN: Vec3 = Vec3::new(0.0, 0.8, 0.6);

/// A level white square that is seen from above, or from below.
fn level(middle: Vec3, half: f32, is_seen_from_above: bool) -> ModelPart {
    let up = if is_seen_from_above { 1.0 } else { -1.0 };
    let corners = [[-1.0, up], [1.0, up], [1.0, -up], [-1.0, -up]];
    let corners = corners.map(|[east, south]| middle + Vec3::new(east, 0.0, south) * half);
    ModelPart {
        positions: corners.map(nvengine_world::axes::to_plugin).into(),
        normals: Some(vec![[0.0, 0.0, up]; 4]),
        colours: Some(vec![[1.0; 4]; 4]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        ..ModelPart::default()
    }
}

/// The parts of the model.
pub fn parts() -> Vec<ModelPart> {
    let mut parts = vec![
        level(Vec3::ZERO, 12.0, true),
        level(ROOF + Vec3::Y * 0.05, HALF_A_ROOF, true),
        level(ROOF, HALF_A_ROOF, false),
        level(PLATE, 0.2, true),
    ];
    parts.extend(CARDS.map(|card| square(Vec3::Z, card, 0.6, [1.0; 3])));
    parts
}

fn from(eye: Vec3, to: Vec3) -> CameraState {
    let eye = SHED + eye;
    CameraState {
        place: eye,
        rotation: Transform::from_translation(eye)
            .looking_at(SHED + to, Vec3::Y)
            .rotation,
        ..CameraState::default()
    }
}

/// Under the thickest clouds level ground in the open has about a sixth less of the light of the sun. A third of it comes from above
/// there: a small shadow is weak, a card has half of it, and nothing under a roof gets any lighter.
pub fn from_above(shown: &mut Shown, room: Space) {
    let low = from(Vec3::new(-6.0, 1.6, 14.0), Vec3::new(-6.0, 1.5, 0.0));
    let high = from(Vec3::new(2.0, 9.0, 12.0), Vec3::new(2.0, 1.0, 0.0));
    in_the_dark(shown, room, low, |shown| {
        // As a room without a light of its own, it has the light of the sky.
        place(shown).light = None;
        let Sky(Some(sky)) = sunny(SUN, true) else {
            unreachable!("there is a sun");
        };
        let mut seen = |spread: f32, is_soft: bool| {
            shown.set(SOFT_UNDER_CLOUDS.name(), SettingValue::Bool(is_soft));
            let sky = SkyState {
                spread,
                ..SkyState::clone(&sky)
            };
            shown.app.insert_resource(Sky(Some(Arc::new(sky))));
            let mut look = |camera: CameraState, places: [Vec3; 3]| {
                shown.app.insert_resource(camera);
                let picture = shown.picture();
                places.map(|place| light_at(&picture, &camera, SHED + place))
            };
            let shade = PLATE.with_y(0.0) - Vec3::Z * PLATE.y * SUN.z / SUN.y;
            [
                look(low, [Vec3::new(-7.5, 0.0, -2.0), CARDS[0], ROOF]),
                look(high, [Vec3::new(6.0, 0.0, 5.0), CARDS[1], shade]),
            ]
        };
        let (shade, in_the_sun) = (of_number(0.25), of_number(0.75));
        // The numbers of both lights are added, and the angle takes from that of the sun.
        let with_sun = |number: f32, share: f32| of_number(0.25 + (number - 0.25) * share);
        let [floor, card] = [SUN.y, SUN.z].map(|share| with_sun(0.75, share));
        let without = [[shade; 3], [floor, card, shade]];
        for (spread, is_soft) in [(0.0, true), (1.0, false)] {
            let now = seen(spread, is_soft);
            for (light, expected) in now.into_iter().flatten().zip(without.concat()) {
                is_lit(light, expected);
            }
        }
        // The clouds take half of the sun, and two thirds of that come down.
        let half = shade.midpoint(in_the_sun).x.powf(1.0 / 2.2);
        let above = (floor - shade) / 3.0;
        let [dim_floor, dim_card] = [SUN.y, SUN.z].map(|share| with_sun(half, share));
        let open = [dim_floor + above, dim_card + above / 2.0, shade + above];
        let part = ((open[0] - shade) / (floor - shade)).x;
        assert!((part - 5.0 / 6.0).abs() < 0.02, "{part}");
        for (light, expected) in seen(1.0, true)
            .into_iter()
            .flatten()
            .zip([[shade; 3], open].concat())
        {
            is_lit(light, expected);
        }
        shown.set(SOFT_UNDER_CLOUDS.name(), SettingValue::Bool(false));
        shown.app.insert_resource(Sky(None));
    });
}
