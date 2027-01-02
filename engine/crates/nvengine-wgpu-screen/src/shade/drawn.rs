// SPDX-License-Identifier: GPL-3.0-only

//! What the shade in corners does to pictures: a box on a floor under an even light, a lamp with no light around, a thing far
//! before a wall, a floor alone, the world drawn smaller than the window, and the surfaces of the engine itself through the
//! `light.wesl` of the seam.
//!
//! Joins this crate with the passes of Bevy and a graphics driver. What a shader does is nowhere else.

mod bench;

use std::f32::consts::{FRAC_PI_4, FRAC_PI_6, PI};

use bevy::app::App;
use bevy::asset::Assets;
use bevy::camera::{Camera3d, Camera3dDepthLoadOp, Exposure};
use bevy::color::Color;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::light::{GlobalAmbientLight, PointLight};
use bevy::math::{Quat, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d, MeshBuilder, Meshable};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvengine_looks::LooksPlugins;
use nvengine_render::CameraState;
use nvengine_render_wgpu::Picture;
use nvengine_settings::{SettingValue, Settings};
use nvengine_testkit::places::{Place, Room};
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_screen::shade::AMBIENT_OCCLUSION;
use nvengine_wgpu_screen::sharp::render_scale::RENDER_SCALE;
use nvengine_wgpu_seam::SceneCamera;
use nvengine_wgpu_seam::alone::{self, SIDE};

use crate::made_up::{MadeUp, looks};
use crate::text;

#[path = "../../examples/two_looks/png.rs"]
mod png;

/// The word with which the four pictures of the room and of the crate are written into the root of the repository.
const PICTURES: &str = "zz-pictures";

/// How many pixels two programs that draw the same may differ by, as in the test of the crate: what a driver does by itself.
const BY_THE_DRIVER: usize = 8;

/// What the grain of the driver may add to the share the shade takes under a lamp, on top of the share the light around
/// has of what is seen there. On this driver the shade takes 0.0038 with the right code, against a bound of 0.0121
/// without the grain; with the light of the lamp multiplied by the occlusion too, in `light.wesl`, it takes 0.0287 and
/// the test fails.
const GRAIN_UNDER_A_LAMP: f32 = 0.005;

pub fn drawn() {
    if bench::is_asked() {
        return bench::crowded_cell();
    }
    if std::env::args().any(|word| word == PICTURES) {
        return pictures();
    }
    let (mut app, cube, wall, floor) = scene(true);
    // The even light stands in for the light around, and no lamp is on. The setting is off, as a new player has it.
    // The wall stands behind the box, which covers it on the screen: a rim around the box would fall on the wall's pixels.
    let off = alone::picture(&mut app);
    off_is_the_picture_without_this_crate(&off);
    word(&mut app, "high");
    let on = alone::picture(&mut app);
    a_thing_far_before_a_wall_darkens_the_wall_only_around_its_outline(&app, &off, &on);
    // The box, the crawl, the floor alone and the lamp are seen from the steep camera.
    app.insert_resource(steep_camera());
    let _ = alone::picture(&mut app);
    word(&mut app, "off");
    let off = alone::picture(&mut app);
    word(&mut app, "high");
    let on = alone::picture(&mut app);
    if debug() {
        dump(&off, "zz-shade-debug-off");
        dump(&on, "zz-shade-debug-on");
    }
    // An effect that is on changes thousands of pixels, or the tests below see nothing.
    let changed = differ(&off, &on);
    println!("the shade changes {changed} pixels");
    assert!(changed > 100, "the shade changes nothing");
    a_box_on_a_floor_is_darker_beside_its_foot(&app, &off, &on);
    no_grain_crawls_from_frame_to_frame(&mut app, &on);
    a_floor_alone_stays_as_it_was(&mut app, cube, wall, floor);
    a_lamp_with_no_light_around_is_not_shaded(&mut app);
    no_shade_is_drawn_at_a_smaller_render_scale();
    the_engine_surfaces_are_shaded_in_a_corner_and_not_under_a_lamp();
}

/// With the shade off the picture is the same to the last bit as without this crate, which is the test of the ticket for
/// both shades off. Contact shade is not built yet (part 2 of the ticket stays open), so off is all there is to turn off.
fn off_is_the_picture_without_this_crate(off: &[[u8; 4]]) {
    let (mut before, _, _, _) = scene(false);
    let plain = alone::picture(&mut before);
    let different = differ(off, &plain);
    assert!(
        different <= BY_THE_DRIVER,
        "{different} pixels differ with the shade off"
    );
}

/// The points of the floor beside the box's foot, where its shade falls.
fn beside_the_foot() -> [Vec3; 6] {
    [
        Vec3::new(0.75, 0.0, 0.5),
        Vec3::new(-0.75, 0.0, 0.5),
        Vec3::new(0.75, 0.0, 0.0),
        Vec3::new(-0.75, 0.0, 0.0),
        Vec3::new(0.75, 0.0, -0.5),
        Vec3::new(-0.75, 0.0, -0.5),
    ]
}

/// The points of the floor one step away from the box, outside the reach of its shade.
fn one_step_away() -> [Vec3; 6] {
    [
        Vec3::new(2.0, 0.0, 0.8),
        Vec3::new(-2.0, 0.0, 0.8),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(-2.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, -0.8),
        Vec3::new(-2.0, 0.0, -0.8),
    ]
}

/// A box on a floor under an even light: the pixels beside its foot are darker than those one step away, by the share stated
/// here. The points stand beside the box, not before it: seen from the camera a metre of floor before the box covers few
/// pixels, while a metre beside it covers many. Bevy looks for occluders in the screen (`sample_scale` in its `ssao.wesl`),
/// not in metres, so the camera stands far back ([`steep_camera`]): then its reach in metres is about its radius at every
/// depth, and 0.25 metres beside the foot is inside it while a step of 1.5 metres is outside. Steeply down, too: seen along
/// its surface the shade darkens a flat floor by itself, so only from above does a step away keep its light exactly. On this
/// driver the share is 0.066 beside the foot against 0.001 one step away.
fn a_box_on_a_floor_is_darker_beside_its_foot(app: &App, off: &[[u8; 4]], on: &[[u8; 4]]) {
    let beside = beside_the_foot();
    let step = one_step_away();
    if debug() {
        for point in beside.iter().chain(step.iter()) {
            println!("{point:?} is at {:?}", pixel(app, *point));
        }
    }
    let beside = pixels_at(app, &beside);
    let step = pixels_at(app, &step);
    let share_beside = share(off, on, &beside);
    let share_step = share(off, on, &step);
    println!("beside the foot {share_beside:.3}, one step away {share_step:.3}");
    assert!(
        share_beside >= 0.03,
        "beside the foot the pixels are only {share_beside:.3} darker"
    );
    assert!(
        share_beside - share_step >= 0.03,
        "one step away the pixels are {share_step:.3} darker, beside the foot {share_beside:.3}"
    );
}

/// A thing far in front of a wall darkens the wall around its outline, and nowhere else. Bevy looks for occluders in the
/// screen (`sample_scale` in its `ssao.wesl`) and does not throw away the samples that land on the thing itself, so the box,
/// eight metres before the wall, darkens the wall within its radius around its outline: at the points below, on this driver,
/// at most twelve steps of the eight-bit picture and four hundredths of the light on mean, and without the box not one pixel
/// changes. The bound states what the offering does at its default radius, and the points two metres from the outline, outside
/// that reach and more than a metre above the floor, keep their light to the grain of the driver (on this driver two pixels by
/// two steps and four ten-thousandths on mean): a shade that darkened the whole wall, or reached further than its radius,
/// would fail here.
fn a_thing_far_before_a_wall_darkens_the_wall_only_around_its_outline(
    app: &App,
    off: &[[u8; 4]],
    on: &[[u8; 4]],
) {
    let outline = pixels_at(app, &at_the_outline(app));
    let changed = differ_at(off, on, &outline);
    let worst = worst_step_at(off, on, &outline);
    let darkening = share(off, on, &outline);
    println!(
        "at the outline {changed} pixels change, at most {worst} steps, and {darkening:.4} darker on mean"
    );
    assert!(
        worst <= 16,
        "a pixel at the outline changes by {worst} steps"
    );
    assert!(
        darkening <= 0.06,
        "the wall at the outline darkens by {darkening:.4} on mean"
    );
    let away = pixels_at(app, &away_from_the_outline(app));
    let changed = differ_at(off, on, &away);
    let worst = worst_step_at(off, on, &away);
    let darkening = share(off, on, &away);
    println!(
        "two metres from the outline {changed} pixels change, at most {worst} steps, and {darkening:.4} darker on mean"
    );
    assert!(
        worst <= 4,
        "a pixel two metres from the outline changes by {worst} steps"
    );
    assert!(
        darkening <= 0.01,
        "the wall two metres away darkens by {darkening:.4} on mean"
    );
}

/// The points of the wall at the outline of the box, about three pixels outside it. The box is one metre wide and high at the
/// origin and the wall eight metres behind it; from the camera, which stands at the height of the middle of the box, the
/// outline of the box on the wall is the projection of its front face: a rectangle that reaches from the floor up to the
/// projection of its upper edge. The points lie above that upper edge and beside the side edges, and more than a metre above
/// the floor, where the corner between the floor and the wall is far out of the reach of the shade: what changes at these
/// points is the rim around the box, and not the shade of that corner.
fn at_the_outline(app: &App) -> Vec<Vec3> {
    let camera = app.world().resource::<CameraState>();
    let wall = -8.0_f32;
    let seen = |corner: Vec3| {
        let t = (camera.place.z - wall) / (camera.place.z - corner.z);
        camera.place + t * (corner - camera.place)
    };
    // The upper edge of the front face of the box, seen on the wall.
    let top = seen(Vec3::new(0.5, 1.0, 0.5));
    let mut points: Vec<Vec3> = [-0.5, 0.0, 0.5]
        .map(|x| seen(Vec3::new(x, 1.0, 0.5)) + Vec3::new(0.0, 0.28, 0.0))
        .to_vec();
    for side in [-1.0, 1.0] {
        for height in [1.0, 1.25] {
            points.push(Vec3::new(side * (top.x + 0.26), height, wall));
        }
    }
    points
}

/// The points of the wall two metres from the outline of the box, outside the reach of the shade around it and more than a
/// metre above the floor, where the corner between the floor and the wall is out of reach too: what changes at these points
/// would be a shade that reaches further than its radius, not a rim around the box.
fn away_from_the_outline(app: &App) -> Vec<Vec3> {
    let camera = app.world().resource::<CameraState>();
    let wall = -8.0_f32;
    let seen = |corner: Vec3| {
        let t = (camera.place.z - wall) / (camera.place.z - corner.z);
        camera.place + t * (corner - camera.place)
    };
    // The upper edge of the front face of the box, seen on the wall, and two metres above and beside it.
    let top = seen(Vec3::new(0.5, 1.0, 0.5));
    let mut points: Vec<Vec3> = [-0.5, 0.0, 0.5]
        .map(|x| seen(Vec3::new(x, 1.0, 0.5)) + Vec3::new(0.0, 2.0, 0.0))
        .to_vec();
    for side in [-1.0, 1.0] {
        for height in [1.5, 2.0] {
            points.push(Vec3::new(side * (top.x + 2.0), height, wall));
        }
    }
    points
}

/// No grain crawls from frame to frame: two pictures of the same frame are the same to the last bit. Bevy turns the noise of
/// the shade by the number of the frame only under its temporal jitter, and nothing here puts that on the camera. That the
/// pattern swims over the world while the camera moves is what the smoothing over time of #610 is for.
fn no_grain_crawls_from_frame_to_frame(app: &mut App, on: &[[u8; 4]]) {
    let again = alone::picture(app);
    let crawled = differ(on, &again);
    println!("{crawled} pixels crawl from frame to frame");
    assert_eq!(crawled, 0, "the grain crawls");
}

/// A floor alone stays as it was: with the box and the wall gone, the shade invents no contact and darkens the floor by no
/// more than its own grain, whose share is stated here. The floor is small enough that its edges stand inside the picture,
/// so the outermost rows are the clear colour, which no shade touches. The camera is the steep one: seen along its surface
/// the shade darkens a flat floor by itself (the thickness of its samples dips below the surface, and its sector count
/// rounds any dip up to a whole sector), while seen from above every sample lies in the surface. What remains is the grain
/// of the sector count itself: on this driver a few hundred pixels of the floor darken by at most a thirty-third and the
/// floor by a sixteenth of a hundredth on mean, where a contact would darken by tenths.
fn a_floor_alone_stays_as_it_was(app: &mut App, cube: Entity, wall: Entity, floor: Entity) {
    assert!(app.world_mut().despawn(cube));
    assert!(app.world_mut().despawn(wall));
    assert!(app.world_mut().despawn(floor));
    block(
        app,
        Vec3::new(16.0, 0.2, 16.0),
        Color::srgb(0.45, 0.45, 0.45),
        Vec3::new(0.0, -0.1, 0.0),
    );
    // One picture to settle the new floor before the two that are compared.
    let _ = alone::picture(app);
    word(app, "off");
    let floor_off = alone::picture(app);
    word(app, "high");
    let floor_on = alone::picture(app);
    if debug() {
        dump(&floor_off, "zz-shade-debug-floor-off");
        dump(&floor_on, "zz-shade-debug-floor-on");
    }
    let changed = differ(&floor_off, &floor_on);
    let (mean_share, worst_share) = shares(&floor_off, &floor_on);
    println!(
        "a floor alone changes {changed} pixels, by {mean_share:.4} on mean and {worst_share:.4} at the most"
    );
    assert!(
        mean_share <= 0.01,
        "a floor alone darkens by {mean_share:.4} on mean"
    );
    assert!(
        worst_share <= 0.10,
        "a pixel of a floor alone darkens by {worst_share:.4}"
    );
}

/// Under a lamp and no light around, the shade in corners changes nothing. The light of a lamp is direct, and Bevy's shade
/// multiplies only the light around: its `diffuse_occlusion` and `specular_occlusion` enter only the `indirect_light` of
/// `pbr_functions.wesl`, never a direct light. Here the light around is exactly nothing: this app has no environment map, no
/// irradiance volume and no lightmap, and the ambient colour is the colour times the brightness, which is zero to the last
/// bit at a brightness of zero, so the shade has nothing to multiply. What the two pictures still differ by is the driver,
/// not the shade: with the shade on, the frame carries its passes and the main pass is another shader binary, and the driver
/// evaluates the same arithmetic of the direct light a last bit differently, flipping the pixels that sit on a rounding
/// boundary of the eight-bit picture by one step, in both directions. On this driver that is a few hundred of the thirteen
/// thousand lit pixels, every one by one step and none by more, by less than a thousandth on mean, and the same pixels flip
/// by the same step at every quality of the shade (the dumps under `zz-debug`), so the grain is not its pattern. Beside the
/// box's foot, where the shade darkens the even light by up to twenty-four steps, the lamp's light changes by at most one
/// step; a shade that truly darkened a lamp would darken them by tenths. The box is back, so that there is a corner where a
/// wrong shade would show.
fn a_lamp_with_no_light_around_is_not_shaded(app: &mut App) {
    block(
        app,
        Vec3::new(1.0, 1.0, 1.0),
        Color::srgb(0.6, 0.6, 0.6),
        Vec3::new(0.0, 0.5, 0.0),
    );
    app.insert_resource(GlobalAmbientLight {
        brightness: 0.0,
        ..GlobalAmbientLight::default()
    });
    app.world_mut().spawn((
        PointLight {
            intensity: 300.0,
            range: 40.0,
            shadow_maps_enabled: false,
            ..PointLight::default()
        },
        Transform::from_translation(Vec3::new(0.0, 3.0, 0.0)),
    ));
    // One picture to settle the new light before the two that are compared.
    let _ = alone::picture(app);
    word(app, "off");
    let lamp_off = alone::picture(app);
    let light = mean(&lamp_off);
    let bright = brightest(&lamp_off);
    println!("under the lamp the mean light is {light:.1} and the brightest pixel is {bright:.0}");
    assert!(light > 4.0, "the lamp gives no light: {light:.1}");
    assert!(bright > 20.0, "the lamp lights no pixel: {bright:.0}");
    word(app, "high");
    let lamp_on = alone::picture(app);
    if debug() {
        dump(&lamp_off, "zz-shade-debug-lamp-off");
        dump(&lamp_on, "zz-shade-debug-lamp-on");
        // The same scene at other qualities of the shade and once more off, to see whether the grain is its pattern.
        for (chosen, name) in [
            ("low", "zz-shade-debug-lamp-low"),
            ("highest", "zz-shade-debug-lamp-highest"),
            ("off", "zz-shade-debug-lamp-off-again"),
        ] {
            word(app, chosen);
            dump(&alone::picture(app), name);
        }
    }
    let changed = differ(&lamp_off, &lamp_on);
    let worst = worst_step(&lamp_off, &lamp_on);
    let (mean_share, _) = shares(&lamp_off, &lamp_on);
    let beside = pixels_at(app, &beside_the_foot());
    let at_the_foot = worst_step_at(&lamp_off, &lamp_on, &beside);
    println!(
        "under the lamp the shade changes {changed} pixels, at most {worst} steps each, {mean_share:.4} on mean, and {at_the_foot} steps beside the foot"
    );
    assert!(
        worst <= 1,
        "a pixel of the lamp's light changes by {worst} steps"
    );
    assert!(
        at_the_foot <= 1,
        "beside the foot the lamp's light changes by {at_the_foot} steps"
    );
    assert!(
        mean_share <= 0.01,
        "under the lamp the light changes by {mean_share:.4} on mean"
    );
}

/// At a render scale below 100 the shade is off, so the picture is the same with the setting on and off. Bevy's passes would
/// build their places from the view at the full size while the prepass of the depths and the normals fills only the smaller
/// part that the folder of the render scale draws, and Bevy offers the passes no smaller view to read: the shade would lie at
/// the wrong places. That the smaller picture is really drawn is checked too, or the test would see nothing.
fn no_shade_is_drawn_at_a_smaller_render_scale() {
    let (mut app, _, _, _) = scene(true);
    app.insert_resource(steep_camera());
    let scale = |app: &mut App, percent: i64| {
        app.world_mut()
            .resource_mut::<Settings>()
            .set(RENDER_SCALE.name(), SettingValue::Integer(percent))
            .expect("it is a setting");
    };
    let _ = alone::picture(&mut app);
    scale(&mut app, 67);
    word(&mut app, "off");
    let _ = alone::picture(&mut app);
    let small_off = alone::picture(&mut app);
    word(&mut app, "high");
    let small_on = alone::picture(&mut app);
    let different = differ(&small_off, &small_on);
    println!("at 67 percent the shade changes {different} pixels");
    assert!(
        different <= BY_THE_DRIVER,
        "at 67 percent the shade changes {different} pixels"
    );
    // The world is really drawn smaller and scaled up, or both pictures would be the full one.
    scale(&mut app, 100);
    word(&mut app, "off");
    let _ = alone::picture(&mut app);
    let full_off = alone::picture(&mut app);
    let scaled = differ(&small_off, &full_off);
    println!("at 67 percent against 100 the picture changes {scaled} pixels");
    assert!(
        scaled > BY_THE_DRIVER,
        "at 67 percent the picture is the full one after all"
    );
}

/// What the engine itself draws: the surfaces of a room through the `light.wesl` of the seam, not Bevy's own material. In the
/// corner where two walls meet the floor the light around is darkened, and under a lamp, whose light dominates there, the
/// shade takes no more than it took of the light around without the lamp, as a share of the brighter picture: it multiplies
/// only the light around, never the light of a lamp, and a shade that did multiply the lamp's light would take more than
/// that bound and fail the test. The tests above with Bevy's own material say what the passes do to a picture of which every
/// pixel is known; this one says that the shade reaches the surfaces of the engine.
#[allow(
    clippy::too_many_lines,
    reason = "the corner and the lamp are one scene, seen in four pictures"
)]
fn the_engine_surfaces_are_shaded_in_a_corner_and_not_under_a_lamp() {
    const SIZE: [u32; 2] = [320, 180];
    let mut game = MadeUp::new(SIZE, &Room, looks);
    // The camera stands in the middle of the room and looks into the corner where the east wall and the south wall meet the
    // floor, so that both walls and the floor are seen, and neither along its surface.
    let place = Vec3::new(1.0, 2.3, 0.0);
    let rotation = Transform::from_translation(place)
        .looking_at(Vec3::new(4.0, 0.0, 3.0), Vec3::Y)
        .rotation;
    game.app.insert_resource(CameraState {
        place,
        rotation,
        field_of_view: FRAC_PI_4,
    });
    let [width, height] = SIZE;
    // The points a hand's width from the corner, where the shade falls: on the floor along both walls and on both walls just
    // above the floor. And the points one step away, a metre or more from every corner and from the board on the wall, outside
    // the reach of the shade.
    let in_the_corner = [
        Vec3::new(3.85, 0.0, 2.6),
        Vec3::new(3.85, 0.0, 2.85),
        Vec3::new(3.6, 0.0, 2.85),
        Vec3::new(3.99, 0.15, 2.6),
        Vec3::new(3.99, 0.15, 2.85),
        Vec3::new(3.6, 0.15, 2.99),
        Vec3::new(3.85, 0.15, 2.99),
    ];
    let one_step_away = [
        Vec3::new(3.0, 0.0, 1.8),
        Vec3::new(2.6, 0.0, 1.4),
        Vec3::new(2.9, 0.0, 1.0),
        Vec3::new(3.99, 1.2, 2.0),
        Vec3::new(3.99, 1.5, 1.5),
        Vec3::new(2.0, 1.5, 2.99),
        Vec3::new(2.0, 1.0, 2.99),
    ];
    let camera = game.app.world().resource::<CameraState>();
    let pixels = |points: &[Vec3]| -> Vec<usize> {
        points
            .iter()
            .map(|point| {
                let at = pixel_in(camera, *point, width, height).as_ivec2();
                let x = u32::try_from(at.x).expect("it is in the picture");
                let y = u32::try_from(at.y).expect("it is in the picture");
                usize::try_from(y * width + x).expect("it is in the picture")
            })
            .collect()
    };
    let corner_pixels = pixels(&in_the_corner);
    let away_pixels = pixels(&one_step_away);
    // The mean of red, green and blue over these pixels of a picture.
    let light_of = |picture: &Picture, points: &[usize]| -> f32 {
        let rows: Vec<[u8; 4]> = picture.pixels().map(|(_, colour)| colour).collect();
        let (sum, count) = points.iter().fold((0.0, 0.0), |(sum, count), at| {
            let [red, green, blue, _] = rows[*at];
            (
                sum + (f32::from(red) + f32::from(green) + f32::from(blue)) / 3.0,
                count + 1.0,
            )
        });
        sum / count
    };
    let choose = |game: &mut MadeUp, chosen: &str| {
        game.set(AMBIENT_OCCLUSION.name(), text(chosen))
            .expect("it is a setting");
    };
    let _ = game.picture();
    choose(&mut game, "off");
    let _ = game.picture();
    let off = game.picture();
    choose(&mut game, "high");
    let on = game.picture();
    if debug() {
        let rows: Vec<[u8; 4]> = off.pixels().map(|(_, colour)| colour).collect();
        let rows_on: Vec<[u8; 4]> = on.pixels().map(|(_, colour)| colour).collect();
        let changed = rows.iter().zip(&rows_on).filter(|(a, b)| a != b).count();
        println!(
            "the whole picture changes {changed} of {} pixels",
            rows.len()
        );
        println!(
            "the light at the corner points is {:.1} and one step away {:.1}",
            light_of(&off, &corner_pixels),
            light_of(&off, &away_pixels)
        );
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../");
        for (name, picture) in [("off", &off), ("on", &on)] {
            let pixels: Vec<[u8; 3]> = picture
                .pixels()
                .map(|(_, [r, g, b, _])| [r, g, b])
                .collect();
            let file = format!("{root}zz-shade-debug-engine-{name}.png");
            std::fs::write(&file, png::png(SIZE, &pixels)).expect("the file can be written");
            println!("{file}");
        }
    }
    let in_corner = 1.0 - light_of(&on, &corner_pixels) / light_of(&off, &corner_pixels);
    let away = 1.0 - light_of(&on, &away_pixels) / light_of(&off, &away_pixels);
    println!("the engine's surfaces: in the corner {in_corner:.3} darker, one step away {away:.3}");
    assert!(
        in_corner >= 0.02,
        "in the corner the engine's surfaces are only {in_corner:.3} darker"
    );
    assert!(
        in_corner - away >= 0.015,
        "one step away they are {away:.3} darker, in the corner {in_corner:.3}"
    );
    // Under a lamp near the corner, whose light dominates there: the shade multiplies only the light around, so with the
    // lamp on it can take no more than it took without the lamp, as a share of the brighter picture. Both are measured,
    // not guessed: `in_corner` is what the shade took of the light around at these pixels, and `around / lit` is the
    // share of the seen light that is not the lamp's. A shade that darkened the lamp's own light too would take more.
    let lamp = game
        .app
        .world_mut()
        .spawn((
            PointLight {
                intensity: 16000.0,
                range: 20.0,
                radius: 1.0,
                shadow_maps_enabled: false,
                ..PointLight::default()
            },
            Transform::from_translation(Vec3::new(3.3, 1.0, 2.3)),
        ))
        .id();
    let _ = game.picture();
    choose(&mut game, "off");
    let _ = game.picture();
    let lamp_off = game.picture();
    choose(&mut game, "high");
    let lamp_on = game.picture();
    assert!(game.app.world_mut().despawn(lamp));
    choose(&mut game, "off");
    let _ = game.picture();
    let dark = game.picture();
    let lit = light_of(&lamp_off, &corner_pixels);
    let around = light_of(&dark, &corner_pixels);
    let changed = 1.0 - light_of(&lamp_on, &corner_pixels) / lit;
    println!(
        "under the lamp the light is {lit:.1}, without the lamp {around:.1}, and the shade takes {changed:.4} of it"
    );
    assert!(lit > 20.0, "the lamp lights no pixel: {lit:.1}");
    assert!(
        lit > around * 2.0,
        "the lamp does not dominate: {lit:.1} against {around:.1} without it"
    );
    assert!(
        changed <= in_corner * around / lit + GRAIN_UNDER_A_LAMP,
        "under the lamp the shade takes {changed:.4}, more than the corner's share of the light around {:.4}",
        in_corner * around / lit
    );
}

/// Where the camera stands for the wall: straight before the box, so that the box covers the wall on the screen and a rim
/// around the box would fall on the wall's pixels. Bevy looks for occluders in the screen, and what is far from the camera
/// covers few pixels.
fn scene_camera() -> CameraState {
    // At the height of the middle of the box and looking straight ahead: the outline of the box on the wall behind it then
    // lies high above the floor, far out of the reach of the shade of the corner where the floor meets the wall, so that what
    // changes at the outline would be a rim around the box and not that corner.
    CameraState {
        place: Vec3::new(0.0, 0.5, 14.0),
        rotation: Quat::IDENTITY,
        field_of_view: FRAC_PI_6,
    }
}

/// Where the camera stands for the box, the crawl, the floor alone and the lamp: far back and steeply down, so that the
/// shade looks at the floor from above and not along it. Seen along its surface, the shade darkens a flat floor by itself;
/// seen from above, a floor alone keeps every pixel and a step away from the box keeps its light exactly, while the reach
/// in metres stays about the radius at every depth.
fn steep_camera() -> CameraState {
    CameraState {
        place: Vec3::new(0.0, 28.0, 28.0),
        rotation: Quat::from_rotation_x(-FRAC_PI_4),
        field_of_view: PI / 9.0,
    }
}

/// An app with a floor, a box on it and a wall eight metres behind it, under an even light. With `with_crate` the looks and
/// this crate are on; without them the picture is the one from before. Gives back the app and the box, the wall and the
/// floor, so that a test can take them away.
fn scene(with_crate: bool) -> (App, Entity, Entity, Entity) {
    let mut app = alone::app();
    if with_crate {
        app.add_plugins((LooksPlugins, ScreenPlugins));
    }
    app.insert_resource(scene_camera());
    app.insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: 4.0,
        ..GlobalAmbientLight::default()
    });
    app.finish();
    app.cleanup();
    // The first update spawns the camera. Without an exposure of its own Bevy divides all light by about a thousand
    // (the default of its physical camera), so the test gives the camera one. The depth of the nothing behind everything
    // is set finite as well: cleared to nothing, the samples of Bevy's shade that reach over an edge would reconstruct
    // their position by dividing by nothing, and what a driver does with that is anybody's guess.
    app.update();
    {
        let world = app.world_mut();
        let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
        let camera = cameras.single(world).expect("alone spawns one camera");
        let mut entity = world.entity_mut(camera);
        entity.insert(Exposure { ev100: 0.0 });
        entity
            .get_mut::<Camera3d>()
            .expect("alone spawns a 3d camera")
            .depth_load_op = Camera3dDepthLoadOp::Clear(0.0001);
    }
    let floor = block(
        &mut app,
        Vec3::new(80.0, 0.2, 80.0),
        Color::srgb(0.45, 0.45, 0.45),
        Vec3::new(0.0, -0.1, -20.0),
    );
    let wall = block(
        &mut app,
        Vec3::new(80.0, 16.0, 0.2),
        Color::srgb(0.5, 0.5, 0.5),
        Vec3::new(0.0, 8.0, -8.1),
    );
    let cube = block(
        &mut app,
        Vec3::new(1.0, 1.0, 1.0),
        Color::srgb(0.6, 0.6, 0.6),
        Vec3::new(0.0, 0.5, 0.0),
    );
    (app, cube, wall, floor)
}

/// Puts a block of this size, colour and place into the app, and gives back its entity.
fn block(app: &mut App, sides: Vec3, colour: Color, place: Vec3) -> Entity {
    let world = app.world_mut();
    let mesh = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::from_size(sides).mesh().build());
    let material = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: colour,
            perceptual_roughness: 1.0,
            ..StandardMaterial::default()
        });
    world
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(place),
        ))
        .id()
}

/// Chooses a word of the setting, as the player does.
fn word(app: &mut App, word: &str) {
    app.world_mut()
        .resource_mut::<Settings>()
        .set(AMBIENT_OCCLUSION.name(), text(word))
        .expect("it is a setting");
}

/// Where a point of the world is in the picture, in pixels from the left and from the top.
fn pixel(app: &App, point: Vec3) -> Vec2 {
    pixel_in(app.world().resource::<CameraState>(), point, SIDE, SIDE)
}

/// Where a point of the world is in a picture of this size, in pixels from the left and from the top. The field of view is
/// the angle between the lower and the upper edge, as [`CameraState`] says, and the picture may be wider than it is high.
fn pixel_in(camera: &CameraState, point: Vec3, width: u32, height: u32) -> Vec2 {
    let seen = camera.rotation.inverse() * (point - camera.place);
    let half = (camera.field_of_view / 2.0).tan();
    let side = |pixels: u32| f32::from(u16::try_from(pixels).expect("it is small"));
    let across = half * side(width) / side(height);
    let at =
        |part: f32, far: f32, pixels: u32| f32::midpoint(part / -seen.z / far, 1.0) * side(pixels);
    Vec2::new(at(seen.x, across, width), at(-seen.y, half, height))
}

/// The pixels around these points of the world, each with its eight neighbours, so that a rounding of the projection changes
/// nothing. Points outside the picture are left out.
fn pixels_at(app: &App, points: &[Vec3]) -> Vec<usize> {
    let side = i32::try_from(SIDE).expect("it is small");
    let mut found = std::collections::BTreeSet::new();
    for point in points {
        let at = pixel(app, *point).as_ivec2();
        for x in at.x - 1..=at.x + 1 {
            for y in at.y - 1..=at.y + 1 {
                if x >= 0 && y >= 0 && x < side && y < side {
                    let x = u32::try_from(x).expect("it is in the picture");
                    let y = u32::try_from(y).expect("it is in the picture");
                    found.insert(y as usize * SIDE as usize + x as usize);
                }
            }
        }
    }
    found.into_iter().collect()
}

/// The mean of red, green and blue over these pixels of a picture.
fn light(picture: &[[u8; 4]], pixels: &[usize]) -> f32 {
    let (sum, count) = pixels.iter().fold((0.0, 0.0), |(sum, count), at| {
        let [red, green, blue, _] = picture[*at];
        let all = f32::from(red) + f32::from(green) + f32::from(blue);
        (sum + all / 3.0, count + 1.0)
    });
    sum / count
}

/// How much darker these pixels are in `on` than in `off`: nothing, or a share of their light.
fn share(off: &[[u8; 4]], on: &[[u8; 4]], pixels: &[usize]) -> f32 {
    1.0 - light(on, pixels) / light(off, pixels)
}

/// The mean and the worst share by which the pixels of `on` differ from those of `off`, over the pixels that have light in
/// `off`: the clear colour has none and no share.
fn shares(off: &[[u8; 4]], on: &[[u8; 4]]) -> (f32, f32) {
    let (sum, worst, count) = off.iter().zip(on).fold(
        (0.0_f32, 0.0_f32, 0.0_f32),
        |(sum, worst, count), (before, after)| {
            let before = (f32::from(before[0]) + f32::from(before[1]) + f32::from(before[2])) / 3.0;
            if before <= 0.0 {
                return (sum, worst, count);
            }
            let after = (f32::from(after[0]) + f32::from(after[1]) + f32::from(after[2])) / 3.0;
            let share = ((before - after) / before).abs();
            (sum + share, worst.max(share), count + 1.0)
        },
    );
    (sum / count, worst)
}

/// The mean of red, green and blue over a whole picture.
fn mean(picture: &[[u8; 4]]) -> f32 {
    light(picture, &(0..picture.len()).collect::<Vec<_>>())
}

/// The brightest of red, green and blue over a whole picture.
fn brightest(picture: &[[u8; 4]]) -> f32 {
    picture
        .iter()
        .fold(0.0_f32, |best, &[red, green, blue, _]| {
            best.max(f32::from(red))
                .max(f32::from(green))
                .max(f32::from(blue))
        })
}

/// How many pixels of two pictures are not the same to the last bit.
fn differ(one: &[[u8; 4]], other: &[[u8; 4]]) -> usize {
    one.iter()
        .zip(other)
        .filter(|(one, other)| one != other)
        .count()
}

/// How many of these pixels of two pictures are not the same to the last bit.
fn differ_at(one: &[[u8; 4]], other: &[[u8; 4]], pixels: &[usize]) -> usize {
    pixels.iter().filter(|at| one[**at] != other[**at]).count()
}

/// The most that any channel of any pixel changes by between two pictures, in steps of the eight-bit picture.
fn worst_step(off: &[[u8; 4]], on: &[[u8; 4]]) -> u8 {
    off.iter()
        .zip(on)
        .flat_map(|(before, after)| before.iter().zip(after.iter()))
        .fold(0, |worst, (before, after)| {
            worst.max(before.abs_diff(*after))
        })
}

/// The most that any channel of these pixels changes by between two pictures, in steps of the eight-bit picture.
fn worst_step_at(off: &[[u8; 4]], on: &[[u8; 4]], pixels: &[usize]) -> u8 {
    pixels
        .iter()
        .flat_map(|at| off[*at].iter().zip(on[*at].iter()))
        .fold(0, |worst, (before, after)| {
            worst.max(before.abs_diff(*after))
        })
}

/// Whether the words ask for the pictures of the scene and the places of the points, to see what the tests see.
fn debug() -> bool {
    std::env::args().any(|word| word == "zz-debug")
}

/// Writes a picture into the root of the repository, to look at it.
fn dump(picture: &[[u8; 4]], name: &str) {
    let pixels: Vec<_> = picture.iter().map(|&[r, g, b, _]| [r, g, b]).collect();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../");
    let file = format!("{root}{name}.png");
    std::fs::write(&file, png::png([SIDE, SIDE], &pixels)).expect("the file can be written");
    println!("{file}");
}

/// Writes the four pictures into the root of the repository: the room and the crate, each with the shade off and on.
fn pictures() {
    const SIZE: [u32; 2] = [640, 360];
    let mut game = MadeUp::new(SIZE, &Room, looks);
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../");
    let crate_view = CameraState {
        place: Vec3::new(3.2, 1.3, 0.3),
        rotation: Quat::from_rotation_x(-0.38),
        ..CameraState::default()
    };
    for (name, camera) in [("room", Room.stands()[0].camera()), ("crate", crate_view)] {
        game.app.insert_resource(camera);
        for (word, suffix) in [("off", "off"), ("high", "on")] {
            game.set(AMBIENT_OCCLUSION.name(), text(word))
                .expect("it is a setting");
            let picture = game.picture();
            let pixels: Vec<_> = picture
                .pixels()
                .map(|(_, [r, g, b, _])| [r, g, b])
                .collect();
            let file = format!("{root}zz-shade-{name}-{suffix}.png");
            std::fs::write(&file, png::png(SIZE, &pixels)).expect("the file can be written");
            println!("{file}");
        }
    }
}
