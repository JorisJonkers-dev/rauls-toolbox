// SPDX-License-Identifier: GPL-3.0-only

//! A made-up part draws through the seam, without the backend.
//!
//! It draws each lamp of the scene as a square of its colour. Its shader calls the shared piece, and has no colour of its own
//! when a value of the view is not the one that the scene has.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Duration;

use bevy::app::{App, Plugin, Update};
use bevy::asset::{Asset, Assets, Handle, embedded_asset};
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Local, Res, ResMut};
use bevy::math::{Rect, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{Material, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::shape::Rectangle;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_render::place::{FogState, LampState, Place, SourceId, WindState};
use nvengine_render::{CameraState, LightState, Scene};
use nvengine_wgpu_seam::alone::{self, SIDE};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, ReadyMaterialPlugin, SceneCamera, ViewBuffer};

/// The part.
struct Squares;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Square {
    #[storage(0, read_only)]
    values: Handle<ShaderBuffer>,
    #[uniform(1)]
    colour: Vec3,
}

impl Material for Square {
    fn fragment_shader() -> ShaderRef {
        "embedded://part/square.wesl".into()
    }
}

impl Plugin for Squares {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "tests", "square.wesl");
        app.world_mut().resource_mut::<CameraNeeds>().depths = true;
        app.add_plugins(ReadyMaterialPlugin::<Square>::default())
            .add_systems(Update, draw.in_set(PartSystems));
    }
}

fn draw(
    mut commands: Commands<'_, '_>,
    scene: Res<'_, Scene>,
    values: Res<'_, ViewBuffer>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut squares: ResMut<'_, Assets<Square>>,
    mut drawn: Local<'_, BTreeMap<SourceId, Entity>>,
) {
    let lamps = &scene.frame().place.lamps;
    for id in lamps.changed() {
        if let Some(before) = drawn.remove(&id) {
            commands.entity(before).despawn();
        }
        let Some(lamp) = lamps.current(id) else {
            continue;
        };
        let (values, colour) = (values.0.clone(), lamp.colour);
        let square = commands.spawn((
            Mesh3d(meshes.add(Rectangle::from_length(2.0 * lamp.radius))),
            MeshMaterial3d(squares.add(Square { values, colour })),
            Transform::from_translation(lamp.place),
        ));
        drawn.insert(id, square.id());
    }
}

/// A green lamp two metres before the camera. The other numbers are those that `square.wesl` looks for.
fn place() -> Place {
    let id = SourceId {
        form: FormId::from_parts(0, 1).unwrap(),
        number: 0,
    };
    let lamp = LampState {
        place: Vec3::new(0.0, 0.0, -2.0),
        colour: Vec3::Y,
        radius: 0.5,
        exponent: 1.0,
        shadow: false,
        spot: None,
        walls: None,
    };
    Place {
        time: Duration::from_millis(1500),
        light: Some(LightState {
            from: Vec3::Y,
            direct: Vec3::ZERO,
            around: Vec3::new(1.0, 2.0, 3.0),
        }),
        lamps: [(id, lamp)].into(),
        fog: Some(FogState {
            colour: Vec3::new(4.0, 5.0, 6.0),
            near: 7.0,
            far: 8.0,
            power: 9.0,
            end: Some(10.0),
        }),
        wind: Some(WindState {
            direction: Vec2::X,
            strength: 0.5,
        }),
        near: Some(Rect::new(11.0, 12.0, 13.0, 14.0)),
        ..Place::default()
    }
}

/// How many pixels are pure green, and whether the one in the middle is. All others have to be black.
fn green(app: &mut App) -> (usize, bool) {
    let pixels = alone::picture(app);
    assert_eq!(pixels.len(), (SIDE * SIDE) as usize);
    let is_green = |pixel: &[u8; 4]| pixel[..3] == [0, 255, 0];
    let is_black = |pixel: &[u8; 4]| pixel[..3] == [0, 0, 0];
    assert!(
        pixels
            .iter()
            .all(|pixel| is_green(pixel) || is_black(pixel))
    );
    let middle = pixels[(SIDE * SIDE / 2 + SIDE / 2) as usize];
    let number = pixels.iter().filter(|pixel| is_green(pixel)).count();
    (number, is_green(&middle))
}

fn a_part_draws() {
    let mut app = alone::app();
    app.add_plugins(Squares);
    app.finish();
    app.cleanup();
    assert_eq!(green(&mut app), (0, false), "nothing is there yet");

    app.insert_resource(place());
    let (number, in_the_middle) = green(&mut app);
    // It is one metre wide at two metres, and the picture is 45 degrees high.
    let side = f64::from(SIDE) / (4.0 * 22.5_f64.to_radians().tan());
    let seen = f64::from(u32::try_from(number).unwrap()).sqrt();
    assert!(
        in_the_middle && (seen - side).abs() < 1.0,
        "{seen} for {side}"
    );

    let world = app.world_mut();
    let mut cameras = world.query_filtered::<(), (With<SceneCamera>, With<DepthPrepass>)>();
    assert_eq!(cameras.iter(world).count(), 1, "it has what the part needs");

    // The camera is that of the scene.
    app.world_mut().resource_mut::<CameraState>().place.x = 10.0;
    assert_eq!(green(&mut app), (0, false), "it is beside the picture");
    app.world_mut().resource_mut::<CameraState>().place.x = 0.0;
    assert_eq!(green(&mut app), (number, true));

    // What moves is drawn at its new place alone, and what is gone is not drawn.
    let lamps = app.world().resource::<Place>().lamps.clone();
    for lamp in app.world_mut().resource_mut::<Place>().lamps.values_mut() {
        lamp.place.x = 10.0;
    }
    assert_eq!(green(&mut app), (0, false), "it is beside the picture");
    app.world_mut().resource_mut::<Place>().lamps = lamps;
    assert_eq!(green(&mut app), (number, true));
    let gone = std::mem::take(&mut app.world_mut().resource_mut::<Place>().lamps);
    assert_eq!(green(&mut app), (0, false), "it is gone");
    app.world_mut().resource_mut::<Place>().lamps = gone;
    assert_eq!(green(&mut app), (number, true));

    // Another value of the view reaches the shader, and nothing of the material was touched.
    let mut place = app.world_mut().resource_mut::<Place>();
    place.time = Duration::from_secs(2);
    (place.light, place.fog) = (None, None);
    assert_eq!(green(&mut app), (0, false), "the shader has the new time");
    light_and_fog(&mut app);
}

/// The square is white now and two metres away. Every number can be worked out by hand. The fog is mixed with what is behind it by
/// the numbers that a screen shows, and 0.735 is the one of half of the light.
fn light_and_fog(app: &mut App) {
    let half = LampState::WHITE / 2.0;
    let light = LightState {
        from: Vec3::Y,
        direct: Vec3::ZERO,
        around: Vec3::new(half, 0.0, 0.0),
    };
    app.world_mut().resource_mut::<Place>().light = Some(light);
    let fog = FogState {
        colour: Vec3::Z,
        near: 1.0,
        far: 5.0,
        power: 1.0,
        end: None,
    };
    for (fog, expected) in [
        (None, [0.735, 0.0]),
        // A quarter of the way from where it begins to where it is thickest.
        (Some(fog), [0.551, 0.25]),
        (Some(FogState { power: 0.5, ..fog }), [0.367, 0.5]),
        (Some(FogState { near: 3.0, ..fog }), [0.735, 0.0]),
        (Some(FogState { far: 1.5, ..fog }), [0.0, 1.0]),
        // Past its end there is nothing but the fog.
        (
            Some(FogState {
                end: Some(1.9),
                ..fog
            }),
            [0.0, 1.0],
        ),
    ] {
        app.world_mut().resource_mut::<Place>().fog = fog;
        let [red, green, blue, _] = alone::picture(app)[(SIDE * SIDE / 2 + SIDE / 2) as usize];
        let [r, b] = expected.map(|part| part * 255.0);
        let off = [f32::from(red) - r, f32::from(green), f32::from(blue) - b];
        assert!(off.iter().all(|off| off.abs() < 2.0), "{off:?} for {fog:?}");
    }
}

fn main() -> ExitCode {
    alone::main("a_made_up_part_draws_through_the_seam", a_part_draws)
}
