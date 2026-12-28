// SPDX-License-Identifier: GPL-3.0-only

//! What the eye makes of pictures of which every pixel is known: cards, ramps, and a white square on black.
//!
//! Joins this crate with the passes of Bevy and a graphics driver. What a shader does is nowhere else.

mod bench;

use std::f32::consts::{FRAC_PI_2, PI};
use std::time::Duration;

use bevy::app::App;
use bevy::asset::{Assets, RenderAssetUsages};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::math::Quat;
use bevy::mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology};
use bevy::pbr::{MeshMaterial3d, ScreenSpaceTransmission, StandardMaterial};
use bevy::time::TimeUpdateStrategy;
use nvengine_looks::{LOOK, Look, LooksPlugins};
use nvengine_render::CameraState;
use nvengine_render::place::{BloomState, CoverState, EyeState, Place, ScreenState};
use nvengine_settings::{SettingValue, Settings};
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_screen::eye::{
    AUTO_EXPOSURE, BLOOM, BLOOM_STRENGTH, BRIGHTNESS, COLOUR_TEMPERATURE, CONTRAST, DITHERING,
    SATURATION, TONE_MAPPING,
};
use nvengine_wgpu_seam::SceneCamera;
use nvengine_wgpu_seam::alone::{self, SIDE};

type Light = [f32; 3];

/// A sheet that fills the picture, on which each pixel has its own colour.
#[derive(Component)]
// state: presentation
struct Sheet;

pub(super) struct Shown(pub(super) App);

impl Shown {
    pub(super) fn new() -> Self {
        Self::beside(|_| ())
    }

    /// The same with these parts, because none can come later.
    pub(super) fn beside(parts: impl FnOnce(&mut App)) -> Self {
        let mut app = alone::app();
        parts(&mut app);
        app.add_plugins((LooksPlugins, ScreenPlugins))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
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

    pub(super) fn set(&mut self, name: &str, value: SettingValue) {
        choose(&mut self.0, name, Some(value));
    }

    fn word(&mut self, name: &str, word: &str) {
        self.set(name, text(word));
    }

    /// Puts all of these back to what a new player has, and takes away what a place says.
    pub(super) fn all_off(&mut self) {
        for name in [
            LOOK.name(),
            BLOOM.name(),
            BLOOM_STRENGTH.name(),
            AUTO_EXPOSURE.name(),
            TONE_MAPPING.name(),
            DITHERING.name(),
            BRIGHTNESS.name(),
            CONTRAST.name(),
            SATURATION.name(),
            COLOUR_TEMPERATURE.name(),
        ] {
            choose(&mut self.0, name, None);
        }
        self.0.insert_resource(Place::default());
    }

    /// Shows this light, where 1 is the white of a screen, for the pixel so far from the left and from the top.
    pub(super) fn show(&mut self, light: impl Fn(u32, u32) -> Light) {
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

    pub(super) fn picture(&mut self) -> Vec<[u8; 4]> {
        alone::picture(&mut self.0)
    }

    /// The light of one pixel in the middle after seven and a half seconds, when the eye is almost at rest.
    pub(super) fn at_rest(&mut self) -> f32 {
        for _ in 0..30 {
            self.0.update();
        }
        self.middle()
    }

    fn middle(&mut self) -> f32 {
        light(self.picture()[at(SIDE / 2, SIDE / 2)][1])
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

/// So much time goes by from one picture to the next.
const FRAME: Duration = Duration::from_millis(250);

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
pub(super) fn light(step: u8) -> f32 {
    let step = f32::from(step) / 255.0;
    if step <= 0.04045 {
        step / 12.92
    } else {
        ((step + 0.055) / 1.055).powf(2.4)
    }
}

/// The step of a screen for some light, with what lies between two of them.
fn to_step(light: f32) -> f32 {
    let step = if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    };
    step * 255.0
}

/// How many pixels of two pictures are not the same to the last bit.
pub(super) fn differ(one: &[[u8; 4]], other: &[[u8; 4]]) -> usize {
    one.iter()
        .zip(other)
        .filter(|(one, other)| one != other)
        .count()
}

/// All light of a picture, as a part of a white one.
fn sum(picture: &[[u8; 4]]) -> f32 {
    let all: f32 = picture.iter().map(|pixel| light(pixel[1])).sum();
    all * part(1) * part(1)
}

pub fn drawn() {
    if bench::is_asked() {
        return bench::day_in_a_minute();
    }
    let mut shown = Shown::new();
    for (name, step) in [
        ("nothing stays when all is off", nothing_stays as fn(&mut _)),
        ("a film cuts nothing and keeps a colour", film),
        ("a slow ramp has no steps", dithering),
        ("what is bright glows, and the rest does not", glow),
        ("the eye comes to rest", eye),
        ("what goes out of sight as the eye goes off is gone", turned),
        ("each colour setting does its own", colours),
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
    for name in [BRIGHTNESS, CONTRAST, SATURATION, COLOUR_TEMPERATURE] {
        shown.set(name.name(), SettingValue::Integer(20));
    }
    let _ = shown.at_rest();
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

    // A pale colour gets no darker in any part when more light comes, so clouds and sand in the sun keep their shape. One that is
    // half as pale is at most a little so.
    shown.show(|x, _| [ramp(x), ramp(x) * 0.8, ramp(x) * 0.55]);
    let sand = shown.picture();
    for part in [0, 1, 2] {
        let row: Vec<u8> = (0..SIDE).map(|x| sand[at(x, 0)][part]).collect();
        assert!(row.is_sorted(), "{part}: {row:?}");
        let [white, twice] = [row[at(SIDE / 4, 0)], row[at(SIDE / 2, 0)]];
        assert!(part == 0 || twice > white + 9, "{part}: {row:?}");
    }

    // More light than the picture has a number for is as bright as a screen can be.
    shown.show(|x, _| [if x % 2 == 0 { f32::INFINITY } else { 0.5 }, 0.0, 0.0]);
    let lamp = shown.picture()[at(2, 2)];
    assert!(lamp[0] == 255 && lamp[1] > 200, "{lamp:?}");
}

fn dithering(shown: &mut Shown) {
    // Dark as at night, and in the middle. There are more than ten pixels for each step of the screen.
    for (dark, bright) in [(0.0, 0.003), (0.2, 0.21)] {
        let step = |x: u32| to_step(dark + (bright - dark) * part(x));
        // How far the middle of a small square is from the right one, in steps.
        let farthest = |shown: &mut Shown| {
            let picture = shown.picture();
            let far = (0..SIDE - 8).map(|left| {
                let small = pixels().filter(|(x, y)| (left..left + 8).contains(x) && *y < 8);
                let (seen, right) = small.fold((0.0, 0.0), |(seen, right), (x, y)| {
                    let seen_here = f32::from(picture[at(x, y)][2]);
                    (seen + seen_here / 64.0, right + step(x) / 64.0)
                });
                (seen - right).abs()
            });
            far.fold(0.0, f32::max)
        };
        shown.show(|x, _| [dark + (bright - dark) * part(x); 3]);
        let before = farthest(shown);
        shown.set(DITHERING.name(), SettingValue::Bool(true));
        let after = farthest(shown);
        println!("  up to {before} steps from the right colour without it, and {after} with it");
        assert!(before > 0.18 && after < 0.1, "{before} {after}");
        shown.all_off();
    }

    // All 256 steps of a screen as small cards.
    let step = |x: u32, y: u32| u8::try_from(y / 8 * 16 + x / 8).unwrap();
    shown.show(|x, y| [light(step(x, y)); 3]);
    shown.set(DITHERING.name(), SettingValue::Bool(true));
    let cards = shown.picture();
    for (x, y) in pixels() {
        let want = step(x, y);
        assert_eq!(cards[at(x, y)], [want, want, want, 255], "{x} {y}");
    }
}

/// Another look while the player turns: the sheet goes out of sight in the very frame in which the eye goes off.
fn turned(shown: &mut Shown) {
    let turn = |shown: &mut Shown, angle: f32| {
        let mut camera = shown.0.world_mut().resource_mut::<CameraState>();
        camera.rotation = Quat::from_rotation_y(angle);
    };
    shown.show(|_, _| [0.5; 3]);
    // Water that bends what is behind it is on a list of its own. It comes first, so that the sheet is as before in the end.
    for bends in [true, false] {
        let world = shown.0.world_mut();
        let mut paints = world.resource_mut::<Assets<StandardMaterial>>();
        for (_, paint) in paints.iter_mut() {
            paint.specular_transmission = if bends { 1.0 } else { 0.0 };
        }
        if bends {
            let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
            let camera = cameras.single(world).unwrap();
            let copies = ScreenSpaceTransmission::default();
            world.entity_mut(camera).insert(copies);
        }
        shown.set(AUTO_EXPOSURE.name(), SettingValue::Bool(true));
        let _ = shown.picture();
        turn(shown, PI);
        shown.all_off();
        let behind = shown.picture();
        let is_gone = behind.iter().all(|pixel| *pixel == [0, 0, 0, 255]);
        assert!(is_gone, "bends: {bends}");
        turn(shown, 0.0);
        let again = shown.middle();
        assert!((again - 0.5).abs() < 0.01, "bends: {bends}, {again}");
    }
}

/// What a place says about the screen.
fn place(shown: &mut Shown, eye: EyeState, bloom: BloomState) {
    let mut place = shown.0.world_mut().resource_mut::<Place>();
    place.screen = Some(ScreenState {
        eye,
        bloom,
        ..of_a_place()
    });
}

/// The look of a place that says of the eye and the glow what most places say, and changes no colour.
pub(super) fn of_a_place() -> ScreenState {
    let nothing = CoverState {
        colour: [0.0; 3].into(),
        share: 0.0,
    };
    ScreenState {
        eye: EYE,
        bloom: PLACE_GLOW,
        saturation: 1.0,
        contrast: 1.0,
        contrast_middle: 0.5,
        brightness: 1.0,
        tint: nothing.clone(),
        fade: nothing,
        blur: 0.0,
        double: 0.0,
        from_middle: None,
        focus: None,
    }
}

const EYE: EyeState = EyeState {
    speed: 0.9,
    goal: 1.0,
    most: 1.0,
};
const PLACE_GLOW: BloomState = BloomState {
    radius: 7.0,
    from: 0.35,
    strength: 1.5,
};

fn glow(shown: &mut Shown) {
    let square = |brightness: f32| {
        move |x: u32, y: u32| {
            let is_in = |at: u32| at.abs_diff(SIDE / 2) < 5;
            [if is_in(x) && is_in(y) {
                brightness
            } else {
                0.0
            }; 3]
        }
    };
    // The light so many pixels beside the middle.
    let beside = |picture: &[[u8; 4]], far: u32| light(picture[at(SIDE / 2 + far, SIDE / 2)][1]);
    // Twice as bright as white.
    shown.show(square(2.0));
    let before = shown.picture();
    let strength = |shown: &mut Shown, strength| {
        shown.set(BLOOM_STRENGTH.name(), SettingValue::Integer(strength));
        let picture = shown.picture();
        let glow = [8, 20].map(|far| beside(&picture, far));
        (glow, sum(&picture) / sum(&before))
    };
    shown.word(BLOOM.name(), "enhanced");
    assert_eq!(strength(shown, 0), ([0.0; 2], 1.0));
    let ([near, far], more) = strength(shown, 50);
    let ([nearer, farther], most) = strength(shown, 100);
    println!("  a square of 9: {near} at 8 pixels and {far} at 20, {more} times the light");
    println!("  at 100: {nearer} and {farther}, {most} times");
    assert!(near > 0.002 && near < 0.1 && far < near / 2.0);
    assert!(nearer > 2.0 * near && farther > far);
    assert!(more > 1.0 && more < 1.5, "{more}");

    // By day a white wall does not glow.
    shown.show(square(1.0));
    assert_eq!(differ(&shown.picture(), &before), 0, "a white wall glows");

    // Without the numbers of a place `original` is the picture without a glow.
    shown.word(BLOOM.name(), "original");
    assert_eq!(differ(&shown.picture(), &before), 0, "nothing says how");
    place(shown, EYE, PLACE_GLOW);
    let wide = shown.picture();
    let narrow = BloomState {
        radius: 2.0,
        ..PLACE_GLOW
    };
    place(shown, EYE, narrow);
    let narrow = shown.picture();
    let more_than_white = BloomState {
        from: 1.5,
        ..PLACE_GLOW
    };
    place(shown, EYE, more_than_white);
    assert_eq!(
        differ(&shown.picture(), &before),
        0,
        "white is bright enough"
    );
    let [wide, narrow] = [wide, narrow].map(|picture| beside(&picture, 8));
    println!("  as the place says: {wide} for a wide one and {narrow} for a narrow one");
    assert!(wide > 0.003 && narrow < 0.7 * wide);
}

fn eye(shown: &mut Shown) {
    shown.set(AUTO_EXPOSURE.name(), SettingValue::Bool(true));
    // A dark card is half as bright again afterwards, and a bright one keeps more than half.
    for (card, least, most) in [(0.02, 1.35, 1.55), (0.177, 0.9, 1.1), (0.8, 0.6, 0.72)] {
        shown.show(|_, _| [card; 3]);
        let seen = shown.at_rest() / card;
        println!("  a card of {card} is seen {seen} times as bright");
        assert!(seen > least && seen < most, "{card}: {seen}");
    }

    // A place moves that: twice the brightness is one stop, of which the eye goes its share, and it can be faster.
    let card = 0.177;
    shown.show(|_, _| [card; 3]);
    let seen = [1.0, 2.0].map(|goal| {
        place(shown, EyeState { goal, ..EYE }, PLACE_GLOW);
        shown.at_rest() / card
    });
    println!("  a card of {card} is seen {seen:?} times as bright with a goal of 1 and of 2");
    assert!(seen[0] > 0.88 && seen[0] < 1.1);
    assert!(seen[1] > 1.2 * seen[0] && seen[1] < 1.35 * seen[0]);

    let seconds = [0.9, 3.6].map(|speed| {
        place(shown, EyeState { speed, ..EYE }, PLACE_GLOW);
        shown.show(|_, _| [1.0; 3]);
        let _ = shown.at_rest();
        shown.show(|_, _| [0.02; 3]);
        let mut frames = 0;
        while shown.middle() < 0.026 {
            frames += 1;
            assert!(frames < 80, "it comes to rest");
        }
        FRAME.as_secs_f32() * part(frames) / part(1)
    });
    println!(
        "  from white to 0.02 in {seconds:?} seconds with the usual speed and four times that"
    );
    assert!(seconds[0] > 2.5 * seconds[1] && seconds[0] < 10.0);
}

fn colours(shown: &mut Shown) {
    // Whatever measured the brightness before is gone, or it would change these.
    shown.show(|_, _| [0.25, 0.2, 0.15]);
    let mut seen = |key: &str, value| {
        shown.set(key, SettingValue::Integer(value));
        let [red, green, blue, _] = shown.picture()[0].map(light);
        shown.set(key, SettingValue::Integer(0));
        [red, green, blue]
    };
    let [red, green, blue] = seen(BRIGHTNESS.name(), 0);
    let near = |one: f32, other: f32| (one - other).abs() < 0.01;
    let bright = seen(BRIGHTNESS.name(), 100);
    assert!(near(bright[0], 2.0 * red) && near(bright[2], 2.0 * blue));
    let dark = seen(BRIGHTNESS.name(), -100);
    assert!(near(dark[1], green / 2.0), "{dark:?}");
    let grey = seen(SATURATION.name(), -100);
    assert!(near(grey[0], grey[2]) && near(grey[1], green), "{grey:?}");
    let strong = seen(SATURATION.name(), 100);
    assert!(strong[0] - strong[2] > 1.5 * (red - blue), "{strong:?}");
    let warm = seen(COLOUR_TEMPERATURE.name(), 100);
    let cold = seen(COLOUR_TEMPERATURE.name(), -100);
    assert!(warm[0] / warm[2] > 1.2 * red / blue, "{warm:?}");
    assert!(cold[0] / cold[2] < 0.8 * red / blue, "{cold:?}");
    let hard = seen(CONTRAST.name(), 100);
    let soft = seen(CONTRAST.name(), -100);
    println!("  contrast: {soft:?} {hard:?}, warm: {warm:?}, cold: {cold:?}");
    assert!(hard[0] / hard[2] > red / blue && soft[0] / soft[2] < red / blue);
    // The middle stays where it is, and black stays black.
    assert!(
        near(hard[1], green) && near(soft[1], green),
        "{hard:?} {soft:?}"
    );
    shown.show(|_, _| [0.0; 3]);
    for contrast in [-100, 100] {
        shown.set(CONTRAST.name(), SettingValue::Integer(contrast));
        assert_eq!(shown.picture()[0], [0, 0, 0, 255]);
    }
}
