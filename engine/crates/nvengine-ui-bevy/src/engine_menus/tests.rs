// SPDX-License-Identifier: GPL-3.0-only

//! What the menus of the engine do, without anything that draws. The time goes on by a tenth of a second in every frame.

use bevy::app::App;
use bevy::time::TimeUpdateStrategy;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::SettingsPlugins;
use nvengine_ui::When;
use nvengine_ui::screens::pause::May;
use nvengine_ui::{Direction, PlainText, PlayerId, Theme};

use super::*;
use crate::menus::MenusPlugin;

pub(crate) struct Player {
    pub(crate) app: App,
    screen: PlainText,
}

impl Player {
    pub(crate) fn new(playing: Playing) -> Self {
        let mut app = App::new();
        app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins))
            .add_plugins(MenusPlugin {
                player: PlayerId(1),
            })
            .insert_resource(playing)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app.update();
        Self {
            app,
            screen: PlainText::default(),
        }
    }

    pub(crate) fn opens(&mut self, menu: fn(&mut Menus, &Playing)) -> String {
        let playing = self.app.world().resource::<Playing>().clone();
        menu(&mut self.app.world_mut().resource_mut::<Menus>(), &playing);
        self.after(1)
    }

    /// What is on the screen after so many frames.
    pub(crate) fn after(&mut self, frames: usize) -> String {
        for _ in 0..frames {
            self.app.update();
        }
        let mut menus = self.app.world_mut().resource_mut::<Menus>();
        menus.0.show(&mut self.screen, &Theme::CALM);
        self.screen.text().to_owned()
    }

    /// Goes down to this part and uses it.
    pub(crate) fn uses(&mut self, part: &str) -> String {
        for _ in 0..20 {
            let host = &mut self.app.world_mut().resource_mut::<Menus>().0;
            if host.focus().is_some_and(|focus| focus.as_str() == part) {
                host.activate();
                return self.after(1);
            }
            host.navigate(Direction::Down);
            self.after(1);
        }
        panic!("{part} is not below");
    }

    pub(crate) fn back(&mut self) -> String {
        self.app.world_mut().resource_mut::<Menus>().0.back();
        self.after(1)
    }
}

/// How many frames a question is open before its answers count.
const A_MOMENT: usize = 5;

#[test]
fn the_first_screen_leads_to_the_settings_and_back() {
    let mut player = Player::new(Playing {
        name: "Nine Bells".to_owned(),
        ..Playing::default()
    });
    let start = player.opens(open_start);
    assert!(start.starts_with("# Nine Bells\n  [Continue] (cannot be used now)\n"));
    let settings = player.uses("settings");
    assert!(
        settings.starts_with("# Settings\n  [Gameplay*]"),
        "{settings}"
    );
    // The step back leads to where one was.
    assert!(player.back().contains("> [Settings]"));
    assert_eq!(player.app.should_exit(), None);
}

#[test]
fn the_page_for_play_is_that_of_the_game_and_changes_with_it() {
    let mut player = Player::new(Playing::default());
    player.opens(open_start);
    assert!(player.uses("settings").contains("Hardcore mode"));
    player.app.world_mut().resource_mut::<Playing>().game = Game::Fallout3;
    let page = player.after(1);
    assert!(!page.contains("Hardcore mode"), "{page}");
    assert!(page.contains("[Difficulty] Not available yet"), "{page}");
}

#[test]
fn the_end_asks_first_and_does_not_hear_whoever_presses_twice() {
    let mut player = Player::new(Playing::default());
    player.opens(open_start);
    let question = player.uses("end");
    assert!(
        question.starts_with("# Quit to desktop?\n> [Cancel]"),
        "{question}"
    );
    // Too early.
    player.uses("end");
    assert_eq!(player.app.should_exit(), None);
    assert!(player.back().starts_with("# nvengine\n"));
    player.uses("end");
    player.after(A_MOMENT);
    player.uses("end");
    assert_eq!(player.app.should_exit(), Some(AppExit::Success));
}

#[test]
fn leaving_the_pause_leads_to_the_first_screen_after_a_question() {
    let mut player = Player::new(Playing {
        company: Company::Host,
        ..Playing::default()
    });
    player.opens(open_pause);
    let question = player.uses("first-screen");
    assert!(question.contains("You are the host"), "{question}");
    player.after(A_MOMENT);
    assert!(player.uses("stay").contains("> [Quit to main menu]"));
    player.uses("first-screen");
    player.after(A_MOMENT);
    assert!(player.uses("leave").starts_with("# nvengine\n"));
    assert_eq!(player.app.should_exit(), None);
    // The pause is gone, and nothing is below the first screen.
    let menus = &player.app.world().resource::<Menus>().0;
    assert!(!menus.has(&Owner::Engine, &pause::id()));
}

#[test]
fn the_loading_screen_goes_on_and_nobody_leaves_it() {
    let mut player = Player::new(Playing::default());
    let at = |share| Loading {
        place: "The dry road".to_owned(),
        share,
        ..Loading::default()
    };
    let mut shows = |share| {
        show_loading(
            &mut player.app.world_mut().resource_mut::<Menus>(),
            &at(share),
        );
        (player.after(1), player.back())
    };
    let (first, after_a_step_back) = shows(0.25);
    assert!(first.starts_with("# The dry road\n"), "{first}");
    assert!(first.contains("Loading: 25 %"), "{first}");
    assert_eq!(after_a_step_back, first);
    assert!(shows(0.5).0.contains("Loading: 50 %"));
    close_loading(&mut player.app.world_mut().resource_mut::<Menus>());
    assert_eq!(player.after(1), "");
}

#[test]
fn the_focus_stays_on_its_entry_while_the_clock_goes_on_and_an_entry_comes_before_it() {
    let mut player = Player::new(Playing::default());
    player.opens(open_pause);
    let focus = |player: &mut Player| {
        player.after(1);
        let menus = player.app.world().resource::<Menus>();
        menus
            .0
            .focus()
            .expect("something has the focus")
            .to_string()
    };
    while focus(&mut player) != "end" {
        player
            .app
            .world_mut()
            .resource_mut::<Menus>()
            .0
            .navigate(Direction::Down);
    }
    for minute in 0..3 {
        let mut playing = player.app.world_mut().resource_mut::<Playing>();
        playing.in_the_pause.added_content = May::Yes;
        playing.here.when = Some(When {
            year: 2000,
            month: 1,
            day: 1,
            weekday: None,
            hour: 9,
            minute,
        });
        assert!(player.after(1).contains(&format!("09:0{minute}")));
        assert_eq!(focus(&mut player), "end");
    }
}

#[test]
fn what_becomes_possible_is_so_in_a_menu_that_is_open() {
    let mut player = Player::new(Playing::default());
    assert!(
        player
            .opens(open_pause)
            .contains("[Save game] (cannot be used now)")
    );
    player
        .app
        .world_mut()
        .resource_mut::<Playing>()
        .in_the_pause
        .save = May::Yes;
    assert!(player.after(1).contains("  [Save game]\n"));
    // The one who saves hears it.
    player.uses("save");
    let mut answers = player
        .app
        .world_mut()
        .resource_mut::<bevy::ecs::message::Messages<Answered>>();
    let last = answers.drain().last().expect("the player pressed it");
    assert_eq!(pause::Wish::of(&last.0), Some(pause::Wish::Save));
}

/// An option of the picture, made up.
const RAYS: nvengine_settings::SettingKey<i64> =
    nvengine_settings::SettingKey::new("graphics.a-made-up");

/// The player is in the settings, on an option of the picture that somebody draws a preview for.
fn at_the_option() -> Player {
    let mut player = Player::new(Playing::default());
    let def = nvengine_settings::SettingDef::number(RAYS, "Made up", "How strong.", 0..=100, 0);
    nvengine_settings::declare(&mut player.app, [def.graphics_addition()]);
    player
        .app
        .world_mut()
        .resource_mut::<OptionPreview>()
        .is_drawn = true;
    player.opens(open_start);
    player.uses("settings");
    for _ in 0..200 {
        let host = &mut player.app.world_mut().resource_mut::<Menus>().0;
        if host
            .focus()
            .is_some_and(|focus| focus.as_str() == RAYS.name())
        {
            player.after(2);
            return player;
        }
        // Down the page, and at its end to the next one.
        let before = host.focus().cloned();
        host.navigate(Direction::Down);
        if host.focus().cloned() == before
            || before.is_some_and(|id| id.as_str().starts_with("reset"))
        {
            host.turn(true);
        }
        player.after(1);
    }
    panic!("nothing leads to the option");
}

impl Player {
    fn goes_right(&mut self) {
        self.app
            .world_mut()
            .resource_mut::<Menus>()
            .0
            .navigate(Direction::Right);
        self.after(2);
    }

    /// The value in force, and whether somebody chose it.
    fn rays(&self) -> (i64, bool) {
        let settings = self.app.world().resource::<Settings>();
        (settings.get(RAYS), settings.is_chosen(RAYS.name()))
    }

    fn preview(&self) -> OptionPreview {
        self.app.world().resource::<OptionPreview>().clone()
    }
}

#[test]
fn leaving_the_settings_without_applying_leaves_the_game_as_it_was() {
    let mut player = at_the_option();
    assert_eq!(player.preview().option.as_deref(), Some(RAYS.name()));
    player.goes_right();
    assert_eq!(player.rays(), (2, false));
    // The first step back leads to the names of the pages, where it is still tried, and the second one out of the settings.
    player.back();
    assert_eq!(player.rays(), (2, false));
    player.back();
    player.after(1);
    assert_eq!(player.rays(), (0, false));
    let preview = player.preview();
    assert!(!preview.is_open && preview.option.is_none());
}

#[test]
fn one_key_shows_the_preview_on_the_whole_screen_and_leads_back() {
    let mut player = at_the_option();
    let presses = |player: &mut Player| {
        let host = &mut player.app.world_mut().resource_mut::<Menus>().0;
        host.use_button(&settings::WHOLE.into());
        player.after(2);
        player.preview()
    };
    let preview = presses(&mut player);
    assert!(preview.is_whole && preview.is_open);
    assert_eq!(preview.option.as_deref(), Some(RAYS.name()));
    // The keys move the line there, and the option keeps its value.
    player.goes_right();
    assert_eq!(player.preview().split, 52);
    assert_eq!(player.rays(), (0, false));
    let preview = presses(&mut player);
    assert!(!preview.is_whole && preview.is_open);
    assert_eq!(preview.option.as_deref(), Some(RAYS.name()));
    // Escape leads back to the option as well, and not out of the settings.
    assert!(presses(&mut player).is_whole);
    player.app.world_mut().resource_mut::<Menus>().0.back();
    player.after(2);
    let preview = player.preview();
    assert!(!preview.is_whole && preview.is_open);
    assert_eq!(preview.option.as_deref(), Some(RAYS.name()));
}

#[test]
fn what_is_applied_stays() {
    let mut player = at_the_option();
    player.goes_right();
    // The key does it, wherever the focus is.
    let host = &mut player.app.world_mut().resource_mut::<Menus>().0;
    host.use_button(&settings::APPLY.into());
    player.after(2);
    assert_eq!(player.rays(), (2, true));
    player.back();
    player.back();
    assert!(!player.preview().is_open);
    assert_eq!(player.rays(), (2, true));
}
