// SPDX-License-Identifier: GPL-3.0-only

//! A lake of plain numbers, with whatever a test puts into it.

use bevy::app::App;
use bevy::asset::Assets;
use bevy::camera::Exposure;
use bevy::color::{Color, LinearRgba};
use bevy::math::{Quat, Rect, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_render::place::{
    Place, Shared, WaterFog, WaterId, WaterLook, WaterState, WaterSurface, WaveState,
};
use nvengine_render::{CameraState, CellId, LightState};
use nvengine_wgpu_seam::alone::{self, SIDE};
use nvengine_wgpu_water::WaterPlugins;

/// The light around, as a white sheet shows it in the picture.
pub const AROUND: f32 = 0.8;

pub struct Lake(pub App);

/// Water that lies still, hides much and mirrors nothing.
pub fn still() -> WaterLook {
    let wave = WaveState {
        direction: Vec2::X,
        speed: 0.0,
        scale: 1.0,
        height: 0.0,
    };
    WaterLook {
        shallow: Vec3::new(0.2, 0.6, 0.5),
        deep: Vec3::new(0.0, 0.1, 0.2),
        mirror: Vec3::ONE,
        opacity: 0.5,
        mirrors_things: false,
        mirrored: 0.0,
        mirrored_from_side: 0.0,
        sun: 100.0,
        fog_above: WaterFog {
            near: 0.0,
            far: 4.0,
            amount: 0.9,
        },
        fog_below: WaterFog {
            near: 0.0,
            far: 10.0,
            amount: 1.0,
        },
        noise: None,
        waves: [wave; 3],
    }
}

pub fn id(number: u32) -> WaterId {
    WaterId::Cell(CellId(FormId::from_parts(0, number).unwrap()))
}

/// Level water of this look, a hundred metres to each side of the middle.
pub fn level(height: f32, look: WaterLook) -> WaterState {
    WaterState {
        surface: WaterSurface::Level {
            height,
            area: Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(100.0)),
        },
        look: Shared(look.into()),
    }
}

impl Lake {
    /// No water yet, and nothing else.
    pub fn new() -> Self {
        let mut app = alone::app();
        app.add_plugins(WaterPlugins);
        app.finish();
        app.cleanup();
        app.insert_resource(Place {
            light: Some(LightState {
                from: Vec3::Y,
                direct: Vec3::ZERO,
                around: Vec3::splat(AROUND / Exposure::default().exposure()),
            }),
            ..Place::default()
        });
        Self(app)
    }

    pub fn with(mut self, water: WaterState) -> Self {
        self.place().waters.insert(id(1), water);
        self
    }

    pub fn place(&mut self) -> bevy::ecs::world::Mut<'_, Place> {
        self.0.world_mut().resource_mut::<Place>()
    }

    /// A block that has its colour without any light.
    pub fn block(&mut self, sides: Vec3, at: Transform, colour: [f32; 3]) {
        let world = self.0.world_mut();
        let [red, green, blue] = colour;
        let material = StandardMaterial {
            base_color: Color::from(LinearRgba::rgb(red, green, blue)),
            unlit: true,
            ..StandardMaterial::default()
        };
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(material);
        let mesh = world
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::from_size(sides));
        world.spawn((Mesh3d(mesh), MeshMaterial3d(material), at));
    }

    /// What is seen from there.
    pub fn picture(&mut self, from: Vec3, rotation: Quat) -> Vec<[u8; 4]> {
        let mut camera = self.0.world_mut().resource_mut::<CameraState>();
        camera.place = from;
        camera.rotation = rotation;
        alone::picture(&mut self.0)
    }
}

/// The pixel in this column and this row.
pub fn at(picture: &[[u8; 4]], column: u32, row: u32) -> [u8; 3] {
    let [red, green, blue, _] = picture[(row * SIDE + column) as usize];
    [red, green, blue]
}
