// SPDX-License-Identifier: GPL-3.0-only

//! Waves, and the sky and the sun in the water.

use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::Duration;

use bevy::image::Image;
use bevy::light::DirectionalLight;
use bevy::math::{Quat, Vec2, Vec3};
use bevy::transform::components::Transform;
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::{TempDir, dds};
use nvengine_assets::{AssetSource, GameFiles, Layers, Loads};
use nvengine_render::place::{DomeState, WaterLook, WaveState};
use nvengine_render::{AirState, Sky};
use nvengine_testkit::made_up_sky;
use nvengine_wgpu_seam::alone::SIDE;

use crate::lake::{Lake, at, id, level, still};

/// A dome that is green straight up and red at the horizon.
fn dome() -> DomeState {
    DomeState {
        above: Vec3::Y,
        horizon: Vec3::X,
        below: Vec3::ZERO,
        discs: Vec::new(),
        night: None,
    }
}

/// A look that mirrors all light.
fn mirror() -> WaterLook {
    WaterLook {
        mirrored: 1.0,
        ..still()
    }
}

fn rough() -> WaterLook {
    let wave = |x: f32, y: f32, scale| WaveState {
        direction: Vec2::new(x, y).normalize(),
        speed: 0.7,
        scale,
        height: 0.05 * scale,
    };
    WaterLook {
        waves: [
            wave(1.0, 0.0, 9.0),
            wave(1.0, 0.6, 5.0),
            wave(0.8, -1.0, 3.0),
        ],
        ..mirror()
    }
}

/// The picture is one of the time of the scene, and of nothing else.
pub fn by_the_time_alone() {
    let from = |lake: &mut Lake, seconds: f32| {
        lake.place().dome = Some(dome());
        lake.place().time = Duration::from_secs_f32(seconds);
        lake.picture(Vec3::Y * 2.0, Quat::from_rotation_x(-0.6))
    };
    let mut lake = Lake::new().with(level(0.0, rough()));
    let first = from(&mut lake, 100.0);
    let next = from(&mut lake, 100.25);
    let moved = first.iter().zip(&next).filter(|(a, b)| a != b).count();
    assert!(moved > first.len() / 2, "only {moved} pixels have changed");
    assert!(from(&mut lake, 100.0) == first, "the same time again");
    // Somebody else, who came later.
    let mut other = Lake::new().with(level(0.0, rough()));
    assert!(from(&mut other, 100.25) == next, "another player");
}

/// Where the camera looks 20 degrees down, the water without waves shows what is 20 degrees up. That is a sine of 0.342, so of the
/// horizon there is (1 - 0.342) ^ 4.5 = 0.152, which is 109 on a screen, and of the green overhead 0.848, which is 237.
pub fn the_sky_and_the_sun() {
    let mut look = mirror();
    look.sun = 5000.0;
    let mut lake = Lake::new().with(level(0.0, look));
    lake.place().dome = Some(dome());
    let down = 20.0_f32.to_radians();
    let look = |lake: &mut Lake| {
        let picture = lake.picture(Vec3::Y * 2.0, Quat::from_rotation_x(-down));
        // The middle is between two pixels.
        let middle = SIDE / 2;
        (
            at(&picture, middle, middle),
            at(&picture, 4, middle),
            at(&picture, middle, SIDE - 4),
        )
    };
    let ([red, green, blue], ..) = look(&mut lake);
    assert!(
        red.abs_diff(109) <= 2 && green.abs_diff(237) <= 1 && blue == 0,
        "{red} {green} {blue}"
    );

    // The sun is ahead and as high as the camera looks down, so it shines from the middle of the picture.
    let sun = DirectionalLight {
        illuminance: 100_000.0,
        ..DirectionalLight::default()
    };
    let to_sun = Vec3::new(0.0, down.sin(), -down.cos());
    let sun = (sun, Transform::default().looking_to(-to_sun, Vec3::Y));
    lake.0.world_mut().spawn(sun);
    let (middle, side, low) = look(&mut lake);
    assert_eq!(middle, [255; 3], "the sun");
    assert!(
        side[2] < 20 && low[2] < 20,
        "it is narrow: {side:?} {low:?}"
    );
}

/// The same light comes from the moon once and from the sun once. The path of the moon is seen, and it is darker than the moon, whose
/// disc is white here. That of the sun is as bright as a screen can be.
pub fn the_path_of_the_moon() {
    let down = 20.0_f32.to_radians();
    let to_light = Vec3::new(0.0, down.sin(), -down.cos());
    let middle_with = |sun: Vec3, moon: Vec3| {
        let mut look = mirror();
        look.sun = 5000.0;
        let mut lake = Lake::new().with(level(0.0, look));
        let mut sky = made_up_sky();
        sky.air = AirState {
            overhead: Vec3::ZERO,
            horizon: Vec3::ZERO,
            above_glow: Vec3::ZERO,
            glow: Vec3::ZERO,
            glow_strength: 0.0,
            halo: Vec3::ZERO,
        };
        sky.sun.direction = sun;
        sky.moon.direction = moon;
        sky.moon.glow = Vec3::ZERO;
        let world = lake.0.world_mut();
        world.insert_resource(Sky(Some(sky.into())));
        let light = DirectionalLight {
            illuminance: 100_000.0,
            ..DirectionalLight::default()
        };
        world.spawn((light, Transform::default().looking_to(-to_light, Vec3::Y)));
        let picture = lake.picture(Vec3::Y * 2.0, Quat::from_rotation_x(-down));
        at(&picture, SIDE / 2, SIDE / 2)
    };
    let of_sun = middle_with(to_light, Vec3::NEG_Y);
    assert_eq!(of_sun, [255; 3], "the sun");
    // Half of the disc, which is white, is 188 on a screen.
    let [red, ..] = middle_with(Vec3::NEG_Y, to_light);
    assert!((60..=188).contains(&red), "the path is {red} of 255");
}

/// The picture rises evenly from its left to its right side, by one step of 255 from each of its 256 pixels to the next. The water
/// is lifted by 0.4 m to both sides and the picture is one metre wide, so its surface rises by 0.8 m for each metre. That turns the
/// light by twice 38.8 degrees, so straight from above one sees the sky 12.4 degrees over the horizon: a sine of 0.215, and
/// 0.336 of the horizon, which is 157 on a screen.
pub fn from_a_file() {
    let folder = TempDir::new("water-waves");
    let rising = dds::masked_file(256, 256, 1, &dds::Layout::L8, |_, x, _| x);
    let layers = Layers {
        folders: vec![(
            "Made".to_owned(),
            ModFolder::new(folder.path().join("made"))
                .file("textures/made/rising.dds", &rising)
                .write(),
        )],
        ..Layers::default()
    };
    let slope = WaveState {
        direction: Vec2::X,
        speed: 0.0,
        scale: 1.0,
        height: 0.4,
    };
    let mut lake = Lake::new();
    let source = AssetSource::mount(&layers);
    lake.0.insert_resource(GameFiles(Arc::new(source)));
    lake.place().dome = Some(dome());
    // Each of the three layers does the same, with its own size.
    for (layer, size) in [(0, 1.0), (1, 2.0), (2, 4.0)] {
        let mut look = mirror();
        look.noise = Some("textures/made/rising.dds".into());
        look.waves[layer] = WaveState {
            scale: size * slope.scale,
            height: size * slope.height,
            ..slope
        };
        lake.place().waters.insert(id(1), level(0.0, look));
        lake.0.update();
        while lake.0.world().resource::<Loads<Image>>().pending() > 0 {
            lake.0.update();
        }
        let picture = lake.picture(Vec3::new(0.5, 1.0, 0.0), Quat::from_rotation_x(-FRAC_PI_2));
        let [red, ..] = at(&picture, SIDE / 2, SIDE / 2);
        assert!(red.abs_diff(157) <= 3, "layer {layer}: {red}");
    }
}
