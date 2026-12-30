// SPDX-License-Identifier: GPL-3.0-only

//! The surface of each water.
//!
//! It is a flat sheet. All that moves on it is in the shader, so that a sheet as large as a cell costs the same as a small one.

use std::collections::BTreeMap;
use std::mem::replace;
use std::time::Duration;

use bevy::asset::{Asset, Assets, Handle};
use bevy::camera::visibility::Visibility;
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::image::{Image, ImageSampler};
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
use nvengine_assets::AssetLoader;
use nvengine_render::Scene;
use nvengine_render::place::{PlaceFrame, Shared, WaterId, WaterLook, WaterState, WaterSurface};
use nvengine_wgpu_seam::{ViewBuffer, mixture};

use crate::mirror::{Mirror, NotMirrored};
use crate::noise::WavePicture;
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
    /// Whether the noise is the picture of a file, which has its own small waves.
    is_of_file: bool,
    /// Whether it bends what is behind it.
    bends: bool,
}

/// What needs a shader of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kinds {
    is_of_file: bool,
    bends: bool,
}

impl From<&SurfaceMaterial> for Kinds {
    fn from(material: &SurfaceMaterial) -> Self {
        Self {
            is_of_file: material.is_of_file,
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
        let Kinds { is_of_file, bends } = key.bind_group_data;
        // Before the first thing that is seen through the picture still has light.
        if !bends {
            mixture::draw(descriptor, key.mesh_key);
        }
        if let Some(fragment) = &mut descriptor.fragment {
            let names = [("WAVES_OF_FILE", is_of_file), ("BENDS", bends)];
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
    /// The picture of its waves when its record names one. It comes some frames later.
    waves: Option<Handle<WavePicture>>,
    /// From how many places that picture was read when the material was made.
    samples: Option<u16>,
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

/// Gives all water the pictures of the mirror image and of its waves when they are other ones, and tells it when it has to bend what
/// is behind it.
///
/// A material is drawn as its textures were read when it was made. So it is made again when a setting changes from how many places
/// its waves are read.
pub fn hold(
    mirror: Res<'_, Mirror>,
    images: Res<'_, Assets<Image>>,
    of_files: Res<'_, Assets<WavePicture>>,
    mut waters: ResMut<'_, Waters>,
    mut materials: ResMut<'_, Assets<SurfaceMaterial>>,
) {
    let bends = mirror.bends;
    let Waters { kinds, noise, .. } = &mut *waters;
    for kind in kinds {
        let of_file = kind.waves.as_ref().and_then(|waves| of_files.get(waves));
        let of_file = of_file.and_then(|waves| waves.picture.as_ref());
        let noise = of_file.unwrap_or(noise);
        let image = images.get(noise);
        let samples = image.and_then(|image| match &image.sampler {
            ImageSampler::Descriptor(sampler) => Some(sampler.anisotropy_clamp),
            ImageSampler::Default => None,
        });
        let is_read_in_another_way = replace(&mut kind.samples, samples) != samples;
        let is_other = |old: &SurfaceMaterial| {
            let has_other_waves = is_read_in_another_way || old.noise != *noise;
            has_other_waves || old.mirror_image != mirror.picture || old.bends != bends
        };
        if materials.get(&kind.material).is_some_and(is_other)
            && let Some(mut material) = materials.get_mut(&kind.material)
        {
            material.noise = noise.clone();
            material.is_of_file = of_file.is_some();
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
    mut files: AssetLoader<'_, WavePicture>,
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
            let material = materials.add(SurfaceMaterial {
                view: view.0.clone(),
                water: numbers.clone(),
                sky: sky.buffer.clone(),
                noise: waters.noise.clone(),
                mirror: mirror.buffer.clone(),
                mirror_image: mirror.picture.clone(),
                // Both are told in the same frame, as far as they are known.
                is_of_file: false,
                bends: false,
            });
            waters.kinds.push(Kind {
                look: look.clone(),
                material: material.clone(),
                numbers,
                waves: look.noise.as_ref().map(|file| files.load(file, ())),
                samples: None,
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

/// Hides far water that is higher than the camera: there is always land before it. As long as no far land is drawn, it hides that of
/// another height than all near water too. A lake goes on behind the near cells, and a pond in the hills would hang in the air as a
/// dark plate. With the far land that second rule has to go.
pub fn hide(scene: Res<'_, Scene>, mut sheets: Query<'_, '_, (&Sheet, &mut Visibility)>) {
    let eye = scene.frame().camera.place.y;
    let near = sheets.iter().map(|(sheet, _)| sheet);
    let near = near.filter(|sheet| !matches!(sheet.of, WaterId::Far(_)));
    let near: Vec<_> = near.map(|sheet| sheet.height).collect();
    for (sheet, mut visibility) in &mut sheets {
        let goes_on = near.iter().any(|near| (near - sheet.height).abs() < 0.01);
        let is_far = matches!(sheet.of, WaterId::Far(_));
        let is_hidden = is_far && (sheet.height >= eye || !goes_on);
        visibility.set_if_neq(if is_hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::{App, TaskPoolPlugin};
    use bevy::asset::{AssetApp, AssetEvent, AssetPlugin};
    use bevy::ecs::message::Messages;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::image::ImageSamplerDescriptor;
    use nvengine_render::place::{WaterFog, WaveState};

    use super::*;

    fn look() -> WaterLook {
        let fog = WaterFog {
            near: 0.0,
            far: 1.0,
            amount: 1.0,
        };
        let wave = WaveState {
            direction: Vec2::X,
            speed: 0.0,
            scale: 1.0,
            height: 0.0,
        };
        WaterLook {
            shallow: Vec3::ONE,
            deep: Vec3::ONE,
            mirror: Vec3::ONE,
            image: 1.0,
            opacity: 1.0,
            mirrors_things: false,
            mirrored: 0.0,
            mirrored_from_side: 0.0,
            sun: 1.0,
            fog_above: fog,
            fog_below: fog,
            noise: None,
            waves: [wave; 3],
        }
    }

    /// The picture of the waves changes without a word to anybody, as the setting for sharp textures does it.
    #[test]
    fn a_material_is_made_again_when_its_waves_are_read_in_another_way() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ShaderBuffer>()
            .init_asset::<SurfaceMaterial>()
            .init_asset::<WavePicture>()
            .init_resource::<Mirror>()
            .init_resource::<Waters>();
        let world = app.world_mut();
        let noise = world.resource::<Waters>().noise.clone();
        let mirror = world.resource::<Mirror>();
        let material = SurfaceMaterial {
            view: Handle::default(),
            water: Handle::default(),
            sky: Handle::default(),
            noise: noise.clone(),
            mirror: mirror.buffer.clone(),
            mirror_image: mirror.picture.clone(),
            is_of_file: false,
            bends: false,
        };
        let mut materials = world.resource_mut::<Assets<SurfaceMaterial>>();
        let material = materials.add(material);
        world.resource_mut::<Waters>().kinds.push(Kind {
            look: Shared(look().into()),
            material,
            numbers: Handle::default(),
            waves: None,
            samples: None,
        });
        let mut made_again = |samples: u16| {
            let world = app.world_mut();
            let mut images = world.resource_mut::<Assets<Image>>();
            let image = images.get_mut_untracked(noise.id()).unwrap();
            image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                anisotropy_clamp: samples,
                ..ImageSamplerDescriptor::linear()
            });
            world.run_system_once(hold).unwrap();
            app.update();
            let world = app.world_mut();
            let mut events = world.resource_mut::<Messages<AssetEvent<SurfaceMaterial>>>();
            let changed = |event: &AssetEvent<_>| matches!(event, AssetEvent::Modified { .. });
            events.drain().filter(changed).count()
        };
        made_again(8);
        let counts = [8, 16, 16, 8].map(&mut made_again);
        assert_eq!(counts, [0, 1, 0, 1]);
    }
}
