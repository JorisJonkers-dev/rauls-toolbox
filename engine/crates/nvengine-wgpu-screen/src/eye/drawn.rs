// SPDX-License-Identifier: GPL-3.0-only

//! What the eye makes of pictures of which every pixel is known: ramps.
//!
//! Joins this crate with the passes of Bevy and a graphics driver. What a shader does is nowhere else.

use std::f32::consts::FRAC_PI_2;

use bevy::app::App;
use bevy::asset::{Assets, RenderAssetUsages};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use nvengine_looks::{LOOK, Look, LooksPlugins};
use nvengine_render::CameraState;
use nvengine_render::place::Place;
use nvengine_settings::{SettingValue, Settings};
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_screen::eye::TONE_MAPPING;
use nvengine_wgpu_seam::alone::{self, SIDE};

type Light = [f32; 3];

/// A sheet that fills the picture, on which each pixel has its own colour.
#[derive(Component)]
// state: presentation
struct Sheet;

struct Shown(App);

impl Shown {
    fn new() -> Self {
        let mut app = alone::app();
        app.add_plugins((LooksPlugins, ScreenPlugins))
            .insert_resource(CameraState {
                field_of_view: FRAC_PI_2,
                ..CameraState::default()
            });
        app.finish();
        app.cleanup();
        let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let paint = materials.add(StandardMaterial {
            unlit: true,
            ..StandardMaterial::default()
        });
        app.world_mut().spawn((Sheet, MeshMaterial3d(paint)));
        Self(app)
    }

    fn set(&mut self, name: &str, value: SettingValue) {
        choose(&mut self.0, name, Some(value));
    }

    fn word(&mut self, name: &str, word: &str) {
        self.set(name, text(word));
    }

    /// Puts all of these back to what a new player has, and takes away what a place says.
    fn all_off(&mut self) {
        for name in [LOOK.name(), TONE_MAPPING.name()] {
            choose(&mut self.0, name, None);
        }
        self.0.insert_resource(Place::default());
    }

    /// Shows this light, where 1 is the white of a screen, for the pixel so far from the left and from the top.
    fn show(&mut self, light: impl Fn(u32, u32) -> Light) {
        let (mut corners, mut colours, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        let at = |number: u32| part(number) * 2.0 - 1.0;
        for (first, (x, y)) in (0..).step_by(4).zip(pixels()) {
            let [red, green, blue] = light(x, y);
            for (x, y) in [(x, y), (x, y + 1), (x + 1, y + 1), (x + 1, y)] {
                corners.push([at(x), -at(y), -1.0]);
                colours.push([red, green, blue, 1.0]);
            }
            triangles.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
        }
        let up = vec![[0.0, 0.0, 1.0]; corners.len()];
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(triangles));
        let world = self.0.world_mut();
        let mesh = Mesh3d(world.resource_mut::<Assets<Mesh>>().add(mesh));
        let mut sheets = world.query_filtered::<Entity, With<Sheet>>();
        let sheet = sheets.single(world).unwrap();
        world.entity_mut(sheet).insert(mesh);
    }

    fn picture(&mut self) -> Vec<[u8; 4]> {
        alone::picture(&mut self.0)
    }
}

/// Sets a value as the player does, or puts back that of a new player.
fn choose(app: &mut App, name: &str, value: Option<SettingValue>) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let chosen = match value {
        Some(value) => settings.set(name, value),
        None => settings.reset(name),
    };
    chosen.unwrap();
}

fn text(word: &str) -> SettingValue {
    SettingValue::Text(word.to_owned())
}

fn pixels() -> impl Iterator<Item = (u32, u32)> {
    (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (x, y)))
}

/// The place of a pixel in a picture.
fn at(x: u32, y: u32) -> usize {
    (y * SIDE + x) as usize
}

/// A number of pixels as a part of the side.
fn part(pixels: u32) -> f32 {
    let of = |pixels: u32| f32::from(u16::try_from(pixels).unwrap());
    of(pixels) / of(SIDE)
}

/// The light of a step of a screen, from 0 to 1.
fn light(step: u8) -> f32 {
    let step = f32::from(step) / 255.0;
    if step <= 0.04045 {
        step / 12.92
    } else {
        ((step + 0.055) / 1.055).powf(2.4)
    }
}

/// How many pixels of two pictures are not the same to the last bit.
fn differ(one: &[[u8; 4]], other: &[[u8; 4]]) -> usize {
    one.iter()
        .zip(other)
        .filter(|(one, other)| one != other)
        .count()
}

pub fn drawn() {
    let mut shown = Shown::new();
    for (name, step) in [
        ("nothing stays when all is off", nothing_stays as fn(&mut _)),
        ("a film cuts nothing and keeps a colour", film),
    ] {
        println!("{name}");
        step(&mut shown);
        shown.all_off();
    }
}

/// From black to four times white, from the left to the right.
fn ramp(x: u32) -> f32 {
    4.0 * part(x)
}

fn nothing_stays(shown: &mut Shown) {
    shown.show(|x, y| [ramp(x), part(y), 0.5]);
    let before = shown.picture();
    assert!(before[at(SIDE / 4 - 1, 0)][0] < 255);
    assert_eq!(before[at(SIDE / 4, 0)][0], 255, "white is cut");
    shown.word(LOOK.name(), Look::Beautiful.name());
    assert!(differ(&shown.picture(), &before) > 0);
    shown.all_off();
    assert_eq!(differ(&shown.picture(), &before), 0, "something stayed");
}

fn film(shown: &mut Shown) {
    shown.word(TONE_MAPPING.name(), "filmic");
    shown.show(|x, _| [ramp(x); 3]);
    let grey = shown.picture();
    let row: Vec<u8> = (0..SIDE).map(|x| grey[at(x, 0)][0]).collect();
    assert!(row.is_sorted(), "{row:?}");
    let [white, brightest] = [row[at(SIDE / 4, 0)], row[at(SIDE - 1, 0)]];
    assert!(white < 246 && brightest > 251, "{white} {brightest}");
    // There is no edge: from one pixel to the next it never goes up by much.
    let steps = row.windows(2).skip(8).map(|two| two[1] - two[0]);
    assert!(steps.max() < Some(12), "{row:?}");

    // What is not close to white stays as it is.
    shown.show(|x, y| [0.79 * part(x), 0.79 * part(y), 0.3]);
    let filmed = shown.picture();
    shown.all_off();
    let plain = shown.picture();
    let far = plain.iter().flatten().zip(filmed.iter().flatten());
    assert!(far.map(|(one, other)| one.abs_diff(*other)).max() <= Some(1));

    shown.word(TONE_MAPPING.name(), "filmic");
    shown.show(|x, _| [ramp(x), ramp(x) * 0.25, 0.0]);
    let red = shown.picture();
    for x in 0..SIDE {
        let [red, green, blue, _] = red[at(x, 0)];
        assert!(
            light(green) < 0.55 * light(red) + 0.01,
            "{red} {green} at {x}"
        );
        assert!(blue < green.max(1), "{green} {blue} at {x}");
    }

    // More light than the picture has a number for is as bright as a screen can be.
    shown.show(|x, _| [if x % 2 == 0 { f32::INFINITY } else { 0.5 }, 0.0, 0.0]);
    let lamp = shown.picture()[at(2, 2)];
    assert!(lamp[0] == 255 && lamp[1] > 200, "{lamp:?}");
}
