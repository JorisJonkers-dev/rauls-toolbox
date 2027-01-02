// SPDX-License-Identifier: GPL-3.0-only

//! The wrist computer from a key to its pages, without anything that draws.

use std::time::Duration;

use bevy::app::App;
use bevy::ecs::message::Messages;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::input::mouse::{MouseButton, MouseButtonInput, MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::time::TimeUpdateStrategy;
use bevy::window::CursorMoved;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::SettingsPlugins;
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::Hills;
use nvengine_ui::screens::wrist::{List, Objective, Quest, Thing};
use nvengine_ui::{Direction, Places, PlainText, PlayerId, Shown, Theme, UiRenderer};

use super::*;
use crate::menus::MenusPlugin;

struct Player {
    app: App,
    screen: PlainText,
    wanted: Vec<(String, Does)>,
}

impl Player {
    fn new() -> Self {
        let mut app = App::new();
        let tenth = TimeUpdateStrategy::ManualDuration(Duration::from_millis(100));
        app.insert_resource(tenth)
            .add_plugins((SettingsPlugins, LoopPlugins, InputPlugins))
            .add_plugins(MenusPlugin {
                player: PlayerId(1),
            });
        app.insert_resource(RunningGame::new(MadeUpWorld::of(&[&Hills]).start()));
        app.update();
        app.update();
        Self {
            app,
            screen: PlainText::default(),
            wanted: Vec::new(),
        }
    }

    fn sees(&mut self) -> String {
        let mut menus = self.app.world_mut().resource_mut::<Menus>();
        menus.0.show(&mut self.screen, &Theme::CALM);
        self.screen.text().to_owned()
    }

    /// Presses a key and lets it go, and says what is seen then.
    fn key(&mut self, name: KeyCode) -> String {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.app.world_mut().write_message(KeyboardInput {
                key_code: name,
                logical_key: Key::Tab,
                state,
                text: None,
                repeat: false,
                window: bevy::ecs::entity::Entity::PLACEHOLDER,
            });
            self.app.update();
            self.hears();
        }
        // What it wants follows in this frame, and what changed then is seen in the next one.
        self.app.update();
        self.sees()
    }

    /// Holds the key that opens it for so many tenths of a second.
    fn holds(&mut self, tenths: u8) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::Tab,
                logical_key: Key::Tab,
                state,
                text: None,
                repeat: false,
                window: bevy::ecs::entity::Entity::PLACEHOLDER,
            });
            let frames = if state == ButtonState::Pressed {
                tenths
            } else {
                1
            };
            for _ in 0..frames {
                self.app.update();
            }
        }
        self.app.update();
    }

    fn wrist(&mut self) -> bevy::ecs::world::Mut<'_, Wrist> {
        self.app.world_mut().resource_mut::<Wrist>()
    }

    /// Goes to this part with the directions: down, and then along the lowest row.
    fn goes_to(&mut self, part: &str) {
        let mut seen = Vec::new();
        for direction in [Direction::Down, Direction::Left, Direction::Right] {
            for _ in 0..8 {
                let host = &mut self.app.world_mut().resource_mut::<Menus>().0;
                let focus = host.focus().map_or_default(ToString::to_string);
                if focus == part {
                    return;
                }
                host.navigate(direction);
                seen.push(focus);
                self.app.update();
                self.sees();
            }
        }
        panic!("{part} is not on the way: {seen:?}");
    }

    fn uses(&mut self, part: &str) -> String {
        self.goes_to(part);
        self.app.world_mut().resource_mut::<Menus>().0.activate();
        self.app.update();
        self.app.update();
        self.sees()
    }

    /// Takes what it wants now: a message is only there for two frames.
    fn hears(&mut self) {
        let mut wants = self.app.world_mut().resource_mut::<Messages<WithThing>>();
        let wants = wants.drain().map(|want| (want.key, want.does));
        self.wanted.extend(wants);
    }

    fn wants(&mut self) -> Vec<(String, Does)> {
        self.hears();
        std::mem::take(&mut self.wanted)
    }

    /// Takes the quests it wants now: a message is only there for two frames.
    fn hears_quests(&mut self) -> Vec<String> {
        let mut wants = self.app.world_mut().resource_mut::<Messages<WithQuest>>();
        wants.drain().map(|want| want.key).collect()
    }

    /// The name of the part with the focus now.
    fn focused(&mut self) -> String {
        self.app
            .world_mut()
            .resource_mut::<Menus>()
            .0
            .focus()
            .map_or_default(ToString::to_string)
    }

    /// Takes one step with a direction, and lets what follows from it happen, before he says what is seen.
    fn steps(&mut self, direction: Direction) -> String {
        self.app
            .world_mut()
            .resource_mut::<Menus>()
            .0
            .navigate(direction);
        self.app.update();
        self.app.update();
        self.sees()
    }

    /// What the mouse did in one frame: where it moved to, whether its button went down and up, and how far its
    /// wheel turned down. Then what follows from it has happened.
    fn mouse(&mut self, at: Option<[f32; 2]>, click: bool, down: f32) {
        let window = bevy::ecs::entity::Entity::PLACEHOLDER;
        let world = self.app.world_mut();
        if let Some(at) = at {
            world.write_message(CursorMoved {
                window,
                position: at.into(),
                delta: None,
            });
        }
        if click {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                world.write_message(MouseButtonInput {
                    button: MouseButton::Left,
                    state,
                    window,
                });
            }
        }
        if down != 0.0 {
            world.write_message(MouseWheel {
                unit: MouseScrollUnit::Line,
                x: 0.0,
                y: -down,
                window,
                phase: TouchPhase::Moved,
            });
        }
        self.app.update();
        self.app.update();
    }
}

fn hammer() -> Known {
    let thing = Thing {
        key: "7 0".to_owned(),
        list: List::Weapons,
        name: "Hammer".to_owned(),
        many: 1,
        weight: Some(3.5),
        value: Some(55),
        condition: Some(80),
        picture: None,
    };
    Known {
        things: vec![thing],
        ..Known::default()
    }
}

#[test]
fn one_key_opens_and_closes_it_and_it_is_where_it_was_closed() {
    let mut player = Player::new();
    assert_eq!(player.sees(), "");
    let items = player.key(KeyCode::Tab);
    assert!(items.contains("[Weapons*]"), "{items}");
    player.app.world_mut().resource_mut::<Menus>().0.turn(true);
    player.app.update();
    assert!(player.sees().contains("[Apparel*]"));
    let stats = player.uses("section stats");
    assert!(stats.contains("[Status*]"), "{stats}");
    assert_eq!(player.key(KeyCode::Tab), "");
    assert!(!player.wrist().is_open());
    assert!(player.key(KeyCode::Tab).contains("[Status*]"));
    // The other section still has its page.
    let items = player.uses("section items");
    assert!(items.contains("[Apparel*]"), "{items}");
    // The key for a step back closes it too, and opens no pause.
    assert_eq!(player.key(KeyCode::Escape), "");
}

#[test]
fn the_same_key_held_switches_the_light_and_opens_nothing() {
    let mut player = Player::new();
    for is_lit in [true, false, true] {
        player.holds(8);
        let wrist = player.wrist();
        assert_eq!((wrist.is_lit(), wrist.is_open()), (is_lit, false));
    }
    // A short press opens it, and the light stays as it is. Held while it is open, the key closes it and does no more.
    player.holds(1);
    assert!(player.wrist().is_open());
    player.holds(8);
    let wrist = player.wrist();
    assert_eq!((wrist.is_lit(), wrist.is_open()), (true, false));
    // Without a game there is none.
    player.app.world_mut().remove_resource::<RunningGame>();
    player.app.update();
    assert!(!player.wrist().is_lit());
}

#[test]
fn what_is_known_is_seen_and_forgotten_when_it_closes() {
    let mut player = Player::new();
    player.key(KeyCode::Tab);
    player.wrist().known = hammer();
    player.app.update();
    assert!(player.sees().contains("Hammer"));
    player.goes_to("thing 7 0");
    player.app.update();
    let beside = player.sees();
    assert!(beside.contains("3.5") && beside.contains("80%"), "{beside}");
    player.key(KeyCode::Tab);
    assert_eq!(player.wrist().known, Known::default());
}

#[test]
fn a_thing_is_used_and_dropped_and_a_line_about_it_goes_with_the_next_row() {
    let mut player = Player::new();
    player.key(KeyCode::Tab);
    player.wrist().known = hammer();
    player.app.update();
    player.uses("thing 7 0");
    assert_eq!(player.wants(), [("7 0".to_owned(), Does::Use)]);
    player.wrist().said = Some("Not now.".to_owned());
    player.app.update();
    assert!(player.sees().contains("Not now."));
    player.key(KeyCode::KeyQ);
    assert_eq!(player.wants(), [("7 0".to_owned(), Does::Drop)]);
    let host = &mut player.app.world_mut().resource_mut::<Menus>().0;
    host.navigate(Direction::Up);
    player.app.update();
    player.app.update();
    assert!(!player.sees().contains("Not now."));
}

#[test]
fn nothing_is_drawn_again_while_nothing_changes() {
    let mut player = Player::new();
    player.key(KeyCode::Tab);
    player.wrist().known = hammer();
    for _ in 0..3 {
        player.app.update();
    }
    let mut counted = Counted::default();
    let mut frames = |player: &mut Player, frames: usize| {
        for _ in 0..frames {
            player.app.update();
            let mut menus = player.app.world_mut().resource_mut::<Menus>();
            menus.0.show(&mut counted, &Theme::CALM);
        }
        std::mem::take(&mut counted.0)
    };
    // The first look at another screen counts.
    assert!(frames(&mut player, 1) > 0);
    assert_eq!(frames(&mut player, 5), 0);
    player.wrist().known.caps = Some(3);
    assert!(frames(&mut player, 2) > 0);
    assert_eq!(frames(&mut player, 5), 0);
}

/// Counts how often a menu is drawn.
#[derive(Debug, Default)]
struct Counted(usize);

impl UiRenderer for Counted {
    fn draw(&mut self, _: Option<&Shown<'_>>, _: &Theme) {
        self.0 += 1;
    }

    fn places(&mut self) -> Option<Places> {
        None
    }
}

#[test]
fn it_opens_neither_without_a_game_nor_over_another_menu_and_closes_with_the_game() {
    let mut player = Player::new();
    player.key(KeyCode::Escape);
    let pause = player.sees();
    assert_eq!(player.key(KeyCode::Tab), pause);
    player.key(KeyCode::Escape);
    player.key(KeyCode::Tab);
    assert!(player.wrist().is_open());
    player.app.world_mut().remove_resource::<RunningGame>();
    player.app.update();
    assert_eq!(
        (player.sees().as_str(), player.wrist().is_open()),
        ("", false)
    );
    assert_eq!(player.key(KeyCode::Tab), "");
}

/// Somebody with one made-up quest on his list.
fn with_a_quest() -> Known {
    let quest = Quest {
        key: "1".to_owned(),
        name: "Find the bell".to_owned(),
        is_bright: true,
        is_followed: false,
        objectives: vec![Objective {
            text: "Ring the bell".to_owned(),
            is_done: false,
        }],
    };
    Known {
        quests: vec![quest],
        ..Known::default()
    }
}

#[test]
fn a_quest_is_followed_by_a_click_and_the_mark_goes_with_the_knowledge() {
    let mut player = Player::new();
    player.key(KeyCode::Tab);
    player.uses("section data");
    player.wrist().known = with_a_quest();
    player.app.update();
    // To the page of the quests.
    for _ in 0..2 {
        player.app.world_mut().resource_mut::<Menus>().0.turn(true);
        player.app.update();
    }
    // Onto the row of the quest: the objectives of it come with the focus.
    player.goes_to("quest 1");
    let seen = player.sees();
    assert!(seen.contains("Find the bell"), "{seen}");
    assert!(seen.contains("Ring the bell"), "{seen}");
    // A click on the row is the wish to follow the quest.
    player.app.world_mut().resource_mut::<Menus>().0.activate();
    player.app.update();
    player.app.update();
    assert_eq!(player.hears_quests(), ["1".to_owned()]);
    // When the knowledge says it is followed, the mark goes with it.
    player.wrist().known.quests[0].is_followed = true;
    player.app.update();
    let seen = player.sees();
    assert!(seen.contains("[Find the bell] *"), "{seen}");
}

/// Two quests on his list: one with a single objective, and one with these. The one with many stands last,
/// for the list of the objectives stands below the list of the quests, and down from a row goes below it.
fn with_quests(texts: &[String]) -> Known {
    let objective = |text: &str| Objective {
        text: text.to_owned(),
        is_done: false,
    };
    let other = Quest {
        key: "1".to_owned(),
        name: "Open the door".to_owned(),
        is_bright: true,
        is_followed: false,
        objectives: vec![objective("Open it.")],
    };
    let owner = Quest {
        key: "2".to_owned(),
        name: "Find the bell".to_owned(),
        is_bright: true,
        is_followed: false,
        objectives: texts.iter().map(|text| objective(text)).collect(),
    };
    Known {
        quests: vec![other, owner],
        ..Known::default()
    }
}

/// Opens the page of the quests with these objectives of the last quest, more than fit in the list.
fn on_the_quests(player: &mut Player, texts: &[String]) {
    player.screen = PlainText::with_lists_of(5);
    player.key(KeyCode::Tab);
    player.uses("section data");
    player.wrist().known = with_quests(texts);
    player.app.update();
    for _ in 0..2 {
        player.app.world_mut().resource_mut::<Menus>().0.turn(true);
        player.app.update();
    }
    player.goes_to("quest 2");
}

#[test]
fn the_directions_reach_every_objective_and_lead_back_to_their_quest() {
    let mut player = Player::new();
    // More objectives than fit in the list, and one of them long, so that all of it is read.
    let long = "Ring the bell of the old tower and leave it ringing behind you when you go down into the dark";
    let texts: Vec<String> = (0..12)
        .map(|at| {
            if at == 5 {
                long.to_owned()
            } else {
                format!("Ring the bell {at}.")
            }
        })
        .collect();
    on_the_quests(&mut player, &texts);
    let seen = player.sees();
    assert!(seen.contains(&texts[0]), "{seen}");
    assert!(!seen.contains("Open it."), "{seen}");
    // Down from the row of the quest to its first objective, and on to the last one.
    for (at, text) in texts.iter().enumerate() {
        let seen = player.steps(Direction::Down);
        assert_eq!(player.focused(), format!("goal {at}"));
        // The list still belongs to the same quest, and the text of the one with the focus is shown whole.
        assert!(seen.contains(text), "{seen}");
        assert!(!seen.contains("Open it."), "{seen}");
    }
    // Back up to the first one.
    for (at, text) in texts.iter().enumerate().take(11).rev() {
        let seen = player.steps(Direction::Up);
        assert_eq!(player.focused(), format!("goal {at}"));
        assert!(seen.contains(text), "{seen}");
        assert!(!seen.contains("Open it."), "{seen}");
    }
    // And from it back to the row of the quest that the objectives belong to, not to the first row.
    let seen = player.steps(Direction::Up);
    assert_eq!(player.focused(), "quest 2");
    assert!(seen.contains("Find the bell"), "{seen}");
    assert!(seen.contains(&texts[0]), "{seen}");
}

#[test]
fn a_click_on_an_objective_and_the_wheel_over_the_list() {
    let mut player = Player::new();
    let texts: Vec<String> = (0..12).map(|at| format!("Ring the bell {at}.")).collect();
    on_the_quests(&mut player, &texts);
    // A click on an objective: the mouse moves to its row, and the button goes down and up.
    let seen = player.sees();
    let lines: Vec<_> = seen.lines().collect();
    let row = lines
        .iter()
        .position(|line| line.contains(&texts[2]))
        .unwrap();
    let y = f32::from(u16::try_from(row).unwrap()) + 0.5;
    player.mouse(Some([2.0, y]), true, 0.0);
    assert_eq!(player.focused(), "goal 2");
    let seen = player.sees();
    assert!(seen.contains(&texts[2]), "{seen}");
    assert!(!seen.contains("Open it."), "{seen}");
    // The wheel over the list moves it down to the last objectives, and not the focus.
    player.mouse(None, false, 1.0);
    let seen = player.sees();
    assert!(seen.contains(&texts[11]), "{seen}");
    assert!(!seen.contains(&texts[0]), "{seen}");
    assert_eq!(player.focused(), "goal 2");
}

/// Four quests, each with two objectives of its own, all open.
fn with_four_quests() -> Known {
    let quest = |key: &str, first: &str, second: &str| Quest {
        key: key.to_owned(),
        name: format!("Quest {key}"),
        is_bright: true,
        is_followed: false,
        objectives: vec![
            Objective {
                text: first.to_owned(),
                is_done: false,
            },
            Objective {
                text: second.to_owned(),
                is_done: false,
            },
        ],
    };
    Known {
        quests: vec![
            quest("1", "First of 1", "Second of 1"),
            quest("2", "First of 2", "Second of 2"),
            quest("3", "First of 3", "Second of 3"),
            quest("4", "First of 4", "Second of 4"),
        ],
        ..Known::default()
    }
}

/// Opens the page of the quests with this knowledge, in a look whose lists show this many lines.
fn on_the_quests_page(player: &mut Player, known: Known, lines: usize) {
    player.screen = PlainText::with_lists_of(lines);
    player.key(KeyCode::Tab);
    player.uses("section data");
    player.wrist().known = known;
    player.app.update();
    for _ in 0..2 {
        player.app.world_mut().resource_mut::<Menus>().0.turn(true);
        player.app.update();
    }
}

/// Points at the row whose line holds this text, so that it gets the focus.
fn point_row(player: &mut Player, text: &str) {
    let seen = player.sees();
    let row = seen.lines().position(|line| line.contains(text)).unwrap();
    let y = f32::from(u16::try_from(row).unwrap()) + 0.5;
    player.mouse(Some([2.0, y]), false, 0.0);
}

/// The way back from an objective leads to the row of the quest that the objectives belong to,
/// wherever that row stands: first, in the middle, or last. The objectives are entered with the
/// mouse, because in this look they stand below the list of the quests; the way back is walked with
/// the directions alone.
#[test]
fn the_way_back_leads_to_the_row_of_the_owner_wherever_it_stands() {
    for owner in [1, 2, 4] {
        let mut player = Player::new();
        on_the_quests_page(&mut player, with_four_quests(), 12);
        // The mouse on the row of the owner: its objectives come with the focus.
        point_row(&mut player, &format!("Quest {owner}"));
        assert_eq!(player.focused(), format!("quest {owner}"), "owner {owner}");
        let seen = player.sees();
        assert!(seen.contains(&format!("First of {owner}")), "{seen}");
        // The mouse on the first objective, and down to the second one and back up.
        point_row(&mut player, &format!("First of {owner}"));
        assert_eq!(player.focused(), "goal 0", "owner {owner}");
        player.steps(Direction::Down);
        assert_eq!(player.focused(), "goal 1", "owner {owner}");
        player.steps(Direction::Up);
        assert_eq!(player.focused(), "goal 0", "owner {owner}");
        // Up from the first objective goes back to the row of the owner, not to another quest.
        player.steps(Direction::Up);
        assert_eq!(player.focused(), format!("quest {owner}"), "owner {owner}");
        // And to the left from an objective, back to the same row.
        point_row(&mut player, &format!("First of {owner}"));
        assert_eq!(player.focused(), "goal 0", "owner {owner}");
        player.steps(Direction::Left);
        assert_eq!(player.focused(), format!("quest {owner}"), "owner {owner}");
    }
}

/// A list of another quest begins at its top, and that of the same quest stays where it was.
#[test]
fn another_quests_list_begins_at_its_top() {
    let mut player = Player::new();
    // Two quests, each with more objectives than fit in the list.
    let objectives = |word: &str| {
        (0..12)
            .map(|at| Objective {
                text: format!("{word} {at}."),
                is_done: false,
            })
            .collect::<Vec<_>>()
    };
    let quest = |key: &str, name: &str, objectives: Vec<Objective>| Quest {
        key: key.to_owned(),
        name: name.to_owned(),
        is_bright: true,
        is_followed: false,
        objectives,
    };
    on_the_quests_page(
        &mut player,
        Known {
            quests: vec![
                quest("1", "Open the door", objectives("Open it")),
                quest("2", "Find the bell", objectives("Ring the bell")),
            ],
            ..Known::default()
        },
        5,
    );
    // Onto the row of the last quest, and the mouse on its first objective.
    player.goes_to("quest 2");
    point_row(&mut player, "Ring the bell 0.");
    assert_eq!(player.focused(), "goal 0");
    // The wheel over the list scrolls it to the bottom, and the focus stays where it was.
    for _ in 0..3 {
        player.mouse(None, false, 1.0);
    }
    let seen = player.sees();
    assert!(seen.contains("[ ] Ring the bell 11."), "{seen}");
    assert!(!seen.contains("[ ] Ring the bell 0."), "{seen}");
    assert_eq!(player.focused(), "goal 0");
    // The mouse on the row of the same quest: its list stays where it was.
    point_row(&mut player, "Find the bell");
    assert_eq!(player.focused(), "quest 2");
    let seen = player.sees();
    assert!(seen.contains("[ ] Ring the bell 11."), "{seen}");
    assert!(!seen.contains("[ ] Ring the bell 0."), "{seen}");
    // The mouse on the row of another quest: its list begins at its top.
    point_row(&mut player, "Open the door");
    assert_eq!(player.focused(), "quest 1");
    let seen = player.sees();
    assert!(seen.contains("[ ] Open it 0."), "{seen}");
    assert!(!seen.contains("[ ] Open it 11."), "{seen}");
}
