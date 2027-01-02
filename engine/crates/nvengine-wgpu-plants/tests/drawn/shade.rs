// SPDX-License-Identifier: GPL-3.0-only

//! Grass in a corner takes the shade in corners as the ground does, and nothing of it under a lamp. On open ground the same
//! grass must be no darker than the flat ground beside it, whatever its file says about its normals: the prepass of a plant
//! writes the normal of its face itself, taken from the derivatives of its place, which no file can change, and not the
//! normal of the file, which may point up to light the grass softly and would make the pass take the card's own pixels for
//! something that covers it.
//!
//! Joins this crate with the effects of the screen and a graphics driver, as the other drawn tests do. What a shader does is
//! nowhere else.

use bevy::asset::Assets;
use bevy::camera::Exposure;
use bevy::color::Color;
use bevy::ecs::entity::Entity;
use bevy::light::GlobalAmbientLight;
use bevy::math::{Quat, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d, MeshBuilder, Meshable};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvengine_render::CameraState;
use nvengine_render::place::TuftState;
use nvengine_settings::SettingValue;
use nvengine_wgpu_screen::shade::AMBIENT_OCCLUSION;
use nvengine_wgpu_seam::alone::SIDE;

use super::meadow::{CARD, CARD_UP, Meadow, tuft};

/// The colour of grass, as linear light by which a tuft multiplies its picture.
const GRASS: Vec3 = Vec3::new(0.12, 0.24, 0.07);
/// The colour of dry grass.
const DRY: Vec3 = Vec3::new(0.35, 0.30, 0.12);

/// A card on open ground may be darker than the flat ground beside it by at most this many steps of the eight-bit picture.
/// On this driver the card whose file says up is 0.00 steps darker where the ground is 6.41; with the normal of the file
/// instead of the face it is 18.50 there, and the test fails. The cards whose file agrees with their face are no darker
/// than the ground at all: at most 4.21 steps where it is 6.61.
const OPEN_STEPS: f32 = 2.0;

/// The card between the walls must be darker with the shade on by at least this many steps of the picture. On this driver
/// it is 8.7.
const IN_THE_ALLEY_STEPS: f32 = 4.0;
/// The same card on open ground, without the walls, may be darker by at most this many steps. On this driver it is 1.1.
const ON_OPEN_GROUND_STEPS: f32 = 4.0;
/// The alley must darken the card more than open ground does, by at least this many steps. On this driver the difference
/// is 7.6.
const THE_ALLEY_MAKES_STEPS: f32 = 3.0;
/// The ground at the foot of the card must be darker with the card standing there than without it, by at least this share
/// of its light. On this driver the difference is 0.029.
const UNDER_THE_PLANT: f32 = 0.01;

/// Under a lamp no pixel may change by more than this many steps of the eight-bit picture, and their mean share may be at
/// most [`MEAN_UNDER_A_LAMP`]: what is left is the grain of the driver, which changes a shader by one step here and there.
/// On this driver 94 of the lit pixels change, every one by one step.
const STEPS_UNDER_A_LAMP: u8 = 2;
/// The mean share by which the lit pixels may change under a lamp. On this driver it is 0.0003.
const MEAN_UNDER_A_LAMP: f32 = 0.01;

/// Between two steps a pixel counts when it changes by at most this much without the shade: the grain of the driver.
const STILL_STEPS: f32 = 1.0;

/// Between two steps of the camera, which moves by a fraction of a pixel while the card stands still, the shade of a pixel
/// that counts may change by at most this much: the grain of the driver, which the test under a lamp measures at one step.
/// On the software driver the change is at most 1.0 steps and on a Radeon RX 7900 XTX 0.7. With another noise in every
/// picture (Bevy's `TemporalJitter`, which moves nothing else) it is 2.0 and the test fails.
const GRAIN_STEPS: f32 = 1.0;
/// The same between two steps of the wind. It bends the card, so what is before each pixel changes too, and the shade goes
/// along with it in the sectors of the pass: at High a pixel has 18 of them, and one is 2.2 of the 92 steps of this card (an
/// eighteenth of the light, in the curve of the picture). The change is measured and not derived: at most 7.3 steps on the
/// software driver and 6.7 on a Radeon RX 7900 XTX, between three and four sectors. The bound leaves one sector more.
const SECTORS_STEPS: f32 = 9.5;

/// How many pixels a picture has from left to right, as a number to count with.
fn side() -> usize {
    usize::try_from(SIDE).expect("a picture is small")
}

/// The word of the shade, as the player chooses it.
fn word(meadow: &mut Meadow, word: &str) {
    meadow.set(
        AMBIENT_OCCLUSION.name(),
        SettingValue::Text(word.to_owned()),
    );
}

/// A thing of Bevy's own material: a floor, a wall.
fn block(meadow: &mut Meadow, size: Vec3, place: Vec3, turn: Quat) -> Entity {
    let world = meadow.app.world_mut();
    let mesh = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::from_size(size).mesh().build());
    let material = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.5, 0.5),
            perceptual_roughness: 1.0,
            ..StandardMaterial::default()
        });
    world
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(place).with_rotation(turn),
        ))
        .id()
}

/// A floor whose top is the ground the grass stands on.
fn floor(meadow: &mut Meadow, size: f32, middle: Vec3) -> Entity {
    block(
        meadow,
        Vec3::new(size, 0.2, size),
        Vec3::new(middle.x, -0.1, middle.z),
        Quat::IDENTITY,
    )
}

/// An even light from Bevy's own ambient, as bright as the light around that the meadow gives the grass, so that what is
/// of Bevy's material is seen too. It is the light around that the shade darkens, never the light of a lamp.
fn even_light(meadow: &mut Meadow) {
    meadow.app.world_mut().insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: 0.8 / Exposure::default().exposure(),
        ..GlobalAmbientLight::default()
    });
}

/// One tuft with this colour, turned this way.
fn coloured(place: Vec3, colour: Vec3, turn: Quat) -> TuftState {
    TuftState {
        colour,
        rotation: turn,
        ..tuft(place)
    }
}

/// The camera, turned this way.
fn look(meadow: &mut Meadow, turn: Quat) {
    meadow
        .app
        .world_mut()
        .resource_mut::<CameraState>()
        .rotation = turn;
}

/// The mean of red, green and blue over these pixels.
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

/// The most that any channel of any of these pixels changes by between two pictures, in steps of the eight-bit picture.
fn worst_step(off: &[[u8; 4]], on: &[[u8; 4]], pixels: &[usize]) -> u8 {
    pixels
        .iter()
        .flat_map(|at| off[*at].iter().zip(on[*at].iter()))
        .fold(0, |worst, (before, after)| {
            worst.max(before.abs_diff(*after))
        })
}

/// The mean share by which these pixels differ between two pictures, over the pixels that have light in `off`.
fn mean_share(off: &[[u8; 4]], on: &[[u8; 4]], pixels: &[usize]) -> f32 {
    let (sum, count) = pixels.iter().fold((0.0, 0.0), |(sum, count), at| {
        let before = light(off, &[*at]);
        if before <= 0.0 {
            return (sum, count);
        }
        let after = light(on, &[*at]);
        (sum + (before - after).abs() / before, count + 1.0)
    });
    sum / count
}

/// The pixels where two pictures differ.
fn differ(off: &[[u8; 4]], on: &[[u8; 4]]) -> Vec<usize> {
    (0..off.len()).filter(|at| off[*at] != on[*at]).collect()
}

/// The row and the column of a pixel.
fn at_pixel(at: usize) -> (usize, usize) {
    (at / side(), at % side())
}

/// The upper quarter of the rows these pixels cover: the part of a card that the floor in front cannot reach, so that what
/// darkens it is the card itself or a wall, and not the ground at its foot.
fn upper(pixels: &[usize]) -> Vec<usize> {
    let rows: Vec<usize> = pixels.iter().map(|at| at_pixel(*at).0).collect();
    let low = rows.iter().min().copied().unwrap_or(0);
    let high = rows.iter().max().copied().unwrap_or(0);
    let cut = low + (high - low) / 4;
    pixels
        .iter()
        .copied()
        .filter(|at| at_pixel(*at).0 <= cut)
        .collect()
}

/// How light these pixels are, one number each, in steps of the eight-bit picture.
fn lights(picture: &[[u8; 4]], pixels: &[usize]) -> Vec<f32> {
    pixels.iter().map(|at| light(picture, &[*at])).collect()
}

/// The shade that a pair of pictures adds to these pixels: how much lighter each is with the shade off than with it on.
fn taken(off: &[[u8; 4]], on: &[[u8; 4]], pixels: &[usize]) -> Vec<f32> {
    pixels
        .iter()
        .map(|at| light(off, &[*at]) - light(on, &[*at]))
        .collect()
}

/// The mean and the worst of how much two lists differ, place by place.
fn changes(before: &[f32], now: &[f32]) -> (f32, f32) {
    let (sum, worst, count) = before.iter().zip(now.iter()).fold(
        (0.0, 0.0_f32, 0.0),
        |(sum, worst, count), (before, now)| {
            let change = (before - now).abs();
            (sum + change, worst.max(change), count + 1.0)
        },
    );
    (sum / count, worst)
}

/// Prints what the shade takes from these pixels, as a share and as steps of the picture.
fn tell(who: &str, off: &[[u8; 4]], on: &[[u8; 4]], pixels: &[usize]) -> f32 {
    let darker = share(off, on, pixels);
    let steps = darker * light(off, pixels);
    println!(
        "{who}: {} pixels, {darker:.4} darker, {steps:.2} steps of 255, lit {:.1}",
        pixels.len(),
        light(off, pixels)
    );
    steps
}

/// Open ground: two cards, one of the colour of grass and one of dry grass, far enough apart that neither reaches the other,
/// on a floor, and no wall. What the shade takes from the upper part of each card and from the flat ground in the near field
/// is printed, with the shade off and on, from a level camera and from one that looks down. Each card may be no darker than
/// the ground by more than [`OPEN_STEPS`] steps.
pub fn open_ground() {
    let mut meadow = Meadow::with_screen();
    even_light(&mut meadow);
    floor(&mut meadow, 16.0, Vec3::new(0.0, 0.0, -3.0));
    let cards = [
        coloured(Vec3::new(-0.6, 0.0, -3.0), GRASS, Quat::IDENTITY),
        coloured(Vec3::new(0.6, 0.0, -3.0), DRY, Quat::IDENTITY),
    ];
    for (name, turn, place) in [
        ("level", Quat::IDENTITY, Vec3::new(0.0, 0.5, 0.0)),
        (
            "down",
            Quat::from_rotation_x(-0.52),
            Vec3::new(0.0, 2.5, 0.5),
        ),
    ] {
        look(&mut meadow, turn);
        meadow.grass(1, CARD, cards.to_vec());
        word(&mut meadow, "off");
        let with = meadow.picture(place);
        meadow.place().grasses.clear();
        let bare = meadow.picture(place);
        meadow.grass(1, CARD, cards.to_vec());
        word(&mut meadow, "high");
        let on = meadow.picture(place);
        let cards_at = upper(&differ(&bare, &with));
        let middle = side() / 2;
        let grass: Vec<usize> = cards_at
            .iter()
            .copied()
            .filter(|at| at_pixel(*at).1 < middle)
            .collect();
        let dry: Vec<usize> = cards_at
            .iter()
            .copied()
            .filter(|at| at_pixel(*at).1 >= middle)
            .collect();
        // The flat ground in the near field, more than a metre from the cards.
        let ground: Vec<usize> = (side() * 7 / 8..side())
            .flat_map(|row| (0..side()).map(move |column| row * side() + column))
            .filter(|at| light(&bare, &[*at]) > 0.0)
            .collect();
        let of_ground = tell(&format!("{name} ground"), &with, &on, &ground);
        for (who, pixels) in [("grass", &grass), ("dry", &dry)] {
            assert!(
                pixels.len() > 100,
                "{name} {who}: the card covers only {} pixels",
                pixels.len()
            );
            let steps = tell(&format!("{name} {who}"), &with, &on, pixels);
            assert!(
                steps <= of_ground + OPEN_STEPS,
                "{name} {who}: the card is {steps:.2} steps darker where the ground is {of_ground:.2}",
            );
        }
    }
}

/// Open ground with a card whose file gives normals that point up, as a file of grass usually does to light it softly.
/// The prepass must write the normal of the face itself, which no file can change: with the normal of the file the pass
/// takes the card's own pixels for something that covers it, and the card darkens on open ground as it did before the
/// repair. The card may be no darker than the flat ground beside it by more than [`OPEN_STEPS`] steps.
pub fn a_card_whose_file_says_up() {
    let mut meadow = Meadow::with_screen();
    even_light(&mut meadow);
    floor(&mut meadow, 16.0, Vec3::new(0.0, 0.0, -3.0));
    let card = coloured(Vec3::new(0.0, 0.0, -3.0), GRASS, Quat::IDENTITY);
    let place = Vec3::new(0.0, 0.5, 0.0);
    look(&mut meadow, Quat::IDENTITY);
    let pixels = card_pixels(&mut meadow, CARD_UP, card, place);
    let off = meadow.picture(place);
    word(&mut meadow, "high");
    let on = meadow.picture(place);
    // The flat ground in the near field, more than a metre from the card.
    let ground: Vec<usize> = (side() * 7 / 8..side())
        .flat_map(|row| (0..side()).map(move |column| row * side() + column))
        .filter(|at| light(&off, &[*at]) > 0.0)
        .collect();
    let of_ground = tell("ground", &off, &on, &ground);
    let steps = tell("the card whose file says up", &off, &on, &pixels);
    assert!(
        steps <= of_ground + OPEN_STEPS,
        "the card whose file says up is {steps:.2} steps darker where the ground is {of_ground:.2}"
    );
}

/// A card of grass between two walls that reach past it towards the camera, and the same card on open ground in the same
/// place, seen from the same camera. What the shade takes from the upper part of the card in each is printed; then the ground
/// at its foot, with the card there and without it; and then nothing under a lamp.
#[allow(
    clippy::too_many_lines,
    reason = "the alley, the open ground and the lamp are three scenes"
)]
pub fn in_a_corner_and_not_under_a_lamp() {
    let mut meadow = Meadow::with_screen();
    even_light(&mut meadow);
    floor(&mut meadow, 16.0, Vec3::new(0.0, 0.0, -1.0));
    // Two walls that make an alley a twentieth of a metre wider than the card on each side, reaching from behind it to
    // half a metre in front of the camera: what stands beside the card is nearer to the camera than the card is.
    let left = block(
        &mut meadow,
        Vec3::new(0.2, 2.0, 3.0),
        Vec3::new(-0.45, 1.0, -0.5),
        Quat::IDENTITY,
    );
    let right = block(
        &mut meadow,
        Vec3::new(0.2, 2.0, 3.0),
        Vec3::new(0.45, 1.0, -0.5),
        Quat::IDENTITY,
    );
    let card = coloured(Vec3::new(0.0, 0.0, -0.5), GRASS, Quat::IDENTITY);
    let place = Vec3::new(0.0, 0.5, 1.5);
    look(&mut meadow, Quat::IDENTITY);
    meadow.grass(1, CARD, vec![card]);
    word(&mut meadow, "off");
    let with = meadow.picture(place);
    meadow.place().grasses.clear();
    let bare = meadow.picture(place);
    meadow.grass(1, CARD, vec![card]);
    word(&mut meadow, "high");
    let on = meadow.picture(place);
    let card_at = upper(&differ(&bare, &with));
    assert!(
        card_at.len() > 100,
        "the card covers only {} pixels",
        card_at.len()
    );
    let in_alley = tell("in the alley", &with, &on, &card_at);
    assert!(
        in_alley >= IN_THE_ALLEY_STEPS,
        "in the alley the card is only {in_alley:.2} steps darker"
    );
    // The same card on open ground: the walls go, the camera and the card stay, so the same pixels are the card's.
    assert!(meadow.app.world_mut().despawn(left));
    assert!(meadow.app.world_mut().despawn(right));
    word(&mut meadow, "off");
    let open_off = meadow.picture(place);
    word(&mut meadow, "high");
    let open_on = meadow.picture(place);
    let on_open = tell("on open ground", &open_off, &open_on, &card_at);
    assert!(
        on_open <= ON_OPEN_GROUND_STEPS,
        "on open ground the card is {on_open:.2} steps darker"
    );
    assert!(
        in_alley - on_open >= THE_ALLEY_MAKES_STEPS,
        "in the alley {in_alley:.2} steps against {on_open:.2} on open ground"
    );
    // The ground at the foot of the card: with the card standing there the shade takes more from it than without the card,
    // so the shade that the repair leaves is real and not nothing.
    meadow.place().grasses.clear();
    word(&mut meadow, "off");
    let bare_off = meadow.picture(place);
    word(&mut meadow, "high");
    let bare_on = meadow.picture(place);
    let near: Vec<usize> = (side() * 13 / 16..side() * 15 / 16)
        .flat_map(|row| {
            (side() * 11 / 32..side() * 21 / 32).map(move |column| row * side() + column)
        })
        .filter(|at| light(&bare_off, &[*at]) > 0.0)
        .collect();
    let with_plant = share(&open_off, &open_on, &near);
    let without_plant = share(&bare_off, &bare_on, &near);
    println!(
        "at the foot: {with_plant:.4} darker with the card, {without_plant:.4} without it, over {} pixels",
        near.len()
    );
    assert!(
        with_plant - without_plant >= UNDER_THE_PLANT,
        "at the foot {with_plant:.4} with the card against {without_plant:.4} without it"
    );
    // Under a lamp and with no light around, the shade takes nothing from the grass and nothing from the floor: it darkens
    // only the light around, and there is none.
    meadow.place().light.as_mut().unwrap().around = Vec3::ZERO;
    meadow.app.world_mut().insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: 0.0,
        ..GlobalAmbientLight::default()
    });
    meadow.lamp(Vec3::new(0.0, 1.5, 0.5));
    meadow.grass(1, CARD, vec![card]);
    word(&mut meadow, "off");
    // The driver is behind: a new lamp has light in the picture only two frames later, so the first pictures are thrown away.
    for _ in 0..2 {
        meadow.picture(place);
    }
    let off = meadow.picture(place);
    word(&mut meadow, "high");
    let on = meadow.picture(place);
    let lit: Vec<usize> = (0..off.len())
        .filter(|at| off[*at][..3] != [0, 0, 0])
        .collect();
    let brightness = light(&off, &lit);
    println!(
        "under the lamp {} pixels have light, {brightness:.1} of 255 on mean",
        lit.len()
    );
    assert!(lit.len() > 500, "the lamp lights only {} pixels", lit.len());
    assert!(brightness > 20.0, "the lamp lights only {brightness:.1}");
    let changed = lit.iter().filter(|at| off[**at] != on[**at]).count();
    let worst = worst_step(&off, &on, &lit);
    let mean = mean_share(&off, &on, &lit);
    println!(
        "under the lamp {changed} pixels change, at most {worst} steps, and {mean:.4} on mean"
    );
    assert!(
        worst <= STEPS_UNDER_A_LAMP,
        "under the lamp a pixel changes by {worst} steps"
    );
    assert!(
        mean <= MEAN_UNDER_A_LAMP,
        "under the lamp the pixels change by {mean:.4} on mean"
    );
}

/// The pixels of the upper part of a card: with the shade off, the card there and not there, and what differs is the card.
fn card_pixels(meadow: &mut Meadow, model: &str, card: TuftState, place: Vec3) -> Vec<usize> {
    meadow.grass(1, model, vec![card]);
    word(meadow, "off");
    let with = meadow.picture(place);
    meadow.place().grasses.clear();
    let bare = meadow.picture(place);
    meadow.grass(1, model, vec![card]);
    let pixels = upper(&differ(&bare, &with));
    assert!(
        pixels.len() > 100,
        "the card covers only {} pixels",
        pixels.len()
    );
    pixels
}

/// The same card on open ground, seen from a camera that moves by a fraction of a pixel and with a wind that blows while
/// time goes by in small steps. What is compared is the shade that each step adds, on minus off, with the shade that the
/// step before added, at each pixel that stays as it was without the shade: a shade whose pattern jumps from picture to
/// picture crawls, and one that moves with the scene does not. [`GRAIN_STEPS`] and [`SECTORS_STEPS`] say where the bounds
/// come from.
pub fn nothing_crawls() {
    // One pixel at the card, two metres off, is 0.013 metres wide with the angle of the camera of 45 degrees over 128
    // pixels, so a step of the camera is a fifth of one pixel.
    const STEP: f32 = 0.0025;
    let mut meadow = Meadow::with_screen();
    even_light(&mut meadow);
    floor(&mut meadow, 16.0, Vec3::new(0.0, 0.0, -2.0));
    let card = coloured(Vec3::new(0.0, 0.0, -2.0), GRASS, Quat::IDENTITY);
    let eye = Vec3::new(0.0, 0.5, 0.0);
    look(&mut meadow, Quat::IDENTITY);
    let pixels = card_pixels(&mut meadow, CARD, card, eye);
    let mut previous = None;
    for step in 0..4u16 {
        let place = eye + Vec3::new(STEP * f32::from(step), 0.0, 0.0);
        word(&mut meadow, "off");
        let off = meadow.picture(place);
        word(&mut meadow, "high");
        let on = meadow.picture(place);
        compare(
            "camera",
            step,
            &mut previous,
            &off,
            &on,
            &pixels,
            GRAIN_STEPS,
        );
    }
    // The wind blows, and time goes by in small steps. The card is bent already at the first step, so its pixels are
    // asked again.
    meadow.blow(
        Vec2::new(1.0, 0.0),
        0.4,
        std::time::Duration::from_secs_f32(0.5),
    );
    let pixels = card_pixels(&mut meadow, CARD, card, eye);
    let mut previous = None;
    for step in 0..4u16 {
        let time = std::time::Duration::from_secs_f32(0.5 + 0.02 * f32::from(step));
        meadow.blow(Vec2::new(1.0, 0.0), 0.4, time);
        word(&mut meadow, "off");
        let off = meadow.picture(eye);
        word(&mut meadow, "high");
        let on = meadow.picture(eye);
        compare(
            "wind",
            step,
            &mut previous,
            &off,
            &on,
            &pixels,
            SECTORS_STEPS,
        );
    }
}

/// Compares the shade that this step adds with the shade that the step before added, pixel by pixel. A pixel counts where
/// the picture without any shade stays as it was between the two steps, within [`STILL_STEPS`]: there the same surface is
/// seen in the same light, so what changes comes from the shade alone. A pixel at the edge of the card goes over to what
/// is behind it and says nothing about the shade.
fn compare(
    who: &str,
    step: u16,
    previous: &mut Option<(Vec<f32>, Vec<f32>)>,
    off: &[[u8; 4]],
    on: &[[u8; 4]],
    pixels: &[usize],
    bound: f32,
) {
    let take = taken(off, on, pixels);
    let light_off = lights(off, pixels);
    if let Some((before_take, before_light)) = previous.as_ref() {
        let still: Vec<usize> = (0..pixels.len())
            .filter(|at| (before_light[*at] - light_off[*at]).abs() <= STILL_STEPS)
            .collect();
        let at_still = |all: &[f32]| still.iter().map(|at| all[*at]).collect::<Vec<_>>();
        let (mean, worst) = changes(&at_still(before_take), &at_still(&take));
        println!(
            "{who} step {step}: over {} of {} pixels the shade changes {mean:.3} steps on mean and {worst:.1} at worst",
            still.len(),
            pixels.len()
        );
        assert!(
            still.len() * 2 > pixels.len(),
            "{who} step {step}: only {} of {} pixels stay as they were without the shade",
            still.len(),
            pixels.len()
        );
        assert!(
            worst <= bound,
            "{who} step {step}: the shade changes {worst:.1} steps at a pixel that stays as it was without it, and the bound is {bound:.1}"
        );
    }
    *previous = Some((take, light_off));
}
