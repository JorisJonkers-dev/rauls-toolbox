// SPDX-License-Identifier: GPL-3.0-only

//! The clouds, in front of the sun, the moon and the stars and behind the fog.
//!
//! The model of the game has a part for each layer. Each is one entity here, which stands around every camera and is as far away as
//! a picture can show. While one weather goes over into another a layer has two pictures, and `clouds.wesl` mixes them, so a sky
//! that is grey before and after is as grey on the way.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::asset::{Asset, Assets, Handle, embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, Visibility};
use bevy::color::{ColorToComponents, LinearRgba};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res, ResMut};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::math::{Vec2, Vec3, Vec4};
use bevy::mesh::{Mesh, Mesh3d, MeshVertexBufferLayoutRef};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, ColorWrites, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::transform::components::Transform;
use nvengine_assets::{AssetLoader, GameFiles, Model, TextureKind};
use nvengine_render::place::{CloudState, CloudsState};
use nvengine_wgpu_seam::ViewBuffer;

use super::Overhead;
use crate::backend::{Inbox, News, WgpuBackend};
use crate::draw::BACKGROUND;

/// After the stars and before everything else that is mixed with what is behind it. The layers follow each other by the second one.
const AFTER_THE_STARS: f32 = -0.9e9;
const NEXT: f32 = 1.0e7;

/// What `clouds.wesl` gets.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
struct CloudNumbers {
    colours: [Vec4; 2],
    speeds: Vec4,
    overhead: Vec4,
    horizon: Vec4,
}

impl CloudNumbers {
    /// A layer with two pictures at most, before a sky with these colours straight up and at the horizon.
    fn of(states: [Option<&CloudState>; 2], sky: [Vec3; 2]) -> Self {
        // The colour comes as light, and the picture is multiplied with its number.
        let colour = |state: &CloudState| state.colour.powf(1.0 / 2.2).extend(state.share);
        let [first, second] = states.map(|state| state.map_or(Vec2::ZERO, |state| state.speed));
        Self {
            colours: states.map(|state| state.map_or(Vec4::ZERO, colour)),
            speeds: Vec4::new(first.x, first.y, second.x, second.y),
            overhead: sky[0].extend(0.0),
            horizon: sky[1].extend(0.0),
        }
    }
}

/// A layer of clouds.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, PartialEq)]
struct CloudMaterial {
    #[uniform(0)]
    numbers: CloudNumbers,
    #[texture(1)]
    #[sampler(2)]
    first: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    second: Handle<Image>,
    #[storage(5, read_only)]
    values: Handle<ShaderBuffer>,
    /// How many are farther away.
    layer: u8,
}

impl Material for CloudMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky/clouds.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky/clouds.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        NEXT.mul_add(f32::from(self.layer), AFTER_THE_STARS)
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
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let mut attributes = vec![
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
        ];
        if layout.0.contains(Mesh::ATTRIBUTE_COLOR) {
            attributes.push(Mesh::ATTRIBUTE_COLOR.at_shader_location(2));
        }
        descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
        descriptor.primitive.cull_mode = None;
        if let Some(shows) = &mut descriptor.fragment {
            for target in shows.targets.iter_mut().flatten() {
                target.write_mask = ColorWrites::COLOR;
            }
        }
        Ok(())
    }
}

/// The clouds that are in the picture.
#[derive(Resource)]
// state: presentation
struct Drawn {
    inbox: Inbox,
    clouds: Option<CloudsState>,
    /// The colours of the sky behind them, straight up and at the horizon.
    sky: [Vec3; 2],
    /// The layers are not as `clouds` says yet, because it changed or because a file of it is still loaded.
    is_due: bool,
    /// The model with the layers. A game can lack a file, and then nothing stands in for it.
    model: Option<Handle<Model>>,
    pictures: BTreeMap<Arc<str>, Handle<Image>>,
    layers: BTreeMap<u8, (Entity, Handle<CloudMaterial>)>,
}

/// Adds the shader and the systems that keep the clouds up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    embedded_asset!(app, "clouds.wesl");
    app.add_plugins(MaterialPlugin::<CloudMaterial>::default())
        .insert_resource(Drawn {
            inbox: backend.inbox(),
            clouds: None,
            sky: [Vec3::ZERO; 2],
            is_due: false,
            model: None,
            pictures: BTreeMap::new(),
            layers: BTreeMap::new(),
        })
        .add_systems(
            Update,
            (ask, gather)
                .chain()
                .after(nvengine_loop::Stage::Present)
                .before(super::hide),
        );
}

/// The colours of the sky straight up and at the horizon. A plain one is as `draw::look` fills the picture before anything is drawn.
fn colours_of(news: &News) -> [Vec3; 2] {
    if let Some(sky) = &news.sky {
        return [sky.air.overhead, sky.air.horizon];
    }
    if let Some(dome) = &news.dome {
        return dome.plain();
    }
    let plain = || LinearRgba::from(BACKGROUND).to_vec3();
    [news.view.fog.map_or_else(plain, |fog| fog.colour); 2]
}

/// Asks for the files of the clouds when they are others than before.
fn ask(
    mut drawn: ResMut<'_, Drawn>,
    files: Res<'_, GameFiles>,
    mut models: AssetLoader<'_, Model>,
    mut images: AssetLoader<'_, Image>,
) {
    let Drawn {
        inbox,
        clouds,
        sky,
        is_due,
        model,
        pictures,
        ..
    } = &mut *drawn;
    let is_other = inbox.with(|news| {
        let behind = colours_of(news);
        if behind != *sky {
            *sky = behind;
            *is_due |= news.clouds.is_some();
        }
        let is_other = news.clouds != *clouds;
        if is_other {
            clouds.clone_from(&news.clouds);
        }
        is_other
    });
    if !is_other {
        return;
    }
    *is_due = true;
    let is_there = |path: &str| files.0.provider(path).is_some();
    let clouds = clouds.as_ref();
    *model = clouds
        .filter(|clouds| is_there(&clouds.model))
        .map(|clouds| models.load(&clouds.model, ()));
    let mut before = std::mem::take(pictures);
    for state in clouds.map_or(&[][..], |clouds| &clouds.layers) {
        let known = before.remove(&state.picture);
        let picture = known.or_else(|| {
            is_there(&state.picture).then(|| images.load(&state.picture, TextureKind::Colour))
        });
        if let Some(picture) = picture {
            pictures.insert(Arc::clone(&state.picture), picture);
        }
    }
}

/// Makes the layers as the clouds say. A picture that is still loaded is not seen until it is there.
fn gather(
    mut commands: Commands<'_, '_>,
    mut drawn: ResMut<'_, Drawn>,
    values: Res<'_, ViewBuffer>,
    models: Res<'_, Assets<Model>>,
    images: Res<'_, Assets<Image>>,
    mut materials: ResMut<'_, Assets<CloudMaterial>>,
) {
    let drawn = &mut *drawn;
    if !drawn.is_due {
        return;
    }
    drawn.is_due = false;
    let mut before = std::mem::take(&mut drawn.layers);
    let clouds = drawn.clouds.as_ref().zip(drawn.model.as_ref());
    let model = clouds.map(|(clouds, model)| (&clouds.layers, models.get(model)));
    let parts = match model {
        Some((states, Some(model))) => (states.as_slice(), model.parts.as_slice()),
        Some((_, None)) => {
            drawn.is_due = true;
            drawn.layers = before;
            return;
        }
        None => Default::default(),
    };
    for (layer, part) in (0..).zip(parts.1) {
        let mut shown = parts.0.iter().filter_map(|state| {
            let picture = drawn.pictures.get(&state.picture);
            let picture = picture.filter(|_| state.layer == layer)?;
            let is_there = images.contains(picture);
            drawn.is_due |= !is_there;
            is_there.then_some((state, picture))
        });
        let both = [shown.next(), shown.next()];
        if both == [None; 2] {
            continue;
        }
        let picture = |shown: Option<(&CloudState, &Handle<Image>)>| {
            shown.map_or_else(Handle::default, |(_, picture)| picture.clone())
        };
        let [first, second] = both.map(picture);
        let material = CloudMaterial {
            numbers: CloudNumbers::of(both.map(|shown| shown.map(|(state, _)| state)), drawn.sky),
            first,
            second,
            values: values.0.clone(),
            layer,
        };
        let known = if let Some(known) = before.remove(&layer) {
            // The clouds are others in many frames, because the sun goes on, and a layer that is not stays as it was.
            if materials.get(&known.1) != Some(&material) {
                let _ = materials.insert(known.1.id(), material);
            }
            known
        } else {
            let handle = materials.add(material);
            let entity = commands.spawn((
                Overhead,
                Mesh3d(part.mesh.clone()),
                MeshMaterial3d(handle.clone()),
                Transform::IDENTITY,
                Visibility::default(),
                NoFrustumCulling,
            ));
            (entity.id(), handle)
        };
        drawn.layers.insert(layer, known);
    }
    for (entity, _) in before.into_values() {
        commands.entity(entity).despawn();
    }
}
