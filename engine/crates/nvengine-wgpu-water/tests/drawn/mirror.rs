// SPDX-License-Identifier: GPL-3.0-only

//! The mirror image.

use bevy::app::App;
use bevy::asset::Assets;
use bevy::camera::Camera;
use bevy::diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore};
use bevy::light::DirectionalLight;
use bevy::math::{Quat, Rect, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::platform::time::Instant;
use bevy::render::RenderApp;
use bevy::render::renderer::RenderDevice;
use bevy::render::settings::WgpuFeatures;
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvengine_looks::{Cost, Costs};
use nvengine_render::place::{DomeState, WaterFog, WaterLook, WaterSurface, WaveState};
use nvengine_wgpu_seam::CameraNeeds;
use nvengine_wgpu_seam::alone::SIDE;

use crate::lake::{Lake, QUALITIES, QUALITY, at, id, level, still};

const REFLECTIONS: &str = "graphics.water-reflections";

const RED: [f32; 3] = [1.0, 0.0, 0.0];
const GREEN: [f32; 3] = [0.0, 1.0, 0.0];
const BLUE: [f32; 3] = [0.0, 0.0, 1.0];

/// How far down the eye looks.
const DOWN: f32 = 20.0;

/// Black water that mirrors all light, and hides all that is a hand below it.
fn mirror() -> WaterLook {
    WaterLook {
        shallow: Vec3::ZERO,
        deep: Vec3::ZERO,
        opacity: 1.0,
        mirrored: 1.0,
        fog_above: WaterFog {
            near: 0.0,
            far: 0.1,
            amount: 1.0,
        },
        ..still()
    }
}

fn down() -> Quat {
    Quat::from_rotation_x(-DOWN.to_radians())
}

/// How many cameras draw.
fn cameras(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut cameras = world.query::<&Camera>();
    let on = cameras.iter(world).filter(|camera| camera.is_active);
    on.count()
}

/// Which of the three colours a pixel has, as a part of the red, the green and the blue. A shader draws an edge over two pixels.
fn is(colour: [f32; 3]) -> impl Fn([u8; 3]) -> bool {
    move |pixel| {
        let both = pixel.iter().zip(colour);
        both.into_iter()
            .all(|(have, want)| if want > 0.0 { *have > 180 } else { *have < 120 })
    }
}

/// The first and the last pixel of a line that has a colour.
fn ends(line: impl Iterator<Item = [u8; 3]>, colour: [f32; 3]) -> Option<(u32, u32)> {
    let is = is(colour);
    let mut places = (0..).zip(line).filter(|(_, pixel)| is(*pixel));
    let first = places.next()?.0;
    Some((first, places.last().map_or(first, |last| last.0)))
}

/// In which row an eye 2 metres over the water sees a place 8 metres ahead that is so high, when it looks [`DOWN`]. The picture is
/// 45 degrees high.
fn row(height: f32) -> f32 {
    let angle = ((height - 2.0) / 8.0).atan() + DOWN.to_radians();
    64.0 - 64.0 * angle.tan() / 22.5_f32.to_radians().tan()
}

/// 8 m ahead stands a post, red up to 2 m and blue in the metre above that. Its image hangs down from the water: the red one from
/// 0 to -2 m, where an eye 2 m high that looks 20 degrees down sees it in the rows 47.9 to 81.8, and the blue one below that, down
/// to -3 m in row 96.9. So the image stands on its head.
///
/// Beside it a green post stands in the water and does not come out of it. In a mirror that is not cut off at the surface it would
/// be seen over the image of the shore behind it.
pub fn of_a_post() {
    let mut lake = Lake::new().with(level(0.0, mirror()));
    lake.post(0.5, 0.0, 2.0, RED);
    lake.post(0.5, 2.0, 3.0, BLUE);
    lake.post(-1.5, -2.9, -0.5, GREEN);
    let eye = Vec3::Y * 2.0;
    let column = |picture: &[[u8; 4]], from: u32| {
        let rows: Vec<_> = (from..SIDE).map(|row| at(picture, 68, row)).collect();
        rows.into_iter()
    };
    // The post itself ends in this row, and below that there is nothing but water.
    let shore = 48;
    let without = lake.picture(eye, down());
    assert_eq!(cameras(&mut lake.0), 1, "nothing is drawn twice");
    assert!(
        column(&without, shore + 1).all(|pixel| pixel == [0; 3]),
        "only the sky, which is black"
    );

    lake.set(REFLECTIONS, "land-and-buildings");
    lake.set(QUALITY, "medium");
    let with = lake.picture(eye, down());
    assert_eq!(cameras(&mut lake.0), 2);
    let near = |place: u32, expected: f32| {
        let place = f32::from(u16::try_from(place).unwrap());
        (place - expected).abs() <= 1.5
    };
    let (top, end) = ends(column(&with, shore), RED).unwrap();
    assert!(
        near(shore + top, row(0.0)) && near(shore + end + 1, row(-2.0)),
        "red {top} {end}"
    );
    let (top, end) = ends(column(&with, shore), BLUE).unwrap();
    assert!(
        near(shore + top, row(-2.0)) && near(shore + end + 1, row(-3.0)),
        "blue {top} {end}"
    );
    // One metre below the water the post is 1 m wide and 0.5 m to the right of the middle, seen from 8.6 m ahead of the eye.
    let line = (0..SIDE).map(|column| at(&with, column, 65));
    let ahead = (8.0_f32).hypot(3.0) * ((3.0_f32 / 8.0).atan() - DOWN.to_radians()).cos();
    let metre = 64.0 / 22.5_f32.to_radians().tan() / ahead;
    let (left, right) = ends(line, RED).unwrap();
    assert!(
        near(left, 64.0) && near(right + 1, 64.0 + metre),
        "{left} {right} {metre}"
    );
    let green = (0..SIDE * SIDE).filter(|pixel| with[*pixel as usize][1] > 60);
    assert_eq!(green.count(), 0, "what is in the water is not mirrored");
    // Over the water nothing has changed.
    let over = |picture: &[[u8; 4]]| picture[..(SIDE * (shore - 1)) as usize].to_vec();
    assert!(over(&with) == over(&without), "what stands over the water");

    // The camera goes away as soon as it is of no use: from in the water, without water, and by the setting.
    lake.picture(Vec3::Y * -1.0, down());
    assert_eq!(cameras(&mut lake.0), 1, "from in the water");
    lake.picture(eye, Quat::from_rotation_x(1.2));
    assert_eq!(cameras(&mut lake.0), 1, "no water is seen");
    lake.picture(eye, down());
    assert_eq!(cameras(&mut lake.0), 2, "again");
    lake.set(REFLECTIONS, "sky-only");
    lake.set(QUALITY, "low");
    assert!(lake.picture(eye, down()) == without, "as it was before");
    assert_eq!(cameras(&mut lake.0), 1, "by the setting");
    lake.set(REFLECTIONS, "land-and-buildings");
    lake.picture(eye, down());
    lake.place().waters.clear();
    lake.picture(eye, down());
    assert_eq!(cameras(&mut lake.0), 1, "without water");
    let world = lake.0.world_mut();
    let all = world.query::<&Camera>().iter(world).count();
    assert_eq!(all, 2, "it is always the same one that rests");
}

/// A red wall stands behind two lakes under a green sky. The large one mirrors the wall, and the small one, which is higher, has
/// the sky in its place.
pub fn of_the_largest_water() {
    let mut lake = Lake::new().with(level(0.0, mirror()));
    let mut small = level(0.3, mirror());
    small.surface = WaterSurface::Level {
        height: 0.3,
        area: Rect::new(0.5, -6.0, 3.0, -4.0),
    };
    lake.place().waters.insert(id(2), small);
    lake.place().dome = Some(DomeState {
        model: "".into(),
        above: Vec3::Y,
        low: Vec3::Y,
        horizon: Vec3::Y,
        discs: Vec::new(),
        night: None,
        clear: 1.0,
        spread: 0.0,
        by_moon: false,
    });
    lake.wall(20.0, RED);
    lake.set(REFLECTIONS, "land-and-buildings");
    let picture = lake.picture(Vec3::Y * 2.0, down());
    // The small lake is 5 m ahead and 1.7 m below the eye, so 18.8 degrees down, and that is near the middle.
    let (large, small) = (at(&picture, 40, 64), at(&picture, 88, 64));
    assert_eq!((large, small), ([255, 0, 0], [0, 255, 0]));
}

/// People are seen in the water only when they are wanted there.
pub fn of_people() {
    let mut lake = Lake::new().with(level(0.0, mirror()));
    lake.person(0.5, 0.0, 2.0, RED);
    let red = |lake: &mut Lake, word: &str| {
        lake.set(REFLECTIONS, word);
        let picture = lake.picture(Vec3::Y * 2.0, down());
        let is = is(RED);
        let count =
            |rows: std::ops::Range<u32>| rows.filter(|row| is(at(&picture, 68, *row))).count();
        (count(0..46), count(50..80))
    };
    let (person, image) = red(&mut lake, "land-and-buildings");
    assert!(person > 30 && image == 0, "{person} {image}");
    let (person, image) = red(&mut lake, "everything");
    assert!(person > 30 && image > 28, "{person} {image}");
}

/// A white wall stands behind the lake, and the sun throws the shadow of a red post on it. The post stands so far to the left that
/// the shadow is ahead, and in the mirror image too.
pub fn of_a_shadow() {
    let mut lake = Lake::new().with(level(0.0, mirror()));
    lake.set(REFLECTIONS, "land-and-buildings");
    let sun = DirectionalLight {
        illuminance: 10_000.0,
        shadow_maps_enabled: true,
        ..DirectionalLight::default()
    };
    let sun = (
        sun,
        Transform::default().looking_to(Vec3::new(1.0, -0.1, -1.0), Vec3::Y),
    );
    let world = lake.0.world_mut();
    world.spawn(sun);
    let wall = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::new(60.0, 20.0, 0.1));
    let white = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial::default());
    let place = Transform::from_xyz(0.0, 0.0, -9.0);
    world.spawn((Mesh3d(wall), MeshMaterial3d(white), place));
    let post = Transform::from_xyz(-3.0, 0.0, -6.0);
    lake.block(Vec3::new(0.5, 20.0, 0.5), post, RED);
    let mut dark = |quality: &str| {
        lake.set(QUALITY, quality);
        let picture = lake.picture(Vec3::Y * 2.0, down());
        // The wall comes out of the water 12.5 degrees down, which is row 43.
        let count = |rows: std::ops::Range<u32>| {
            let row = |row: u32| at(&picture, 64, row)[1] < 80;
            rows.filter(|number| row(*number)).count()
        };
        (count(10..40), count(50..120))
    };
    for quality in QUALITIES {
        let (shadow, image) = dark(quality);
        assert_eq!(shadow, 30, "{quality}: the shadow itself");
        assert_eq!(image, 70, "{quality}");
    }
}

/// Waves turn the light and the image with it, and more so where they are steeper.
pub fn in_waves() {
    let mut lake = Lake::new();
    lake.post(0.5, 0.0, 3.0, RED);
    lake.set(REFLECTIONS, "land-and-buildings");
    let mut picture = |height: f32| {
        let wave = WaveState {
            direction: Vec2::Y,
            speed: 0.0,
            scale: 8.0,
            height,
        };
        let look = WaterLook {
            waves: [wave; 3],
            ..mirror()
        };
        lake.place().waters.insert(id(1), level(0.0, look));
        lake.picture(Vec3::Y * 2.0, down())
    };
    let still = picture(0.0);
    let mut bent = |height: f32| {
        let waves = picture(height);
        let both = still.iter().zip(&waves);
        both.filter(|(a, b)| a[0].abs_diff(b[0]) > 60).count()
    };
    let (little, much) = (bent(0.01), bent(0.08));
    assert!(little > 20 && much > 2 * little, "{little} {much}");
}

/// A row of posts stands across the picture, each as wide as the gap to the next one. Steep waves bring many of them into one pixel,
/// so it shows a mix of the red posts and the black between them, which is nearly the same in the next pixel.
pub fn of_a_fence_in_steep_waves() {
    let mut lake = Lake::new();
    for post in -60_i16..=60 {
        let right = f32::from(post) * 0.3;
        lake.block(
            Vec3::new(0.15, 6.0, 0.01),
            Transform::from_xyz(right, 3.0, -8.0),
            RED,
        );
    }
    lake.set(REFLECTIONS, "land-and-buildings");
    lake.set(QUALITY, "high");
    let wave = |direction| WaveState {
        direction,
        speed: 0.0,
        scale: 1.5,
        height: 0.05,
    };
    let look = WaterLook {
        waves: [Vec2::Y, Vec2::X, Vec2::NEG_X].map(wave),
        ..mirror()
    };
    lake.place().waters.insert(id(1), level(0.0, look));
    let picture = lake.picture(Vec3::Y * 2.0, down());
    let (mut steps, mut count) = (0, 0);
    for row in 60..100 {
        for column in 10..118 {
            let [one, next] = [column, column + 1].map(|column| at(&picture, column, row)[0]);
            steps += u32::from(one.abs_diff(next));
            count += 1;
        }
    }
    // It is 25 of 255, and 43 when a pixel looks into the image only as often as in still water.
    let step = steps / count;
    assert!(step < 33, "from pixel to pixel it changes by {step}");
}

/// A small light stands on the other shore, and steep waves show it over much of the water. The flames of a fire add up to hundreds
/// of times white. That counts no more than ten times white, or there would be a white field in the water.
pub fn of_a_fire_in_steep_waves() {
    let picture = |whites: f32| {
        let steep = WaveState {
            direction: Vec2::Y,
            speed: 0.0,
            scale: 1.5,
            height: 0.05,
        };
        let look = WaterLook {
            waves: [steep; 3],
            ..mirror()
        };
        let mut lake = Lake::new().with(level(0.0, look));
        let mut needs = lake.0.world_mut().resource_mut::<CameraNeeds>();
        needs.brighter_than_white = true;
        lake.set(REFLECTIONS, "everything");
        lake.set(QUALITY, "ultra");
        let at = Transform::from_xyz(0.0, 1.0, -8.0);
        lake.block(Vec3::new(0.2, 0.2, 0.01), at, [whites; 3]);
        let picture = lake.picture(Vec3::Y * 2.0, down());
        // The light itself is seen over the water.
        let water = picture.into_iter().skip((48 * SIDE) as usize);
        water.map(|[red, ..]| u32::from(red)).collect::<Vec<_>>()
    };
    let [one, ten, thousand] = [1.0, 10.0, 1000.0].map(picture);
    assert_eq!(ten, thousand);
    let [one, ten] = [one, ten].map(|water| water.iter().sum::<u32>());
    println!("the light in the water: {one} and {ten}");
    assert!(one > 0 && ten > one, "{one} {ten}");
}

/// The sun is as high as the eye looks down, so the water is white in the middle of the picture. A hill that is far behind the lake
/// takes that away when it is higher than the sun, and is seen there itself. It throws no shadow here, as nothing does so far away.
/// Without a mirror image the water knows of no hill.
pub fn of_a_hill_before_the_sun() {
    let mut lake = Lake::new();
    lake.place().waters.insert(
        id(1),
        level(
            0.0,
            WaterLook {
                sun: 5000.0,
                ..mirror()
            },
        ),
    );
    let sun = DirectionalLight {
        illuminance: 100_000.0,
        ..DirectionalLight::default()
    };
    let to_sun = down() * Vec3::NEG_Z * Vec3::new(1.0, -1.0, 1.0);
    let sun = (sun, Transform::default().looking_to(-to_sun, Vec3::Y));
    lake.0.world_mut().spawn(sun);
    lake.set(QUALITY, "high");
    let middle = |lake: &mut Lake| {
        let picture = lake.picture(Vec3::Y * 2.0, down());
        at(&picture, SIDE / 2, SIDE / 2)
    };
    // From the lake the sun stands over a place that is 150 m away and 55 m high.
    let hill = |lake: &mut Lake, height: f32, colour| {
        let at = Transform::from_xyz(0.0, height / 2.0, -150.0);
        lake.block(Vec3::new(60.0, height, 1.0), at, colour);
    };
    lake.set(REFLECTIONS, "land-and-buildings");
    hill(&mut lake, 30.0, BLUE);
    assert_eq!(middle(&mut lake), [255; 3], "the hill is lower");
    hill(&mut lake, 90.0, GREEN);
    let seen = middle(&mut lake);
    assert!(is(GREEN)(seen), "the hill is higher: {seen:?}");
    lake.set(REFLECTIONS, "sky-only");
    assert_eq!(middle(&mut lake), [255; 3], "nothing is mirrored");
}

/// The newest time of the graphics card for the mirror image.
fn newest(lake: &Lake) -> Option<Instant> {
    let times = lake.0.world().resource::<DiagnosticsStore>();
    let path = DiagnosticPath::from_components(["render", "water_mirror", "elapsed_gpu"]);
    let time = times.get(&path).and_then(Diagnostic::measurement);
    time.map(|time| time.time)
}

/// Water behind a wall costs nothing. As soon as it is seen again it has its image.
pub fn behind_a_wall() {
    let mut lake = Lake::measured().with(level(0.0, mirror()));
    lake.set(REFLECTIONS, "everything");
    lake.set(QUALITY, "ultra");
    lake.post(0.5, 0.0, 2.0, RED);
    // The lowest place in the picture is 2.2 m ahead.
    lake.wall(1.5, BLUE);
    let device = lake.0.sub_app(RenderApp).world().resource::<RenderDevice>();
    let has_a_clock = device
        .features()
        .contains(WgpuFeatures::TIMESTAMP_QUERY | WgpuFeatures::TIMESTAMP_QUERY_INSIDE_ENCODERS)
        && !cfg!(target_os = "macos");
    // Seen once from beside the wall, so that the card has written a time down where it has a clock: without one
    // the comparison below would hold two missing times and say nothing.
    let beside = |lake: &mut Lake| {
        let from = Vec3::new(0.0, 2.0, -2.0);
        (0..10).fold(Vec::new(), |_, _| lake.picture(from, down()))
    };
    beside(&mut lake);
    // The card says some frames later what it has seen, so the time of the last visible frame can still
    // arrive in the first frames behind the wall: the time is read between two hidden phases, as `timed`
    // does, and only what comes after is compared.
    let after_some_frames = |lake: &mut Lake, from: f32| {
        let from = Vec3::new(0.0, 2.0, from);
        (0..10).fold(Vec::new(), |_, _| lake.picture(from, down()))
    };
    let picture = after_some_frames(&mut lake, 0.0);
    assert!(picture.iter().all(|pixel| pixel[..3] == [0, 0, 255]));
    assert_eq!(cameras(&mut lake.0), 1, "behind the wall");
    let last = newest(&lake);
    if has_a_clock {
        assert!(
            last.is_some(),
            "the mirror image has no time, although the card has a clock"
        );
    }
    after_some_frames(&mut lake, 0.0);
    assert_eq!(newest(&lake), last, "it takes no time");

    let picture = after_some_frames(&mut lake, -2.0);
    assert_eq!(cameras(&mut lake.0), 2, "before the wall");
    let red = picture.iter().filter(|[r, g, b, _]| is(RED)([*r, *g, *b]));
    assert!(red.count() > 500, "the post and its image");
}

/// Somebody looks away for a while and turns around in a few frames. Each of them has the image as if they had looked there for long.
pub fn after_a_quick_turn() {
    let mut lake = Lake::new().with(level(0.0, mirror()));
    lake.set(REFLECTIONS, "everything");
    lake.set(QUALITY, "ultra");
    for (number, colour) in [(-2.0, GREEN), (0.0, RED), (2.0, BLUE)] {
        lake.post(3.0 * number, 0.0, 2.0, colour);
    }
    let from = Vec3::Y * 2.0;
    let turned = |degrees: f32| Quat::from_rotation_y(degrees.to_radians()) * down();
    let ways = [60.0, 40.0, 20.0, 0.0, -20.0];
    let wanted = ways.map(|way| (0..10).fold(Vec::new(), |_, _| lake.picture(from, turned(way))));
    for _ in 0..10 {
        lake.picture(from, Quat::from_rotation_x(1.2));
    }
    assert_eq!(cameras(&mut lake.0), 1, "no water is seen");
    for (way, wanted) in ways.into_iter().zip(wanted) {
        let picture = lake.picture(from, turned(way));
        let posts = [RED, GREEN, BLUE].map(is);
        let posts = picture.iter().filter(|[r, g, b, _]| {
            let mut posts = posts.iter();
            posts.any(|post| post([*r, *g, *b]))
        });
        println!("{} pixels of posts at {way} degrees", posts.count());
        assert!(picture == wanted, "turned by {way} degrees");
    }
}

/// The mirror image has its time beside its setting, and takes none when the setting is off or no water is there.
pub fn timed() {
    let mut lake = Lake::measured().with(level(0.0, mirror()));
    lake.post(0.5, 0.0, 2.0, RED);
    let device = lake.0.sub_app(RenderApp).world().resource::<RenderDevice>();
    let has_a_clock = device
        .features()
        .contains(WgpuFeatures::TIMESTAMP_QUERY | WgpuFeatures::TIMESTAMP_QUERY_INSIDE_ENCODERS)
        && !cfg!(target_os = "macos");
    let cost = |lake: &Lake| lake.0.world().resource::<Costs>().beside(REFLECTIONS);
    // The times come some frames later.
    let some_frames = |lake: &mut Lake| {
        for _ in 0..10 {
            lake.picture(Vec3::Y * 2.0, down());
        }
    };
    some_frames(&mut lake);
    assert_eq!((cost(&lake), newest(&lake)), (None, None), "it is off");

    lake.set(REFLECTIONS, "everything");
    some_frames(&mut lake);
    let measured = cost(&lake).expect("it is on");
    println!("the mirror image: {measured}");
    assert_eq!(matches!(measured, Cost::Measured(_)), has_a_clock);
    assert_eq!(newest(&lake).is_some(), has_a_clock);

    let no_time_after = |lake: &mut Lake, why: &str| {
        some_frames(lake);
        let last = newest(lake);
        some_frames(lake);
        assert_eq!(newest(lake), last, "{why}");
    };
    lake.place().waters.remove(&id(1));
    no_time_after(&mut lake, "no water is there");
    let mut lake = lake.with(level(0.0, mirror()));
    some_frames(&mut lake);
    lake.set(REFLECTIONS, "sky-only");
    no_time_after(&mut lake, "it is off");
    assert_eq!(cost(&lake), None);
}
