// SPDX-License-Identifier: GPL-3.0-only

//! The way from a key to a setting, without anything that draws.

use bevy::ecs::entity::Entity;
use bevy::input::ButtonState;
use bevy::input::gamepad::{GamepadButton, GamepadButtonChangedEvent, GamepadEvent};
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use nvdata_testkit::TempDir;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::{SettingValue, SettingsFile, SettingsPlugins, use_file};
use nvengine_ui::PlainText;

use super::*;
use crate::settings::SIZE;

const PLAYER: PlayerId = PlayerId(3);

/// The engine with its menus as text, and what the player keeps in this folder.
struct Played {
    app: App,
    screen: PlainText,
}

impl Played {
    fn new(folder: &TempDir) -> Self {
        let mut app = App::new();
        app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins));
        app.add_plugins(MenusPlugin { player: PLAYER });
        use_file(&mut app, SettingsFile::new(folder.path()));
        // What the player does now counts from the next frame on.
        app.update();
        app.update();
        Self {
            app,
            screen: PlainText::default(),
        }
    }

    /// Presses a key and lets it go, and says what the player sees then.
    fn key(&mut self, name: KeyCode, letter: &str) -> String {
        let logical_key = match name {
            KeyCode::Enter => Key::Enter,
            KeyCode::Escape => Key::Escape,
            KeyCode::Backspace => Key::Backspace,
            _ => Key::Character(letter.into()),
        };
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.app.world_mut().write_message(KeyboardInput {
                key_code: name,
                logical_key: logical_key.clone(),
                state,
                text: Some(letter.into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            self.app.update();
        }
        self.sees()
    }

    fn keys(&mut self, names: &[KeyCode]) -> String {
        for name in names {
            self.key(*name, "");
        }
        self.sees()
    }

    fn pad(&mut self, button: GamepadButton) -> String {
        for (state, value) in [(ButtonState::Pressed, 1.0), (ButtonState::Released, 0.0)] {
            let entity = Entity::PLACEHOLDER;
            let change = GamepadButtonChangedEvent::new(entity, button, state, value);
            self.app
                .world_mut()
                .write_message(GamepadEvent::Button(change));
            self.app.update();
        }
        self.sees()
    }

    fn sees(&mut self) -> String {
        let mut menus = self.app.world_mut().resource_mut::<Menus>();
        menus.0.show(&mut self.screen, &Theme::CALM);
        self.screen.text().to_owned()
    }

    fn setting(&self, name: &str) -> SettingValue {
        let settings = self.app.world().resource::<Settings>();
        settings.chosen(name).unwrap().clone()
    }

    fn context(&self) -> InputContext {
        self.app.world().resource::<Controls>().context()
    }
}

use GamepadButton::{DPadDown, DPadRight, East, South, Start};
use KeyCode::{ArrowDown, ArrowRight, ArrowUp, Backspace, Enter, Escape, PageDown};

#[test]
fn a_setting_that_was_changed_on_the_page_is_there_after_a_restart() {
    let folder = TempDir::new("menus-settings");
    let mut played = Played::new(&folder);
    assert_eq!(
        (played.sees().as_str(), played.context()),
        ("", InputContext::Play)
    );
    // The same with a controller as with a keyboard.
    let pause = "# Paused\n> [Go on]\n  [Settings]\n  [Leave the game]";
    assert_eq!(played.pad(Start), pause);
    assert_eq!(played.context(), InputContext::Menu);
    assert_eq!(played.pad(East), "");
    assert_eq!(played.key(Escape, ""), pause);
    played.pad(DPadDown);
    let page = played.pad(South);
    assert!(
        page.starts_with("# Settings\n  [Menus*]    [Speed]    [Keys]\n"),
        "{page}"
    );
    // The settings of a page are in the order of their names.
    assert!(
        page.contains("> Clear colours: Off\n  Size of the menus: 100"),
        "{page}"
    );
    played.pad(DPadDown);
    let page = played.pad(DPadRight);
    assert!(page.contains("> Size of the menus: 105"), "{page}");
    assert_eq!(played.setting(SIZE.name()), SettingValue::Integer(105));
    let look = played.app.world().resource::<ThemeOfMenus>().0;
    assert_eq!(look.percent, 105);
    played.app.update();
    drop(played);

    let mut again = Played::new(&folder);
    assert_eq!(again.setting(SIZE.name()), SettingValue::Integer(105));
    // Back to the default with the button of the page.
    again.keys(&[Escape, ArrowDown, Enter, ArrowDown, ArrowDown]);
    let page = again.keys(&[Enter]);
    assert!(page.contains("  Size of the menus: 100"), "{page}");
    assert_eq!(again.setting(SIZE.name()), SettingValue::Integer(100));
    // Out again, step by step.
    assert!(again.keys(&[Escape]).contains("> [Settings]"));
    assert_eq!(again.keys(&[Escape]), "");
    assert_eq!(again.context(), InputContext::Play);
}

#[test]
fn a_key_is_written_and_one_that_does_not_fit_is_refused_with_the_reason() {
    let folder = TempDir::new("menus-keys");
    let mut played = Played::new(&folder);
    played.keys(&[Escape, ArrowDown, Enter]);
    let page = played.keys(&[PageDown, PageDown]);
    assert!(page.contains("[Keys*]"), "{page}");
    // It begins with the first action in the order of the names.
    assert!(page.contains("> Back: key:Escape pad:East"), "{page}");
    played.keys(&[Enter]);
    assert_eq!(played.context(), InputContext::Text);
    // The arrow and the page key do nothing in a text, and a letter is a letter.
    let page = played.key(KeyCode::KeyX, "x");
    assert!(page.contains("> Back: key:Escape pad:Eastx|"), "{page}");
    played.keys(&[ArrowUp, PageDown]);
    let page = played.keys(&[Enter]);
    assert!(page.contains("! This does not fit: "), "{page}");
    let name = "input.bind.menu.back";
    let before = SettingValue::Text("key:Escape pad:East".to_owned());
    assert_eq!(played.setting(name), before);
    played.keys(&[Enter, Backspace]);
    // Escape leaves the field and not the page.
    let page = played.keys(&[Escape]);
    assert!(page.contains("[Keys*]"), "{page}");
    played.keys(&[Enter]);
    for _ in 0.." pad:East".len() {
        played.keys(&[Backspace]);
    }
    let page = played.keys(&[Enter]);
    assert!(!page.contains("does not fit"), "{page}");
    let after = SettingValue::Text("key:Escape".to_owned());
    assert_eq!(played.setting(name), after);
}

#[test]
fn a_setting_that_changes_elsewhere_changes_on_the_page() {
    let folder = TempDir::new("menus-elsewhere");
    let mut played = Played::new(&folder);
    played.keys(&[Escape, ArrowDown, Enter]);
    let mut settings = played.app.world_mut().resource_mut::<Settings>();
    settings
        .set(SIZE.name(), SettingValue::Integer(150))
        .unwrap();
    played.app.update();
    assert!(played.sees().contains("  Size of the menus: 150"));
    // One of a saved game cannot be changed without a game.
    let page = played.keys(&[PageDown]);
    assert!(page.contains("(cannot be used now)"), "{page}");
    assert!(page.contains("[Speed*]"), "{page}");
    played.keys(&[ArrowRight]);
    // The menu of a mod below hears nothing of all this.
    let menus = &mut played.app.world_mut().resource_mut::<Menus>().0;
    assert_eq!(menus.answers(), []);
}

#[test]
fn a_settings_page_that_somebody_opens_changes_like_that_of_the_pause_menu() {
    let folder = TempDir::new("menus-opened");
    let mut played = Played::new(&folder);
    let settings = played.app.world().resource::<Settings>();
    let page = settings_page::menu(settings, &nvengine_ui::ENGLISH, None, false);
    open(&mut played.app.world_mut().resource_mut::<Menus>(), page);
    played.app.update();
    let mut settings = played.app.world_mut().resource_mut::<Settings>();
    let size = SettingValue::Integer(150);
    settings.set(SIZE.name(), size).unwrap();
    played.app.update();
    assert!(played.sees().contains("  Size of the menus: 150"));
}

#[test]
fn leaving_ends_the_engine() {
    let folder = TempDir::new("menus-leave");
    let mut played = Played::new(&folder);
    played.keys(&[Escape, ArrowDown, ArrowDown, Enter]);
    assert_eq!(played.app.should_exit(), Some(AppExit::Success));
}
