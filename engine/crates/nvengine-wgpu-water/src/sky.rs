// SPDX-License-Identifier: GPL-3.0-only

//! What the water knows of the sky, for all of it that has no better mirror image.

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::{Camera, ClearColor, ClearColorConfig};
use bevy::color::ColorToComponents;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Query, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::math::{Vec3, Vec4};
use bevy::render::storage::ShaderBuffer;
use nvengine_render::place::DomeState;
use nvengine_render::{Scene, SceneFrame};
use nvengine_wgpu_seam::SceneCamera;

/// Half of the width of the real moon, in radians. A path on the water asks only whether there is one.
const OF_A_MOON: f32 = 0.0045;

/// The numbers of `Sky` in `sky.wesl`, in the same order.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct SkyNumbers {
    overhead: Vec3,
    horizon: Vec3,
    /// With its strength.
    glow: Vec4,
    above_glow: Vec3,
    halo: Vec3,
    /// The direction, and half of the width.
    sun: Vec4,
    moon: Vec4,
    /// With how bright its disc is behind the clouds.
    moon_glow: Vec4,
}

impl SkyNumbers {
    /// Behind a place without a sky there is one colour.
    fn of(frame: &SceneFrame, behind: Vec3) -> Self {
        if let Some(sky) = &frame.sky {
            return Self {
                overhead: sky.air.overhead,
                horizon: sky.air.horizon,
                glow: sky.air.glow.extend(sky.air.glow_strength),
                above_glow: sky.air.above_glow,
                halo: sky.air.halo,
                sun: sky.sun.direction.extend(sky.sun.radius),
                moon: sky.moon.direction.extend(sky.moon.radius),
                moon_glow: sky.moon.glow.extend(sky.moon.lit.max_element() * sky.clear),
            };
        }
        let dome = frame.place.dome.as_ref();
        let [overhead, horizon] = dome.map_or([behind; 2], DomeState::plain);
        // The path of the moon on the water is dim. Before the moon is seen it has none.
        let light = frame.place.light.as_ref();
        let moon = dome
            .filter(|dome| dome.by_moon)
            .zip(light)
            .map(|(dome, light)| {
                let seen = dome.discs.iter().map(|disc| disc.share).sum::<f32>();
                let path = Vec3::ZERO.extend(seen * dome.clear);
                (light.from.extend(OF_A_MOON), path)
            });
        let (moon, moon_glow) = moon.unwrap_or_default();
        Self {
            overhead,
            horizon,
            moon,
            moon_glow,
            ..Self::default()
        }
    }

    fn numbers(&self) -> [Vec4; 8] {
        let Self {
            overhead,
            horizon,
            glow,
            above_glow,
            halo,
            sun,
            moon,
            moon_glow,
        } = *self;
        let [overhead, horizon] = [overhead, horizon].map(|colour| colour.extend(0.0));
        let [above_glow, halo] = [above_glow, halo].map(|colour| colour.extend(0.0));
        [
            overhead, horizon, glow, above_glow, halo, sun, moon, moon_glow,
        ]
    }
}

/// The sky on the graphics card. All water has this one among its bindings.
#[derive(Resource, Debug)]
// state: presentation
pub struct SkyBuffer {
    pub buffer: Handle<ShaderBuffer>,
    sent: SkyNumbers,
}

fn buffer(numbers: &SkyNumbers) -> ShaderBuffer {
    ShaderBuffer::new(numbers.numbers().to_vec(), RenderAssetUsages::default())
}

impl FromWorld for SkyBuffer {
    fn from_world(world: &mut World) -> Self {
        let sent = SkyNumbers::default();
        let mut buffers = world.resource_mut::<Assets<ShaderBuffer>>();
        Self {
            buffer: buffers.add(buffer(&sent)),
            sent,
        }
    }
}

/// Sends the sky when it is another one than before.
pub fn send(
    scene: Res<'_, Scene>,
    clear: Option<Res<'_, ClearColor>>,
    cameras: Query<'_, '_, &Camera, With<SceneCamera>>,
    mut to: ResMut<'_, SkyBuffer>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
) {
    let clear = clear.map(|clear| clear.0);
    let behind = match cameras.iter().next().map(|camera| camera.clear_color) {
        Some(ClearColorConfig::Custom(colour)) => Some(colour),
        Some(ClearColorConfig::Default) => clear,
        Some(ClearColorConfig::None) | None => None,
    };
    let behind = behind.map_or(Vec3::ZERO, |colour| colour.to_linear().to_vec3());
    let sky = SkyNumbers::of(scene.frame(), behind);
    if sky == to.sent {
        return;
    }
    buffers
        .insert(&to.buffer, buffer(&sky))
        .expect("the buffer is there for as long as the water");
    to.sent = sky;
}
