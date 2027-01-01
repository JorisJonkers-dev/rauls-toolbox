// SPDX-License-Identifier: GPL-3.0-only

//! The first screen, the pause and the settings in the looks of both games, as Bevy lays them out: a controller and the mouse
//! reach every entry, wherever it stands.

use std::collections::BTreeSet;

use nvengine_ui::screens::pause::{self, Company, Here, Leaving, Quest, Saved};
use nvengine_ui::screens::start::{LastSave, SavedAt};
use nvengine_ui::{ENGLISH, Game, Moon, When, spoken};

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

fn open(size: [u32; 2], percent: i64, (played, look): (Game, &str), screen: Screen) -> Laid {
    let playing = Playing {
        game: played,
        name: "Nine Bells".to_owned(),
        company: Company::Host,
        ..Playing::default()
    };
    open_with(playing, size, percent, look, screen)
}

fn open_with(playing: Playing, size: [u32; 2], percent: i64, look: &str, screen: Screen) -> Laid {
    let mut laid = Laid::empty(size);
    laid.set(LOOK.name(), SettingValue::Text(look.to_owned()));
    laid.set(SIZE.name(), SettingValue::Integer(percent));
    let played = playing.game;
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
            let menu = settings_page::menu(
                all,
                &ENGLISH,
                played,
                None,
                false,
                None,
                &crate::OptionPreview::default(),
            );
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
        self.goes_to(&[Up, Down, Right, Up, Down], part);
    }

    /// The same, as far as it goes in each of these directions.
    pub(super) fn goes_to(&mut self, ways: &[Direction], part: &str) {
        for &way in ways {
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
    let sizes = SIZES.map(|size| (size, 100));
    let sizes = sizes.into_iter().chain([([320, 180], 200)]);
    let games = [Game::NewVegas, Game::Fallout3].into_iter().cycle();
    for ((size, percent), played) in sizes.zip(games) {
        everything_is_reached(size, percent, (played, "auto"));
    }
}

#[test]
fn like_the_original_a_controller_reaches_every_entry_too() {
    everything_is_reached([1600, 900], 100, (Game::NewVegas, "original"));
    everything_is_reached([1024, 768], 100, (Game::Fallout3, "original"));
    everything_is_reached([320, 180], 200, (Game::NewVegas, "original"));
}

fn everything_is_reached(size: [u32; 2], percent: i64, of: (Game, &str)) {
    use Direction::{Down, Left, Right, Up};
    // The names of the pages are below each other at the right, or beside each other at the top.
    let (along, into, back) = match of.1 {
        "original" => (Down, Left, &[Up, Right, Up, Down][..]),
        _ => (Right, Down, &[Up, Left, Right][..]),
    };
    for screen in SCREENS {
        let mut laid = open(size, percent, of, screen);
        let here = format!("{screen:?} of {of:?} on {size:?} at {percent}");
        let whole = laid.screen(size.map(|length| f32::from(u16::try_from(length).unwrap())));
        let mut reached = BTreeSet::from([laid.go(&[])]);
        if screen == Screen::Settings {
            laid.goes_to_the_names();
            reached.insert(laid.go(&[]));
            reached.extend(laid.far(along));
            let pages = reached.clone().into_iter();
            for page in pages.filter(|name| name.starts_with("page ")) {
                for way in [Down, Up] {
                    laid.goes_to(back, &page);
                    reached.insert(laid.step(into));
                    reached.extend(laid.far(way));
                }
            }
        } else {
            reached.extend(laid.far(Down));
            reached.extend(laid.far(Up));
        }
        assert_eq!(reached, laid.usable(), "{here}");
        let focus = laid.go(&[]);
        assert!(is_in(&whole, &laid.place(&focus)), "{here}: {focus}");
    }
}

#[test]
fn the_mouse_gives_every_entry_the_focus_and_a_click_on_an_arrow_takes_the_value_beside_it() {
    let mut laid = open([1600, 900], 100, (Game::NewVegas, "auto"), Screen::Settings);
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
    let place = middle(laid.place("page interface"));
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
        let mut laid = open([1600, 900], 100, (Game::NewVegas, "auto"), screen);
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
            let mut laid = open(size, 100, (Game::Fallout3, "original"), screen);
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

/// This again and again, until it has so many letters.
pub(super) fn spelled(word: &str, letters: usize) -> String {
    let all = word.chars().cycle().take(letters);
    all.collect::<String>().trim().to_owned()
}

/// Everything that there can be, with names of so many letters.
fn with_names_of(letters: usize, game: Game) -> Playing {
    let name = |word: &str| spelled(word, letters);
    let when = When {
        year: 2281,
        month: 9,
        day: 28,
        weekday: Some(3),
        hour: 20,
        minute: 48,
    };
    let moon = Moon {
        lit: 38,
        grows: true,
    };
    let goal = |at: usize| (name("Climb the tower and look for the rope "), at < 2);
    Playing {
        game,
        name: name("Nine Bells over the dry sea "),
        line: name("A story of three towns and one well "),
        mods: Some(1_280),
        saves: Some(1_204),
        last_save: Some(LastSave {
            name: "Ada".to_owned(),
            picture: None,
            place: name("Saltwell, the square "),
            when: Some(when),
            moon: Some(moon),
            level: Some(50),
            played: Some(Duration::from_mins(9_999)),
            saved: Some(SavedAt {
                days_ago: 1,
                clock: [20, 48],
            }),
        }),
        here: Here {
            place: Some(name("Saltwell, the square ")),
            when: Some(when),
            moon: Some(moon),
            weather: Some("thunderstorm".to_owned()),
            quest: Some(Quest {
                name: name("The silent bell "),
                goals: (0..4).map(goal).collect(),
            }),
            health: Some([1_186, 1_220]),
            action_points: Some([1_071, 1_085]),
            level: Some((50, [101_340, 102_050])),
        },
        players: Some(16),
        company: Company::Host,
        saved: Saved::Until(Duration::from_mins(1_499)),
        ..Playing::default()
    }
}

#[test]
fn no_text_is_cut_off_or_leaves_its_box() {
    let sizes = [[1280, 720], [1920, 1080], [2520, 1080], [1440, 1080]].map(|size| (size, 100));
    for (size, percent) in
        sizes
            .into_iter()
            .chain([([1600, 900], 130), ([1440, 1080], 160), ([1440, 1080], 200)])
    {
        for letters in [12, 60] {
            for screen in SCREENS {
                let playing = with_names_of(letters, Game::NewVegas);
                let mut laid = open_with(playing, size, percent, "auto", screen);
                let here = format!("{screen:?} on {size:?} at {percent} with names of {letters}");
                let texts = laid.texts();
                assert!(texts.len() > 3, "{here}: {texts:?}");
                let cut: Vec<_> = texts.iter().filter(|text| !text.is_whole).collect();
                assert!(cut.is_empty(), "{here}: {cut:?}");
                // A question lies above another menu.
                if screen != Screen::Leave {
                    for (at, one) in texts.iter().enumerate() {
                        for other in &texts[at + 1..] {
                            assert!(!is_over(one, other), "{here}: {one:?} and {other:?}");
                        }
                    }
                }
            }
        }
    }
}

/// Whether the letters of the two are on top of each other by more than the room around letters.
pub(super) fn is_over(one: &Written, other: &Written) -> bool {
    let [one, other] = [one.seen, other.seen];
    let across = one.right().min(other.right()) - one.left.max(other.left);
    let down = one.bottom().min(other.bottom()) - one.top.max(other.top);
    across > 1.0 && down > 4.0
}

/// The middle of a place.
fn middle(place: Rect) -> [f32; 2] {
    [
        place.left + place.width / 2.0,
        place.top + place.height / 2.0,
    ]
}
