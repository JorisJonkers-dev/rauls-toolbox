// SPDX-License-Identifier: GPL-3.0-only

//! The colours of a place: how strong they are, how far bright and dark are apart, how bright everything is, and the tint that
//! makes a desert warm.
//!
//! An image space of the game says them, and the weather changes them in the course of a day. The scene has them as they are at
//! the moment of the frame, in [`ScreenState`]. A place without one has the picture as it is, to the last bit.
//!
//! **What the numbers do** is in `image_space.wesl` and nowhere else. It is one of three formulas that were tried, chosen by the
//! picture: claim C13 of `specs/weather/image-spaces.md`, a `[hypothesis]` with the request `image-space-curve`.
//!
//! **When.** After the glow and before what the eye and a film make of the picture. So a colour that is brighter than white is
//! still that here, a darker contrast brings it back, and the brightness of the player comes on top.
//!
//! It belongs to the original look and is no addition, so it is always on. The player can have less of the tint, with
//! [`COLOUR_FILTER`].

mod pass;

use bevy::app::{App, Update};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::math::Vec4;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use nvengine_render::Scene;
use nvengine_render::place::{CoverState, ScreenState};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, SceneCamera};

use crate::Effect;

/// How much of the tint of a place is seen, in percent. 100 is what the game has.
pub const COLOUR_FILTER: SettingKey<i64> = SettingKey::new("graphics.colour-filter");

/// Adds the setting, the system and the pass.
pub fn register(app: &mut App) -> Vec<Effect> {
    declare(
        app,
        [SettingDef::number(
            COLOUR_FILTER,
            "Colour filter",
            "How strong the tint is that the game gives to a place: the orange of the Mojave, the green of the Capital \
             Wasteland, and that of many rooms. 100 is as in the game, and 0 leaves the colours as they are.",
            0..=100,
            100,
        )],
    );
    pass::add(app);
    app.add_systems(Update, equip.in_set(PartSystems));
    vec![Effect {
        switch: COLOUR_FILTER.name(),
        passes: |_| Some(&[pass::PASS]),
        // Only a place that has these colours needs something of the camera, and `needs` says when.
        needs: CameraNeeds::default(),
    }]
}

/// Whether the camera has to keep what is brighter than white for the look of this place.
#[must_use]
pub fn needs(scene: &Scene) -> bool {
    scene.frame().place.screen.is_some()
}

/// The colours of the place of the camera, as the shader gets them. The names are those of `Colours` in `image_space.wesl`.
///
/// It is on the camera only while the place changes something.
#[derive(Component, ExtractComponent, ShaderType, Debug, Clone, Copy, PartialEq)]
#[extract_app(bevy::render::RenderApp)]
// state: presentation
pub struct Colours {
    /// The colour and, last, its share.
    tint: Vec4,
    fade: Vec4,
    saturation: f32,
    contrast: f32,
    contrast_middle: f32,
    brightness: f32,
}

impl Colours {
    /// Those of a place with so much of its tint, from 0 to 1. Nothing when they change nothing.
    fn of(screen: &ScreenState, filter: f32) -> Option<Self> {
        let cover = |CoverState { colour, share }: &CoverState, part: f32| {
            let share = (share * part).clamp(0.0, 1.0);
            // A colour of which nothing is seen is no difference.
            if share > 0.0 {
                colour.extend(share)
            } else {
                Vec4::ZERO
            }
        };
        let colours = Self {
            tint: cover(&screen.tint, filter),
            fade: cover(&screen.fade, 1.0),
            saturation: screen.saturation,
            contrast: screen.contrast,
            contrast_middle: screen.contrast_middle,
            brightness: screen.brightness,
        };
        let neutral = Self {
            tint: Vec4::ZERO,
            fade: Vec4::ZERO,
            saturation: 1.0,
            contrast: 1.0,
            brightness: 1.0,
            ..colours
        };
        let numbers = [
            colours.saturation,
            colours.contrast,
            colours.contrast_middle,
            colours.brightness,
        ];
        let is_sound = numbers.iter().all(|number| number.is_finite())
            && colours.tint.is_finite()
            && colours.fade.is_finite();
        (is_sound && colours != neutral).then_some(colours)
    }
}

/// Puts the colours of the place on the camera when they are other ones than before, and takes them off again.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn equip(
    mut commands: Commands<'_, '_>,
    cameras: Query<'_, '_, (Entity, Option<&Colours>), With<SceneCamera>>,
    settings: Res<'_, Settings>,
    scene: Res<'_, Scene>,
) {
    #[expect(clippy::cast_precision_loss, reason = "it is at most 100")]
    let filter = settings.get(COLOUR_FILTER) as f32 / 100.0;
    let screen = scene.frame().place.screen.as_ref();
    let colours = screen.and_then(|screen| Colours::of(screen, filter));
    for (camera, before) in &cameras {
        if colours.as_ref() == before {
            continue;
        }
        match colours {
            Some(colours) => commands.entity(camera).insert(colours),
            None => commands.entity(camera).remove::<Colours>(),
        };
    }
}
