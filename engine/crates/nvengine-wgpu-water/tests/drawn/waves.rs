// SPDX-License-Identifier: GPL-3.0-only

//! Waves, and the sky and the sun in the water.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;
use std::time::Duration;

use bevy::camera::Exposure;
use bevy::light::DirectionalLight;
use bevy::math::{Quat, Vec2, Vec3};
use bevy::transform::components::Transform;
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::{TempDir, dds};
use nvengine_assets::{AssetSource, GameFiles, Layers, Loads};
use nvengine_render::place::{DiscState, DomeState, WaterLook, WaveState};
use nvengine_render::{AirState, CameraState, LightState, Sky};
use nvengine_testkit::made_up_sky;
use nvengine_wgpu_seam::alone::SIDE;
use nvengine_wgpu_water::WavePicture;

use crate::lake::{Lake, at, id, level, still};

/// A dome that is green and red at the horizon. For the water that is six tenths of the red and four of the green just above the
/// horizon, as numbers of a screen, so 0.319 and 0.133 of their light.
fn dome() -> DomeState {
    DomeState {
        model: "".into(),
        above: Vec3::Y,
        low: Vec3::Y,
        horizon: Vec3::X,
        discs: Vec::new(),
        night: None,
        clear: 1.0,
        spread: 0.0,
        by_moon: false,
    }
}

/// A sky without a light of its own.
fn without_air() -> AirState {
    AirState {
        overhead: Vec3::ZERO,
        horizon: Vec3::ZERO,
        above_glow: Vec3::ZERO,
        glow: Vec3::ZERO,
        glow_strength: 0.0,
        halo: Vec3::ZERO,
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
/// horizon there is (1 - 0.342) ^ 4.5 = 0.152. Its red is 0.048, which is 62 on a screen, and with the green overhead there is 0.868
/// of green, which is 240.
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
        red.abs_diff(62) <= 2 && green.abs_diff(240) <= 1 && blue == 0,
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

/// Water that hides nothing, because its record says that it mirrors no light from above and is clear, still shows the sun that
/// its waves give back. What the sun adds hides nothing, so it is not lost where the water hides all of nothing.
pub fn the_sun_on_clear_water() {
    let mut look = still();
    look.opacity = 0.0;
    look.fog_above.amount = 0.0;
    look.mirrored = 0.0;
    look.mirrored_from_side = 1.0;
    look.sun = 5000.0;
    let mut lake = Lake::new().with(level(0.0, look));
    let up = 10.0_f32.to_radians();
    // The eye looks as steeply down as the sun stands above the horizon and ahead of it, so the flat water between them
    // lies as the mirror of the sun does: what is half way between the two ways points straight up.
    let ahead = Quat::from_rotation_x(-up);
    let middle = |lake: &mut Lake| at(&lake.picture(Vec3::Y * 2.0, ahead), SIDE / 2, SIDE / 2);
    let plain = middle(&mut lake);
    let to_sun = Vec3::new(0.0, up.sin(), -up.cos());
    let sun = DirectionalLight {
        illuminance: 100_000.0,
        ..DirectionalLight::default()
    };
    lake.0
        .world_mut()
        .spawn((sun, Transform::default().looking_to(-to_sun, Vec3::Y)));
    let bright = middle(&mut lake);
    assert!(
        (0..3).all(|colour| bright[colour] > plain[colour] + 100),
        "the sun: {bright:?} over {plain:?}"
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
        sky.air = without_air();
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
    under_the_sky_of_the_original();
}

/// With the sky of the original it is the same. As long as its moon is not seen, it has no path.
fn under_the_sky_of_the_original() {
    let down = 20.0_f32.to_radians();
    let to_light = Vec3::new(0.0, down.sin(), -down.cos());
    let middle_with = |by_moon: bool, seen: f32| {
        let mut look = mirror();
        look.sun = 5000.0;
        let mut lake = Lake::new().with(level(0.0, look));
        let disc = DiscState {
            picture: "".into(),
            direction: to_light,
            radius: 0.05,
            colour: Vec3::ONE,
            share: seen,
            adds: !by_moon,
            glare_of: None,
        };
        lake.place().dome = Some(DomeState {
            low: Vec3::ZERO,
            above: Vec3::ZERO,
            horizon: Vec3::ZERO,
            discs: vec![disc],
            by_moon,
            ..dome()
        });
        lake.place().light = Some(LightState {
            from: to_light,
            direct: Vec3::ZERO,
            around: Vec3::ZERO,
        });
        let light = DirectionalLight {
            illuminance: 100_000.0,
            ..DirectionalLight::default()
        };
        let towards = Transform::default().looking_to(-to_light, Vec3::Y);
        lake.0.world_mut().spawn((light, towards));
        let picture = lake.picture(Vec3::Y * 2.0, Quat::from_rotation_x(-down));
        at(&picture, SIDE / 2, SIDE / 2)[0]
    };
    let [sun, moon, none] =
        [(false, 1.0), (true, 1.0), (true, 0.0)].map(|(by_moon, seen)| middle_with(by_moon, seen));
    assert_eq!(sun, 255, "the sun");
    assert!((60..=188).contains(&moon), "the path is {moon} of 255");
    assert!(none < 8, "a moon that is not seen has a path of {none}");
}

/// A wave with the sun in it is 2.5 times white, however bright the sun is, so what is beside it gets darker. The row looks 11.9 degrees
/// farther down than where the sun is seen, so a slope of half of that would fit. With a sun of 100 there are exp(-tan(5.9)^2 *
/// 201) = 0.116 as many of those, and 0.29 of white is 147 on a screen.
pub fn a_sun_that_is_far_brighter_than_white() {
    let down = 20.0_f32.to_radians();
    let to_light = Vec3::new(0.0, down.sin(), -down.cos());
    let beside = |illuminance: f32| {
        let mut lake = Lake::new().with(level(0.0, mirror()));
        let light = DirectionalLight {
            illuminance,
            ..DirectionalLight::default()
        };
        let light = (light, Transform::default().looking_to(-to_light, Vec3::Y));
        lake.0.world_mut().spawn(light);
        let picture = lake.picture(Vec3::Y * 2.0, Quat::from_rotation_x(-down));
        assert_eq!(at(&picture, SIDE / 2, SIDE / 2)[0], 255);
        at(&picture, SIDE / 2, 96)[0]
    };
    for illuminance in [100_000.0, 1.0e7] {
        let seen = beside(illuminance);
        assert!(seen.abs_diff(147) <= 3, "{seen} with {illuminance} lux");
    }
}

/// The light around is 0.2 of the white of a screen here, and the sun adds 0.5 to that where a surface faces it. As numbers of a file
/// these are 0.481 and 0.850 (as light, by the power of 2.2), so the number of the sun alone is 0.369, which is a light of 0.112. The
/// water in the middle mirrors the sun straight, with slopes that make 0.477 of it times pi: 0.167, which is 114 on a screen. With
/// the light of the engine itself it is 0.749, which is 224.
pub fn the_sun_of_a_weather() {
    let down = 20.0_f32.to_radians();
    let to_light = Vec3::new(0.0, down.sin(), -down.cos());
    let white = Exposure::default().exposure();
    let middle_with = |is_of_weather: bool| {
        let mut look = mirror();
        look.sun = 2.5;
        look.deep = Vec3::ZERO;
        look.shallow = Vec3::ZERO;
        let mut lake = Lake::new().with(level(0.0, look));
        let mut sky = made_up_sky();
        sky.air = without_air();
        sky.sun.direction = to_light;
        sky.moon.direction = Vec3::NEG_Y;
        sky.moon.glow = Vec3::ZERO;
        sky.light.around = Vec3::splat(0.2 / white);
        sky.is_of_weather = is_of_weather;
        lake.place().light = None;
        let world = lake.0.world_mut();
        world.insert_resource(Sky(Some(sky.into())));
        let light = DirectionalLight {
            illuminance: 0.5 * PI / white,
            ..DirectionalLight::default()
        };
        world.spawn((light, Transform::default().looking_to(-to_light, Vec3::Y)));
        let picture = lake.picture(Vec3::Y * 2.0, Quat::from_rotation_x(-down));
        at(&picture, SIDE / 2, SIDE / 2)[0]
    };
    let [of_engine, of_weather] = [false, true].map(middle_with);
    assert!(of_engine.abs_diff(224) <= 3, "{of_engine}");
    assert!(of_weather.abs_diff(114) <= 3, "{of_weather}");
}

/// Where the picture of waves lies in the files of a mod.
const WAVES: &str = "textures/made/waves.dds";

/// A lake below the dome, with a file that has a height from 0 to 255 for each of 256 columns and rows. The folder has to stay.
fn with_a_file(height: impl Fn(u32, u32, u32) -> u32) -> (Lake, TempDir) {
    let folder = TempDir::new("water-waves");
    let picture = dds::masked_file(256, 256, 1, &dds::Layout::L8, height);
    let made = ModFolder::new(folder.path().join("made")).file(WAVES, &picture);
    let layers = Layers {
        folders: vec![("Made".to_owned(), made.write())],
        ..Layers::default()
    };
    let mut lake = Lake::new();
    let source = AssetSource::mount(&layers);
    lake.0.insert_resource(GameFiles(Arc::new(source)));
    lake.place().dome = Some(dome());
    (lake, folder)
}

/// Waits until the picture of the waves is there.
fn load(lake: &mut Lake) {
    lake.0.update();
    while lake.0.world().resource::<Loads<WavePicture>>().pending() > 0 {
        lake.0.update();
    }
}

/// A picture of waves repeats every four metres, and from high above that is every sixteenth pixel. The water there does not repeat,
/// or the light of the sun would stand on a lake in rows.
pub fn that_do_not_repeat_far_away() {
    // One hill that is steeper to one side.
    let up = |at: u32| if at < 64 { at * 2 } else { (255 - at) * 2 / 3 };
    let (mut lake, _folder) = with_a_file(|_, x, y| u32::midpoint(up(x), up(y)));
    let mut look = mirror();
    look.noise = Some(WAVES.into());
    look.waves[0] = WaveState {
        direction: Vec2::X,
        speed: 0.0,
        scale: 4.0,
        height: 1.5,
    };
    let lake_with = level(0.0, look);
    lake.place().waters.insert(id(1), lake_with);
    load(&mut lake);
    let mut differ = |metres_in_a_pixel: f32| {
        let angle = 0.05_f32;
        let half = metres_in_a_pixel * f32::from(u8::try_from(SIDE / 2).unwrap());
        let mut camera = lake.0.world_mut().resource_mut::<CameraState>();
        camera.field_of_view = angle;
        let from = Vec3::Y * half / (0.5 * angle).tan();
        let picture = lake.picture(from, Quat::from_rotation_x(-FRAC_PI_2));
        let step = 4.0 / metres_in_a_pixel;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is 16"
        )]
        let step = step as u32;
        let pixels = (0..SIDE).flat_map(|row| (step..SIDE).map(move |column| (column, row)));
        let pairs = pixels.map(|(column, row)| {
            let both = [column, column - step].map(|column| at(&picture, column, row));
            let [one, other] = both;
            one.iter()
                .zip(other)
                .any(|(one, other)| one.abs_diff(other) > 12)
        });
        let (count, all) = pairs.fold((0, 0), |(count, all), is| (count + u32::from(is), all + 1));
        println!("{count} of {all} pixels are other ones a picture farther");
        f64::from(count) / f64::from(all)
    };
    assert!(differ(0.25) > 0.3);
}

/// The picture rises evenly from its left to its right side, by one step of 255 from each of its 256 pixels to the next. The water
/// is lifted by 0.4 m to both sides and the picture is one metre wide, so its surface rises by 0.8 m for each metre. That turns the
/// light by twice 38.8 degrees, so straight from above one sees the sky 12.4 degrees over the horizon: a sine of 0.215, and
/// 0.336 of the horizon, whose red is 92 on a screen.
pub fn from_a_file() {
    let slope = WaveState {
        direction: Vec2::X,
        speed: 0.0,
        scale: 1.0,
        height: 0.4,
    };
    let (mut lake, _folder) = with_a_file(|_, x, _| x);
    // Each of the three layers does the same, with its own size.
    for (layer, size) in [(0, 1.0), (1, 2.0), (2, 4.0)] {
        let mut look = mirror();
        look.noise = Some(WAVES.into());
        look.waves[layer] = WaveState {
            scale: size * slope.scale,
            height: size * slope.height,
            ..slope
        };
        lake.place().waters.insert(id(1), level(0.0, look));
        load(&mut lake);
        let picture = lake.picture(Vec3::new(0.5, 1.0, 0.0), Quat::from_rotation_x(-FRAC_PI_2));
        let [red, ..] = at(&picture, SIDE / 2, SIDE / 2);
        assert!(red.abs_diff(92) <= 3, "layer {layer}: {red}");
    }
}
