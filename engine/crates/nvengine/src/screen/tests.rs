// SPDX-License-Identifier: GPL-3.0-only

use nvengine_ui::{
    DisplayColour, NodeId, Places as Parts, Shown, Theme, UiHost, UiRenderer, UiRequest,
};
use nvplay_contract::game::Game;
use nvplay_ownership::Invalid;

use super::*;

fn plan(games: &[Game]) -> LaunchPlan {
    LaunchPlan {
        games: games.to_vec(),
        ..LaunchPlan::default()
    }
}

/// One of each kind: with two commands, with one, and with none.
fn reasons() -> [Refused; 3] {
    [
        Refused::Invalid(Invalid::NoRecord),
        Refused::Invalid(Invalid::Expired),
        Refused::NoCopy("there is no made-up file in the game".to_owned()),
    ]
}

/// A screen of this size, and the words that were drawn on it last.
struct Screen([f32; 2], Vec<String>);

impl UiRenderer for Screen {
    fn screen(&self) -> Option<[f32; 2]> {
        Some(self.0)
    }

    fn draw(&mut self, shown: Option<&Shown<'_>>, _: &Theme) {
        let parts = shown.into_iter().flat_map(|shown| shown.tree.parts());
        let words = parts.map(|part| part.kind.text().to_owned());
        self.1 = words.filter(|words| !words.is_empty()).collect();
    }

    fn places(&mut self) -> Option<Parts> {
        None
    }
}

/// The menu for this reason on a screen of this size.
fn shown(refused: &Refused, look: GameLook, size: [f32; 2]) -> (UiHost, Vec<String>) {
    let mut host = UiHost::new(PlayerId(0));
    host.use_faces(Arc::new(Places::default()));
    let model = menu(host.texts(), "A made-up game", refused);
    let open = UiRequest::Open(PlayerId(0), model);
    host.handle(&Owner::Engine, open).unwrap();
    let mut screen = Screen(size, Vec::new());
    host.show(&mut screen, &look.theme(DisplayColour::OfTheLook, false));
    (host, screen.1)
}

#[test]
fn it_says_the_game_the_reason_and_every_command() {
    for refused in reasons() {
        let (host, words) = shown(&refused, GameLook::NewVegas, [1600.0, 900.0]);
        let has = |text: &str| words.iter().any(|words| words == text);
        assert!(has("A made-up game") && has(TITLE), "{words:?}");
        let why = format!("{}.", sentence(&refused.to_string()));
        assert!(
            has(&why) && why.starts_with(char::is_uppercase),
            "{words:?}"
        );
        for command in refused.help().commands {
            assert!(has(command), "{command}: {words:?}");
        }
        assert_eq!(has(IN_THE_WINDOW), !refused.help().commands.is_empty());
        assert_eq!(host.focus().map(NodeId::as_str), Some("leave"));
    }
}

/// No part stands on another one or beside the screen, in both looks and on screens of every shape.
#[test]
fn everything_has_its_own_place_on_every_screen() {
    for refused in reasons() {
        for size in [
            [1600.0, 900.0],
            [2100.0, 900.0],
            [1200.0, 900.0],
            [1000.0, 620.0],
        ] {
            for look in [GameLook::NewVegas, GameLook::Fallout3] {
                let (host, _) = shown(&refused, look, size);
                let shown = host.shown().unwrap();
                let arrangement = shown.arrangement.expect("a game has places for it");
                let placed: Vec<_> = arrangement.placed.iter().collect();
                for (at, (id, one)) in placed.iter().enumerate() {
                    let one = one.rect;
                    assert!(
                        one.left >= 0.0 && one.top >= 0.0 && one.width > 0.0 && one.height > 0.0,
                        "{size:?} {id:?}: {one:?}"
                    );
                    assert!(
                        one.right() <= size[0] && one.bottom() <= size[1],
                        "{size:?} {id:?}: {one:?}"
                    );
                    for (other_id, other) in &placed[at + 1..] {
                        let other = other.rect;
                        let is_apart = one.right() <= other.left
                            || other.right() <= one.left
                            || one.bottom() <= other.top
                            || other.bottom() <= one.top;
                        assert!(is_apart, "{size:?}: {id:?} is on {other_id:?}");
                    }
                }
            }
        }
    }
    // With letters that are very large it is the box of every other menu, and the plain look puts everything itself.
    let (host, _) = shown(&reasons()[0], GameLook::NewVegas, [800.0, 450.0]);
    let arrangement = host.shown().unwrap().arrangement.unwrap();
    assert!(!arrangement.placed.contains_key(&"commands".into()));
    let (host, _) = shown(&reasons()[0], GameLook::Plain, [1600.0, 900.0]);
    assert!(host.shown().unwrap().arrangement.is_none());
}

#[test]
fn the_button_and_a_step_back_end_the_program_and_nothing_else_does() {
    for leaves in [UiHost::activate, UiHost::back] {
        let mut app = app(&plan(&[Game::Fallout3]), &reasons()[0], None);
        app.finish();
        app.cleanup();
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.should_exit(), None);
        leaves(&mut app.world_mut().resource_mut::<Menus>().0);
        app.update();
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }
}

#[test]
fn the_look_is_that_of_the_game_in_the_plan() {
    for (games, look, name) in [
        (
            &[Game::NewVegas][..],
            GameLook::NewVegas,
            "Fallout: New Vegas",
        ),
        (&[Game::Fallout3][..], GameLook::Fallout3, "Fallout 3"),
        (
            &[Game::NewVegas, Game::Fallout3][..],
            GameLook::NewVegas,
            "Tale of Two Wastelands",
        ),
    ] {
        let app = app(&plan(games), &reasons()[0], None);
        let playing = app.world().resource::<Playing>();
        assert_eq!(GameLook::from(playing.game), look, "{name}");
        assert_eq!(playing.name, name);
    }
}
