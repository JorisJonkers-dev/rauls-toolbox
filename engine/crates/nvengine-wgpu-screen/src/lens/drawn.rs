// SPDX-License-Identifier: GPL-3.0-only

//! What the lens makes of pictures of which every number is known: a box that swings, strips of one colour for the
//! grain, and cards for the rest.
//!
//! Joins this crate with the passes of Bevy and a graphics driver. What a shader does is nowhere else.
//!
//! Pictures are written as PNG files only when the environment variable `NVENGINE_LENS_PNG` asks for it, and never
//! otherwise, so that a run of the test leaves the source as it found it.

use std::f32::consts::FRAC_PI_2;
use std::time::{Duration, Instant};

use bevy::app::{App, Update};
use bevy::asset::{Assets, RenderAssetUsages};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::system::{Local, Query};
use bevy::mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::RenderApp;
use bevy::render::render_resource::{CachedPipelineState, PipelineCache, PipelineDescriptor};
use bevy::time::TimeUpdateStrategy;
use bevy::transform::components::Transform;
use nvengine_looks::LooksPlugins;
use nvengine_render::CameraState;
use nvengine_settings::SettingValue;
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_screen::lens::{
    CHROMATIC_ABERRATION, FILM_GRAIN, LENS_FLARES, MOTION_BLUR, VIGNETTE,
};
use nvengine_wgpu_seam::alone::{SIDE, app, picture};

/// The environment variable that asks for the pictures to be written as PNG files.
const PNG: &str = "NVENGINE_LENS_PNG";

/// A flat card that fills the view at a known distance, with one colour.
#[derive(Debug, Clone, Copy)]
struct Card {
    /// How far away it is, in metres.
    distance: f32,
    /// Its colour, where 1 is the white of a screen.
    colour: [f32; 3],
    /// How much of the view it fills, where 1 fills it exactly.
    size: f32,
    /// Where its middle is, in metres, from the middle of the view.
    at: [f32; 3],
}

/// A box that swings from side to side, so that the blur of motion has a way to smear along.
#[derive(Component)]
// state: presentation
struct Swinging;

/// An app with the looks and this crate, and a camera that looks along -Z.
fn shown() -> App {
    let mut app = app();
    app.add_plugins((LooksPlugins, ScreenPlugins));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        250,
    )));
    app.insert_resource(CameraState {
        field_of_view: FRAC_PI_2,
        ..CameraState::default()
    });
    app.add_systems(Update, swing);
    app.finish();
    app.cleanup();
    app
}

/// Moves every swinging box to the other side, from frame to frame.
fn swing(mut boxes: Query<'_, '_, &mut Transform, With<Swinging>>, mut frame: Local<'_, u32>) {
    *frame = frame.wrapping_add(1);
    let x = if (*frame).is_multiple_of(2) {
        0.5
    } else {
        -0.5
    };
    for mut transform in &mut boxes {
        transform.translation.x = x;
    }
}

/// Waits for the shaders of a frame, with an end: after so much time it names what is still
/// missing and stops, instead of waiting for ever. A fast card draws many frames while the
/// shaders are built on other threads, so the end is a time and not a number of frames.
fn wait(app: &mut App, what: &str) {
    const LIMIT: Duration = Duration::from_secs(60);
    let start = Instant::now();
    let mut settled: Option<usize> = None;
    loop {
        app.update();
        let world = app.sub_app_mut(RenderApp).world_mut();
        let mut cache = world.resource_mut::<PipelineCache>();
        cache.process_queue();
        let waiting: Vec<_> = cache.waiting_pipelines().collect();
        let count = cache.pipelines().count();
        if waiting.is_empty() && settled == Some(count) {
            return;
        }
        settled = waiting.is_empty().then_some(count);
        if start.elapsed() >= LIMIT {
            break;
        }
        if !waiting.is_empty() {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    let world = app.sub_app_mut(RenderApp).world_mut();
    let cache = world.resource::<PipelineCache>();
    let waiting: Vec<_> = cache.waiting_pipelines().collect();
    eprintln!(
        "{what}: {} of {} pipelines never came:",
        waiting.len(),
        cache.pipelines().count()
    );
    for (i, pipeline) in cache.pipelines().enumerate() {
        let label = match &pipeline.descriptor {
            PipelineDescriptor::RenderPipelineDescriptor(d) => format!("{:?}", d.label),
            PipelineDescriptor::ComputePipelineDescriptor(d) => format!("{:?}", d.label),
            PipelineDescriptor::MeshPipelineDescriptor(d) => format!("{:?}", d.label),
        };
        let state = match &pipeline.state {
            CachedPipelineState::Queued => String::from("Queued"),
            CachedPipelineState::Creating(_) => String::from("Creating"),
            CachedPipelineState::Ok(_) => String::from("Ok"),
            CachedPipelineState::Err(e) => format!("Err({e})"),
        };
        eprintln!("  [{i}] {label} {state}");
    }
    panic!(
        "{what}: the shaders did not come within {} seconds",
        LIMIT.as_secs()
    );
}

/// A picture, after the shaders have come. The wait has an end that names what was missing.
fn shot(app: &mut App, what: &str) -> Vec<[u8; 4]> {
    wait(app, what);
    picture(app)
}

/// Puts a flat rectangle into the world at this distance, with these half widths in metres and this colour.
fn rectangle(
    app: &mut App,
    distance: f32,
    colour: [f32; 3],
    half: [f32; 2],
    at: [f32; 3],
) -> Entity {
    let corners = vec![
        [-half[0], -half[1], -distance],
        [half[0], -half[1], -distance],
        [half[0], half[1], -distance],
        [-half[0], half[1], -distance],
    ];
    let colours: Vec<[f32; 4]> = (0..4)
        .map(|_| [colour[0], colour[1], colour[2], 1.0])
        .collect();
    let up = vec![[0.0, 0.0, 1.0]; 4];
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    let world = app.world_mut();
    let mesh = Mesh3d(world.resource_mut::<Assets<Mesh>>().add(mesh));
    let paint = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            unlit: true,
            ..StandardMaterial::default()
        });
    world
        .spawn((
            mesh,
            MeshMaterial3d(paint),
            Transform::from_xyz(at[0], at[1], at[2]),
        ))
        .id()
}

/// Puts a card into the world at this distance and place, filling this much of the view.
fn card(app: &mut App, card: Card) -> Entity {
    let half = card.distance * (FRAC_PI_2 / 2.0).tan() * card.size;
    rectangle(app, card.distance, card.colour, [half, half], card.at)
}

/// Sets a value as the player does.
fn set(app: &mut App, name: &str, value: SettingValue) {
    let mut settings = app
        .world_mut()
        .resource_mut::<nvengine_settings::Settings>();
    settings.set(name, value).unwrap();
}

fn word(word: &str) -> SettingValue {
    SettingValue::Text(word.to_owned())
}

/// The pixel of a picture at a place.
fn at(x: u32, y: u32) -> usize {
    (y * SIDE + x) as usize
}

/// How many pixels of two pictures are not the same to the last bit.
fn differ(one: &[[u8; 4]], other: &[[u8; 4]]) -> usize {
    one.iter()
        .zip(other)
        .filter(|(one, other)| one != other)
        .count()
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

/// Writes a chunk of a PNG file: its length, its name, its data and the check of the name and the data.
fn chunk(file: &mut std::fs::File, name: &[u8], data: &[u8]) {
    use std::io::Write;
    let len = u32::try_from(data.len()).expect("a chunk is at most 4 GiB");
    file.write_all(&len.to_be_bytes()).unwrap();
    file.write_all(name).unwrap();
    file.write_all(data).unwrap();
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in name.iter().chain(data) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    file.write_all(&(!crc).to_be_bytes()).unwrap();
}

/// Saves a picture as a PNG file without compression, but only when the environment asks for it.
fn save_png(name: &str, pixels: &[[u8; 4]]) {
    use std::io::Write;
    if std::env::var_os(PNG).is_none() {
        return;
    }
    let mut file = std::fs::File::create(name).expect("the file can be created");
    file.write_all(&[137, 80, 78, 71, 13, 10, 26, 10]).unwrap();
    let mut header = Vec::new();
    header.extend_from_slice(&SIDE.to_be_bytes());
    header.extend_from_slice(&SIDE.to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut file, b"IHDR", &header);
    let mut raw = Vec::new();
    for y in 0..SIDE {
        raw.push(0);
        for x in 0..SIDE {
            raw.extend_from_slice(&pixels[at(x, y)]);
        }
    }
    let mut zlib = vec![0x78, 0x01];
    let mut start = 0;
    while start < raw.len() {
        let len = (raw.len() - start).min(65_535);
        let last = start + len >= raw.len();
        let len = u16::try_from(len).expect("a block is at most 65535 bytes");
        zlib.push(u8::from(last));
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(&raw[start..start + usize::from(len)]);
        start += usize::from(len);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());
    chunk(&mut file, b"IDAT", &zlib);
    chunk(&mut file, b"IEND", &[]);
}

/// The test of this folder. It is one app with one step after the other, because each app compiles its shaders anew.
/// Before each step the cards of the last one are taken out, so that every step sees only its own.
pub fn drawn() {
    let mut app = shown();
    for (name, step) in [
        (
            "nothing stays when all is off",
            nothing_stays as fn(&mut App),
        ),
        ("the grain of frame n against n+1 and n+2", grain),
        ("the corners are darker", corners),
        ("the fringes on a grey edge", fringes),
        ("a bright spot throws flares", flares),
        ("the smear along the way and not across it", motion),
    ] {
        println!("{name}");
        // Take out what the last step put into the world, so that this one starts empty.
        {
            let world = app.world_mut();
            let cards: Vec<_> = world
                .query_filtered::<Entity, With<Mesh3d>>()
                .iter(world)
                .collect();
            for card in cards {
                world.despawn(card);
            }
        }
        step(&mut app);
    }
}

/// With every strength at 0 the picture is the same to the last bit as before.
fn nothing_stays(app: &mut App) {
    card(
        app,
        Card {
            distance: 5.0,
            colour: [0.5, 0.25, 0.75],
            size: 1.0,
            at: [0.0, 0.0, 0.0],
        },
    );
    let before = shot(app, "the picture with everything off");
    save_png("zz-lens-off.png", &before);
    // Every setting on, and then off again.
    set(app, MOTION_BLUR.name(), word("enhanced"));
    set(app, FILM_GRAIN.name(), SettingValue::Integer(50));
    set(app, CHROMATIC_ABERRATION.name(), SettingValue::Integer(50));
    set(app, VIGNETTE.name(), SettingValue::Integer(50));
    set(app, LENS_FLARES.name(), SettingValue::Integer(50));
    let on = shot(app, "the picture with everything on");
    assert!(
        differ(&on, &before) > 0,
        "nothing changed with everything on"
    );
    // All off again: the same picture to the last bit.
    set(app, MOTION_BLUR.name(), word("off"));
    set(app, FILM_GRAIN.name(), SettingValue::Integer(0));
    set(app, CHROMATIC_ABERRATION.name(), SettingValue::Integer(0));
    set(app, VIGNETTE.name(), SettingValue::Integer(0));
    set(app, LENS_FLARES.name(), SettingValue::Integer(0));
    let after = shot(app, "the picture with everything off again");
    assert_eq!(differ(&after, &before), 0, "something stayed");
}

/// The grain is another one in every frame over 64 frames, black stays black, and the mean of a
/// dark, a middle and a light grey stays the same.
fn grain(app: &mut App) {
    // Four strips at 5 m: black, dark grey, middle grey, light grey.
    for (i, colour) in [[0.0; 3], [0.05; 3], [0.5; 3], [0.9; 3]].iter().enumerate() {
        #[allow(clippy::cast_precision_loss, reason = "it is at most 3")]
        let x = -3.75 + i as f32 * 2.5;
        card(
            app,
            Card {
                distance: 5.0,
                colour: *colour,
                size: 0.25,
                at: [x, 0.0, 0.0],
            },
        );
    }
    let before = shot(app, "the strips without grain");
    set(app, FILM_GRAIN.name(), SettingValue::Integer(100));
    // 64 frames: the grain of each must be another one.
    let mut seen = std::collections::HashSet::new();
    let mut frames = Vec::new();
    for _ in 0..64 {
        let frame = shot(app, "a frame with grain");
        seen.insert(frame.clone());
        frames.push(frame);
    }
    assert_eq!(seen.len(), 64, "the grain repeats within 64 frames");
    // Frames 0, 1, 2 differ from each other.
    assert!(differ(&frames[0], &frames[1]) > 0, "frame 0 = frame 1");
    assert!(differ(&frames[1], &frames[2]) > 0, "frame 1 = frame 2");
    assert!(differ(&frames[0], &frames[2]) > 0, "frame 0 = frame 2");
    // Black stays black: the first strip (x < 32) is bit-identical in every frame.
    for frame in &frames {
        for y in 0..SIDE {
            for x in 0..32 {
                assert_eq!(frame[at(x, y)], before[at(x, y)], "black lifted at {x} {y}");
            }
        }
    }
    // The mean of each strip is preserved (within 0.01 in linear light).
    for (strip, xs) in [(0, 0..32), (1, 32..64), (2, 64..96), (3, 96..128)] {
        #[allow(clippy::cast_precision_loss, reason = "the count is at most 64 * 32")]
        let mean_of = |picture: &[[u8; 4]]| {
            let mut sum = 0.0;
            let mut count = 0;
            for y in 32..96 {
                for x in xs.clone() {
                    sum += light(picture[at(x, y)][1]);
                    count += 1;
                }
            }
            sum / count as f32
        };
        let before_mean = mean_of(&before);
        for frame in &frames {
            let after_mean = mean_of(frame);
            assert!(
                (after_mean - before_mean).abs() < 0.01,
                "strip {strip}: mean {before_mean} -> {after_mean}"
            );
        }
    }
    save_png("zz-lens-grain.png", &frames[0]);
    set(app, FILM_GRAIN.name(), SettingValue::Integer(0));
}

/// The corners are darker with the vignette, and the middle stays.
fn corners(app: &mut App) {
    card(
        app,
        Card {
            distance: 5.0,
            colour: [0.8; 3],
            size: 1.0,
            at: [0.0, 0.0, 0.0],
        },
    );
    let before = shot(app, "the picture without vignette");
    set(app, VIGNETTE.name(), SettingValue::Integer(100));
    let after = shot(app, "the picture with vignette");
    save_png("zz-lens-corners.png", &after);
    let middle = SIDE / 2;
    // The middle stays as it is.
    assert!(
        (light(after[at(middle, middle)][1]) - light(before[at(middle, middle)][1])).abs() < 0.02,
        "the middle changed"
    );
    // The corner is darker.
    assert!(
        light(after[at(2, 2)][1]) < light(before[at(2, 2)][1]) - 0.1,
        "the corner is not darker"
    );
    set(app, VIGNETTE.name(), SettingValue::Integer(0));
}

/// The fringes colour a grey edge: before, every pixel is grey; after, red and blue differ at the edge.
fn fringes(app: &mut App) {
    // Two grey cards side by side: a light one and a dark one, with an edge between them at pixel 96.
    card(
        app,
        Card {
            distance: 5.0,
            colour: [0.8; 3],
            size: 0.75,
            at: [-1.25, 0.0, 0.0],
        },
    );
    card(
        app,
        Card {
            distance: 5.0,
            colour: [0.2; 3],
            size: 0.25,
            at: [3.75, 0.0, 0.0],
        },
    );
    let before = shot(app, "grey cards without fringes");
    // Before: every pixel of the middle row is grey (r == g == b).
    for x in 0..SIDE {
        let [r, g, b, _] = before[at(x, 64)];
        assert_eq!(r, g, "not grey before at {x}");
        assert_eq!(g, b, "not grey before at {x}");
    }
    set(app, CHROMATIC_ABERRATION.name(), SettingValue::Integer(100));
    let after = shot(app, "grey cards with fringes");
    save_png("zz-lens-fringes.png", &after);
    // After: somewhere near the edge (pixels 88..104) red and blue differ.
    let mut found = false;
    for x in 88..104 {
        let [r, _, b, _] = after[at(x, 64)];
        if r.abs_diff(b) > 20 {
            found = true;
            break;
        }
    }
    assert!(found, "no coloured fringe at the grey edge");
    set(app, CHROMATIC_ABERRATION.name(), SettingValue::Integer(0));
}

/// A spot brighter than white throws flares into the picture.
fn flares(app: &mut App) {
    // A dark card that fills the view, and a small bright one half a metre before it, so that no two
    // cards fight over the same depth and the spot is there in every driver.
    card(
        app,
        Card {
            distance: 5.0,
            colour: [0.2; 3],
            size: 1.0,
            at: [0.0, 0.0, 0.0],
        },
    );
    card(
        app,
        Card {
            distance: 5.0,
            colour: [4.0; 3],
            size: 0.25,
            at: [1.0, 1.0, 0.5],
        },
    );
    let before = shot(app, "the picture without flares");
    set(app, LENS_FLARES.name(), SettingValue::Integer(100));
    let after = shot(app, "the picture with flares");
    save_png("zz-lens-flares.png", &after);
    assert!(differ(&after, &before) > 0, "there are no flares");
    set(app, LENS_FLARES.name(), SettingValue::Integer(0));
}

/// What moves is smeared along its way and not across it: a box that swings from side to side.
fn motion(app: &mut App) {
    // A yellow box at 5 m that swings from side to side.
    let boxed = card(
        app,
        Card {
            distance: 5.0,
            colour: [0.9, 0.9, 0.1],
            size: 0.25,
            at: [0.0, 0.0, 0.0],
        },
    );
    app.world_mut().entity_mut(boxed).insert(Swinging);
    set(app, MOTION_BLUR.name(), word("enhanced"));
    for i in 0..4 {
        let frame = shot(app, &format!("the swinging box, frame {i}"));
        if i == 0 {
            save_png("zz-lens-motion.png", &frame);
        }
        // The smear is along the way (horizontal): partial-green pixels appear in the row but not in the column.
        let max_g = (0..SIDE).map(|x| frame[at(x, 64)][1]).max().unwrap();
        let row_partials = (0..SIDE)
            .filter(|&x| {
                let g = frame[at(x, 64)][1];
                g > 0 && g < max_g
            })
            .count();
        assert!(
            (3..=16).contains(&row_partials),
            "row partials: {row_partials}"
        );
        let max_g_col = (0..SIDE).map(|y| frame[at(64, y)][1]).max().unwrap();
        let col_partials = (0..SIDE)
            .filter(|&y| {
                let g = frame[at(64, y)][1];
                g > 0 && g < max_g_col
            })
            .count();
        assert_eq!(
            col_partials, 0,
            "the smear goes across the way: {col_partials}"
        );
    }
    set(app, MOTION_BLUR.name(), word("off"));
}
