// SPDX-License-Identifier: GPL-3.0-only

//! What the settings and the place make of the camera, without a graphics card.

use bevy::app::App;
use nvengine_render::place::{BloomState, CoverState, EyeState, ScreenState};
use nvengine_settings::{SettingDef, SettingValue, Settings, declare};

use super::camera::{RENDER_SCALE, at_full_size, blur_of_the_place, lens, motion_blur};
use super::{CHROMATIC_ABERRATION, FILM_GRAIN, LENS_FLARES, MOTION_BLUR, VIGNETTE};

/// A screen of a place that changes nothing, as the tests of the other folders make it.
fn neutral() -> ScreenState {
    let nothing = CoverState {
        colour: [0.0; 3].into(),
        share: 0.0,
    };
    ScreenState {
        eye: EyeState {
            speed: 0.9,
            goal: 1.0,
            most: 1.0,
        },
        bloom: BloomState {
            radius: 7.0,
            from: 0.35,
            strength: 1.5,
        },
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

/// The settings of this folder, with these values set.
fn with_settings(set: &[(&str, SettingValue)]) -> Settings {
    let mut app = App::new();
    super::settings(&mut app);
    let mut settings = app.world_mut().resource_mut::<Settings>();
    for (name, value) in set {
        settings.set(name, value.clone()).unwrap();
    }
    settings.clone()
}

/// The same, with the setting of the render scale declared as `sharp` declares it, at this percentage. A crate
/// that does not declare it draws at full size.
fn with_render_scale(set: &[(&str, SettingValue)], percent: i64) -> Settings {
    let mut app = App::new();
    super::settings(&mut app);
    declare(
        &mut app,
        [SettingDef::number(
            RENDER_SCALE,
            "Render scale",
            "Draws the world with fewer pixels.",
            50..=100,
            100,
        )],
    );
    let mut settings = app.world_mut().resource_mut::<Settings>();
    for (name, value) in set {
        settings.set(name, value.clone()).unwrap();
    }
    settings
        .set(RENDER_SCALE.name(), SettingValue::Integer(percent))
        .unwrap();
    settings.clone()
}

fn word(word: &str) -> SettingValue {
    SettingValue::Text(word.to_owned())
}

/// Off means off: no component for any setting.
#[test]
fn off_puts_nothing_on_the_camera() {
    let settings = with_settings(&[]);
    assert!(motion_blur(&settings, None, false).is_none());
    assert!(lens(&settings, 0).is_none());
}

/// While the world is drawn smaller than the window, the blur of motion is left out, and at full size it is on.
#[test]
fn smaller_world_leaves_the_blur_out() {
    let set = [(MOTION_BLUR.name(), word("enhanced"))];
    // At full size the blur is on.
    let settings = with_render_scale(&set, 100);
    assert!(at_full_size(&settings));
    assert!(motion_blur(&settings, None, false).is_some());
    // At half the size it is left out.
    let settings = with_render_scale(&set, 50);
    assert!(!at_full_size(&settings));
    assert!(motion_blur(&settings, None, false).is_none());
    // One that does not declare the setting draws at full size.
    let settings = with_settings(&set);
    assert!(at_full_size(&settings));
    assert!(motion_blur(&settings, None, false).is_some());
}

/// `enhanced` puts the blur of motion on with a number of ours.
#[test]
fn enhanced_motion_blur_uses_a_number_of_ours() {
    let settings = with_settings(&[(MOTION_BLUR.name(), word("enhanced"))]);
    let blur = motion_blur(&settings, None, false).unwrap();
    assert!(blur.shutter_angle > 0.0);
    assert!(blur.samples > 0);
}

/// `original` takes the strength from the place, and nothing without one.
#[test]
fn original_motion_blur_takes_the_number_of_the_place() {
    let settings = with_settings(&[(MOTION_BLUR.name(), word("original"))]);
    assert!(motion_blur(&settings, None, false).is_none());
    let screen = neutral();
    assert!(motion_blur(&settings, Some(&screen), false).is_none());
    let screen = ScreenState {
        blur: 0.5,
        ..neutral()
    };
    let blur = motion_blur(&settings, Some(&screen), false).unwrap();
    assert!(blur.shutter_angle > 0.0);
    // A number without sense counts as none.
    for wrong in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let screen = ScreenState {
            blur: wrong,
            ..neutral()
        };
        assert!(
            motion_blur(&settings, Some(&screen), false).is_none(),
            "{wrong}"
        );
    }
}

/// A carrying to another place leaves the blur of motion out.
#[test]
fn a_carrying_leaves_the_blur_out() {
    let settings = with_settings(&[(MOTION_BLUR.name(), word("enhanced"))]);
    assert!(motion_blur(&settings, None, false).is_some());
    assert!(motion_blur(&settings, None, true).is_none());
}

/// The four strengths go into one component, and all at 0 give none.
#[test]
fn the_four_strengths_are_one_component() {
    let settings = with_settings(&[]);
    assert!(lens(&settings, 0).is_none());

    let settings = with_settings(&[(FILM_GRAIN.name(), SettingValue::Integer(50))]);
    let one = lens(&settings, 0).unwrap();
    assert!((one.grain - 0.5).abs() < 1e-6);
    assert_eq!(one.fringes, 0.0);
    assert_eq!(one.corners, 0.0);
    assert_eq!(one.flares, 0.0);

    let settings = with_settings(&[
        (FILM_GRAIN.name(), SettingValue::Integer(50)),
        (CHROMATIC_ABERRATION.name(), SettingValue::Integer(30)),
        (VIGNETTE.name(), SettingValue::Integer(70)),
        (LENS_FLARES.name(), SettingValue::Integer(20)),
    ]);
    let all = lens(&settings, 42).unwrap();
    assert!((all.grain - 0.5).abs() < 1e-6);
    assert!((all.fringes - 0.3).abs() < 1e-6);
    assert!((all.corners - 0.7).abs() < 1e-6);
    assert!((all.flares - 0.2).abs() < 1e-6);
    assert_eq!(all.frame, 42);
}

/// The blur of the place is read only with `original`.
#[test]
fn the_place_is_read_only_as_the_game_says() {
    let screen = ScreenState {
        blur: 0.5,
        ..neutral()
    };
    // With `off` and `enhanced` the place is not read.
    for value in ["off", "enhanced"] {
        let settings = with_settings(&[(MOTION_BLUR.name(), word(value))]);
        assert!(
            blur_of_the_place(&settings, Some(&screen)).is_none(),
            "{value}"
        );
    }
    // With `original` it is read.
    let settings = with_settings(&[(MOTION_BLUR.name(), word("original"))]);
    assert!(blur_of_the_place(&settings, Some(&screen)).is_some());
}

/// No look puts a setting on: all start off and are additions.
#[test]
fn no_look_puts_a_setting_on() {
    let settings = with_settings(&[]);
    assert_eq!(settings.get(MOTION_BLUR), "off");
    assert_eq!(settings.get(FILM_GRAIN), 0);
    assert_eq!(settings.get(CHROMATIC_ABERRATION), 0);
    assert_eq!(settings.get(VIGNETTE), 0);
    assert_eq!(settings.get(LENS_FLARES), 0);
}
