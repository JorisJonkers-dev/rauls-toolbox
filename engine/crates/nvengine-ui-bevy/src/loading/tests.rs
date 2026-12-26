// SPDX-License-Identifier: GPL-3.0-only

//! What the loading screen shows while something is loaded, without anything that draws. The time goes on by a tenth of a second in
//! every frame.

use bevy::time::TimeUpdateStrategy;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::{SettingValue, SettingsPlugins};
use nvengine_ui::screens::loading::hints::HINTS as ALL;
use nvengine_ui::{Game, PlainText, PlayerId, Theme};

use super::*;
use crate::menus::MenusPlugin;

struct Loads {
    app: App,
    screen: PlainText,
}

impl Loads {
    fn new() -> Self {
        let mut app = App::new();
        let step = TimeUpdateStrategy::ManualDuration(Duration::from_millis(100));
        app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins))
            .add_plugins(MenusPlugin {
                player: PlayerId(0),
            })
            .insert_resource(step);
        app.update();
        Self {
            app,
            screen: PlainText::default(),
        }
    }

    fn set(&mut self, name: &str, value: SettingValue) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings.set(name, value).unwrap();
    }

    fn comes(&mut self, coming: Option<Coming>) {
        self.app.world_mut().resource_mut::<LoadingScreen>().coming = coming;
    }

    fn after(&mut self, frames: usize) -> String {
        for _ in 0..frames {
            self.app.update();
        }
        let mut menus = self.app.world_mut().resource_mut::<Menus>();
        menus.0.show(&mut self.screen, &Theme::CALM);
        self.screen.text().to_owned()
    }

    fn last(&self) -> &Loading {
        &self.app.world().resource::<LoadingScreen>().last
    }
}

fn saltwell(share: f32) -> Coming {
    Coming {
        place: "Saltwell".to_owned(),
        share,
        ..Coming::default()
    }
}

#[test]
fn it_is_there_while_something_is_loaded_and_goes_when_all_of_it_is_there() {
    let mut loads = Loads::new();
    assert_eq!(loads.after(3), "");
    loads.comes(Some(saltwell(0.25)));
    let first = loads.after(1);
    assert!(first.contains("# Saltwell\n"), "{first}");
    assert!(first.contains("Loading: 25 %"), "{first}");
    assert_eq!(loads.last().spinner, Some(Spinner::Wheel));
    loads.comes(Some(saltwell(0.75)));
    assert!(loads.after(20).contains("Loading: 75 %"));
    // It is full before it goes.
    loads.comes(None);
    assert!(loads.after(1).contains("Loading: 100 %"));
    assert_eq!(loads.after(10), "");
    assert!(!loads.app.world().resource::<LoadingScreen>().is_there());
}

#[test]
fn a_hint_changes_after_eight_seconds_or_with_a_key() {
    let mut loads = Loads::new();
    loads.comes(Some(saltwell(0.25)));
    loads.after(1);
    let first = loads.last().tip.clone();
    assert_ne!(first, "");
    loads.after(78);
    assert_eq!(loads.last().tip, first);
    loads.after(4);
    let second = loads.last().tip.clone();
    assert_ne!(second, first);
    let mut menus = loads.app.world_mut().resource_mut::<Menus>();
    menus.0.activate();
    loads.after(1);
    let third = loads.last().tip.clone();
    assert!(![first, second].contains(&third), "{third}");
    // It begins its own eight seconds.
    loads.after(78);
    assert_eq!(loads.last().tip, third);
}

#[test]
fn the_player_chooses_the_spinner_and_can_switch_the_hints_off() {
    let mut loads = Loads::new();
    loads.set(HINTS.name(), SettingValue::Bool(false));
    let mut spinner = |word: &str, game: Game| {
        loads.set(SPINNER.name(), SettingValue::Text(word.to_owned()));
        loads.app.world_mut().resource_mut::<Playing>().game = game;
        loads.comes(Some(saltwell(0.5)));
        let shown = loads.after(5);
        assert!(!shown.contains("Next hint"), "{shown}");
        assert_eq!(loads.last().tip, "");
        let spinner = loads.last().spinner;
        loads.comes(None);
        assert_eq!(loads.after(12), "");
        spinner
    };
    assert_eq!(spinner("auto", Game::Fallout3), Some(Spinner::Radiation));
    assert_eq!(spinner("tape-reel", Game::Fallout3), Some(Spinner::Tape));
    assert_eq!(spinner("none", Game::NewVegas), None);
    let any: Vec<_> = (0..6).map(|_| spinner("random", Game::NewVegas)).collect();
    assert!(any.windows(2).all(|pair| pair[0] != pair[1]), "{any:?}");
}

#[test]
fn a_screen_from_elsewhere_has_its_own_picture_text_and_colour() {
    let mut loads = Loads::new();
    let own = OwnScreen {
        picture: Some(Source::Free("a dry well".to_owned())),
        text: Some("Made up by whoever made the place.".to_owned()),
        letters: Some(Colour::solid(0x01_C8_03)),
    };
    let coming = Coming {
        own: Some(own.clone()),
        ..saltwell(0.5)
    };
    loads.comes(Some(coming));
    let shown = loads.after(200);
    assert!(shown.contains("Made up by whoever"), "{shown}");
    assert!(!shown.contains("Next hint"), "{shown}");
    assert_eq!(loads.last().picture, own.picture);
    assert_eq!(loads.last().letters, own.letters);
}

#[test]
fn a_hint_has_the_keys_of_the_device_in_the_hands_of_the_player() {
    let mut loads = Loads::new();
    let action = "menu.put-back";
    let hint = ALL.iter().find(|hint| hint.text.contains(action));
    assert!(hint.is_some());
    let settings = loads.app.world().resource::<Settings>();
    let key = |device| keys::named(settings, device, action);
    assert_eq!(key(Device::Keyboard).as_deref(), Some("R"));
    assert_eq!(key(Device::Pad).as_deref(), Some("X"));
    assert_eq!(keys::named(settings, Device::Pad, "no.action"), None);
    loads.set(
        "input.bind.menu.put-back",
        SettingValue::Text(String::new()),
    );
    let settings = loads.app.world().resource::<Settings>();
    assert_eq!(keys::named(settings, Device::Keyboard, action), None);
}
