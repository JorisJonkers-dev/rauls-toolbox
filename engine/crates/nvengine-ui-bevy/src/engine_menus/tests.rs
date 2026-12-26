// SPDX-License-Identifier: GPL-3.0-only

//! What the menus of the engine do, without anything that draws. The time goes on by a tenth of a second in every frame.

use bevy::app::App;
use bevy::time::TimeUpdateStrategy;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::SettingsPlugins;
use nvengine_ui::screens::pause::May;
use nvengine_ui::{Direction, PlainText, PlayerId, Theme};

use super::*;
use crate::menus::MenusPlugin;

struct Player {
    app: App,
    screen: PlainText,
}

impl Player {
    fn new(playing: Playing) -> Self {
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

    fn opens(&mut self, menu: fn(&mut Menus, &Playing)) -> String {
        let playing = self.app.world().resource::<Playing>().clone();
        menu(&mut self.app.world_mut().resource_mut::<Menus>(), &playing);
        self.after(1)
    }

    /// What is on the screen after so many frames.
    fn after(&mut self, frames: usize) -> String {
        for _ in 0..frames {
            self.app.update();
        }
        let mut menus = self.app.world_mut().resource_mut::<Menus>();
        menus.0.show(&mut self.screen, &Theme::CALM);
        self.screen.text().to_owned()
    }

    /// Goes down to this part and uses it.
    fn uses(&mut self, part: &str) -> String {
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

    fn back(&mut self) -> String {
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
    assert!(start.starts_with("# Nine Bells\n> [Go on] (cannot be used now)\n"));
    assert!(player.uses("settings").starts_with("# Settings\n> [Play*]"));
    // The step back leads to where one was.
    assert!(player.back().contains("> [Settings]"));
    assert_eq!(player.app.should_exit(), None);
}

#[test]
fn the_page_for_play_is_that_of_the_game_and_changes_with_it() {
    let mut player = Player::new(Playing::default());
    player.opens(open_start);
    assert!(player.uses("settings").contains("Hunger, thirst and sleep"));
    player.app.world_mut().resource_mut::<Playing>().game = Game::Fallout3;
    let page = player.after(1);
    assert!(!page.contains("Hunger, thirst and sleep"), "{page}");
    assert!(page.contains("Difficulty: Normal"), "{page}");
}

#[test]
fn the_end_asks_first_and_does_not_hear_whoever_presses_twice() {
    let mut player = Player::new(Playing::default());
    player.opens(open_start);
    let question = player.uses("end");
    assert!(
        question.starts_with("# End the program?\n> [Stay]"),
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
    assert!(player.uses("stay").contains("> [To the first screen]"));
    player.uses("first-screen");
    player.after(A_MOMENT);
    assert!(player.uses("leave").starts_with("# nvengine\n"));
    assert_eq!(player.app.should_exit(), None);
    // The pause is gone, and nothing is below the first screen.
    let menus = &player.app.world().resource::<Menus>().0;
    assert!(!menus.has(&Owner::Engine, &pause::id()));
}

#[test]
fn what_becomes_possible_is_so_in_a_menu_that_is_open() {
    let mut player = Player::new(Playing::default());
    assert!(
        player
            .opens(open_pause)
            .contains("[Save] (cannot be used now)")
    );
    player
        .app
        .world_mut()
        .resource_mut::<Playing>()
        .in_the_pause
        .save = May::Yes;
    assert!(player.after(1).contains("  [Save]\n"));
    // The one who saves hears it.
    player.uses("save");
    let mut answers = player
        .app
        .world_mut()
        .resource_mut::<bevy::ecs::message::Messages<Answered>>();
    let last = answers.drain().last().expect("the player pressed it");
    assert_eq!(pause::Wish::of(&last.0), Some(pause::Wish::Save));
}
