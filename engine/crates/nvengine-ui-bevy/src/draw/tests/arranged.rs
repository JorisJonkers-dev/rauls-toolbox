// SPDX-License-Identifier: GPL-3.0-only

//! The first screen, the pause and the settings in the looks of both games, as Bevy lays them out: a controller and the mouse
//! reach every entry, wherever it stands.

use std::collections::BTreeSet;

use nvengine_ui::screens::pause::{self, Company, Leaving, Saved};
use nvengine_ui::{ENGLISH, Game, spoken};

use super::*;
use crate::engine_menus::{Playing, open_pause, open_start};
use crate::settings_page;

/// 16:9, 21:9 and 4:3, and a tiny one.
const SIZES: [[u32; 2]; 4] = [[1600, 900], [2520, 1080], [1024, 768], [320, 180]];

/// Which of the menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Start,
    Pause,
    Settings,
    Leave,
}

const SCREENS: [Screen; 4] = [
    Screen::Start,
    Screen::Pause,
    Screen::Settings,
    Screen::Leave,
];

fn open(size: [u32; 2], percent: i64, played: Game, screen: Screen) -> Laid {
    let mut laid = Laid::empty(size);
    laid.set(SIZE.name(), SettingValue::Integer(percent));
    let playing = Playing {
        game: played,
        name: "Nine Bells".to_owned(),
        company: Company::Host,
        ..Playing::default()
    };
    laid.app.insert_resource(playing.clone());
    let menus = |laid: &mut Laid, menu: UiModel| {
        let open = UiRequest::Open(PLAYER, menu);
        laid.menus().handle(&Owner::Engine, open).unwrap();
    };
    let world = laid.app.world_mut();
    match screen {
        Screen::Start => open_start(&mut world.resource_mut::<Menus>(), &playing),
        Screen::Pause | Screen::Leave => {
            open_pause(&mut world.resource_mut::<Menus>(), &playing);
        }
        Screen::Settings => {
            open_start(&mut world.resource_mut::<Menus>(), &playing);
            let all = world.resource::<Settings>();
            let menu = settings_page::menu(all, &ENGLISH, played, None, false);
            menus(&mut laid, menu);
        }
    }
    if screen == Screen::Leave {
        let long = nvengine_ui::screens::MOMENT;
        let menu = pause::question(&ENGLISH, Leaving::End, Company::Host, Saved::Never, long);
        menus(&mut laid, menu);
    }
    laid.menus().use_device(Device::Pad);
    laid.settle();
    laid
}

impl Laid {
    /// One step, and the part with the focus then.
    pub(super) fn step(&mut self, way: Direction) -> String {
        self.menus().navigate(way);
        self.app.update();
        self.app.update();
        let focus = self.menus().focus().expect("something has the focus");
        focus.to_string()
    }

    /// Goes this way until it leads no further, and gives everything on it.
    pub(super) fn far(&mut self, way: Direction) -> BTreeSet<String> {
        let mut all = BTreeSet::new();
        let mut before = String::new();
        let mut last = Vec::new();
        for _ in 0..200 {
            let now = self.step(way);
            // A step can also read on.
            if now == before && self.step(way) == now {
                return all;
            }
            all.insert(now.clone());
            last.push(now.clone());
            before = now;
        }
        let places = |part: &String| (part.clone(), self.place(part));
        let places: Vec<_> = last[190..].iter().map(places).collect();
        panic!("{way:?} never ends: {places:#?}");
    }

    /// Goes to this part with the directions alone.
    pub(super) fn to(&mut self, part: &str) {
        use Direction::{Down, Right, Up};
        for way in [Up, Down, Right, Up, Down] {
            for _ in 0..60 {
                if self
                    .menus()
                    .focus()
                    .is_some_and(|focus| focus.as_str() == part)
                {
                    return;
                }
                let before = self.menus().focus().map(ToString::to_string);
                if Some(self.step(way)) == before {
                    break;
                }
            }
        }
        panic!("nothing leads to {part}");
    }

    /// The parts of the menu on top that can be used, also those on other pages.
    fn usable(&mut self) -> BTreeSet<String> {
        let shown = self.menus().shown().unwrap();
        let parts = shown.tree.parts().iter().filter(|part| part.is_used());
        parts.map(|part| part.id.to_string()).collect()
    }
}

#[test]
fn a_controller_reaches_every_entry_and_each_is_seen_where_the_focus_is() {
    for (size, percent) in SIZES
        .map(|size| (size, 100))
        .into_iter()
        .chain([([320, 180], 200)])
    {
        for played in [Game::NewVegas, Game::Fallout3] {
            for screen in SCREENS {
                let mut laid = open(size, percent, played, screen);
                let here = format!("{screen:?} of {played:?} on {size:?} at {percent}");
                let whole =
                    laid.screen(size.map(|length| f32::from(u16::try_from(length).unwrap())));
                let mut reached = BTreeSet::from([laid.go(&[])]);
                if screen == Screen::Settings {
                    let names = laid.far(Direction::Down);
                    reached.extend(names.iter().cloned());
                    for page in reached
                        .clone()
                        .iter()
                        .filter(|name| name.starts_with("page "))
                    {
                        for way in [Direction::Down, Direction::Up] {
                            laid.to(page);
                            reached.insert(laid.step(Direction::Left));
                            reached.extend(laid.far(way));
                        }
                    }
                } else {
                    reached.extend(laid.far(Direction::Down));
                    reached.extend(laid.far(Direction::Up));
                }
                assert_eq!(reached, laid.usable(), "{here}");
                let focus = laid.go(&[]);
                assert!(is_in(&whole, &laid.place(&focus)), "{here}: {focus}");
            }
        }
    }
}

#[test]
fn the_mouse_gives_every_entry_the_focus_and_a_click_on_an_arrow_takes_the_value_beside_it() {
    let mut laid = open([1600, 900], 100, Game::NewVegas, Screen::Settings);
    laid.menus().use_device(Device::Mouse);
    for part in [
        "page display",
        "page sound",
        "back",
        "reset play",
        "game.needs",
        "save.on-wait",
    ] {
        let place = middle(laid.place(part));
        laid.menus().point(place);
        assert_eq!(laid.go(&[]), part);
    }
    // One that nothing happens with takes no click, and one of ours takes the next word or the one before.
    let locked = laid.place("game.difficulty");
    laid.menus().press(middle(locked));
    laid.menus().release();
    assert_eq!(laid.menus().answers(), []);
    let place = middle(laid.place("page display"));
    laid.menus().press(place);
    laid.menus().release();
    laid.settle();
    let chosen = |laid: &mut Laid| {
        laid.app.update();
        laid.settle();
        laid.app.world().resource::<Settings>().get(crate::COLOUR)
    };
    let after = |laid: &mut Laid| middle(laid.place("ui.colour.display"));
    let at = after(&mut laid);
    laid.menus().press(at);
    laid.menus().release();
    assert_eq!(chosen(&mut laid), "amber");
    laid.menus().press(at);
    laid.menus().release();
    assert_eq!(chosen(&mut laid), "green");
    let before = laid.before("ui.colour.display");
    laid.menus().press(middle(before));
    laid.menus().release();
    assert_eq!(chosen(&mut laid), "amber");
}

#[test]
fn every_entry_is_said_with_its_words() {
    for screen in SCREENS {
        let mut laid = open([1600, 900], 100, Game::NewVegas, screen);
        laid.go(&[]);
        for _ in 0..12 {
            let shown = laid.menus().shown().unwrap();
            let part = &shown.tree.parts()[shown.focus.unwrap()];
            let said = spoken(&shown).unwrap();
            assert!(said.starts_with(part.kind.text()), "{said}");
            assert_eq!(said.contains(ENGLISH.cannot_be_used), part.locked, "{said}");
            // An entry that nothing happens with says why.
            assert!(
                !part.locked || said.ends_with(part.about.as_deref().unwrap()),
                "{said}"
            );
            laid.step(Direction::Down);
        }
    }
}

#[test]
fn the_entries_stand_in_the_lower_half_of_the_right_third_and_the_sentence_beside_them() {
    for size in [[1600, 900], [2520, 1080], [1024, 768]] {
        for screen in [Screen::Start, Screen::Pause] {
            let mut laid = open(size, 100, Game::Fallout3, screen);
            let [wide, high] = laid.app.world().resource::<Drawing>().screen.unwrap();
            let entries = laid.place("entries");
            // In a session the pause has one line more than the original, and that one is above the half.
            let first = laid.place("go-on");
            assert!(
                first.top >= high / 2.0 - 2.0,
                "{screen:?} on {size:?}: {first:?}"
            );
            assert!(entries.left >= wide * 2.0 / 3.0 - 2.0, "{entries:?}");
            assert!(entries.bottom() <= high * 0.95 && entries.bottom() > high * 0.9);
        }
    }
}

/// The middle of a place.
fn middle(place: Rect) -> [f32; 2] {
    [
        place.left + place.width / 2.0,
        place.top + place.height / 2.0,
    ]
}
