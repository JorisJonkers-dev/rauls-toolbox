// SPDX-License-Identifier: GPL-3.0-only

//! What a kind of water is for the picture: its numbers in the units and the axes of the scene.

use std::sync::Arc;

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use nvengine_render::place::{WaterFog, WaterLook, WaveState};
use nvengine_world::axes::{direction_to_bevy, to_bevy};
use nvsim_scenery::water::{Fog, Layer, WaterForm};

/// The look of this kind of water with this picture of its waves.
pub fn look(water: &WaterForm, noise: Option<Arc<str>>) -> WaterLook {
    WaterLook {
        shallow: linear(water.shallow),
        deep: linear(water.deep),
        mirror: linear(water.mirror),
        image: water.image,
        opacity: water.opacity,
        mirrors_things: water.mirrors,
        mirrored: water.mirrored,
        mirrored_from_side: water.mirrored_from_side,
        sun: water.sun,
        fog_above: fog(water.above),
        fog_below: fog(water.below),
        noise,
        waves: water.layers.map(waves),
    }
}

/// A colour of a record as light. That it is stored like the colours of a texture is a `[hypothesis]`, as with those of a room.
fn linear([red, green, blue]: [u8; 3]) -> Vec3 {
    LinearRgba::from(Srgba::rgb_u8(red, green, blue)).to_vec3()
}

/// A length of a plugin in metres.
pub fn metres(units: f32) -> f32 {
    to_bevy([0.0, 0.0, units]).y
}

fn fog(Fog { near, far, amount }: Fog) -> WaterFog {
    WaterFog {
        near: metres(near),
        far: metres(far),
        amount,
    }
}

fn waves(layer: Layer) -> WaveState {
    let (east, north) = layer.degrees.to_radians().sin_cos();
    WaveState {
        direction: direction_to_bevy([east, north, 0.0])
            .xz()
            .normalize_or(Vec2::X),
        speed: metres(layer.speed),
        scale: metres(layer.size),
        height: metres(layer.height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_of_a_kind_come_in_metres_and_in_the_axes_of_the_scene() {
        let waves = |degrees| Layer {
            degrees,
            speed: 35.0,
            size: 700.0,
            height: 7.0,
        };
        let water = WaterForm {
            shallow: [255, 0, 0],
            deep: [0, 188, 0],
            mirror: [188, 0, 0],
            image: 0.25,
            above: Fog {
                near: -70.0,
                far: 1400.0,
                amount: 0.5,
            },
            layers: [waves(0.0), waves(90.0), waves(225.0)],
            ..WaterForm::default()
        };
        let noise: Arc<str> = "textures\\made\\waves.dds".into();
        let look = look(&water, Some(Arc::clone(&noise)));
        assert_eq!(look.shallow, Vec3::X);
        assert!((look.deep.y - 0.5).abs() < 0.01, "{}", look.deep);
        assert!((look.mirror.x - 0.5).abs() < 0.01, "{}", look.mirror);
        assert_eq!(look.image, 0.25);
        assert_eq!(look.noise, Some(noise));
        let WaterFog { near, far, amount } = look.fog_above;
        assert_eq!([near, far, amount], [-1.0, 20.0, 0.5]);
        // North is -z.
        let half = 0.5_f32.sqrt();
        let ways = [Vec2::NEG_Y, Vec2::X, Vec2::new(-half, half)];
        for (wave, way) in look.waves.into_iter().zip(ways) {
            assert!(wave.direction.distance(way) < 1.0e-5, "{}", wave.direction);
            assert_eq!([wave.speed, wave.scale], [0.5, 10.0]);
            assert!((wave.height - 0.1).abs() < 1.0e-6);
        }
    }
}
