// SPDX-License-Identifier: GPL-3.0-only

//! The scenes: two that the graphics plan measures with, and the road of the pictures.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::color::Color;
use bevy::image::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::material::AlphaMode;
use bevy::math::{Quat, Vec3};
use bevy::mesh::{Mesh, Mesh3d, MeshBuilder, Meshable};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use bevy::shape::{Cuboid, Rectangle};
use bevy::transform::components::Transform;
use nvengine_render::CameraState;
use nvengine_testkit::places::{EYES, Hills, Place, Street, Village};

use crate::made_up::{MadeUp, looks};

/// How many models the crowded cell has, how many things, and how long it is along a side, in metres.
const MODELS: u32 = 500;
const THINGS: u32 = 20_000;
const CELL: f32 = 58.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    /// 20,000 things of 500 models in one cell. Every tenth model is a fence with holes.
    CrowdedCell,
    /// Open land with a pole and a pool, under the sky from hour 0 to 24.
    DayInAMinute,
    /// A road through the village.
    Road,
}

impl Scene {
    /// Those that are measured.
    pub const MEASURED: [Self; 2] = [Self::CrowdedCell, Self::DayInAMinute];

    pub fn begin(self, size: [u32; 2]) -> MadeUp {
        let place: &'static dyn Place = if self == Self::Road {
            &Village
        } else {
            &Street
        };
        // The example measures, so it asks the card for the times of its passes; a program of a player does not.
        let mut game = MadeUp::new(size, place, |app| {
            looks(app);
            app.add_plugins(nvengine_wgpu_screen::PassTimesPlugin);
        });
        match self {
            Self::CrowdedCell => crowd(&mut game),
            Self::DayInAMinute => land(&mut game),
            Self::Road => road(&mut game),
        }
        game
    }

    /// Makes what is different in this picture of so many.
    pub fn goes_on(self, game: &mut MadeUp, picture: u32, of: u32) {
        if self == Self::DayInAMinute {
            let minutes = picture * 24 * 60 / of;
            let part = |number| u8::try_from(number).expect("a day is short");
            game.at(part(minutes / 60), part(minutes % 60));
        }
    }
}

/// A number from 0 to 255 that looks like chance, and is the same on every machine.
fn dice(number: u32, seed: u32) -> u8 {
    let mixed = (number ^ seed.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b);
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(0xc2b2_ae35);
    mixed.to_be_bytes()[0]
}

/// The same from 0 to 1.
fn chance(number: u32, seed: u32) -> f32 {
    f32::from(dice(number, seed)) / 255.0
}

/// Puts the same thing on each of these places.
fn put(game: &mut MadeUp, mesh: Mesh, material: StandardMaterial, places: &[Transform]) {
    let world = game.app.world_mut();
    let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let thing = (Mesh3d(mesh), MeshMaterial3d(materials.add(material)));
    let things = places.iter().map(|place| (thing.clone(), *place));
    world.spawn_batch(things.collect::<Vec<_>>());
}

fn add(game: &mut MadeUp, image: Image) -> Handle<Image> {
    game.app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(image)
}

fn crowd(game: &mut MadeUp) {
    let spots = add(
        game,
        texture(64, |[x, y]| {
            let light = 150 + u32::from(dice(x / 4 + y / 4 * 16, 0)) * 100 / 255;
            [light, light, light, 255]
        }),
    );
    let bars = add(
        game,
        texture(64, |[x, y]| {
            let is_bar = x % 8 < 3 || y % 16 < 3;
            [130, 115, 100, if is_bar { 255 } else { 0 }]
        }),
    );
    for model in 0..MODELS {
        let of = |seed| chance(model, seed);
        let is_fence = model % 10 == 0;
        let sides = if is_fence {
            Vec3::new(1.5, 1.0, 0.0)
        } else {
            Vec3::new(of(1), 1.2 * of(2), of(3)) + 0.2
        };
        let colour = Vec3::new(of(4), of(5), of(6)) * 0.5 + 0.4;
        let material = StandardMaterial {
            base_color: Color::srgb(colour.x, colour.y, colour.z),
            base_color_texture: Some(if is_fence { &bars } else { &spots }.clone()),
            alpha_mode: if is_fence {
                AlphaMode::Mask(0.5)
            } else {
                AlphaMode::Opaque
            },
            cull_mode: (!is_fence).then_some(Face::Back),
            double_sided: is_fence,
            perceptual_roughness: 0.9,
            ..StandardMaterial::default()
        };
        let mesh = if is_fence {
            Rectangle::new(sides.x, sides.y).mesh().build()
        } else {
            Cuboid::from_size(sides).mesh().build()
        };
        let places = (0..THINGS / MODELS).map(|thing| {
            let of = |seed| chance(thing * MODELS + model, seed);
            // Some lie on others.
            let high = sides.y / 2.0 + 2.0 * of(9) * of(10);
            let place = Vec3::new(CELL * (of(7) - 0.5), high, CELL * (of(8) - 0.5));
            Transform::from_translation(place).with_rotation(Quat::from_rotation_y(TAU * of(11)))
        });
        put(game, mesh, material, &places.collect::<Vec<_>>());
    }
    // From an edge of the cell one sees all of it.
    game.app.insert_resource(CameraState {
        place: Vec3::new(0.0, 6.0, CELL / 2.0),
        rotation: Quat::from_rotation_x(-0.25),
        ..CameraState::default()
    });
}

fn land(game: &mut MadeUp) {
    let camera = Hills.stands()[0].camera();
    let ahead = camera.place + camera.rotation * Vec3::NEG_Z * 14.0;
    game.app.insert_resource(camera);
    let water = StandardMaterial {
        base_color: Color::srgb(0.05, 0.12, 0.12),
        perceptual_roughness: 0.05,
        ..StandardMaterial::default()
    };
    let wood = StandardMaterial::from(Color::srgb(0.35, 0.27, 0.2));
    for (sides, material, at) in [
        (Vec3::new(12.0, 1.0, 8.0), water, Vec3::Y * -2.4),
        (Vec3::new(0.25, 9.0, 0.25), wood, Vec3::X * 7.0),
    ] {
        let place = Transform::from_translation(ahead + at);
        put(
            game,
            Cuboid::from_size(sides).mesh().build(),
            material,
            &[place],
        );
    }
}

fn road(game: &mut MadeUp) {
    let material = StandardMaterial {
        base_color_texture: Some(add(game, texture(512, setts))),
        perceptual_roughness: 0.95,
        ..StandardMaterial::default()
    };
    let (width, long) = (4.0, 120.0);
    let mut mesh = Rectangle::new(width, long).mesh().build();
    // The texture is there once in the width.
    let times = long / width;
    let uv = vec![[1.0, 0.0], [0.0, 0.0], [0.0, times], [1.0, times]];
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    // It goes past the well to the gap between two houses, where the horizon is.
    let turned = Quat::from_rotation_y(-0.133);
    let begin = Vec3::new(0.0, 0.03, 24.0);
    let middle = begin + turned * Vec3::NEG_Z * (long / 2.0 - 4.0);
    let lies = turned * Quat::from_rotation_x(-FRAC_PI_2);
    put(
        game,
        mesh,
        material,
        &[Transform::from_translation(middle).with_rotation(lies)],
    );
    game.at(14, 30);
    let mut camera = game.app.world_mut().resource_mut::<CameraState>();
    camera.place = begin + Vec3::Y * EYES;
    camera.rotation = turned * Quat::from_rotation_x(-0.06);
}

/// The setts of the road, with a pale line along its middle and along each side.
fn setts([x, y]: [u32; 2]) -> [u32; 4] {
    let row = y / 32;
    let along = (x + row % 2 * 32) % 512;
    let is_gap = along % 64 < 4 || y % 32 < 4;
    // In percent: each sett has a shade of its own, and each pixel a little of one.
    let shade = u32::from(dice(row * 8 + along / 64, 1)) * 35 / 255;
    let light = if is_gap {
        35
    } else {
        55 + shade + u32::from(dice(y * 512 + x, 2)) * 12 / 255
    };
    let from_the_middle = x.abs_diff(256);
    let is_line = from_the_middle < 10 || (225..240).contains(&from_the_middle);
    let [red, green, blue] = if is_line {
        [250, 240, 210]
    } else {
        [155, 140, 125]
    };
    [
        red * light / 100,
        green * light / 100,
        blue * light / 100,
        255,
    ]
}

/// A texture with so many pixels along a side, and all of its smaller pictures. Each pixel of one is the middle of four of the
/// one before.
fn texture(side: u32, colour: impl Fn([u32; 2]) -> [u32; 4]) -> Image {
    let places = (0..side).flat_map(|y| (0..side).map(move |x| [x, y]));
    let mut pixels: Vec<_> = places.map(colour).collect();
    let mut data = Vec::new();
    let mut now = side as usize;
    loop {
        let bytes = pixels
            .iter()
            .flatten()
            .map(|part| u8::try_from(*part).unwrap_or(u8::MAX));
        data.extend(bytes);
        if now == 1 {
            break;
        }
        let half = now / 2;
        let smaller = (0..half * half).map(|at| {
            let first = at / half * 2 * now + at % half * 2;
            let four = [first, first + 1, first + now, first + now + 1].map(|at| pixels[at]);
            std::array::from_fn(|part| (four.iter().map(|pixel| pixel[part]).sum::<u32>() + 2) / 4)
        });
        pixels = smaller.collect();
        now = half;
    }
    let extent = Extent3d {
        width: side,
        height: side,
        depth_or_array_layers: 1,
    };
    let usage = RenderAssetUsages::RENDER_WORLD;
    let mut image = Image::new_uninit(
        extent,
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        usage,
    );
    image.texture_descriptor.mip_level_count = side.ilog2() + 1;
    image.data = Some(data);
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler.set_address_mode(ImageAddressMode::Repeat);
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}
