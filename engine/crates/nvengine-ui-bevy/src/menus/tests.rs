// SPDX-License-Identifier: GPL-3.0-only

//! The way from a key to a setting, without anything that draws.

use std::time::Duration;

use bevy::app::AppExit;
use bevy::ecs::entity::Entity;
use bevy::input::ButtonState;
use bevy::input::gamepad::{GamepadButton, GamepadButtonChangedEvent, GamepadEvent};
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_input::InputPlugins;
use nvengine_looks::{Cost, Costs};
use nvengine_loop::{LoopPlugins, RunningGame};
use nvengine_settings::{SettingValue, SettingsFile, SettingsPlugins, use_file};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::Hills;
use nvengine_ui::PlainText;
use nvengine_ui::screens::start;

use super::*;
use crate::engine_menus::{Playing, open_start};
use crate::settings::SIZE;
use crate::settings_page;

const PLAYER: PlayerId = PlayerId(3);

/// The engine with its menus as text, and what the player keeps in this folder.
struct Played {
    app: App,
    screen: PlainText,
}

/// A game in made-up hills.
fn game() -> RunningGame {
    RunningGame::new(MadeUpWorld::of(&[&Hills]).start())
}

impl Played {
    /// While a game runs.
    fn new(folder: &TempDir) -> Self {
        let mut played = Self::without_a_game(folder);
        played.app.insert_resource(game());
        played
    }

    fn without_a_game(folder: &TempDir) -> Self {
        let mut app = App::new();
        let tenth = TimeUpdateStrategy::ManualDuration(Duration::from_millis(100));
        app.insert_resource(tenth);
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

    /// Goes down until this part has the focus.
    fn down_to(&mut self, part: &str) -> String {
        for _ in 0..60 {
            let menus = &self.app.world().resource::<Menus>().0;
            if menus.focus().is_some_and(|focus| focus.as_str() == part) {
                return self.sees();
            }
            self.keys(&[ArrowDown]);
        }
        panic!("{part} is not below");
    }

    /// Opens the settings from the pause, and turns so many pages.
    fn settings(&mut self, pages: usize) -> String {
        self.keys(&[Escape]);
        self.down_to("settings");
        self.keys(&[Enter]);
        self.keys(&vec![PageDown; pages])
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
    let pause = played.pad(Start);
    assert!(pause.starts_with("# Paused\n> [Resume]\n  [Save game] (cannot be used now)\n"));
    assert_eq!(played.context(), InputContext::Menu);
    assert_eq!(played.pad(East), "");
    assert_eq!(played.key(Escape, ""), pause);
    for _ in 0..3 {
        played.pad(DPadDown);
    }
    let page = played.pad(South);
    let names =
        "  [Gameplay*]    [Display]    [Audio]    [Interface]    [Controls]    [Advanced]\n";
    assert!(page.starts_with(&format!("# Settings\n{names}")), "{page}");
    // Those of ours are in the order of their names, below the options of the original.
    let page = played.keys(&[PageDown, PageDown, PageDown]);
    let ours = "\n## More options\n  High contrast: Off\n  HUD shadow: Off\n  Reduce motion: Off\n";
    assert!(page.contains(ours), "{page}");
    played.down_to(SIZE.name());
    let page = played.pad(DPadRight);
    assert!(page.contains("> Menu size: 105"), "{page}");
    assert_eq!(played.setting(SIZE.name()), SettingValue::Integer(105));
    let look = played.app.world().resource::<ThemeOfMenus>().0;
    assert_eq!(look.percent, 105);
    // The end waits for the file.
    played.app.world_mut().write_message(AppExit::Success);
    played.app.update();
    drop(played);

    let mut again = Played::new(&folder);
    assert_eq!(again.setting(SIZE.name()), SettingValue::Integer(105));
    // Back to the default with the button of the page. It asks first, and does not hear whoever presses twice.
    again.settings(3);
    again.down_to("reset interface");
    for early in [Enter, ArrowDown] {
        let question = again.keys(&[Enter, early, Enter]);
        assert!(
            question.starts_with("# Reset all settings on this page to their defaults?\n"),
            "{question}"
        );
        assert!(again.keys(&[Escape]).contains("> [Reset to defaults]"));
        assert_eq!(again.setting(SIZE.name()), SettingValue::Integer(105));
    }
    again.keys(&[Enter]);
    (0..5).for_each(|_| again.app.update());
    let page = again.keys(&[ArrowDown, Enter]);
    assert!(page.contains("  Menu size: 100"), "{page}");
    assert_eq!(again.setting(SIZE.name()), SettingValue::Integer(100));
    // Out again, step by step: to the name of the page, out of the settings and out of the pause.
    assert!(again.keys(&[Escape]).contains("> [Interface*]"));
    assert!(again.keys(&[Escape]).contains("> [Settings]"));
    assert_eq!(again.keys(&[Escape]), "");
    assert_eq!(again.context(), InputContext::Play);
}

#[test]
fn one_key_gives_an_option_its_default_and_nothing_else() {
    let folder = TempDir::new("menus-put-back");
    let mut played = Played::new(&folder);
    played.settings(3);
    played.down_to(SIZE.name());
    played.pad(DPadRight);
    let page = played.keys(&[ArrowDown, ArrowUp]);
    assert!(page.contains("> Menu size: 105"), "{page}");
    assert!(page.contains("1 setting changed"), "{page}");
    played.keys(&[ArrowUp]);
    // This one is as it was at first, so nothing happens.
    let page = played.key(KeyCode::KeyR, "r");
    assert!(page.contains("  Menu size: 105"), "{page}");
    played.keys(&[ArrowDown]);
    let page = played.pad(GamepadButton::West);
    assert!(page.contains("> Menu size: 100"), "{page}");
    assert!(!page.contains("changed"), "{page}");
    assert_eq!(played.setting(SIZE.name()), SettingValue::Integer(100));
}

#[test]
fn a_key_is_written_and_one_that_does_not_fit_is_refused_with_the_reason() {
    let folder = TempDir::new("menus-keys");
    let mut played = Played::new(&folder);
    let page = played.settings(4);
    assert!(page.contains("[Controls*]"), "{page}");
    // Each action has its key, in the order of the names.
    let page = played.down_to("input.bind.menu.back");
    assert!(page.contains("> Back: key:Escape pad:East"), "{page}");
    played.keys(&[Enter]);
    assert_eq!(played.context(), InputContext::Text);
    // The arrow and the page key do nothing in a text, and a letter is a letter.
    let page = played.key(KeyCode::KeyX, "x");
    assert!(page.contains("> Back: key:Escape pad:Eastx|"), "{page}");
    played.keys(&[ArrowUp, PageDown]);
    let page = played.keys(&[Enter]);
    assert!(page.contains("! Invalid value: "), "{page}");
    let name = "input.bind.menu.back";
    let before = SettingValue::Text("key:Escape pad:East".to_owned());
    assert_eq!(played.setting(name), before);
    played.keys(&[Enter, Backspace]);
    // Escape leaves the field and not the page.
    let page = played.keys(&[Escape]);
    assert!(page.contains("[Controls*]"), "{page}");
    played.keys(&[Enter]);
    for _ in 0.." pad:East".len() {
        played.keys(&[Backspace]);
    }
    let page = played.keys(&[Enter]);
    assert!(!page.contains("Invalid value"), "{page}");
    let after = SettingValue::Text("key:Escape".to_owned());
    assert_eq!(played.setting(name), after);
}

#[test]
fn a_setting_that_changes_elsewhere_changes_on_the_page() {
    let folder = TempDir::new("menus-elsewhere");
    let mut played = Played::new(&folder);
    played.settings(3);
    let mut settings = played.app.world_mut().resource_mut::<Settings>();
    settings
        .set(SIZE.name(), SettingValue::Integer(150))
        .unwrap();
    played.app.update();
    assert!(played.sees().contains("  Menu size: 150"));
    // One of a saved game cannot be changed without a game.
    played.app.world_mut().remove_resource::<RunningGame>();
    let page = played.keys(&[PageDown, PageDown]);
    assert!(page.contains("[Advanced*]"), "{page}");
    let page = played.key(ArrowDown, "");
    assert!(page.contains("Load a game to change this."), "{page}");
    played.keys(&[ArrowRight]);
    // The menu of a mod below hears nothing of all this.
    let menus = &mut played.app.world_mut().resource_mut::<Menus>().0;
    assert_eq!(menus.answers(), []);
}

#[test]
fn the_pause_opens_only_while_a_game_runs_and_never_from_the_first_screen() {
    let folder = TempDir::new("menus-first-screen");
    let mut played = Played::without_a_game(&folder);
    assert_eq!(played.keys(&[Escape]), "");
    let playing = played.app.world().resource::<Playing>().clone();
    let mut menus = played.app.world_mut().resource_mut::<Menus>();
    open_start(&mut menus, &playing);
    played.app.update();
    let first = played.sees();
    assert!(first.starts_with("# nvengine\n"), "{first}");
    // It stays however often the player steps back: the question about the end comes and goes.
    for _ in 0..3 {
        let question = played.keys(&[Escape]);
        assert!(question.starts_with("# Quit to desktop?\n"), "{question}");
        assert_eq!(played.keys(&[Escape]), first);
    }
    // Its owner closes it, and the game is still loading.
    let mut menus = played.app.world_mut().resource_mut::<Menus>();
    let closes = UiRequest::Close(start::id());
    menus.0.handle(&Owner::Engine, closes).unwrap();
    played.app.update();
    assert_eq!(played.keys(&[Escape]), "");
    assert_eq!(played.pad(Start), "");
    played.app.insert_resource(game());
    assert!(played.keys(&[Escape]).starts_with("# Paused\n"));
}

#[test]
fn a_settings_page_that_somebody_opens_changes_like_that_of_the_pause_menu() {
    let folder = TempDir::new("menus-opened");
    let mut played = Played::new(&folder);
    let settings = played.app.world().resource::<Settings>();
    let page = settings_page::menu(
        settings,
        &nvengine_ui::ENGLISH,
        nvengine_ui::Game::NewVegas,
        None,
        false,
        None,
        &OptionPreview::default(),
    );
    open(&mut played.app.world_mut().resource_mut::<Menus>(), page);
    played.app.update();
    played.keys(&[PageDown, PageDown, PageDown]);
    let mut settings = played.app.world_mut().resource_mut::<Settings>();
    let size = SettingValue::Integer(150);
    settings.set(SIZE.name(), size).unwrap();
    played.app.update();
    assert!(played.sees().contains("  Menu size: 150"));
}

/// What the page of settings says beside the switch of an effect: the time that it costs on the graphics card, or that
/// nothing measured it. Without [`Costs`] it says nothing.
#[test]
fn beside_the_switch_of_an_effect_is_what_it_costs_on_the_card() {
    let folder = TempDir::new("menus-costs");
    let played = Played::new(&folder);
    let mut costs = Costs::default();
    costs.set(
        "air",
        [(SIZE.name(), Cost::Measured(Duration::from_micros(420)))],
    );
    let page = |costs: Option<&Costs>| {
        let settings = played.app.world().resource::<Settings>();
        settings_page::menu(
            settings,
            &nvengine_ui::ENGLISH,
            nvengine_ui::Game::NewVegas,
            None,
            false,
            costs,
            &OptionPreview::default(),
        )
    };
    // The page says the time beside the switch, in the words that [`Cost`] gives, and nothing when it was not measured
    // yet or the effect is off.
    let mut unmeasured = costs.clone();
    unmeasured.set("air", [(SIZE.name(), Cost::NotMeasured)]);
    for (costs, want) in [
        (Some(&costs), "0.42 ms"),
        (Some(&unmeasured), "not measured"),
    ] {
        let model = page(costs);
        let said: Vec<String> = model
            .nodes
            .iter()
            .filter(|node| {
                node.id.as_str() == nvengine_ui::screens::settings::name_of_part(SIZE.name())
            })
            .flat_map(
                |node| match node.kind.values.get(nvengine_ui::parts::FACTS) {
                    Some(nvengine_ui::Value::Texts(all)) => all.clone(),
                    _ => Vec::new(),
                },
            )
            .collect();
        assert!(
            said.contains(&nvengine_ui::ENGLISH.effect_time.to_owned())
                && said.contains(&want.to_owned()),
            "the facts of the size say {said:?}, and not {want}"
        );
    }
    // Without the costs nothing is said.
    let said = page(None)
        .nodes
        .iter()
        .flat_map(
            |node| match node.kind.values.get(nvengine_ui::parts::FACTS) {
                Some(nvengine_ui::Value::Texts(all)) => all.clone(),
                _ => Vec::new(),
            },
        )
        .any(|fact| fact == nvengine_ui::ENGLISH.effect_time);
    assert!(!said, "the page says a time without costs");
}
