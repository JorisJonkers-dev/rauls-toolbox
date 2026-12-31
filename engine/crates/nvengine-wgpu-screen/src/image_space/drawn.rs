// SPDX-License-Identifier: GPL-3.0-only

//! What the colours of a place make of cards of which every number is known.
//!
//! Joins this crate with the passes of Bevy and a graphics driver. The numbers to expect are worked out by hand from claim C13
//! of `specs/weather/image-spaces.md`.

use bevy::asset::{Asset, Assets, Handle, uuid_handle};
use bevy::material::AlphaMode;
use bevy::math::Vec2;
use bevy::mesh::{Mesh, Mesh3d, MeshVertexBufferLayoutRef};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::{Shader, ShaderRef};
use bevy::shape::Rectangle;
use bevy::transform::components::Transform;
use nvengine_looks::LOOK;
use nvengine_render::place::{CoverState, Place, ScreenState};
use nvengine_settings::SettingValue;
use nvengine_wgpu_screen::eye::{AUTO_EXPOSURE, BLOOM, SATURATION};
use nvengine_wgpu_screen::image_space::COLOUR_FILTER;
use nvengine_wgpu_seam::ReadyMaterialPlugin;
use nvengine_wgpu_seam::mixture;

use super::eye::{Shown, differ, light, of_a_place};

type Numbers = [f32; 3];

const GREY: Numbers = [0.5; 3];

/// The look of a place that changes nothing.
fn neutral() -> ScreenState {
    of_a_place()
}

fn cover(colour: Numbers, share: f32) -> CoverState {
    CoverState {
        colour: colour.into(),
        share,
    }
}

/// The light of a number of a screen, which can be brighter than white.
fn lit(number: f32) -> f32 {
    if number <= 0.04045 {
        number / 12.92
    } else {
        ((number + 0.055) / 1.055).powf(2.4)
    }
}

impl Shown {
    fn looks(&mut self, screen: Option<ScreenState>) {
        self.0.world_mut().resource_mut::<Place>().screen = screen;
    }

    /// The numbers that a card shows with this look.
    fn card(&mut self, card: Numbers, screen: ScreenState) -> Numbers {
        self.show(move |_, _| card.map(lit));
        self.looks(Some(screen));
        let [red, green, blue, _] = self.picture()[0];
        [red, green, blue].map(|step| f32::from(step) / 255.0)
    }
}

#[track_caller]
fn is(shown: Numbers, expected: Numbers, what: &str) {
    let far = shown
        .iter()
        .zip(expected)
        .map(|(one, two)| (one - two).abs());
    // A step of the screen and a half.
    let is_near = far.fold(0.0, f32::max) < 1.5 / 255.0;
    assert!(is_near, "{what}: {shown:?} for {expected:?}");
}

pub fn drawn() {
    let mut shown = Shown::beside(|app| {
        app.add_plugins(ReadyMaterialPlugin::<Glass>::default());
    });
    // The pass asks for its shader while it draws, so its first picture is without it.
    shown.looks(Some(ScreenState {
        brightness: 0.5,
        ..neutral()
    }));
    let _ = shown.picture();
    shown.all_off();
    for (name, step) in [
        (
            "a look without a change changes no pixel",
            nothing as fn(&mut _),
        ),
        ("each number does its own", each),
        ("they come in one order", order),
        ("what is brighter than white can come back", bright),
        ("the player has as much of the tint as he wants", filter),
        ("the eye does not see the colours of a place", eye),
        ("glass is mixed alike with a look and without one", glass),
    ] {
        println!("{name}");
        step(&mut shown);
        shown.all_off();
    }
}

fn nothing(shown: &mut Shown) {
    // Whole steps of the screen, all of them with the first two colours, and some light above white with the third. A light that is
    // half way between two steps goes to either by the last digit, and the way through the numbers can change that one.
    let step = |step: u32| lit(f32::from(u16::try_from(step).unwrap()) / 255.0);
    shown.show(|x, y| [step(2 * x), step(2 * y + 1), step(3 * u32::midpoint(x, y))]);
    let before = shown.picture();
    shown.looks(Some(neutral()));
    assert_eq!(differ(&shown.picture(), &before), 0);
    shown.looks(Some(ScreenState {
        brightness: 0.5,
        ..neutral()
    }));
    assert!(differ(&shown.picture(), &before) > 10_000);
    shown.looks(None);
    assert_eq!(differ(&shown.picture(), &before), 0, "something stayed");
}

fn each(shown: &mut Shown) {
    let base = neutral;
    let orange = cover([1.0, 0.5, 0.0], 0.5);
    for (what, card, screen, expected) in [
        (
            "without saturation",
            [1.0, 0.0, 0.0],
            ScreenState {
                saturation: 0.0,
                ..base()
            },
            [0.2126; 3],
        ),
        (
            // The brightness of the card is 0.514, and each colour is twice as far away from it.
            "twice the saturation",
            [0.6, 0.5, 0.4],
            ScreenState {
                saturation: 2.0,
                ..base()
            },
            [0.686, 0.486, 0.286],
        ),
        (
            "half of an orange tint",
            GREY,
            ScreenState {
                tint: orange.clone(),
                ..base()
            },
            [0.5, 0.375, 0.25],
        ),
        (
            // It leaves dark what is dark, as a colour that lies on the picture would not.
            "the same on black",
            [0.0; 3],
            ScreenState {
                tint: orange,
                ..base()
            },
            [0.0; 3],
        ),
        (
            "half as bright again",
            [0.5, 0.2, 0.1],
            ScreenState {
                brightness: 1.5,
                ..base()
            },
            [0.75, 0.3, 0.15],
        ),
        (
            "twice as far from a quarter",
            [0.5, 0.25, 0.2],
            ScreenState {
                contrast: 2.0,
                contrast_middle: 0.25,
                ..base()
            },
            [0.75, 0.25, 0.15],
        ),
        (
            "darker than black is black",
            [0.3, 0.1, 0.0],
            ScreenState {
                contrast: 2.0,
                contrast_middle: 0.25,
                ..base()
            },
            [0.35, 0.0, 0.0],
        ),
        (
            "half of a blue on it",
            GREY,
            ScreenState {
                fade: cover([0.0, 0.0, 1.0], 0.5),
                ..base()
            },
            [0.25, 0.25, 0.75],
        ),
    ] {
        is(shown.card(card, screen), expected, what);
    }
}

fn order(shown: &mut Shown) {
    let screen = ScreenState {
        contrast: 2.0,
        contrast_middle: 0.25,
        brightness: 1.5,
        ..neutral()
    };
    // The other way round it would be 0.375.
    let what = "the contrast after the brightness";
    is(shown.card([0.25; 3], screen), [0.5; 3], what);
    let screen = ScreenState {
        saturation: 0.0,
        tint: cover([1.0, 0.5, 0.0], 0.5),
        ..neutral()
    };
    let what = "the tint after the saturation";
    is(shown.card(GREY, screen), [0.5, 0.375, 0.25], what);
}

fn bright(shown: &mut Shown) {
    let screen = ScreenState {
        brightness: 0.5,
        ..neutral()
    };
    let what = "half of one and a half";
    is(
        shown.card([1.5, 1.5, 0.5], screen),
        [0.75, 0.75, 0.25],
        what,
    );
    // A number that no picture has.
    shown.show(|_, _| [f32::INFINITY, 0.0, 0.5]);
    let pixel = shown.picture()[0];
    assert!(pixel[0] == 255 && pixel[1] == 0, "{pixel:?}");
}

fn filter(shown: &mut Shown) {
    let tinted = || ScreenState {
        tint: cover([1.0, 0.5, 0.0], 0.5),
        ..neutral()
    };
    for (percent, expected) in [
        (100, [0.5, 0.375, 0.25]),
        (50, [0.5, 0.4375, 0.375]),
        (0, GREY),
    ] {
        shown.set(COLOUR_FILTER.name(), SettingValue::Integer(percent));
        let what = format!("{percent} percent of the tint");
        is(shown.card(GREY, tinted()), expected, &what);
    }
    // What else a place says stays.
    let dark = ScreenState {
        brightness: 0.5,
        ..tinted()
    };
    is(
        shown.card(GREY, dark),
        [0.25; 3],
        "the brightness of the place",
    );

    // The colours of the player come over those of the place, so with a saturation of -100 no colour is left.
    shown.set(COLOUR_FILTER.name(), SettingValue::Integer(100));
    shown.set(SATURATION.name(), SettingValue::Integer(-100));
    let [red, _, blue] = shown.card(GREY, tinted());
    assert!((red - blue).abs() < 1.5 / 255.0, "{red} {blue}");
}

/// The eye adapts to the light of the place, and a place that is made brighter by its look is seen brighter.
fn eye(shown: &mut Shown) {
    shown.set(AUTO_EXPOSURE.name(), SettingValue::Bool(true));
    shown.show(|_, _| [lit(0.3); 3]);
    let mut seen = |brightness| {
        shown.looks(Some(ScreenState {
            brightness,
            ..neutral()
        }));
        shown.at_rest()
    };
    let [plain, brighter] = [1.0, 2.0].map(&mut seen);
    let expected = lit(0.6) / lit(0.3);
    println!("  {plain} and {brighter} for a look that is {expected} times as bright");
    assert!((brighter / plain / expected - 1.0).abs() < 0.05);
    assert!(light(255) > brighter);
}

const GLASS: Handle<Shader> = uuid_handle!("2f0f7b0a-6e0b-4b57-9f0e-0c3b7a4a9d11");

/// So much of the number of a card is that of the white glass before it.
const SHARE: f32 = 0.1;

/// White glass. It is mixed as everything of this engine that is seen through.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Glass {}

impl Material for Glass {
    fn fragment_shader() -> ShaderRef {
        GLASS.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        mixture::draw(descriptor, key.mesh_key);
        Ok(())
    }
}

/// Glass, smoke and beams of light are mixed the same way in each style, whether the place has a look of the screen or none. They were
/// far too thick in a room without one.
fn glass(shown: &mut Shown) {
    let shader = format!(
        "import nvengine_wgpu_seam::mixture::mixture::mixed;\n\
         @fragment fn fragment() -> @location(0) vec4<f32> {{ return vec4(mixed(vec3(1.0)), {SHARE:?}); }}"
    );
    let world = shown.0.world_mut();
    let shader = Shader::from_wesl(shader, "embedded://glass.wesl");
    let mut shaders = world.resource_mut::<Assets<Shader>>();
    shaders.insert(&GLASS, shader).unwrap();
    let mesh = Mesh::from(Rectangle::from_size(Vec2::splat(4.0)));
    let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
    let material = world.resource_mut::<Assets<Glass>>().add(Glass {});
    let before_the_cards = Transform::from_xyz(0.0, 0.0, -0.5);
    let glass = world.spawn((Mesh3d(mesh), MeshMaterial3d(material), before_the_cards));
    let glass = glass.id();
    for number in [0.0, 0.2, 0.7] {
        let card = [number; 3];
        for style in ["original", "enhanced"] {
            shown.set(LOOK.name(), SettingValue::Text(style.to_owned()));
            // Both ask the look of the place how much of them there is.
            shown.set(AUTO_EXPOSURE.name(), SettingValue::Bool(false));
            shown.set(BLOOM.name(), SettingValue::Text("off".to_owned()));
            let with = shown.card(card, neutral());
            shown.looks(None);
            let [red, green, blue, _] = shown.picture()[0];
            let without = [red, green, blue].map(|step| f32::from(step) / 255.0);
            is(without, with, &format!("{number} in the style {style}"));
            if style == "original" {
                let mixed = number * (1.0 - SHARE) + SHARE;
                is(without, [mixed; 3], "by its number");
            }
        }
    }
    shown.0.world_mut().despawn(glass);
}
