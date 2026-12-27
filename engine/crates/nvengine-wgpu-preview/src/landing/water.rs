// SPDX-License-Identifier: GPL-3.0-only

//! The pond that is left of the lake.

use bevy::math::{Rect, Vec2, Vec3};
use nvengine_render::place::{Shared, WaterFog, WaterLook, WaterState, WaterSurface, WaveState};

/// How high it is. The road is at 0.
pub const LEVEL: f32 = -1.6;

/// Clear, shallow water with small waves. The ground rises out of it on all sides, so its corners are never seen.
pub fn pond() -> WaterState {
    let wave = |x: f32, y: f32, speed, scale, height| WaveState {
        direction: Vec2::new(x, y).normalize(),
        speed,
        scale,
        height,
    };
    let look = WaterLook {
        shallow: Vec3::new(0.13, 0.20, 0.15),
        deep: Vec3::new(0.02, 0.055, 0.055),
        mirror: Vec3::ONE,
        image: 1.0,
        opacity: 0.25,
        mirrors_things: true,
        mirrored: 0.02,
        mirrored_from_side: 0.98,
        sun: 260.0,
        fog_above: WaterFog {
            near: 0.0,
            far: 2.6,
            amount: 0.95,
        },
        fog_below: WaterFog {
            near: 0.0,
            far: 12.0,
            amount: 0.97,
        },
        noise: None,
        waves: [
            wave(1.0, 0.35, 0.7, 11.0, 0.012),
            wave(0.8, 0.9, 0.5, 5.1, 0.006),
            wave(1.0, -0.4, 0.4, 2.3, 0.002),
        ],
    };
    WaterState {
        surface: WaterSurface::Level {
            height: LEVEL,
            area: Rect::new(34.0, -54.0, 96.0, 10.0),
        },
        look: Shared(look.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::super::height;
    use super::*;

    #[test]
    fn the_pond_has_a_shore_all_around_and_water_in_its_middle() {
        let WaterSurface::Level {
            height: level,
            area,
        } = pond().surface
        else {
            panic!("a pond is level");
        };
        let steps = |from: f32, to: f32| {
            (0..=64u8).map(move |step| from + (to - from) * f32::from(step) / 64.0)
        };
        for x in steps(area.min.x, area.max.x) {
            assert!(
                height(x, area.min.y).min(height(x, area.max.y)) > level,
                "{x}"
            );
        }
        for z in steps(area.min.y, area.max.y) {
            assert!(
                height(area.min.x, z).min(height(area.max.x, z)) > level,
                "{z}"
            );
        }
        assert!(height(62.0, -20.0) < level - 0.5);
    }
}
