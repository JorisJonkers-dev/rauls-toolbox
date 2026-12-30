// SPDX-License-Identifier: GPL-3.0-only

//! The two looks in an app of the engine, without a picture.
//!
//! Joins `nvengine-looks` with the settings, the input and the scene of a made-up world. Only here a key and a file of the
//! player are there, and only here a look can be compared with a world without one by what a backend is given.

use std::path::Path;
use std::time::Duration;

use bevy::app::{App, AppExit};
use bevy::ecs::entity::Entity;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_input::{Controls, InputContext, InputPlugins};
use nvengine_looks::{Fault, LOOK, Line, Look, Looks, LooksPlugins, QUALITY, Quality, add_line};
use nvengine_loop::{LoopPlugins, RunningGame};
use nvengine_mirror::MirrorPlugins;
use nvengine_render::{RenderPlugins, Renderer};
use nvengine_settings::{
    NotSet, SettingDef, SettingKey, SettingValue, Settings, SettingsFile, SettingsPlugins, declare,
    use_file,
};
use nvengine_testkit::places::{Hills, Place, Size, Street};
use nvengine_testkit::{DigestBackend, Digests, MadeUpWorld};
use nvengine_world::{CELLS_AROUND, CameraSpace, WorldPlugins};

/// Two additions to the picture that nobody draws.
const GLOW: SettingKey<i64> = SettingKey::new("example.glow");
const RAYS: SettingKey<bool> = SettingKey::new("example.rays");
/// The setting of a crate that this one has a line for and does not know.
const SHADE: SettingKey<bool> = SettingKey::new("ui.display-shade");

fn engine() -> App {
    let mut app = App::new();
    app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins, MirrorPlugins))
        .add_plugins((WorldPlugins, RenderPlugins))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )));
    app
}

/// The engine with the looks and the two additions, with the file of the player in this folder.
fn app(folder: &Path) -> App {
    let mut app = engine();
    app.add_plugins(LooksPlugins);
    let glow = SettingDef::number(GLOW, "Glow", "How strong things glow.", 0..=100, 0);
    let rays = SettingDef::switch(RAYS, "Rays", "Whether light is seen.", false);
    let shade = SettingDef::switch(SHADE, "Shade", "Whether there is a shade.", false);
    let additions = [glow, rays, shade].map(SettingDef::graphics_addition);
    declare(&mut app, additions);
    add_line(&mut app, Line::of(GLOW).beautiful([30, 40, 50, 60]));
    add_line(
        &mut app,
        Line::of(RAYS).beautiful([false, false, true, true]),
    );
    use_file(&mut app, SettingsFile::new(folder));
    app.world_mut()
        .resource_mut::<Controls>()
        .enter(InputContext::Play);
    app
}

fn set(app: &mut App, name: &str, value: impl Into<Value>) {
    let mut settings = app.world_mut().resource_mut::<Settings>();
    settings.set(name, value.into().0).unwrap();
    app.update();
}

/// A value that a test writes in short.
struct Value(SettingValue);

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self(SettingValue::Text(text.to_owned()))
    }
}

impl From<i64> for Value {
    fn from(number: i64) -> Self {
        Self(SettingValue::Integer(number))
    }
}

/// The two additions and the number of cells.
fn values(app: &App) -> (i64, bool, i64) {
    let settings = app.world().resource::<Settings>();
    (
        settings.get(GLOW),
        settings.get(RAYS),
        settings.get(CELLS_AROUND),
    )
}

fn shown(app: &App) -> (Look, Quality) {
    app.world().resource::<Looks>().shown()
}

fn press(app: &mut App, key_code: KeyCode) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::F8,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

#[test]
fn every_line_of_the_table_names_a_setting_that_takes_its_values() {
    let folder = TempDir::new("looks-table");
    let app = app(folder.path());
    let table = app.world().resource::<Looks>().table();
    let faults = table.faults(app.world().resource::<Settings>());
    assert_eq!(faults, []);
    // The default is what is shown without any look, so the first look and the first step show that.
    let steps = table.of(Look::Original, Quality::High);
    let cells = SettingValue::Integer(4);
    let named: Vec<_> = steps.filter(|(_, value)| value.is_some()).collect();
    assert_eq!(named, [(CELLS_AROUND.name(), Some(&cells))]);
}

#[test]
fn a_line_with_a_fault_is_found_and_named() {
    let folder = TempDir::new("looks-faults");
    let mut app = app(folder.path());
    let nobody = SettingKey::<bool>::new("example.nobody");
    add_line(&mut app, Line::of(nobody).beautiful([true; 4]));
    let ticks = nvengine_loop::TICKS_PER_SECOND;
    add_line(&mut app, Line::of(ticks).original([20, 30, 60, 60]));
    let bells = SettingKey::<i64>::new("example.bells");
    let def = SettingDef::number(bells, "Bells", "How many.", 0..=9, 0).graphics_addition();
    declare(&mut app, [def]);
    add_line(
        &mut app,
        Line::of(bells)
            .original([0, 0, 0, 0])
            .beautiful([7, 8, 9, 10]),
    );
    let faults = app
        .world()
        .resource::<Looks>()
        .table()
        .faults(app.world().resource::<Settings>());
    let count = |name: &str| {
        let is_it = |fault: &&Fault| match fault {
            Fault::NotSet { why, .. } => match why {
                NotSet::Unknown(of) | NotSet::DoesNotFit { name: of, .. } => of == name,
            },
            Fault::AddsToTheOriginal(of) => *of == name,
        };
        faults.iter().filter(is_it).count()
    };
    // In both looks and every step; the same for one that belongs to the game; the ten, and the original look.
    assert_eq!(
        [nobody.name(), ticks.name(), bells.name()].map(count),
        [8, 8, 2]
    );
    assert_eq!(
        faults[0].to_string(),
        "original at low: there is no setting `example.nobody`"
    );
    // It stops nothing.
    app.update();
}

#[test]
fn an_addition_starts_off_and_a_look_puts_it_on_and_off_again() {
    let folder = TempDir::new("looks-additions");
    let mut app = app(folder.path());
    app.update();
    assert_eq!(shown(&app), (Look::Original, Quality::High));
    assert_eq!(values(&app), (0, false, 4));
    set(&mut app, LOOK.name(), "enhanced");
    assert_eq!(values(&app), (50, true, 4));
    set(&mut app, QUALITY.name(), "low");
    assert_eq!(shown(&app), (Look::Beautiful, Quality::Low));
    assert_eq!(values(&app), (30, false, 2));
    set(&mut app, LOOK.name(), "original");
    assert_eq!(values(&app), (0, false, 2));
    set(&mut app, QUALITY.name(), "ultra");
    assert_eq!(values(&app), (0, false, 6));
}

#[test]
fn a_single_change_stays_with_every_look_and_step_and_is_all_that_is_kept() {
    let folder = TempDir::new("looks-single");
    let mut playing = app(folder.path());
    set(&mut playing, GLOW.name(), 7);
    for look in Look::ALL {
        set(&mut playing, LOOK.name(), look.name());
        for quality in Quality::ALL {
            set(&mut playing, QUALITY.name(), quality.name());
            assert_eq!(shown(&playing), (look, quality));
            assert_eq!(values(&playing).0, 7);
        }
    }
    assert_eq!(values(&playing), (7, true, 6));
    // At the next start the look and the change are there, and the rest is worked out anew. The end waits for the file.
    playing.world_mut().write_message(AppExit::Success);
    playing.update();
    let file = SettingsFile::new(folder.path());
    let kept = std::fs::read_to_string(file.path()).unwrap();
    assert!(
        !kept.contains(RAYS.name()) && !kept.contains(CELLS_AROUND.name()),
        "{kept}"
    );
    let mut next = app(folder.path());
    next.update();
    assert_eq!(values(&next), (7, true, 6));
    // Without the change the look decides again.
    let mut settings = next.world_mut().resource_mut::<Settings>();
    settings.reset(GLOW.name()).unwrap();
    next.update();
    assert_eq!(values(&next), (60, true, 6));
}

#[test]
fn the_key_shows_the_other_look_and_changes_no_setting() {
    let folder = TempDir::new("looks-key");
    let mut playing = app(folder.path());
    playing.update();
    press(&mut playing, KeyCode::F8);
    assert_eq!(shown(&playing), (Look::Beautiful, Quality::High));
    assert_eq!(values(&playing), (50, true, 4));
    let settings = playing.world().resource::<Settings>();
    assert_eq!(settings.get(LOOK), "original");
    assert!(!SettingsFile::new(folder.path()).path().exists());
    // Once more, and it is as before.
    press(&mut playing, KeyCode::F8);
    assert_eq!(values(&playing), (0, false, 4));

    // A new start has the look of the settings.
    press(&mut playing, KeyCode::F8);
    let mut next = app(folder.path());
    next.update();
    assert_eq!(shown(&next).0, Look::Original);

    // Who chooses a look during a comparison sees the one that they chose.
    set(&mut playing, LOOK.name(), "enhanced");
    assert_eq!(shown(&playing).0, Look::Beautiful);
    assert!(!playing.world().resource::<Looks>().compares());
    // The key does nothing in a menu.
    playing
        .world_mut()
        .resource_mut::<Controls>()
        .enter(InputContext::Menu);
    playing.update();
    press(&mut playing, KeyCode::F8);
    assert_eq!(shown(&playing).0, Look::Beautiful);
}

/// The hashes of some frames of the made-up street, in which something moves on the way.
fn frames(mut app: App) -> Digests {
    let size = Size {
        cells_around: 6,
        pixels: 4,
    };
    let world = MadeUpWorld::of(&[&Street, &Hills]).size(size);
    let backend = DigestBackend::default();
    let digests = backend.digests();
    app.insert_resource(RunningGame::new(world.start()))
        .insert_resource(CameraSpace(Some(Street.space())))
        .insert_resource(Street.stands()[0].camera());
    app.world_mut()
        .resource_mut::<Renderer>()
        .switch_to(backend);
    for _ in 0..4 {
        app.update();
    }
    digests
}

#[test]
fn the_original_look_gives_a_backend_the_same_scene_as_no_look() {
    let without = frames(engine()).all();
    let with = |look: &str, quality: &str| {
        let mut app = engine();
        app.add_plugins(LooksPlugins);
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings.set(LOOK.name(), Value::from(look).0).unwrap();
        settings
            .set(QUALITY.name(), Value::from(quality).0)
            .unwrap();
        frames(app).all()
    };
    assert_eq!(with("original", "high"), without);
    // Another step is another scene, so the comparison above says something.
    assert_ne!(with("original", "low"), without);
}
