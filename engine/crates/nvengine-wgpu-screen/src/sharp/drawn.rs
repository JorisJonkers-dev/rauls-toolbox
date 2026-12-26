// SPDX-License-Identifier: GPL-3.0-only

//! What is seen of each setting, in a small place of a few shapes.

use std::collections::BTreeSet;
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::app::App;
use bevy::asset::{Assets, RenderAssetUsages};
use bevy::camera::MainPassResolutionOverride;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::system::{Commands, Query};
use bevy::image::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::material::AlphaMode;
use bevy::math::{Quat, UVec2, Vec2, Vec3};
use bevy::mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::camera::ExtractedCamera;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::{ExtractSchedule, RenderApp};
use nvengine_looks::LooksPlugins;
use nvengine_render::CameraState;
use nvengine_settings::{SettingValue, Settings};
use nvengine_testkit::places::Street;
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_seam::alone::{SIDE, app, picture};

use crate::made_up::{MadeUp, looks};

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
    a_slanted_edge_is_smooth(&mut app);
    a_fence_is_smooth(&mut app);
    sharpening_adds_contrast(&mut app);
    drop(app);
    the_sun_is_in_its_place_in_a_smaller_picture();
}

/// Chooses a value, as the player does.
fn set(app: &mut App, name: &str, value: &str) {
    choose(app, name, SettingValue::Text(value.to_owned()));
}

fn choose(app: &mut App, name: &str, value: SettingValue) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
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

/// Looks straight ahead from the middle, so that a wall 1 metre away is 2 metres high in the picture.
fn look_ahead(app: &mut App) {
    app.insert_resource(CameraState {
        place: Vec3::ZERO,
        field_of_view: FRAC_PI_2,
        ..CameraState::default()
    });
}

/// A wall 1 metre ahead. Its first corner is at the lower left, and it fills the picture and more.
const WALL: [Vec3; 4] = [
    Vec3::new(-2.0, -2.0, -1.0),
    Vec3::new(2.0, -2.0, -1.0),
    Vec3::new(2.0, 2.0, -1.0),
    Vec3::new(-2.0, 2.0, -1.0),
];

/// How many kinds of grey there are between black and white.
fn greys(seen: &Seen) -> usize {
    let greys = seen.iter().map(|[red, ..]| *red);
    let greys = greys.filter(|light| ![0, 255].contains(light));
    greys.collect::<BTreeSet<_>>().len()
}

/// A white wall ends before the black behind it, along a line from the bottom to the top that leans a little.
fn show_a_slanted_edge(app: &mut App) {
    look_ahead(app);
    let mut wall = WALL;
    wall[1].x = -0.2;
    wall[2].x = 0.2;
    let white = texture(|_, _| [255; 4]);
    show(app, wall, StandardMaterial::default(), white);
}

fn a_slanted_edge_is_smooth(app: &mut App) {
    show_a_slanted_edge(app);
    let mut seen = |value| {
        set(app, "graphics.anti-aliasing", value);
        greys(&picture(app))
    };
    // With so many samples of a pixel between one and all but one are white. Some of these cases may not be on this edge. A card
    // that does not know a number of samples takes the next one, and many know no more than four. The filters work out a slope
    // along the edge.
    let kinds = [
        ("msaa-2x", 1),
        ("msaa-4x", 2),
        ("msaa-8x", 2),
        ("fxaa", 8),
        ("smaa", 8),
    ];
    for (value, at_least) in kinds {
        let greys = seen(value);
        assert!(greys >= at_least, "{value}: {greys} kinds of grey");
        assert_eq!(seen("off"), 0, "after {value}");
    }
}

/// A fence of squares, half of which are cut out.
fn a_fence_is_smooth(app: &mut App) {
    look_ahead(app);
    // Closer, so that a pixel of the texture is larger than one of the picture, and its edges are not on theirs.
    app.world_mut().resource_mut::<CameraState>().place.z = -0.37;
    let fence = texture(|[x, y], side| {
        let wide = (side / 8).max(1);
        let is_there = (x / wide + y / wide) % 2 == 0;
        [255, 255, 255, if is_there { 255 } else { 0 }]
    });
    let material = StandardMaterial {
        alpha_mode: AlphaMode::Mask(0.5),
        ..StandardMaterial::default()
    };
    show(app, WALL, material, fence);
    let mut seen = |value| {
        set(app, "graphics.anti-aliasing", value);
        let picture = picture(app);
        // This is the number for half of the light of white.
        let light = picture.iter().filter(|[red, ..]| *red >= 188).count();
        (greys(&picture), light)
    };
    let off = seen("off");
    assert_eq!(off.0, 0);
    for (value, at_least) in [("msaa-2x", 1), ("msaa-4x", 2), ("msaa-8x", 2)] {
        let (greys, light) = seen(value);
        assert!(greys >= at_least, "{value}: {greys} kinds of grey");
        // The fence is neither thinner nor thicker than before.
        assert!(
            light.abs_diff(off.1) < off.1 / 10,
            "{value}: {light} of {}",
            off.1
        );
        assert_eq!(seen("off"), off, "after {value}");
    }
}

/// The light stripes of a wall become lighter and the dark ones darker.
fn sharpening_adds_contrast(app: &mut App) {
    look_ahead(app);
    let stripes = texture(|[x, _], side| {
        let light = if x / (side / 8).max(1) % 2 == 0 {
            96
        } else {
            160
        };
        [light, light, light, 255]
    });
    show(app, WALL, StandardMaterial::default(), stripes);
    // Closer, so that the card mixes the greys between two pixels of the texture.
    app.world_mut().resource_mut::<CameraState>().place.z = -0.77;
    let mut seen = |value| {
        choose(app, "graphics.sharpening", SettingValue::Integer(value));
        let picture = picture(app);
        (contrast(&picture, SIDE / 2), picture)
    };
    let (off, before) = seen(0);
    let [some, most] = [30, 100].map(|value| seen(value).0);
    // With all of it the contrast is more than a tenth higher.
    assert!(
        off < some && some < most && most > off * 1.1,
        "{off}, {some}, {most}"
    );
    assert_eq!(seen(0).1, before);
    // It comes after the filters of the edges. An edge from black to white cannot be sharper, and one that is smooth can.
    show_a_slanted_edge(app);
    for (value, can_be_sharper) in [("fxaa", true), ("smaa", true), ("off", false)] {
        set(app, "graphics.anti-aliasing", value);
        let [sharp, plain] = [100, 0].map(|value| {
            choose(app, "graphics.sharpening", SettingValue::Integer(value));
            picture(app)
        });
        assert_eq!(sharp != plain, can_be_sharper, "{value}");
    }
}

/// How many pixels the picture of the whole engine has here.
const STREET: UVec2 = UVec2::new(320, 180);

/// Where the middle of the sun is, in pixels from the left and from the top. Nothing else is as light as it is.
fn sun(app: &mut MadeUp) -> Vec2 {
    let picture = app.picture();
    let white = picture.pixels().filter(|(_, pixel)| *pixel == [255; 4]);
    let (sum, count) = white.fold((Vec2::ZERO, 0.0), |(sum, count), (place, _)| {
        (sum + UVec2::from(place).as_vec2() + 0.5, count + 1.0)
    });
    assert!(count > 9.0, "{count} pixels of the sun are in the picture");
    sum / count
}

/// The sky works out for each pixel where it looks, and for that it has to know how large the picture is that is drawn. Here that
/// is a quarter of the whole, at the upper left.
fn the_sun_is_in_its_place_in_a_smaller_picture() {
    let mut app = MadeUp::new(STREET.into(), &Street, looks);
    let mut camera = app.app.world_mut().resource_mut::<CameraState>();
    camera.rotation = Quat::from_rotation_y(PI) * Quat::from_rotation_x(0.6);
    let whole = sun(&mut app);
    let render = app.app.sub_app_mut(RenderApp);
    render.add_systems(ExtractSchedule, halve);
    let small = sun(&mut app) * 2.0;
    assert!(small.distance(whole) < 2.0, "{small} and not {whole}");
}

fn halve(mut commands: Commands<'_, '_>, cameras: Query<'_, '_, Entity, With<ExtractedCamera>>) {
    for camera in &cameras {
        let half = MainPassResolutionOverride(STREET / 2);
        commands.entity(camera).insert(half);
    }
}
