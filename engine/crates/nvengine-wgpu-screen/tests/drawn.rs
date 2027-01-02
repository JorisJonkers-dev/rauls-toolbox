// SPDX-License-Identifier: GPL-3.0-only

//! What this crate does to a picture, looked at in memory: that the original look changes nothing, that a folder is timed, and the
//! test of each folder.
//!
//! Joins the whole engine, the backend that draws and this crate. No test of one of them has the picture with and without the
//! others. Each test is a program run of its own, because most of its time goes to the shaders.
//!
//! A machine without a graphics driver has nothing to draw with. This program then has another test, whose name says that
//! everything is left out.

#[path = "../examples/two_looks/made_up.rs"]
mod made_up;

use std::process::ExitCode;

use bevy::anti_alias::fxaa::{Fxaa, FxaaPlugin};
use bevy::app::{App, Update};
use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Res, Single};
use bevy::render::RenderApp;
use bevy::render::renderer::RenderDevice;
use bevy::render::settings::WgpuFeatures;
use nvengine_looks::{Cost, Costs, LOOK, Line, Look, Looks, add_line};
use nvengine_render_wgpu::{Picture, adapter};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_testkit::places::Street;
use nvengine_wgpu_screen::{Effect, PassTimesPlugin, add_folder};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, SceneCamera};

use made_up::{MadeUp, looks};

include!(concat!(env!("OUT_DIR"), "/drawn.rs"));

/// The tests that need no folder.
const OF_THE_CRATE: &[(&str, fn())] = &[
    (
        "drawn::the_original_look_is_the_picture_without_this_crate",
        original,
    ),
    ("drawn::a_folder_is_timed_by_its_name_while_it_is_on", timed),
    (
        "drawn::the_card_writes_a_time_down_only_when_a_program_asks_for_it",
        asked_for_or_not,
    ),
];

const LEFT_OUT: &str = "all_left_out_because_there_is_no_graphics_driver";

const SIZE: [u32; 2] = [320, 180];

fn text(word: &str) -> SettingValue {
    SettingValue::Text(word.to_owned())
}

/// So many of the 57,600 pixels may differ between two programs that draw the same. On the macOS runner two did, where two
/// surfaces are equally far away and the driver takes now one and now the other. An effect that is on changes thousands.
const BY_THE_DRIVER: usize = 8;

/// How many pixels of two pictures are not the same to the last bit.
fn differ(one: &Picture, other: &Picture) -> usize {
    let both = one.pixels().zip(other.pixels());
    both.filter(|(one, other)| one != other).count()
}

/// The picture of an app with the looks and this crate is that of an app without them, but for what a [driver](BY_THE_DRIVER)
/// does by itself. After the beautiful look it is so again.
fn original() {
    let mut without = MadeUp::new(SIZE, &Street, |_| ());
    let mut with = MadeUp::new(SIZE, &Street, looks);
    // By day, and with a low sun, when most of what is added to a picture would be seen.
    for (hours, minutes) in [(13, 0), (17, 0)] {
        without.at(hours, minutes);
        with.at(hours, minutes);
        let want = without.picture();
        // Land and houses are more red than blue, and the sky is not. Two pictures of nothing would be the same too.
        let [all, land] =
            [|_: [u8; 4]| true, |[red, _, blue, _]: [u8; 4]| red > blue].map(|is_meant| {
                want.pixels()
                    .filter(|(_, colour)| is_meant(*colour))
                    .count()
            });
        assert!(land * 4 > all, "{land} of {all} pixels show the street");
        let is_same = |picture: &Picture, when: &str| {
            let other = differ(picture, &want);
            assert!(
                other <= BY_THE_DRIVER,
                "{other} pixels differ at {hours} {when}"
            );
        };
        is_same(&with.picture(), "from the start");
        with.set(LOOK.name(), text("enhanced")).unwrap();
        let _ = with.picture();
        with.set(LOOK.name(), text("original")).unwrap();
        is_same(&with.picture(), "after the enhanced look");
    }
    // Two pictures can differ.
    without.at(13, 0);
    assert!(differ(&without.picture(), &with.picture()) > 100 * BY_THE_DRIVER);
}

/// Smooth edges of Bevy, which some folder may bring too. Nothing of them is measured here but their time.
const EDGES: SettingKey<bool> = SettingKey::new("example.edges");

fn folder(app: &mut App) {
    if !app.is_plugin_added::<FxaaPlugin>() {
        app.add_plugins(FxaaPlugin);
    }
    let def = SettingDef::switch(EDGES, "Edges", "Whether they are smooth.", false);
    declare(app, [def.graphics_addition()]);
    add_line(app, Line::of(EDGES).beautiful([true; 4]));
    app.add_systems(Update, smooth.in_set(PartSystems));
    let edges = Effect {
        switch: EDGES.name(),
        passes: |settings| settings.get(EDGES).then_some(&["fxaa"]),
        // The filter needs none of them. They show that the camera gives them back.
        needs: CameraNeeds {
            depths: true,
            brighter_than_white: true,
            normals: true,
            movement: true,
        },
    };
    add_folder(app, "example", vec![edges]);
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn smooth(
    mut commands: Commands<'_, '_>,
    settings: Res<'_, Settings>,
    camera: Single<'_, '_, Entity, With<SceneCamera>>,
) {
    let mut camera = commands.entity(*camera);
    if settings.get(EDGES) {
        camera.insert(Fxaa::default());
    } else {
        camera.remove::<Fxaa>();
    }
}

/// A folder that is on is listed under its name with the time of the graphics card, or as not measured where the driver has no
/// clock. One that is off is not listed.
fn timed() {
    let mut made_up = MadeUp::new(SIZE, &Street, |app| {
        looks(app);
        folder(app);
        // This test is the one that asks for the times.
        app.add_plugins(PassTimesPlugin);
    });
    let cost = |made_up: &MadeUp| {
        let costs = made_up.app.world().resource::<Costs>();
        let of_the_folder = costs.parts().find(|(name, _)| *name == "example");
        let cost = of_the_folder.map(|(_, cost)| cost);
        assert_eq!(costs.beside(EDGES.name()), cost);
        cost
    };
    let plain = made_up.picture();
    assert_eq!(cost(&made_up), None);

    made_up.app.world_mut().resource_mut::<Looks>().switch();
    let smooth = made_up.picture();
    assert_eq!(
        made_up.app.world().resource::<Looks>().shown().0,
        Look::Beautiful
    );
    assert!(differ(&smooth, &plain) > 0);
    let device = made_up
        .app
        .sub_app(RenderApp)
        .world()
        .resource::<RenderDevice>();
    let has_a_clock = device
        .features()
        .contains(WgpuFeatures::TIMESTAMP_QUERY | WgpuFeatures::TIMESTAMP_QUERY_INSIDE_ENCODERS)
        && !cfg!(target_os = "macos");
    // The numbers come some frames later.
    for _ in 0..100 {
        if has_a_clock && matches!(cost(&made_up), Some(Cost::Measured(_))) {
            break;
        }
        let _ = made_up.picture();
    }
    let measured = cost(&made_up).expect("the folder is on");
    println!("the edges: {measured}");
    assert_eq!(matches!(measured, Cost::Measured(_)), has_a_clock);

    made_up.app.world_mut().resource_mut::<Looks>().switch();
    assert_eq!(differ(&made_up.picture(), &plain), 0);
    assert_eq!(cost(&made_up), None);
}

/// Without [`PassTimesPlugin`] the card writes no time down, also not while an effect is on: nothing is measured unless a
/// program asks for it, because it costs a little in every frame. With it there is one.
fn asked_for_or_not() {
    let mut made_up = MadeUp::new(SIZE, &Street, |app| {
        looks(app);
        folder(app);
    });
    made_up.app.world_mut().resource_mut::<Looks>().switch();
    let is_written_down = |made_up: &MadeUp| {
        let store = made_up.app.world().resource::<DiagnosticsStore>();
        store.iter().any(|of_a_pass| {
            let path = of_a_pass.path().as_str();
            path.starts_with("render/")
                && path.ends_with("/elapsed_gpu")
                && of_a_pass.measurement().is_some()
        })
    };
    for _ in 0..20 {
        let _ = made_up.picture();
    }
    assert!(
        !is_written_down(&made_up),
        "a time was written down without anybody asking for it"
    );

    let mut asked = MadeUp::new(SIZE, &Street, |app| {
        looks(app);
        folder(app);
        app.add_plugins(PassTimesPlugin);
    });
    asked.app.world_mut().resource_mut::<Looks>().switch();
    let device = asked
        .app
        .sub_app(RenderApp)
        .world()
        .resource::<RenderDevice>();
    let has_a_clock = device
        .features()
        .contains(WgpuFeatures::TIMESTAMP_QUERY | WgpuFeatures::TIMESTAMP_QUERY_INSIDE_ENCODERS)
        && !cfg!(target_os = "macos");
    for _ in 0..100 {
        if is_written_down(&asked) {
            break;
        }
        let _ = asked.picture();
    }
    assert_eq!(
        is_written_down(&asked),
        has_a_clock,
        "the card writes a time down while it draws only when it has a clock"
    );
}

/// The part of the interface of Rust's test programs that a test runner uses.
fn main() -> ExitCode {
    let tests: Vec<(&str, fn())> = if adapter().is_some() {
        [OF_THE_CRATE, OF_THE_FOLDERS].concat()
    } else {
        vec![(LEFT_OUT, || {
            println!("no graphics driver was found, so nothing was drawn");
        })]
    };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let has = |word: &str| words.iter().any(|one| one == word);
    if has("--list") {
        // None is one that has to be asked for.
        for (name, _) in tests.iter().filter(|_| !has("--ignored")) {
            println!("{name}: test");
        }
        return ExitCode::SUCCESS;
    }
    let names: Vec<_> = words.iter().filter(|word| !word.starts_with('-')).collect();
    let is_meant = |test: &str| {
        let fits = |name: &&String| {
            if has("--exact") {
                test == **name
            } else {
                test.contains(name.as_str())
            }
        };
        names.is_empty() || names.iter().any(fits)
    };
    for (name, test) in tests.into_iter().filter(|(name, _)| is_meant(name)) {
        println!("{name}");
        test();
    }
    ExitCode::SUCCESS
}
