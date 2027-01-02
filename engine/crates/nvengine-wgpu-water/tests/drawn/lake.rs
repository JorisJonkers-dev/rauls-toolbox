// SPDX-License-Identifier: GPL-3.0-only

//! A lake of plain numbers, with whatever a test puts into it.

use bevy::app::App;
use bevy::asset::Assets;
use bevy::camera::Exposure;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::color::{Color, LinearRgba};
use bevy::ecs::world::EntityWorldMut;
use bevy::math::{Mat4, Quat, Rect, Vec2, Vec3};
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{Mesh, Mesh3d, VertexAttributeValues};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_looks::LooksPlugins;
use nvengine_render::place::{
    Place, Shared, WaterFog, WaterId, WaterLook, WaterState, WaterSurface, WaveState,
};
use nvengine_render::{CameraState, CellId, LightState};
use nvengine_settings::{SettingValue, Settings};
use nvengine_wgpu_screen::PassTimesPlugin;
use nvengine_wgpu_screen::ScreenPlugins;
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
        image: 1.0,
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

/// The setting for how fine water is, and its words.
pub const QUALITY: &str = "graphics.water-quality";
pub const QUALITIES: [&str; 4] = ["low", "medium", "high", "ultra"];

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
        Self::beside(|_| ())
    }

    /// The same with what measures the times of the graphics card. It asks the card for them: nothing is written down
    /// unless a program does.
    pub fn measured() -> Self {
        Self::beside(|app| {
            app.add_plugins((LooksPlugins, ScreenPlugins, PassTimesPlugin));
        })
    }

    fn beside(parts: impl FnOnce(&mut App)) -> Self {
        let mut app = alone::app();
        parts(&mut app);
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

    /// Changes a setting.
    pub fn set(&mut self, name: &str, word: &str) {
        let value = SettingValue::Text(word.to_owned());
        let mut settings = self.0.world_mut().resource_mut::<Settings>();
        settings.set(name, value).unwrap();
    }

    pub fn place(&mut self) -> bevy::ecs::world::Mut<'_, Place> {
        self.0.world_mut().resource_mut::<Place>()
    }

    /// A post one metre wide, 8 metres ahead and so far to the right, from one height to the other.
    pub fn post(&mut self, right: f32, from: f32, to: f32, colour: [f32; 3]) {
        let at = Transform::from_xyz(right, from.midpoint(to), -8.0);
        self.block(Vec3::new(1.0, to - from, 0.01), at, colour);
    }

    /// The same post as somebody whom bones move.
    pub fn person(&mut self, right: f32, from: f32, to: f32, colour: [f32; 3]) {
        let world = self.0.world_mut();
        let bone = Transform::from_xyz(right, from.midpoint(to), -8.0);
        let bone = world.spawn(bone).id();
        let at_rest = SkinnedMeshInverseBindposes::from(vec![Mat4::IDENTITY]);
        let at_rest = world
            .resource_mut::<Assets<SkinnedMeshInverseBindposes>>()
            .add(at_rest);
        let mesh = Mesh::from(Cuboid::new(1.0, to - from, 0.01));
        let points = mesh.count_vertices();
        let bones = VertexAttributeValues::Uint16x4(vec![[0; 4]; points]);
        let mesh = mesh
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, bones)
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_JOINT_WEIGHT,
                vec![[1.0, 0.0, 0.0, 0.0]; points],
            );
        let skin = SkinnedMesh {
            inverse_bindposes: at_rest,
            joints: vec![bone],
        };
        let mut body = self.thing(mesh, colour);
        body.insert((skin, NoFrustumCulling));
    }

    /// A wall across the whole picture, so far ahead.
    pub fn wall(&mut self, ahead: f32, colour: [f32; 3]) {
        let at = Transform::from_xyz(0.0, 0.0, -ahead);
        self.block(Vec3::new(500.0, 200.0, 0.01), at, colour);
    }

    /// A block that has its colour without any light.
    pub fn block(&mut self, sides: Vec3, at: Transform, colour: [f32; 3]) {
        self.thing(Cuboid::from_size(sides).into(), colour)
            .insert(at);
    }

    fn thing(&mut self, mesh: Mesh, colour: [f32; 3]) -> EntityWorldMut<'_> {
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
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        world.spawn((Mesh3d(mesh), MeshMaterial3d(material)))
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
