// SPDX-License-Identifier: GPL-3.0-only

//! Shade in the corners of a place: where two surfaces meet, less of the light around reaches them, so they are darker, and a
//! thing has a dark line where it stands on the ground.
//!
//! Bevy has it as screen space ambient occlusion, [`ScreenSpaceAmbientOcclusion`]: three passes that read the depths and the
//! normals of the picture, timed under the one name [`PASS`]. It darkens only the light around and never the light of a lamp:
//! of what a surface gives back, the part of the light around is multiplied by the occlusion in the `light.wesl` of the seam,
//! and what a lamp or the sun gives is not. A thing that stands far in front of a wall darkens the wall within the radius
//! around its outline: Bevy's passes look for occluders in the screen and do not reject the samples that land on the thing
//! itself. The plants read the same occlusion in their own shader, as the ground does; what is blended, such as glass, writes
//! no depth and gets none.
//!
//! The shade needs the depths and the normals of the camera, which `camera::lend` lends only while it is on, and no smoothing by
//! samples: Bevy draws it only with `Msaa::Off`. With samples asked the setting does nothing and costs nothing. Nor is it drawn
//! while the world is drawn smaller than the window ([`RENDER_SCALE`] below 100): Bevy's passes then read the view at the full
//! size while the prepass fills only the smaller part, and Bevy offers no way to tell them the smaller size, so the shade would
//! lie at the wrong places. On a card without five storage textures in a stage Bevy draws no shade at all and says so; the same
//! question is asked where the camera is equipped and where the effect is asked what it draws and counts. What the shade costs
//! counts the prepass of the depths and the normals only while nothing else that is on needs them and no part asks for them,
//! which is asked in one place for all folders. Bevy draws the depths and the normals in one pass and times it under one name,
//! so that time cannot be split between what drew it: in the game the sky and the water ask for the depths, the prepass is
//! drawn with or without the shade, and what shows beside the setting is the time of the three passes of the shade alone.
//!
//! Shade at contact is not here yet. Bevy's contact shadows live only in the lighting of Bevy's own material, and the surfaces of
//! a place are lit by the `light.wesl` of the seam, which does not call it, so they would shade no floor and no wall. Their rays
//! are also jittered anew in every frame, which crawls without the smoothing over time that #610 brings.

use bevy::app::{App, Update};
use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, With};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::pbr::{ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel};
use bevy::render::renderer::RenderDevice;
use bevy::render::view::Msaa;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, SceneCamera};

use crate::Effect;
use crate::measure::{Ask, add_ask};
use crate::sharp::anti_aliasing::ANTI_ALIASING;
use crate::sharp::render_scale::RENDER_SCALE;

/// How strong the shade in corners is: one of the words of [`STEPS`].
pub const AMBIENT_OCCLUSION: SettingKey<String> = SettingKey::new("graphics.ambient-occlusion");

/// The words of the setting, each with the step of Bevy's that it gives. `off` gives none.
const STEPS: [(&str, Option<ScreenSpaceAmbientOcclusionQualityLevel>); 4] = [
    ("off", None),
    ("low", Some(ScreenSpaceAmbientOcclusionQualityLevel::Low)),
    ("high", Some(ScreenSpaceAmbientOcclusionQualityLevel::High)),
    (
        "highest",
        Some(ScreenSpaceAmbientOcclusionQualityLevel::Ultra),
    ),
];

/// The name under which Bevy times its three passes.
const PASS: &str = "ssao";

/// The name under which Bevy times the prepass of the depths and the normals, which the shade switches on.
const PREPASS: &str = "early prepass";

/// The passes the shade draws, and the one that is drawn for what it needs of the camera.
const ONLY: &[&str] = &[PASS];
const FOR_NEEDS: &[&str] = &[PREPASS];

/// The setting, its line for the looks, and the effect.
pub fn register(app: &mut App) -> Vec<Effect> {
    let about = "Where two surfaces meet, less of the light around reaches, so a corner is darker and a thing has a dark line \
                 where it stands on the ground. It darkens only the light around, never the light of a lamp. It does nothing \
                 while edges are smoothed by samples (MSAA), nor while the world is drawn smaller than the window (render scale \
                 below 100). What is blended, such as glass, gets none.";
    declare(
        app,
        [SettingDef::choice(
            AMBIENT_OCCLUSION,
            "Shade in corners",
            about,
            &STEPS.map(|(word, _)| word),
            STEPS[0].0,
        )
        .graphics_addition()],
    );
    // In the enhanced look the shade is off at the step Low, as the table of the design says, `low` at Medium and at
    // High, and `highest` with Ultra. High is the step of a new installation, and `high` there would cost 0.37 to
    // 0.50 ms on a Radeon RX 7900 XTX at 1920 by 1080 in the crowded cell, two runs, where `low` costs 0.17 ms: the
    // default stays below the aim of a quarter of a millisecond only with `low`, so the table gives `low` at High and
    // says why. Measured, two runs: low 0.17 ms, high 0.37 and 0.50 ms, highest 0.88 and 1.02 ms.
    add_line(
        app,
        Line::of(AMBIENT_OCCLUSION).beautiful([STEPS[0].0, STEPS[1].0, STEPS[1].0, STEPS[3].0]),
    );
    // Whether the card can draw the shade is asked here and in `equip`, the same question in both places. The prepass
    // counts only while nothing else that is on needs what the shade needs, which is asked in one place for all
    // folders in `measure`.
    add_ask(
        app,
        AMBIENT_OCCLUSION.name(),
        Ask {
            card: Some(can_draw),
            for_needs: FOR_NEEDS,
        },
    );
    app.add_systems(Update, equip.in_set(PartSystems));
    vec![Effect {
        switch: AMBIENT_OCCLUSION.name(),
        passes: |settings| drawn(settings).then_some(ONLY),
        needs: CameraNeeds {
            depths: true,
            normals: true,
            ..CameraNeeds::default()
        },
    }]
}

/// Whether the shade is drawn with these settings: on, no samples asked, and the world at the full size of the window.
fn drawn(settings: &Settings) -> bool {
    level(settings).is_some() && !samples_asked(settings) && at_full_size(settings)
}

/// The step of Bevy's that the setting gives, or nothing when it is off.
fn level(settings: &Settings) -> Option<ScreenSpaceAmbientOcclusionQualityLevel> {
    let word = settings.get(AMBIENT_OCCLUSION);
    let (_, step) = STEPS.into_iter().find(|(name, _)| *name == word)?;
    step
}

/// Whether the player has smoothing by samples on, with which Bevy draws no shade.
fn samples_asked(settings: &Settings) -> bool {
    matches!(
        settings.value(ANTI_ALIASING.name()),
        Some(SettingValue::Text(word)) if word.starts_with("msaa-")
    )
}

/// Whether the world is drawn at the full size of the window. Below that Bevy draws the shade at the wrong places: its passes
/// build their places from the view at the full size while the prepass fills only the smaller part, and Bevy offers the pass no
/// smaller view to read, so the shade is off there. An app without the folder of the render scale has no such setting, and the
/// world is at its full size.
fn at_full_size(settings: &Settings) -> bool {
    !matches!(
        settings.value(RENDER_SCALE.name()),
        Some(SettingValue::Integer(percent)) if *percent < 100
    )
}

/// A camera of the scene, whether it smooths by samples, whether the depths and the normals are
/// lent to it, and the shade it has.
type Camera = (
    Entity,
    &'static Msaa,
    Has<DepthPrepass>,
    Has<NormalPrepass>,
    Option<&'static ScreenSpaceAmbientOcclusion>,
);

/// Whether a card with this many storage textures in a stage can draw the shade: Bevy's plugin draws nothing below
/// five, warns and leaves it out.
fn enough_storage_textures(limit: u32) -> bool {
    limit >= 5
}

/// Whether the card can draw the shade. Without a card nothing is drawn, so nothing can go wrong either. Asked here
/// and for the effect in `measure`, the same question in both places.
fn can_draw(card: Option<&RenderDevice>) -> bool {
    card.is_none_or(|card| {
        enough_storage_textures(card.limits().max_storage_textures_per_shader_stage)
    })
}

/// Puts the shade on the camera while the setting is on and the camera can draw it, and takes it off again.
///
/// The depths and the normals are lent before this runs, in the same frame, so they are there while the setting is on. Without
/// them Bevy would draw nothing, and its component would ask for them by itself and never give them back.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn equip(
    mut commands: Commands<'_, '_>,
    cameras: Query<'_, '_, Camera, With<SceneCamera>>,
    settings: Res<'_, Settings>,
    device: Option<Res<'_, RenderDevice>>,
) {
    let step = level(&settings).filter(|_| can_draw(device.as_deref()) && at_full_size(&settings));
    for (camera, msaa, has_depths, has_normals, before) in &cameras {
        let now = step
            .filter(|_| *msaa == Msaa::Off && has_depths && has_normals)
            .map(|quality_level| ScreenSpaceAmbientOcclusion {
                quality_level,
                ..ScreenSpaceAmbientOcclusion::default()
            });
        if now.as_ref() == before {
            continue;
        }
        let mut camera = commands.entity(camera);
        match now {
            Some(shade) => camera.insert(shade),
            None => camera.remove::<ScreenSpaceAmbientOcclusion>(),
        };
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::App;
    use nvengine_looks::{Look, Looks, Quality};
    use nvengine_settings::SettingValue;

    use super::*;
    use crate::Asks;
    use crate::add_folder;

    /// An app with the setting, the system and the effect, and one camera with what the shade needs.
    fn app() -> (App, Entity, Vec<Effect>) {
        let mut app = App::new();
        let effects = register(&mut app);
        let camera = app
            .world_mut()
            .spawn((SceneCamera, Msaa::Off, DepthPrepass, NormalPrepass))
            .id();
        (app, camera, effects)
    }

    fn set(app: &mut App, word: &str) {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings
            .set(
                AMBIENT_OCCLUSION.name(),
                SettingValue::Text(word.to_owned()),
            )
            .unwrap();
    }

    fn shade(app: &App, camera: Entity) -> Option<ScreenSpaceAmbientOcclusionQualityLevel> {
        app.world()
            .entity(camera)
            .get::<ScreenSpaceAmbientOcclusion>()
            .map(|shade| shade.quality_level)
    }

    /// Bevy's steps, written out here and not read from the table the words are declared from.
    const BEVY: [(&str, Option<ScreenSpaceAmbientOcclusionQualityLevel>); 4] = [
        ("off", None),
        ("low", Some(ScreenSpaceAmbientOcclusionQualityLevel::Low)),
        ("high", Some(ScreenSpaceAmbientOcclusionQualityLevel::High)),
        (
            "highest",
            Some(ScreenSpaceAmbientOcclusionQualityLevel::Ultra),
        ),
    ];

    #[test]
    fn the_words_give_the_steps_of_bevy_and_off_gives_none() {
        let (mut app, camera, _) = app();
        for (word, want) in BEVY {
            set(&mut app, word);
            app.update();
            assert_eq!(shade(&app, camera), want, "{word}");
        }
    }

    #[test]
    fn the_camera_has_the_shade_only_while_it_is_on_and_can_draw_it() {
        let (mut app, camera, _) = app();
        app.update();
        assert_eq!(shade(&app, camera), None);
        set(&mut app, "high");
        app.update();
        assert_eq!(
            shade(&app, camera),
            Some(ScreenSpaceAmbientOcclusionQualityLevel::High)
        );
        // Another step gives another quality.
        set(&mut app, "low");
        app.update();
        assert_eq!(
            shade(&app, camera),
            Some(ScreenSpaceAmbientOcclusionQualityLevel::Low)
        );
        set(&mut app, "off");
        app.update();
        assert_eq!(shade(&app, camera), None);
    }

    #[test]
    fn no_shade_is_put_on_a_camera_that_cannot_draw_it() {
        let (mut app, camera, _) = app();
        set(&mut app, "high");
        // Smoothing by samples is on.
        app.world_mut().entity_mut(camera).insert(Msaa::Sample4);
        app.update();
        assert_eq!(shade(&app, camera), None);
        app.world_mut().entity_mut(camera).insert(Msaa::Off);
        // The depths and the normals are not lent.
        app.world_mut().entity_mut(camera).remove::<DepthPrepass>();
        app.update();
        assert_eq!(shade(&app, camera), None);
        app.world_mut().entity_mut(camera).insert(DepthPrepass);
        app.update();
        assert_eq!(
            shade(&app, camera),
            Some(ScreenSpaceAmbientOcclusionQualityLevel::High)
        );
    }

    #[test]
    fn no_shade_is_drawn_while_the_world_is_smaller_than_the_window() {
        let (mut app, camera, effects) = app();
        declare(
            &mut app,
            [SettingDef::number(
                RENDER_SCALE,
                "Render scale",
                "Made up.",
                50..=100,
                100,
            )],
        );
        let passes = |app: &App| (effects[0].passes)(app.world().resource::<Settings>());
        set(&mut app, "high");
        app.update();
        assert_eq!(
            shade(&app, camera),
            Some(ScreenSpaceAmbientOcclusionQualityLevel::High)
        );
        assert_eq!(passes(&app), Some(ONLY));
        // The world drawn at two thirds of the window: the shade is off, costs nothing and lends nothing.
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings
            .set(RENDER_SCALE.name(), SettingValue::Integer(67))
            .unwrap();
        app.update();
        assert_eq!(shade(&app, camera), None);
        assert_eq!(passes(&app), None);
        // At the full size it is on again.
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings
            .set(RENDER_SCALE.name(), SettingValue::Integer(100))
            .unwrap();
        app.update();
        assert_eq!(
            shade(&app, camera),
            Some(ScreenSpaceAmbientOcclusionQualityLevel::High)
        );
    }

    #[test]
    fn the_pass_is_named_only_while_the_shade_is_on_and_no_samples_are_asked() {
        let (mut app, _, effects) = app();
        let passes = |app: &App| (effects[0].passes)(app.world().resource::<Settings>());
        assert_eq!(passes(&app), None);
        set(&mut app, "low");
        assert_eq!(passes(&app), Some(ONLY));
        // The prepass of the depths and the normals is not named here: whether it counts is asked in one place for all
        // folders, in `measure`, and what the shade asks besides its settings says what it is.
        let ask = app.world().resource::<Asks>().of(AMBIENT_OCCLUSION.name());
        assert_eq!(ask.for_needs, FOR_NEEDS);
        assert!(ask.card.is_some());
        // Another folder has the switch of the samples, when it is there.
        declare(
            &mut app,
            [SettingDef::choice(
                ANTI_ALIASING,
                "Edges",
                "Made up.",
                &["off", "msaa-4x"],
                "off",
            )],
        );
        assert_eq!(passes(&app), Some(ONLY));
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings
            .set(
                ANTI_ALIASING.name(),
                SettingValue::Text("msaa-4x".to_owned()),
            )
            .unwrap();
        assert_eq!(passes(&app), None);
    }

    /// The card is asked the same question where the camera is equipped and where the effect is asked what it draws
    /// and counts: the function that is registered is the one that equips the camera, and five storage textures in a
    /// stage are needed, and without a card nothing is drawn.
    #[test]
    fn the_card_is_asked_the_same_question_for_the_camera_and_the_effect() {
        let (app, _, _) = app();
        let ask = app.world().resource::<Asks>().of(AMBIENT_OCCLUSION.name());
        let can = ask
            .card
            .expect("the shade asks whether the card can draw it");
        // Not another function that would answer the same where there is no card: the one that is registered is
        // compared with the one that equips the camera itself.
        assert!(std::ptr::fn_addr_eq(
            can,
            can_draw as fn(Option<&RenderDevice>) -> bool
        ));
        assert!(!enough_storage_textures(4));
        assert!(enough_storage_textures(5));
        assert!(can_draw(None), "without a card nothing is drawn");
    }

    #[test]
    fn the_folder_is_added_under_its_name() {
        let mut app = App::new();
        let effects = register(&mut app);
        add_folder(&mut app, "shade", effects);
        let settings = app.world().resource::<Settings>();
        assert!(settings.value(AMBIENT_OCCLUSION.name()).is_some());
    }

    /// The enhanced look gives the shade by step as the table of the design says: off at Low, `low` at Medium and at
    /// High, and `highest` with Ultra. High is the step of a new installation, and it gets `low` so that the default
    /// stays below the aim of a quarter of a millisecond (the times are written at [`register`]). Written out here,
    /// not read from the line.
    #[test]
    fn the_enhanced_look_gives_off_low_low_and_highest_by_step() {
        let mut app = App::new();
        register(&mut app);
        let table = app.world().resource::<Looks>().table();
        let given: Vec<String> = Quality::ALL
            .map(|quality| {
                table
                    .of(Look::Beautiful, quality)
                    .find(|(name, _)| *name == AMBIENT_OCCLUSION.name())
                    .and_then(|(_, value)| value)
                    .map(|value| match value {
                        SettingValue::Text(word) => word.clone(),
                        other => panic!("the setting takes a word, not {other:?}"),
                    })
                    .expect("the enhanced look names the setting")
            })
            .into_iter()
            .collect();
        assert_eq!(given, ["off", "low", "low", "highest"]);
    }
}
