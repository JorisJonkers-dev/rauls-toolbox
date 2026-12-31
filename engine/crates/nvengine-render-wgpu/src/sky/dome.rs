// SPDX-License-Identifier: GPL-3.0-only

//! The sky of the original from the files of the game, for a player who has the real one off.
//!
//! The model of the air is one entity, and `dome.wesl` draws the sun and the moon on it too: the games mix numbers, and one
//! shader that knows all of them does that without an error. Each part of the model of the night is another one, whose stars
//! `night.wesl` adds. Both stand around every camera and are as far away as a picture can show.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::asset::{Asset, Assets, Handle, embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, Visibility};
use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res, ResMut};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::math::{Vec3, Vec4};
use bevy::mesh::{Mesh, Mesh3d, MeshVertexAttribute, MeshVertexBufferLayoutRef};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, ColorWrites, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::transform::components::Transform;
use nvengine_assets::{AssetLoader, GameFiles, Model, TextureKind};
use nvengine_render::place::{DISCS, DiscState, DomeState, NightState};
use nvengine_wgpu_seam::ReadyMaterialPlugin;
use nvengine_wgpu_seam::ViewBuffer;
use nvengine_wgpu_seam::mixture;
use nvengine_wgpu_seam::sun::SunBuffer;

use super::Overhead;
use crate::backend::{Inbox, WgpuBackend};

/// What `dome.wesl` gets of a picture.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
struct DiscNumbers {
    /// Where its middle is, and whether it comes on top of the sky: 1 or 0.
    middle: Vec4,
    /// The way to its right side and to its upper one, each as long as one over half of its width at a distance of 1. The first one
    /// also says whether it is a glare: 1 or 0.
    right: Vec4,
    up: Vec4,
    /// The number by which it is multiplied, and how much of it is there.
    colour: Vec4,
}

impl DiscNumbers {
    fn of(state: &DiscState) -> Self {
        let middle = state.direction;
        // It stands upright. Straight up there is no upright, and there the east is to its right.
        let right = middle.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(middle);
        let width = state.radius.tan().recip();
        Self {
            middle: middle.extend(f32::from(u8::from(state.adds))),
            right: (right * width).extend(f32::from(u8::from(state.glare_of.is_some()))),
            up: (up * width).extend(0.0),
            colour: number(state.colour).extend(state.share),
        }
    }
}

/// The number that a screen shows for this light.
fn number(light: Vec3) -> Vec3 {
    Srgba::from(LinearRgba::from_vec3(light)).to_vec3()
}

/// What `dome.wesl` gets: the numbers of the three colours, and the pictures.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
struct DomeNumbers {
    above: Vec4,
    low: Vec4,
    horizon: Vec4,
    discs: [DiscNumbers; DISCS],
}

/// The air with the sun and the moon on it.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, PartialEq)]
struct DomeMaterial {
    #[uniform(0)]
    numbers: DomeNumbers,
    #[texture(1)]
    #[sampler(5)]
    first: Handle<Image>,
    #[texture(2)]
    second: Handle<Image>,
    #[texture(3)]
    third: Handle<Image>,
    #[texture(4)]
    fourth: Handle<Image>,
    #[storage(6, read_only)]
    values: Handle<ShaderBuffer>,
    #[storage(7, read_only)]
    sun: Handle<ShaderBuffer>,
}

impl Material for DomeMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky/dome.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky/dome.wesl".into()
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
        far_away(descriptor, layout, Mesh::ATTRIBUTE_COLOR)?;
        // Their pass is the one that mixes numbers, and without this word they would add light to the numbers of the picture.
        mixture::draw(descriptor, key.mesh_key);
        Ok(())
    }
}

/// What `night.wesl` gets.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
struct NightNumbers {
    /// The number by which the stars are multiplied.
    stars: Vec4,
    /// Where the moon is, and how near a direction has to be to be behind it. Without one the last number is 2.
    moon: Vec4,
}

impl NightNumbers {
    fn of(state: &NightState) -> Self {
        let moon = state.moon.map(|moon| {
            let near = moon.radius.cos();
            moon.direction.extend(near)
        });
        Self {
            stars: number(state.colour).extend(0.0),
            moon: moon.unwrap_or(Vec4::new(0.0, 1.0, 0.0, 2.0)),
        }
    }
}

/// The stars.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, PartialEq)]
struct NightMaterial {
    #[uniform(0)]
    numbers: NightNumbers,
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
    #[storage(3, read_only)]
    values: Handle<ShaderBuffer>,
}

impl Material for NightMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky/night.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky/night.wesl".into()
    }

    /// Their light comes on top of what is there.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    /// Everything else that is mixed with what is behind it is drawn after them.
    fn depth_bias(&self) -> f32 {
        -1.0e9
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
        far_away(descriptor, layout, Mesh::ATTRIBUTE_UV_0)?;
        mixture::draw(descriptor, key.mesh_key);
        Ok(())
    }
}

/// A shader that takes the places of the corners and this about them, and draws both sides. No camera has seen a thing there.
fn far_away(
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
    second: MeshVertexAttribute,
) -> Result<(), SpecializedMeshPipelineError> {
    let attributes = [
        Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
        second.at_shader_location(1),
    ];
    descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
    descriptor.primitive.cull_mode = None;
    if let Some(shows) = &mut descriptor.fragment {
        for target in shows.targets.iter_mut().flatten() {
            target.write_mask = ColorWrites::COLOR;
        }
    }
    Ok(())
}

/// The sky of the original that is in the picture.
#[derive(Resource)]
// state: presentation
struct Drawn {
    inbox: Inbox,
    dome: Option<DomeState>,
    /// The entities are not as `dome` says yet, because it changed or because a file of it is still loaded.
    is_due: bool,
    /// The models of the air and of the night. A game can lack a file, and then nothing stands in for it.
    models: [Option<(Arc<str>, Handle<Model>)>; 2],
    pictures: BTreeMap<Arc<str>, Handle<Image>>,
    air: Vec<(Entity, Handle<DomeMaterial>)>,
    night: Vec<(Entity, Handle<NightMaterial>)>,
}

/// Adds the shaders and the systems that keep the sky of the original up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    embedded_asset!(app, "dome.wesl");
    embedded_asset!(app, "night.wesl");
    app.add_plugins((
        ReadyMaterialPlugin::<DomeMaterial>::default(),
        ReadyMaterialPlugin::<NightMaterial>::default(),
    ))
    .insert_resource(Drawn {
        inbox: backend.inbox(),
        dome: None,
        is_due: false,
        models: [None, None],
        pictures: BTreeMap::new(),
        air: Vec::new(),
        night: Vec::new(),
    })
    .add_systems(
        Update,
        (ask, gather)
            .chain()
            .after(nvengine_loop::Stage::Present)
            .before(super::hide),
    );
}

/// Takes the sky when it is another one than before, and asks for its files.
fn ask(
    mut drawn: ResMut<'_, Drawn>,
    files: Res<'_, GameFiles>,
    mut models: AssetLoader<'_, Model>,
    mut images: AssetLoader<'_, Image>,
) {
    let Drawn {
        inbox,
        dome,
        is_due,
        models: known_models,
        pictures,
        ..
    } = &mut *drawn;
    let is_other = inbox.with(|news| {
        // A program can show a real sky of its own over it.
        let now = news.dome.as_ref().filter(|_| news.sky.is_none());
        let is_other = now != dome.as_ref();
        if is_other {
            *dome = now.cloned();
        }
        is_other
    });
    if !is_other {
        return;
    }
    *is_due = true;
    let is_there = |path: &str| files.0.provider(path).is_some();
    let night = dome.as_ref().and_then(|dome| dome.night.as_ref());
    let paths = [
        dome.as_ref().map(|dome| &dome.model),
        night.map(|night| &night.model),
    ];
    for (model, path) in known_models.iter_mut().zip(paths) {
        // The model of the night is kept by day, so that it is there at once in the evening.
        let Some(path) = path else { continue };
        if model.as_ref().is_none_or(|(known, _)| known != path) {
            *model = is_there(path).then(|| (Arc::clone(path), models.load(path, ())));
        }
    }
    for disc in dome.iter().flat_map(|dome| &dome.discs) {
        let path = &disc.picture;
        if !pictures.contains_key(path) && is_there(path) {
            let picture = images.load(path, TextureKind::Colour);
            pictures.insert(Arc::clone(path), picture);
        }
    }
}

/// Makes the air and the night as the sky says. What is still loaded is not seen until it is there.
#[allow(clippy::too_many_arguments, reason = "Bevy hands them in one by one")]
fn gather(
    mut commands: Commands<'_, '_>,
    mut drawn: ResMut<'_, Drawn>,
    values: Res<'_, ViewBuffer>,
    sun: Res<'_, SunBuffer>,
    models: Res<'_, Assets<Model>>,
    images: Res<'_, Assets<Image>>,
    mut airs: ResMut<'_, Assets<DomeMaterial>>,
    mut nights: ResMut<'_, Assets<NightMaterial>>,
) {
    let drawn = &mut *drawn;
    if !std::mem::take(&mut drawn.is_due) {
        return;
    }
    let mut waits = false;
    let mut meshes = |model: &Option<(Arc<str>, Handle<Model>)>| {
        let handle = model.as_ref().map(|(_, handle)| handle);
        let model = handle.and_then(|handle| models.get(handle));
        waits |= handle.is_some() && model.is_none();
        model.map_or(&[][..], |model| &model.parts)
    };
    let [air, night] = &drawn.models;
    let (air, night) = (meshes(air), meshes(night));

    let dome = drawn.dome.as_ref();
    let material = dome.map(|dome| {
        let mut discs = [DiscNumbers::default(); DISCS];
        let mut pictures: [Handle<Image>; DISCS] = Default::default();
        for ((disc, picture), state) in discs.iter_mut().zip(&mut pictures).zip(&dome.discs) {
            let Some(known) = drawn.pictures.get(&state.picture) else {
                continue;
            };
            if images.contains(known) {
                (*disc, *picture) = (DiscNumbers::of(state), known.clone());
            } else {
                waits = true;
            }
        }
        let [first, second, third, fourth] = pictures;
        let [above, low, horizon] =
            [dome.above, dome.low, dome.horizon].map(|colour| number(colour).extend(0.0));
        DomeMaterial {
            numbers: DomeNumbers {
                above,
                low,
                horizon,
                discs,
            },
            first,
            second,
            third,
            fourth,
            values: values.0.clone(),
            sun: sun.0.clone(),
        }
    });
    let parts = material
        .iter()
        .flat_map(|material| air.iter().map(|part| (&part.mesh, material.clone())));
    keep(&mut commands, &mut airs, &mut drawn.air, parts);

    let state = dome.and_then(|dome| dome.night.as_ref());
    let numbers = state.map(NightNumbers::of);
    let parts = numbers.iter().flat_map(|numbers| {
        night.iter().filter_map(|part| {
            let material = NightMaterial {
                numbers: *numbers,
                picture: part.colour.clone()?,
                values: values.0.clone(),
            };
            Some((&part.mesh, material))
        })
    });
    keep(&mut commands, &mut nights, &mut drawn.night, parts);
    drawn.is_due = waits;
}

/// Makes the entities as these parts say. One that is there already stays, and so does a material that is the same.
fn keep<'a, M: Material + PartialEq>(
    commands: &mut Commands<'_, '_>,
    materials: &mut Assets<M>,
    known: &mut Vec<(Entity, Handle<M>)>,
    parts: impl Iterator<Item = (&'a Handle<Mesh>, M)>,
) {
    let mut count = 0;
    for (mesh, material) in parts {
        if let Some((entity, handle)) = known.get(count) {
            commands.entity(*entity).insert(Mesh3d(mesh.clone()));
            if materials.get(handle) != Some(&material) {
                let _ = materials.insert(handle.id(), material);
            }
        } else {
            let handle = materials.add(material);
            let entity = commands.spawn((
                Overhead,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(handle.clone()),
                Transform::IDENTITY,
                Visibility::default(),
                NoFrustumCulling,
            ));
            known.push((entity.id(), handle));
        }
        count += 1;
    }
    for (entity, _) in known.drain(count..) {
        commands.entity(entity).despawn();
    }
}
