// SPDX-License-Identifier: GPL-3.0-only

//! The settings in the app.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, AppExit, Last, Plugin, PluginGroup, PluginGroupBuilder, Startup};
use bevy::ecs::message::MessageReader;
use bevy::ecs::system::{Local, Res};

use crate::{SettingDef, Settings, SettingsFile, WhyAside};

/// Declares settings. Call it in the plugin that uses them.
///
/// # Panics
///
/// Panics when there is a setting with one of the names already, or when something is wrong with
/// one. Both are faults in the code, so the engine does not start with them.
pub fn declare(app: &mut App, defs: impl IntoIterator<Item = SettingDef>) {
    app.init_resource::<Settings>();
    let mut settings = app.world_mut().resource_mut::<Settings>();
    for def in defs {
        if let Err(fault) = settings.declare(def) {
            panic!("{fault}");
        }
    }
}

/// Reads what the player chose from this file, and writes every change into it from now on. Whoever
/// starts the engine calls it once, before the first frame. Without it the settings have their
/// defaults, and a change holds until the engine ends.
///
/// A file that cannot be read stops nothing. The run log says what is wrong with it.
pub fn use_file(app: &mut App, file: SettingsFile) {
    app.init_resource::<Settings>();
    let mut settings = app.world_mut().resource_mut::<Settings>();
    if let Err(error) = file.read(&mut settings) {
        let error = error.to_string();
        tracing::warn!(error, "the settings of the player were not read");
    }
    app.insert_resource(file);
}

/// Says in the run log what of the file does not count.
fn tell_left_aside(settings: Res<'_, Settings>) {
    for aside in settings.left_aside() {
        let said = aside.to_string();
        if aside.why == WhyAside::Unknown {
            tracing::info!(said, "something in the settings of the player is not known");
        } else {
            tracing::warn!(said, "a setting of the player does not count");
        }
    }
}

/// How far the file is, as numbers of [`Settings::choices`].
#[derive(Debug, Default)]
struct Written {
    tried: u64,
    done: u64,
}

/// Writes the file at the end of a frame in which somebody chose something. When that failed, it
/// tries again with the next change and at the end of the engine, and not in every frame.
fn write(
    settings: Res<'_, Settings>,
    file: Option<Res<'_, SettingsFile>>,
    mut exits: MessageReader<'_, '_, AppExit>,
    mut written: Local<'_, Written>,
) {
    let ends = exits.read().count() > 0;
    let choices = settings.choices();
    let Some(file) = file.filter(|_| choices != written.done) else {
        return;
    };
    if choices == written.tried && !ends {
        return;
    }
    written.tried = choices;
    match file.write(&settings) {
        Ok(_) => written.done = choices,
        Err(error) => {
            let error = error.to_string();
            tracing::warn!(error, "the settings of the player were not written");
        }
    }
}

/// Keeps the [`Settings`], and the file of the player up to date.
#[derive(Debug, Clone, Copy, Default)]
pub struct KeepSettingsPlugin;

impl Plugin for KeepSettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Settings>()
            .add_systems(Startup, tell_left_aside)
            .add_systems(Last, write);
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct SettingsPlugins;

impl PluginGroup for SettingsPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(KeepSettingsPlugin)
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;

    use super::*;
    use crate::SettingValue;
    use crate::testing::{LAMPS, PACE, defs, pace};

    fn app(folder: &TempDir) -> App {
        let mut app = App::new();
        app.add_plugins(SettingsPlugins);
        use_file(&mut app, SettingsFile::new(folder.path()));
        declare(&mut app, defs());
        app
    }

    fn set(app: &mut App, name: &str, value: SettingValue) {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings.set(name, value).unwrap();
    }

    #[test]
    fn a_change_is_in_the_file_after_the_frame_and_there_at_the_next_start() {
        let folder = TempDir::new("engine-settings");
        let mut playing = app(&folder);
        playing.update();
        let path = SettingsFile::new(folder.path()).path().to_owned();
        // Nobody chose anything, and that needs no file.
        assert!(!path.exists());
        set(&mut playing, "test.pace", SettingValue::Integer(7));
        playing.update();
        assert!(path.exists());
        // Nothing new, so nothing is written.
        std::fs::remove_file(&path).unwrap();
        playing.update();
        assert!(!path.exists());
        set(&mut playing, "test.lamps", SettingValue::Bool(true));
        playing.update();

        let next = app(&folder);
        let settings = next.world().resource::<Settings>();
        assert_eq!((settings.get(LAMPS), settings.get(PACE)), (true, 7));
    }

    #[test]
    fn a_file_that_cannot_be_read_stops_nothing() {
        let folder = TempDir::new("engine-settings-damaged");
        let path = SettingsFile::new(folder.path()).path().to_owned();
        std::fs::write(&path, "no settings").unwrap();
        let mut playing = app(&folder);
        playing.update();
        assert_eq!(playing.world().resource::<Settings>().get(PACE), 4);
        // It is as it was, until somebody chooses something.
        assert_eq!(std::fs::read(&path).unwrap(), b"no settings");
    }

    #[test]
    fn what_could_not_be_written_is_written_at_the_end() {
        let folder = TempDir::new("engine-settings-later");
        let mut playing = app(&folder);
        // A folder has the name of the file, so nothing can be written there.
        let path = SettingsFile::new(folder.path()).path().to_owned();
        std::fs::create_dir(&path).unwrap();
        set(&mut playing, "test.pace", SettingValue::Integer(7));
        playing.update();
        std::fs::remove_dir(&path).unwrap();
        playing.update();
        assert!(!path.exists());
        playing.world_mut().write_message(AppExit::Success);
        playing.update();
        assert!(std::fs::read_to_string(&path).unwrap().contains("= 7"));
    }

    #[test]
    #[should_panic(expected = "two settings are called `test.pace`")]
    fn two_settings_with_one_name_stop_the_start() {
        let mut app = App::new();
        app.add_plugins(SettingsPlugins);
        declare(&mut app, defs());
        declare(&mut app, [pace()]);
    }
}
