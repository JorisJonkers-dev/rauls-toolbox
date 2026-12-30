// SPDX-License-Identifier: GPL-3.0-only

//! From the sky of a frame to what Bevy draws of it.
//!
//! A real sky is two things: one triangle over the whole picture, on which `sky.wesl` draws the air, the
//! sun and the moon, and one small square for each star, which `stars.wesl` puts in its place. Both are
//! as far away as a picture can show, so everything else is in front of them. The plain sky has neither.
//! With the real sky off there is that of the original from the files of the game, which is in [`dome`]. In front of every sky are the
//! clouds of the weather, which are in [`clouds`]. Rain and snow are in [`falls`].

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod clouds;
mod dome;
mod falls;

use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::asset::{Asset, Assets, Handle, RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, Visibility};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::image::{
    CompressedImageFormats, Image, ImageAddressMode, ImageFilterMode, ImageSampler,
    ImageSamplerDescriptor, ImageType,
};
use bevy::material::AlphaMode;
use bevy::math::{Mat3, Vec2, Vec3, Vec4};
use bevy::mesh::{Indices, Mesh, Mesh3d, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, ColorWrites, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    TextureFormat,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::transform::components::Transform;
pub use falls::RAIN_AND_SNOW;
use nvengine_render::{SkyState, StarState};
use nvengine_wgpu_seam::sun::{Disc, SunBuffer, SunSeen};
use nvengine_wgpu_seam::{CameraNeeds, ReadyMaterialPlugin, ViewBuffer, mixture, own_light};

use crate::backend::{Inbox, WgpuBackend};

/// The planets have the last squares. Their directions change every day, so they are not in the squares.
const PLANETS: usize = 5;

/// What `sky.wesl` gets.
#[derive(Debug, Clone, Copy, Default, ShaderType)]
struct AirNumbers {
    overhead: Vec4,
    horizon: Vec4,
    /// With its strength.
    glow: Vec4,
    above_glow: Vec4,
    /// With 1 while the light comes from the sun.
    halo: Vec4,
    /// The direction, and half of the width.
    sun: Vec4,
    /// With how much of the sun and the moon comes through the clouds.
    sun_colour: Vec4,
    moon: Vec4,
    to_sun: Vec4,
    lit: Vec4,
    dark: Vec4,
    moon_glow: Vec4,
    /// From a direction of the world to a point of the map of the moon.
    to_map: Mat3,
    milky_way: Vec4,
    /// From a direction of the world to a point of the map of the Milky Way.
    to_milky_way: Mat3,
}

/// The air with the sun and the moon in it.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct AirMaterial {
    #[uniform(0)]
    numbers: AirNumbers,
    #[texture(1)]
    #[sampler(2)]
    map: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    milky_way: Handle<Image>,
    #[storage(5, read_only)]
    values: Handle<ShaderBuffer>,
    #[storage(6, read_only)]
    sun_seen: Handle<ShaderBuffer>,
}

impl Material for AirMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/sky.wesl".into()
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
        let corner = Mesh::ATTRIBUTE_POSITION.at_shader_location(0);
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[corner])?];
        // Only a camera with `Hdr` keeps what is brighter than white.
        if let Some(shows) = &mut descriptor.fragment {
            let mut formats = shows.targets.iter().flatten().map(|to| to.format);
            if formats.any(|format| format == TextureFormat::Rgba16Float) {
                shows.shader_defs.push("BRIGHTER_THAN_WHITE".into());
            }
            // The air is no thing. A camera that begins with 0 there finds out where it saw one.
            for target in shows.targets.iter_mut().flatten() {
                target.write_mask = ColorWrites::COLOR;
            }
        }
        Ok(())
    }
}

/// What `stars.wesl` gets.
#[derive(Debug, Clone, Copy, Default, ShaderType)]
struct StarNumbers {
    from_stars: Mat3,
    /// The direction, and half of the width.
    moon: Vec4,
    /// The faintest that is seen, the contrast, the strength and the growth.
    light: Vec4,
    /// The direction and the magnitude of each planet.
    planets: [Vec4; PLANETS],
    planet_colours: [Vec4; PLANETS],
}

/// The stars and the planets.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct StarMaterial {
    #[uniform(0)]
    numbers: StarNumbers,
    #[storage(1, read_only)]
    values: Handle<ShaderBuffer>,
}

impl Material for StarMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/stars.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/stars.wesl".into()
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
        let attributes = [
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(2),
        ];
        descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
        descriptor.primitive.cull_mode = None;
        // Their light is added in every look, because the real sky is no work of the game. The mark in the alpha says how much.
        let targets = descriptor.fragment.iter_mut();
        for target in targets.flat_map(|shows| shows.targets.iter_mut().flatten()) {
            target.blend = Some(own_light::ADDED);
        }
        mixture::draw(descriptor, key.mesh_key);
        Ok(())
    }
}

/// The sky that is in the picture.
#[derive(Resource)]
// state: presentation
struct Painted {
    inbox: Inbox,
    sky: Option<Arc<SkyState>>,
    parts: Option<Parts>,
}

/// The two entities of a real sky and what they are drawn with.
struct Parts {
    air: (Entity, Handle<AirMaterial>),
    stars: (Entity, Handle<StarMaterial>),
}

/// Adds the shaders and the system that keeps the sky up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    embedded_asset!(app, "sky.wesl");
    embedded_asset!(app, "stars.wesl");
    app.add_plugins((
        ReadyMaterialPlugin::<AirMaterial>::default(),
        ReadyMaterialPlugin::<StarMaterial>::default(),
    ))
    .insert_resource(Painted {
        inbox: backend.inbox(),
        sky: None,
        parts: None,
    })
    .add_systems(
        Update,
        (paint, hide, look_for_the_sun)
            .chain()
            .after(nvengine_loop::Stage::Present),
    );
    app.world_mut().get_resource_or_init::<CameraNeeds>().depths = true;
    clouds::add(app, backend);
    dome::add(app, backend);
    falls::add(app, backend);
}

/// The mark of what is drawn of a sky: the two entities of a real one, the parts of that of the original, the layers of clouds, and what
/// falls.
#[derive(Component, Clone)]
// state: presentation
struct Overhead;

/// In a room nothing of the sky is seen. It is kept, because whoever goes out sees it again at once.
fn hide(painted: Res<'_, Painted>, mut parts: Query<'_, '_, &mut Visibility, With<Overhead>>) {
    let seen = if painted.inbox.with(|news| news.view.is_a_room) {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut part in &mut parts {
        part.set_if_neq(seen);
    }
}

/// Says where the sun is, for all that is there only as long as an eye sees it.
fn look_for_the_sun(painted: Res<'_, Painted>, mut seen: ResMut<'_, SunSeen>) {
    let disc = painted.inbox.with(|news| {
        if news.view.is_a_room {
            return None;
        }
        if let Some(sky) = &news.sky {
            return Some(of_the_real_sky(sky));
        }
        let mut discs = news.dome.iter().flat_map(|dome| &dome.discs);
        discs.find_map(|disc| {
            Some(Disc {
                direction: disc.direction,
                radius: disc.glare_of?,
            })
        })
    });
    let now = SunSeen { disc, ..*seen };
    seen.set_if_neq(now);
}

/// The sun, or the moon while that one gives the light.
fn of_the_real_sky(sky: &SkyState) -> Disc {
    let SkyState { sun, moon, .. } = sky;
    if comes_from_the_moon(sky) {
        Disc {
            direction: moon.direction,
            radius: moon.radius,
        }
    } else {
        Disc {
            direction: sun.direction,
            radius: sun.radius,
        }
    }
}

fn comes_from_the_moon(sky: &SkyState) -> bool {
    sky.light.from == sky.moon.direction
}

/// Changes the picture when the sky is another one than before, and does nothing when it is the same.
#[allow(clippy::too_many_arguments, reason = "Bevy hands them in one by one")]
fn paint(
    mut commands: Commands<'_, '_>,
    mut painted: ResMut<'_, Painted>,
    values: Res<'_, ViewBuffer>,
    sun_seen: Res<'_, SunBuffer>,
    mut airs: ResMut<'_, Assets<AirMaterial>>,
    mut stars: ResMut<'_, Assets<StarMaterial>>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut images: ResMut<'_, Assets<Image>>,
) {
    let painted = &mut *painted;
    let sky = painted.inbox.with(|news| news.sky.clone());
    let same = match (&painted.sky, &sky) {
        (None, None) => true,
        (Some(old), Some(new)) => Arc::ptr_eq(old, new),
        _ => false,
    };
    if same {
        return;
    }
    let before = std::mem::replace(&mut painted.sky, sky.clone());
    let Some(sky) = sky else {
        if let Some(Parts { air, stars }) = painted.parts.take() {
            commands.entity(air.0).despawn();
            commands.entity(stars.0).despawn();
        }
        return;
    };
    let parts = painted.parts.get_or_insert_with(|| {
        let triangle = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![[-1.0, -1.0, 0.0], [3.0, -1.0, 0.0], [-1.0, 3.0, 0.0]],
        );
        let air = airs.add(AirMaterial {
            numbers: AirNumbers::default(),
            map: Handle::default(),
            milky_way: Handle::default(),
            values: values.0.clone(),
            sun_seen: sun_seen.0.clone(),
        });
        let points = stars.add(StarMaterial {
            numbers: StarNumbers::default(),
            values: values.0.clone(),
        });
        let always = (
            Overhead,
            Transform::IDENTITY,
            Visibility::default(),
            NoFrustumCulling,
        );
        let triangle = (Mesh3d(meshes.add(triangle)), MeshMaterial3d(air.clone()));
        Parts {
            air: (commands.spawn((triangle, always.clone())).id(), air),
            stars: (
                commands
                    .spawn((MeshMaterial3d(points.clone()), always))
                    .id(),
                points,
            ),
        }
    });
    let known = before
        .as_ref()
        .is_some_and(|before| Arc::ptr_eq(&before.stars, &sky.stars));
    if !known {
        let squares = Mesh3d(meshes.add(squares(&sky.stars)));
        commands.entity(parts.stars.0).insert(squares);
    }
    if let Some(mut air) = airs.get_mut(&parts.air.1) {
        air.numbers = air_numbers(&sky);
        let before = before.as_ref();
        if !before.is_some_and(|before| std::ptr::eq(before.moon.map, sky.moon.map)) {
            air.map = images.add(map(sky.moon.map));
        }
        if !before.is_some_and(|before| std::ptr::eq(before.milky_way.map, sky.milky_way.map)) {
            air.milky_way = images.add(map(sky.milky_way.map));
        }
    }
    if let Some(mut stars) = stars.get_mut(&parts.stars.1) {
        stars.numbers = star_numbers(&sky);
    }
}

fn air_numbers(sky: &SkyState) -> AirNumbers {
    let SkyState {
        air,
        sun,
        moon,
        milky_way,
        ..
    } = sky;
    AirNumbers {
        overhead: air.overhead.extend(0.0),
        horizon: air.horizon.extend(0.0),
        glow: air.glow.extend(air.glow_strength),
        above_glow: air.above_glow.extend(0.0),
        halo: air
            .halo
            .extend(f32::from(u8::from(!comes_from_the_moon(sky)))),
        sun: sun.direction.extend(sun.radius),
        sun_colour: sun.colour.extend(sky.clear),
        moon: moon.direction.extend(moon.radius),
        to_sun: moon.to_sun.extend(0.0),
        lit: moon.lit.extend(0.0),
        dark: moon.dark.extend(0.0),
        moon_glow: moon.glow.extend(0.0),
        // It only turns, so the way back is the transposed one.
        to_map: moon.from_map.transpose(),
        milky_way: milky_way.light.extend(0.0),
        to_milky_way: milky_way.from_map.transpose(),
    }
}

fn star_numbers(sky: &SkyState) -> StarNumbers {
    let light = sky.starlight;
    StarNumbers {
        from_stars: sky.from_stars,
        moon: sky.moon.direction.extend(sky.moon.radius),
        light: Vec4::new(light.faintest, light.contrast, light.strength, light.growth),
        planets: sky
            .planets
            .map(|planet| planet.direction.extend(planet.magnitude)),
        planet_colours: sky.planets.map(|planet| planet.colour.extend(0.0)),
    }
}

/// One square for each star, and one for each planet. A square is four times the same direction with
/// four corners, and the graphics card spreads them.
fn squares(stars: &[StarState]) -> Mesh {
    let count = stars.len() + PLANETS;
    let mut directions = Vec::with_capacity(count * 4);
    let mut corners = Vec::with_capacity(count * 4);
    let mut colours = Vec::with_capacity(count * 4);
    let mut triangles: Vec<u32> = Vec::with_capacity(count * 6);
    // A planet has its number in the place of a direction, and a direction is never as long as that.
    let planets = [2.0, 3.0, 4.0, 5.0, 6.0].map(|number| StarState {
        direction: Vec3::X * number,
        magnitude: 0.0,
        colour: Vec3::ONE,
    });
    let mut first = 0;
    for star in stars.iter().chain(&planets) {
        for corner in [
            Vec2::NEG_ONE,
            Vec2::new(1.0, -1.0),
            Vec2::ONE,
            Vec2::new(-1.0, 1.0),
        ] {
            directions.push(star.direction.to_array());
            corners.push(corner.to_array());
            colours.push(star.colour.extend(star.magnitude).to_array());
        }
        triangles.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
        first += 4;
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, directions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(triangles))
}

/// A map of a whole ball as a texture, with the smaller pictures of it for where it is drawn small.
fn map(file: &[u8]) -> Image {
    let sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        // West of 180 degrees west it goes on in the east.
        address_mode_u: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::default()
    });
    let image = Image::from_buffer(
        file,
        ImageType::Extension("jpg"),
        CompressedImageFormats::NONE,
        true,
        sampler,
        RenderAssetUsages::RENDER_WORLD,
    );
    let mut image = image.expect("a map of the scene is a JPEG file");
    let size = image.texture_descriptor.size;
    let (mut width, mut height) = (size.width as usize, size.height as usize);
    let mut data = image.data.take().expect("it was just read");
    let mut last = data.clone();
    let mut count = 1;
    while width > 1 && height > 1 {
        last = half(&last, width);
        data.extend_from_slice(&last);
        (width, height) = (width / 2, height / 2);
        count += 1;
    }
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = count;
    image
}

/// A picture of half the width and half the height. Each pixel is the middle of four, with the numbers as
/// they are in the file: next to each other they are much alike in both maps.
fn half(picture: &[u8], width: usize) -> Vec<u8> {
    let row = width * 4;
    let pairs = picture.chunks_exact(row * 2);
    pairs
        .flat_map(|rows| {
            let (upper, lower) = rows.split_at(row);
            (0..row / 8 * 4).map(move |part| {
                let at = part / 4 * 8 + part % 4;
                let sum: u16 = [upper[at], upper[at + 4], lower[at], lower[at + 4]]
                    .map(u16::from)
                    .iter()
                    .sum();
                u8::try_from((sum + 2) / 4).expect("it is the middle of four bytes")
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
