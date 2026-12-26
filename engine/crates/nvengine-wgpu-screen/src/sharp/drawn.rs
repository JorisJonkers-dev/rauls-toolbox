// SPDX-License-Identifier: GPL-3.0-only

//! What is seen of each setting, in a small place of a few shapes.

use bevy::app::App;
use bevy::asset::{Assets, RenderAssetUsages};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::image::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Vec3;
use bevy::mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use nvengine_looks::LooksPlugins;
use nvengine_render::CameraState;
use nvengine_settings::{SettingValue, Settings};
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_seam::alone::{SIDE, app, picture};

/// How many pixels the textures here have along each side.
const PIXELS: u32 = 64;

type Seen = Vec<[u8; 4]>;

/// The test of this folder. It is one app with one step after the other, because each app compiles its shaders anew.
pub fn drawn() {
    let mut app = app();
    app.add_plugins((LooksPlugins, ScreenPlugins));
    // What `App::run` does before the first frame.
    app.finish();
    app.cleanup();
    a_floor_stays_sharp_at_a_slant(&mut app);
}

/// Chooses a value, as the player does.
fn set(app: &mut App, name: &str, value: &str) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let value = SettingValue::Text(value.to_owned());
    let set = settings.set(name, value);
    set.expect("it is a value of the setting");
}

/// A texture with all of its smaller pictures. `colour` has the colour of a pixel at a place of a size with so many pixels.
fn texture(colour: impl Fn([u32; 2], u32) -> [u8; 4]) -> Image {
    let sizes = PIXELS.ilog2() + 1;
    let pixels = (0..sizes).flat_map(|smaller| {
        let side = PIXELS >> smaller;
        let places = (0..side).flat_map(move |y| (0..side).map(move |x| [x, y]));
        places.map(move |place| (place, side))
    });
    let pixels = pixels.flat_map(|(place, side)| colour(place, side));
    let size = Extent3d {
        width: PIXELS,
        height: PIXELS,
        depth_or_array_layers: 1,
    };
    let usage = RenderAssetUsages::RENDER_WORLD;
    let format = TextureFormat::Rgba8Unorm;
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, usage);
    image.texture_descriptor.mip_level_count = sizes;
    image.data = Some(pixels.collect());
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler.set_address_mode(ImageAddressMode::Repeat);
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

/// Puts a flat piece between four corners into the place, seen in its own colours, and nothing else. A metre of `across` and of
/// `along` is as long as the texture.
fn show(app: &mut App, corners: [Vec3; 4], material: StandardMaterial, texture: Image) {
    let world = app.world_mut();
    let mut before = world.query_filtered::<Entity, With<Mesh3d>>();
    for entity in before.iter(world).collect::<Vec<_>>() {
        world.despawn(entity);
    }
    let [across, along] = [1, 3].map(|corner| (corners[corner] - corners[0]).normalize());
    let places = corners.map(|corner| [across, along].map(|way| corner.dot(way)));
    let usage = RenderAssetUsages::RENDER_WORLD;
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, usage)
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            corners.map(<[f32; 3]>::from).to_vec(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, places.to_vec())
        .with_inserted_indices(Indices::U16(vec![0, 1, 2, 0, 2, 3]));
    let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
    let texture = world.resource_mut::<Assets<Image>>().add(texture);
    let material = StandardMaterial {
        base_color_texture: Some(texture),
        unlit: true,
        ..material
    };
    let material = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(material);
    world.spawn((Mesh3d(mesh), MeshMaterial3d(material)));
}

/// How different the light and the dark pixels of a row are: from 0, when all are the same, to 1.
fn contrast(seen: &Seen, row: u32) -> f32 {
    let row = seen.chunks(SIDE as usize).nth(row as usize);
    let light = row
        .expect("it is in the picture")
        .iter()
        .map(|[red, ..]| f32::from(*red));
    let (least, most) = light.fold((f32::MAX, 0.0_f32), |(least, most), light| {
        (least.min(light), most.max(light))
    });
    (most - least) / (most + least)
}

/// A floor of stripes goes from the feet to the horizon, which is in the middle of the picture. The stripes go away from the
/// viewer, so none of them is too thin to be seen long before the horizon.
fn a_floor_stays_sharp_at_a_slant(app: &mut App) {
    app.insert_resource(CameraState {
        place: Vec3::new(0.05, 1.6, 0.0),
        ..CameraState::default()
    });
    let stripes = texture(|[x, _], side| {
        // Four light ones and four dark ones to a metre. In the smallest pictures they are too thin, and one grey is left.
        let light = match side / 8 {
            0 => 128,
            wide if x / wide % 2 == 0 => 255,
            _ => 0,
        };
        [light, light, light, 255]
    });
    let floor = [
        [-200.0, 10.0],
        [200.0, 10.0],
        [200.0, -2000.0],
        [-200.0, -2000.0],
    ];
    let floor = floor.map(|[x, z]| Vec3::new(x, 0.0, z));
    show(app, floor, StandardMaterial::default(), stripes);
    // A tenth of the height of the picture below the horizon.
    let far = SIDE / 2 + SIDE / 10;
    let mut seen = |value| {
        set(app, "graphics.anisotropic-filtering", value);
        contrast(&picture(app), far)
    };
    let all = ["off", "2x", "4x", "8x", "16x"].map(&mut seen);
    assert!(all.is_sorted(), "{all:?}");
    // First it is one grey. Then a light stripe is at least half as light again as a dark one.
    let [off, .., most] = all;
    assert!(off < 0.05 && most > 0.2, "{all:?}");
    // Nothing of it stays.
    assert!(seen("off") < 0.05);
}
