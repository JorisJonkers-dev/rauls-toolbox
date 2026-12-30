// SPDX-License-Identifier: GPL-3.0-only

//! Rain and snow around the camera.
//!
//! The weather says how much falls, and `falls.wesl` works out where each drop is, from the time and from a place of its own in a
//! box that goes on for ever. So nothing is kept and nothing goes to the card from one frame to the next. All drops are one mesh and
//! one call. A drop that is under a roof is not drawn.
//!
//! How they look is a choice of this engine: the two games have no model that a weather names for what falls, claim C50 of
//! `specs/weather/weather-climate-and-day.md`.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Update};
use bevy::asset::{Asset, Assets, Handle, RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, Visibility};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res, ResMut};
use bevy::material::AlphaMode;
use bevy::mesh::{Indices, Mesh, Mesh3d, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, ColorWrites, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::transform::components::Transform;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{ROOFS, ReadyMaterialPlugin, ViewBuffer, mixture};

use super::Overhead;
use crate::backend::{Inbox, WgpuBackend};

/// Whether rain and snow are drawn.
pub const RAIN_AND_SNOW: SettingKey<bool> = SettingKey::new("graphics.rain-and-snow");

/// So many drops are around the camera in a heavy shower, and so many flakes when much snow falls.
const DROPS: u16 = 16_000;
const FLAKES: u16 = 56_000;
/// One of so many is in the small box, right around the camera. The others are the rain in front of the houses.
const NEAR: u16 = 4;

/// How something that falls looks. The names and the order are those of `Falls` in `falls.wesl`.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
struct FallNumbers {
    /// How many metres it falls in a second.
    speed: f32,
    /// Half of its width, in metres.
    radius: f32,
    /// How long the eye sees it at once, in seconds. So long is its streak.
    seen: f32,
    /// How far it sways, in metres.
    sways: f32,
    /// How much of what is behind it one of them hides.
    hides: f32,
    /// It is a round flake and no streak: 1 or 0.
    is_round: f32,
    /// One of the large box stands for the many that are too far away to be seen, so it is so many times as wide.
    wider: f32,
    /// So much wider is one right before the eye, in metres, because the eye looks at what is far away.
    blurs: f32,
    /// How much falls, from 0 to 1.
    share: f32,
}

const RAIN: FallNumbers = FallNumbers {
    speed: 8.5,
    radius: 0.0018,
    seen: 0.02,
    sways: 0.0,
    hides: 0.34,
    is_round: 0.0,
    wider: 1.8,
    blurs: 0.0,
    share: 0.0,
};
const SNOW: FallNumbers = FallNumbers {
    speed: 1.3,
    radius: 0.0085,
    seen: 0.004,
    sways: 0.18,
    hides: 0.9,
    is_round: 1.0,
    wider: 1.2,
    blurs: 0.012,
    share: 0.0,
};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, PartialEq)]
struct FallMaterial {
    #[uniform(0)]
    numbers: FallNumbers,
    #[storage(1, read_only)]
    values: Handle<ShaderBuffer>,
    #[storage(2, read_only)]
    roofs: Handle<ShaderBuffer>,
}

impl Material for FallMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky/falls.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky/falls.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Most of it is nearer than everything else that is mixed with what is behind it, so it is drawn last.
    fn depth_bias(&self) -> f32 {
        1.0e9
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let attributes = [
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(1),
        ];
        descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
        descriptor.primitive.cull_mode = None;
        if let Some(shows) = &mut descriptor.fragment {
            for target in shows.targets.iter_mut().flatten() {
                target.write_mask = ColorWrites::COLOR;
            }
        }
        mixture::draw(descriptor, key.mesh_key);
        Ok(())
    }
}

/// What falls in the picture.
#[derive(Resource)]
// state: presentation
struct Drawn {
    inbox: Inbox,
    /// Those of the rain and those of the snow, each made when it falls for the first time.
    drops: [Option<Handle<Mesh>>; 2],
    /// The rain and the snow, as long as there is some.
    now: [Option<(Entity, Handle<FallMaterial>)>; 2],
}

/// Adds the shader, the setting and the system that keeps rain and snow up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    embedded_asset!(app, "falls.wesl");
    declare(app, [def()]);
    add_line(app, Line::of(RAIN_AND_SNOW).beautiful([true; 4]));
    app.add_plugins(ReadyMaterialPlugin::<FallMaterial>::default())
        .insert_resource(Drawn {
            inbox: backend.inbox(),
            drops: [None, None],
            now: [None, None],
        })
        .add_systems(
            Update,
            fall.after(nvengine_loop::Stage::Present)
                .before(super::hide),
        );
}

fn def() -> SettingDef {
    let about = "Drops and flakes fall in a weather with rain or snow, and the wind drives them. Under a roof it is dry. In the \
                 original game a weather brings none by itself.";
    SettingDef::switch(RAIN_AND_SNOW, "Rain and snow", about, false).graphics_addition()
}

/// The mesh of so many drops: four corners for each. A corner has the place of its drop in the box, from 0 to 1. Its colour is no colour: it
/// says which corner it is, after how many others the drop comes, and a number of its own whose sign says in which box it is.
#[allow(clippy::cast_precision_loss, reason = "it has 16 bits")]
fn drops(count: u16) -> Mesh {
    // Numbers that nobody can foresee and that are always the same.
    let mut bits = 0x2545_f491_4f6c_dd1d_u64;
    let mut chance = || {
        bits ^= bits << 13;
        bits ^= bits >> 7;
        bits ^= bits << 17;
        let upper = u16::try_from(bits >> 48).unwrap_or_default();
        f32::from(upper) / 65536.0
    };
    let mut places = Vec::with_capacity(usize::from(count) * 4);
    let mut others = Vec::with_capacity(usize::from(count) * 4);
    let mut corners = Vec::with_capacity(usize::from(count) * 6);
    for number in 0..count {
        let place = [chance(), chance(), chance()];
        let own = chance().max(1.0 / 65536.0);
        let own = if number.is_multiple_of(NEAR) {
            own
        } else {
            -own
        };
        let before = f32::from(number) / f32::from(count);
        for [aside, along] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            places.push(place);
            others.push([aside, along, before, own]);
        }
        let first = u32::from(number) * 4;
        corners.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, others)
    .with_inserted_indices(Indices::U32(corners))
}

/// Lets as much fall as the weather says.
fn fall(
    mut commands: Commands<'_, '_>,
    mut drawn: ResMut<'_, Drawn>,
    settings: Res<'_, Settings>,
    values: Res<'_, ViewBuffer>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<FallMaterial>>,
) {
    let drawn = &mut *drawn;
    let is_wanted = settings.get(RAIN_AND_SNOW);
    let [rain, snow] = drawn.inbox.with(|news| {
        let falls = news.falls.as_ref().filter(|_| is_wanted);
        falls.map_or([0.0; 2], |falls| [falls.rain, falls.snow])
    });
    let kinds = [(rain, RAIN, DROPS), (snow, SNOW, FLAKES)];
    let both = drawn.now.iter_mut().zip(&mut drawn.drops);
    for ((now, mesh), (share, looks, count)) in both.zip(kinds) {
        if share <= 0.0 {
            if let Some((entity, _)) = now.take() {
                commands.entity(entity).despawn();
            }
            continue;
        }
        let material = FallMaterial {
            numbers: FallNumbers { share, ..looks },
            values: values.0.clone(),
            roofs: ROOFS,
        };
        if let Some((_, handle)) = now {
            if materials.get(&*handle) != Some(&material) {
                let _ = materials.insert(handle.id(), material);
            }
            continue;
        }
        let drops = mesh.get_or_insert_with(|| meshes.add(drops(count)));
        let handle = materials.add(material);
        let entity = commands.spawn((
            Overhead,
            Mesh3d(drops.clone()),
            MeshMaterial3d(handle.clone()),
            Transform::IDENTITY,
            Visibility::default(),
            NoFrustumCulling,
        ));
        *now = Some((entity.id(), handle));
    }
}
