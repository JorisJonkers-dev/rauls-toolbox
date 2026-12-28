// SPDX-License-Identifier: GPL-3.0-only

//! Particles in a picture that is drawn into memory.
//!
//! Joins this crate with the renderer of Bevy, because no function says what a shader draws. It is one test, because most of its
//! time goes to the shaders. A machine without a graphics driver has another one, whose name says that nothing was drawn.

#[allow(dead_code, reason = "only some of the effects are needed here")]
#[path = "../../nvengine-particles/tests/effects/mod.rs"]
mod effects;

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use bevy::app::App;
use bevy::asset::Assets;
use bevy::camera::Camera3d;
use bevy::color::{Color, LinearRgba, Srgba};
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::math::{Quat, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::shape::Plane3d;
use bevy::transform::components::Transform;
use effects::{Made, emitter};
use nvdata_nif::particles::{EmitterShape, ModifierKind, Particles, SystemKind};
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvengine_assets::{AssetSource, GameFiles, Layers};
use nvengine_looks::LooksPlugins;
use nvengine_render::place::{EmitterState, FogState, Place, SourceId};
use nvengine_render::{CameraState, LightState};
use nvengine_settings::{SettingValue, Settings};
use nvengine_wgpu_particles::{Drawn, PARTICLE_DENSITY, ParticlesPlugins, SOFT_PARTICLES};
use nvengine_wgpu_seam::alone::{self, SIDE};

fn main() -> ExitCode {
    let name = "drawn::particles_are_in_the_picture_as_their_file_says";
    alone::main(name, particles_are_drawn)
}

const FIRE: &str = "meshes\\made\\camp fire.nif";
const SQUARE: &str = "meshes\\made\\square.nif";
const SHADE: &str = "meshes\\made\\shade.nif";
const TRAIL: &str = "meshes\\made\\trail.nif";
const PUFF: &str = "meshes\\made\\puff.nif";

/// Particles of half a metre that stay where they are, one after the other in the same place. Each is `first` in the first half of its
/// life and `then` after it. They come forward, so the oldest one hides the others.
fn square(first: [f32; 4], then: [f32; 4], adds: bool, is_lit: bool) -> Particles {
    let mut emitter = emitter(EmitterShape::Ball {
        object: None,
        radius: 0.0,
    });
    // To the viewer, who looks to the north.
    (emitter.declination, emitter.planar_angle_variation) = (std::f32::consts::FRAC_PI_2, 0.0);
    emitter.planar_angle = -std::f32::consts::FRAC_PI_2;
    (emitter.speed, emitter.radius, emitter.life) = (0.7, 17.5, 4.0);
    let colours = ModifierKind::SimpleColour {
        fade_in: 0.0,
        fade_out: 1.0,
        first_end: 0.5,
        first_start: 0.5,
        second_end: 1.0,
        second_start: 1.0,
        colours: [first, then, then],
    };
    let made = Made {
        name: "Square",
        texture: "white",
        kind: SystemKind::Plain,
        most: 8,
        rate: 1.0,
        emitter,
        modifiers: vec![colours],
        adds,
        is_lit,
        pictures: [1, 1],
    };
    effects::file(&[(made, 0.0)])
}

/// White smoke that stays where it is.
fn puff() -> Particles {
    let mut file = square([1.0; 4], [1.0; 4], false, true);
    for modifier in &mut file.systems[0].modifiers {
        if let ModifierKind::Emitter(emitter) = &mut modifier.kind {
            emitter.speed = 0.0;
        }
    }
    file
}

/// A spark that flies to the east and has a trail behind it.
fn trail() -> Particles {
    let mut file = square([1.0; 4], [1.0; 4], true, false);
    let mut sparks = effects::sparks(0.0);
    (sparks.rate, sparks.most) = (1.0, 8);
    sparks.modifiers.clear();
    sparks.emitter = emitter(EmitterShape::Ball {
        object: None,
        radius: 0.0,
    });
    // Three metres in its only second.
    (sparks.emitter.speed, sparks.emitter.life) = (210.0, 1.0);
    (
        sparks.emitter.speed_variation,
        sparks.emitter.life_variation,
    ) = (0.0, 0.0);
    (
        sparks.emitter.declination,
        sparks.emitter.planar_angle_variation,
    ) = (std::f32::consts::FRAC_PI_2, 0.0);
    sparks.emitter.radius = 3.5;
    file.systems = vec![sparks.system(1)];
    file
}

struct Scene {
    app: App,
    _dir: TempDir,
}

fn app() -> Scene {
    let dir = TempDir::new("particles");
    let green = [0.0, 1.0, 0.0, 1.0];
    let red = [1.0, 0.0, 0.0, 1.0];
    for (path, particles) in [
        (FIRE, effects::camp_fire()),
        (SQUARE, square(red, green, false, false)),
        (SHADE, square([1.0; 4], [1.0; 4], false, true)),
        (TRAIL, trail()),
        (PUFF, puff()),
        (
            "meshes\\made\\light.nif",
            square([0.0, 0.0, 1.0, 0.5], [0.0, 0.0, 1.0, 0.5], true, false),
        ),
    ] {
        let path = dir.path().join(path.replace('\\', "/"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, particles.to_file().unwrap().write().unwrap()).unwrap();
    }
    // Only the shapes and the colours of the particles are of interest here.
    let white = masked_file(2, 2, 1, &Layout::ARGB8888, |_, _, _| u32::MAX);
    std::fs::create_dir_all(dir.path().join("textures/made")).unwrap();
    for name in ["white", "flames", "smoke", "spark", "dust"] {
        let path = dir.path().join(format!("textures/made/{name}.dds"));
        std::fs::write(path, &white).unwrap();
    }
    let layers = Layers {
        folders: vec![("Made Up".to_owned(), dir.path().to_owned())],
        ..Layers::default()
    };
    let mut app = alone::app();
    app.add_plugins((LooksPlugins, ParticlesPlugins))
        .insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))));
    app.finish();
    app.cleanup();
    Scene { app, _dir: dir }
}

fn emitter_of(model: &str, metres: f32) -> EmitterState {
    EmitterState {
        model: model.into(),
        place: Vec3::new(0.0, 0.0, -metres),
        rotation: Quat::IDENTITY,
        size: 1.0,
        seed: 3,
        born: Duration::ZERO,
        limit: None,
        share: 1.0,
    }
}

/// The picture with these emitters, once their files are there.
fn picture(app: &mut App, emitters: &[EmitterState]) -> Vec<[u8; 4]> {
    let mut place = app.world_mut().resource_mut::<Place>();
    let numbered = (0_u16..).zip(emitters).map(|(number, state)| {
        let form = FormId::from_parts(0, 1).unwrap();
        (SourceId { form, number }, state.clone())
    });
    place.emitters = numbered.collect();
    app.update();
    while app.world().resource::<Drawn>().waiting() > 0 {
        std::thread::yield_now();
        app.update();
    }
    alone::picture(app)
}

fn pixel(picture: &[[u8; 4]], x: u32, y: u32) -> [u8; 3] {
    let [red, green, blue, _] = picture[(y * SIDE + x) as usize];
    [red, green, blue]
}

const MIDDLE: u32 = SIDE / 2;

fn at(app: &mut App, seconds: f32) {
    app.world_mut().resource_mut::<Place>().time = Duration::from_secs_f32(seconds);
}

/// Whether a pixel has this much light of each colour, from 0 to 1.
fn is(pixel: [u8; 3], light: [f32; 3]) -> bool {
    let [r, g, b] = light;
    let Srgba {
        red, green, blue, ..
    } = LinearRgba::rgb(r, g, b).into();
    let expected = [red, green, blue].map(|part| part * 255.0);
    let off = pixel
        .iter()
        .zip(expected)
        .map(|(is, expected)| f32::from(*is) - expected);
    off.into_iter().all(|off| off.abs() < 4.0)
}

fn particles_are_drawn() {
    let Scene { mut app, _dir } = app();
    at(&mut app, 10.5);
    let nothing = picture(&mut app, &[]);
    assert!(nothing.iter().all(|pixel| pixel[..3] == [0; 3]));

    // The oldest particle is green and before the red ones, which came later.
    let square = picture(&mut app, &[emitter_of(SQUARE, 2.0)]);
    assert_eq!(pixel(&square, MIDDLE, MIDDLE), [0, 255, 0]);
    // It is half a metre wide at two metres, and the picture is 45 degrees high.
    let across = (0..SIDE).filter(|x| pixel(&square, *x, MIDDLE) == [0, 255, 0]);
    let side = f64::from(SIDE) / (8.0 * 22.5_f64.to_radians().tan());
    let seen = f64::from(u32::try_from(across.count()).unwrap());
    assert!((seen - side).abs() < 3.0, "{seen} for {side}");

    added(&mut app);
    lit_and_in_the_fog(&mut app);
    where_a_wall_is(&mut app);
    with_a_trail(&mut app);
    a_whole_fire(&mut app);
}

/// What is added makes brighter what is behind it, and hides nothing of it.
fn added(app: &mut App) {
    let light = emitter_of("meshes\\made\\light.nif", 1.5);
    let both = picture(app, &[emitter_of(SQUARE, 2.0), light.clone()]);
    let middle = pixel(&both, MIDDLE, MIDDLE);
    assert!(
        middle[0] == 0 && middle[1] == 255 && middle[2] > 200,
        "{middle:?}"
    );
    // Behind the square nothing of it is seen in the middle.
    let behind = EmitterState {
        place: Vec3::new(0.0, 0.0, -3.0),
        ..light
    };
    let both = picture(app, &[emitter_of(SQUARE, 2.0), behind]);
    assert_eq!(pixel(&both, MIDDLE, MIDDLE), [0, 255, 0]);
}

/// Smoke that goes into a wall ends there in a line, as in the game. With the option it gets thinner towards the wall.
fn where_a_wall_is(app: &mut App) {
    /// How far a side of the puff is from its middle, in metres.
    const HALF: f32 = 0.25;
    let world = app.world_mut();
    // It goes through the middle of the puff, and away from the viewer to the right.
    let wall = Plane3d::new(Vec3::new(1.0, 0.0, 1.0).normalize(), Vec2::splat(4.0));
    let wall = world.resource_mut::<Assets<Mesh>>().add(wall);
    let black = StandardMaterial {
        base_color: Color::BLACK,
        unlit: true,
        ..StandardMaterial::default()
    };
    let black = world.resource_mut::<Assets<StandardMaterial>>().add(black);
    let at = Transform::from_xyz(0.0, 0.0, -2.0);
    let wall = world.spawn((Mesh3d(wall), MeshMaterial3d(black), at)).id();
    let mut eyes = world.query_filtered::<Entity, With<Camera3d>>();
    let eye = eyes.single(world).unwrap();
    world.entity_mut(eye).insert(DepthPrepass);
    world.resource_mut::<Place>().light = Some(LightState {
        from: Vec3::Y,
        direct: Vec3::ZERO,
        around: Vec3::ONE * nvengine_render::place::LampState::WHITE,
    });
    let puff = EmitterState {
        limit: Some(1),
        ..emitter_of(PUFF, 2.0)
    };
    for is_soft in [false, true] {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        let chosen = settings.set(SOFT_PARTICLES.name(), SettingValue::Bool(is_soft));
        chosen.unwrap();
        let picture = picture(app, std::slice::from_ref(&puff));
        for x in MIDDLE - 16..MIDDLE + 16 {
            #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
            let off = (x as f32 + 0.5 - MIDDLE as f32) / MIDDLE as f32;
            // How far the ray through this pixel goes to the side on each metre, and how far behind the puff the wall is.
            let aside = off * 22.5_f32.to_radians().tan();
            let gap = 2.0 / (1.0 - aside) - 2.0;
            let near = (gap / HALF).clamp(0.0, 1.0);
            let left = if is_soft {
                near * near * (3.0 - 2.0 * near)
            } else {
                f32::from(u8::from(gap > 0.0))
            };
            let seen = pixel(&picture, x, MIDDLE);
            // The puff is white and the wall black, and their numbers are mixed.
            let light = LinearRgba::from(Srgba::rgb(left, left, left)).red;
            assert!(is(seen, [light; 3]), "{is_soft}, {x}: {seen:?} for {left}");
        }
    }
    let world = app.world_mut();
    world.entity_mut(eye).remove::<DepthPrepass>();
    world.despawn(wall);
    world.resource_mut::<Place>().light = None;
}

/// Smoke has the light of the place, and the fog is before it. Light that is added loses in the fog and brings none of it.
fn lit_and_in_the_fog(app: &mut App) {
    app.world_mut().resource_mut::<Place>().light = Some(LightState {
        from: Vec3::Y,
        direct: Vec3::ZERO,
        around: Vec3::new(0.5, 0.25, 0.0) * nvengine_render::place::LampState::WHITE,
    });
    let shade = picture(app, &[emitter_of(SHADE, 2.0)]);
    let middle = pixel(&shade, MIDDLE, MIDDLE);
    assert!(is(middle, [0.5, 0.25, 0.0]), "{middle:?}");
    let fog = FogState {
        colour: Vec3::Z,
        near: 0.0,
        far: 4.0,
        power: 1.0,
        end: None,
    };
    app.world_mut().resource_mut::<Place>().fog = Some(fog);
    // The oldest one came a little nearer than half of the way.
    let shade = picture(app, &[emitter_of(SHADE, 2.0)]);
    let [red, green, blue] = pixel(&shade, MIDDLE, MIDDLE);
    assert!(
        (92..104).contains(&red) && (66..77).contains(&green),
        "{red} {green}"
    );
    assert!((112..129).contains(&blue), "{blue}");
    let far = picture(
        app,
        &[
            emitter_of(FIRE, 6.0),
            emitter_of("meshes\\made\\light.nif", 5.0),
        ],
    );
    let light = far.iter().filter(|pixel| pixel[0] > 0 || pixel[1] > 0);
    assert_eq!(light.count(), 0, "all of it is in the fog");
    let mut place = app.world_mut().resource_mut::<Place>();
    (place.light, place.fog) = (None, None);
}

/// It goes from where the spark is back to where it was, and is no wider than the spark.
fn with_a_trail(app: &mut App) {
    let state = emitter_of(TRAIL, 4.0);
    // One is born in every second, so there is always one.
    at(app, 11.5);
    let mut camera = app.world_mut().resource_mut::<CameraState>();
    camera.place.x = 1.5;
    let spark = picture(app, &[state]);
    let bright: Vec<_> = (0..SIDE * SIDE)
        .filter(|at| spark[*at as usize][0] > 0)
        .map(|at| (at % SIDE, at / SIDE))
        .collect();
    let range = |of: fn(&(u32, u32)) -> u32| {
        let all = bright.iter().map(of);
        all.clone().max().unwrap_or(0) - all.min().unwrap_or(0) + 1
    };
    let (wide, high) = (range(|at| at.0), range(|at| at.1));
    assert!(wide > 3 * high && high >= 2, "{wide} by {high}");
    app.world_mut().resource_mut::<CameraState>().place.x = 0.0;
    at(app, 10.5);
}

/// A fire with all of its systems: how many particles there are, and that nobody works for what is not seen.
fn a_whole_fire(app: &mut App) {
    app.world_mut().resource_mut::<CameraState>().place.y = 1.0;
    let fire = [emitter_of(FIRE, 6.0)];
    let first = picture(app, &fire);
    let count = |app: &App| app.world().resource::<Drawn>().particles();
    let all = count(app);
    assert!((90..160).contains(&all), "{all}");
    let bright = first.iter().filter(|pixel| pixel[0] > 200).count();
    assert!(bright > 100, "{bright}");
    // Later there is another picture, and at the same time again the same one.
    at(app, 11.0);
    assert_ne!(picture(app, &fire), first);
    at(app, 10.5);
    assert_eq!(picture(app, &fire), first);
    // Whoever looks away has none, and finds the same ones when he looks back.
    let turn = |app: &mut App, angle: f32| {
        let mut camera = app.world_mut().resource_mut::<CameraState>();
        camera.rotation = Quat::from_rotation_y(angle);
        for _ in 0..3 {
            app.update();
        }
    };
    turn(app, 2.0);
    assert_eq!(count(app), 0);
    turn(app, 0.0);
    assert_eq!((count(app), picture(app, &fire)), (all, first));
    // The setting and the limit of a record.
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let low = SettingValue::Text("low".to_owned());
    settings.set(PARTICLE_DENSITY.name(), low).unwrap();
    let _ = picture(app, &fire);
    let few = count(app);
    assert!((all / 3..all / 2).contains(&few), "{few} of {all}");
    let limited = EmitterState {
        limit: Some(20),
        ..fire[0].clone()
    };
    let _ = picture(app, &[limited]);
    assert!(count(app) <= 10, "{}", count(app));
    let _ = picture(app, &[]);
    assert_eq!(count(app), 0);
}
