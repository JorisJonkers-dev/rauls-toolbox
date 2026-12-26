// SPDX-License-Identifier: GPL-3.0-only

//! The surface of each water.
//!
//! It is a flat sheet. All that moves on it is in the shader, so that a sheet as large as a cell costs the same as a small one.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::asset::{Asset, Assets, Handle};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::math::{Rect, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d, MeshVertexBufferLayoutRef};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::shape::Plane3d;
use bevy::transform::components::Transform;
use nvengine_assets::{AssetLoader, TextureKind};
use nvengine_render::Scene;
use nvengine_render::place::{PlaceFrame, Shared, WaterId, WaterLook, WaterState, WaterSurface};
use nvengine_settings::Settings;
use nvengine_wgpu_seam::ViewBuffer;

use crate::mirror::{Mirror, NotMirrored};
use crate::settings::Fineness;
use crate::sky::SkyBuffer;
use crate::{noise, numbers};

/// The surface of one kind of water.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Kinds)]
pub struct SurfaceMaterial {
    #[storage(0, read_only)]
    view: Handle<ShaderBuffer>,
    #[storage(1, read_only)]
    water: Handle<ShaderBuffer>,
    #[storage(2, read_only)]
    sky: Handle<ShaderBuffer>,
    #[texture(3)]
    #[sampler(4)]
    noise: Handle<Image>,
    #[storage(5, read_only)]
    mirror: Handle<ShaderBuffer>,
    #[texture(6)]
    #[sampler(7)]
    mirror_image: Handle<Image>,
    /// Whether the noise is a picture with nothing but heights.
    heights: bool,
    /// Whether it bends what is behind it.
    bends: bool,
}

/// What needs a shader of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kinds {
    heights: bool,
    bends: bool,
}

impl From<&SurfaceMaterial> for Kinds {
    fn from(material: &SurfaceMaterial) -> Self {
        Self {
            heights: material.heights,
            bends: material.bends,
        }
    }
}

impl Material for SurfaceMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_wgpu_water/surface.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    /// Then it is drawn after all things that one cannot see through, and gets a copy of the picture with them.
    fn reads_view_transmission_texture(&self) -> bool {
        self.bends
    }

    /// The picture of the depths has to show what is below.
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // It is seen from below too.
        descriptor.primitive.cull_mode = None;
        // Sheets are sorted by their middles, which says little when they are large. So one hides the other by its depth.
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_write_enabled = Some(true);
        }
        let Kinds { heights, bends } = key.bind_group_data;
        if let Some(fragment) = &mut descriptor.fragment {
            let names = [("HEIGHTS", heights), ("BENDS", bends)];
            let names = names.into_iter().filter(|(_, is_on)| *is_on);
            fragment
                .shader_defs
                .extend(names.map(|(name, _)| name.into()));
        }
        Ok(())
    }
}

/// The sheet of one water.
#[derive(Component)]
// state: presentation
pub struct Sheet {
    /// How high it is.
    pub height: f32,
    /// From where to where it goes: east and south, as x and z of a place.
    pub area: Rect,
    /// Which water it is.
    pub of: WaterId,
}

/// The water that is drawn.
#[derive(Resource)]
// state: presentation
pub struct Waters {
    drawn: BTreeMap<WaterId, (Entity, Shared<WaterLook>)>,
    kinds: Vec<Kind>,
    /// A sheet of one metre by one.
    sheet: Handle<Mesh>,
    /// The waves of water whose record names no picture of them.
    noise: Handle<Image>,
    /// The time for which the numbers of all kinds are.
    time: Duration,
}

/// What all water with the same look has in common.
struct Kind {
    look: Shared<WaterLook>,
    material: Handle<SurfaceMaterial>,
    /// Its numbers, with the place of the waves.
    numbers: Handle<ShaderBuffer>,
}

impl FromWorld for Waters {
    fn from_world(world: &mut World) -> Self {
        let sheet = Plane3d::new(Vec3::Y, Vec2::splat(0.5));
        Self {
            drawn: BTreeMap::new(),
            kinds: Vec::new(),
            sheet: world.resource_mut::<Assets<Mesh>>().add(sheet),
            noise: world.resource_mut::<Assets<Image>>().add(noise::picture()),
            time: Duration::ZERO,
        }
    }
}

impl Waters {
    /// The numbers of the look of a water.
    pub fn numbers(&self, of: WaterId) -> Option<&Handle<ShaderBuffer>> {
        let (_, look) = self.drawn.get(&of)?;
        let kind = self.kinds.iter().find(|kind| kind.look == *look);
        kind.map(|kind| &kind.numbers)
    }
}

/// Gives all water the picture of the mirror image when it is another one, and tells it when it has to bend what is behind it.
pub fn hold(
    mirror: Res<'_, Mirror>,
    settings: Res<'_, Settings>,
    waters: Res<'_, Waters>,
    mut materials: ResMut<'_, Assets<SurfaceMaterial>>,
) {
    let bends = Fineness::chosen(&settings).bends;
    for kind in &waters.kinds {
        let old = materials.get(&kind.material);
        if old.is_some_and(|old| old.mirror_image != mirror.picture || old.bends != bends)
            && let Some(mut material) = materials.get_mut(&kind.material)
        {
            material.mirror_image = mirror.picture.clone();
            material.bends = bends;
        }
    }
}

/// Lays the surfaces that are new or changed, and takes away those that are gone.
pub fn lay(
    mut commands: Commands<'_, '_>,
    scene: Res<'_, Scene>,
    (view, sky, mirror): (Res<'_, ViewBuffer>, Res<'_, SkyBuffer>, Res<'_, Mirror>),
    mut waters: ResMut<'_, Waters>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut materials: ResMut<'_, Assets<SurfaceMaterial>>,
    mut files: AssetLoader<'_, Image>,
) {
    let PlaceFrame {
        time, waters: all, ..
    } = &scene.frame().place;
    let waters = &mut *waters;
    let mut changed = false;
    for id in all.changed() {
        changed = true;
        if let Some((entity, _)) = waters.drawn.remove(&id) {
            commands.entity(entity).despawn();
        }
        // Water in the form of a model waits for its own ticket.
        let Some(WaterState {
            surface: WaterSurface::Level { height, area },
            look,
        }) = all.current(id)
        else {
            continue;
        };
        let known = waters.kinds.iter().find(|kind| kind.look == *look);
        let material = known.map(|kind| kind.material.clone());
        let material = material.unwrap_or_else(|| {
            let numbers = buffers.add(numbers::buffer(look, waters.time));
            let noise = look.noise.as_ref();
            let picture = noise.map(|file| files.load(file, TextureKind::Values));
            let material = materials.add(SurfaceMaterial {
                view: view.0.clone(),
                water: numbers.clone(),
                sky: sky.buffer.clone(),
                noise: picture.unwrap_or_else(|| waters.noise.clone()),
                mirror: mirror.buffer.clone(),
                mirror_image: mirror.picture.clone(),
                heights: noise.is_some(),
                // It is told in the same frame.
                bends: false,
            });
            waters.kinds.push(Kind {
                look: look.clone(),
                material: material.clone(),
                numbers,
            });
            material
        });
        let middle = area.center();
        let size = area.size();
        let (height, area) = (*height, *area);
        let sheet = commands.spawn((
            Sheet {
                height,
                area,
                of: id,
            },
            NotMirrored,
            Mesh3d(waters.sheet.clone()),
            MeshMaterial3d(material),
            Transform::from_xyz(middle.x, height, middle.y)
                .with_scale(Vec3::new(size.x, 1.0, size.y)),
        ));
        waters.drawn.insert(id, (sheet.id(), look.clone()));
    }
    if changed {
        let Waters { drawn, kinds, .. } = waters;
        kinds.retain(|kind| drawn.values().any(|(_, look)| *look == kind.look));
    }
    if waters.time != *time {
        waters.time = *time;
        for kind in &waters.kinds {
            buffers
                .insert(&kind.numbers, numbers::buffer(&kind.look, *time))
                .expect("the buffer is there for as long as its kind");
        }
    }
}
