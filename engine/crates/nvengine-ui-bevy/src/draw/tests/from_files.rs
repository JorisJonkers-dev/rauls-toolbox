// SPDX-License-Identifier: GPL-3.0-only

//! The menus of a made-up game out of its files, as Bevy lays them out. The files lie in a folder, and those of a mod in
//! another one.

use std::collections::BTreeSet;
use std::sync::Arc;

use nvdata_testkit::TempDir;
use nvdata_testkit::menu::screens::{self, Hand};
use nvengine_assets::{AssetSource, GameFiles, Layers};
use nvengine_ui::bindings::{Binding, Bindings};
use nvengine_ui::{Decor, Drawn, Game, spoken};

use super::*;
use crate::art::Shows;
use crate::display::OnDisplay;
use crate::engine_menus::{Playing, open_pause, open_start};
use crate::files::BindingsOfMenus;
use crate::settings::{LESS_MOTION, MENU_FILES, SHADE};

struct Folders {
    game: TempDir,
    of_a_mod: TempDir,
}

fn write(folder: &TempDir, path: &str, bytes: &[u8]) {
    let file = path
        .split('/')
        .fold(folder.path().to_owned(), |file, part| file.join(part));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, bytes).unwrap();
}

/// The made-up menus on a screen with the face that this word says, and with a mod when there are files for it. The folders go when
/// they are dropped.
fn made_up(
    game: Game,
    hand: Hand,
    face: &str,
    files_of_the_mod: &[(&str, Vec<u8>)],
) -> (Laid, Folders) {
    let folders = Folders {
        game: TempDir::new("menus-of-the-game"),
        of_a_mod: TempDir::new("menus-of-a-mod"),
    };
    let mut bindings = Bindings::default();
    let menus = screens::screens(hand).into_iter();
    for menu in menus.chain([screens::display(hand)]) {
        write(&folders.game, menu.file, &menu.part.bytes());
        bindings = bindings.with(menu.menu.into(), Binding::read(&menu.binding).unwrap());
    }
    for (path, bytes) in screens::pictures() {
        write(&folders.game, path, &bytes);
    }
    for (path, bytes) in files_of_the_mod {
        write(&folders.of_a_mod, path, bytes);
    }
    let folder = |name: &str, folder: &TempDir| (name.to_owned(), folder.path().to_owned());
    let layers = Layers {
        folders: vec![
            folder("Game", &folders.game),
            folder("Bells", &folders.of_a_mod),
        ],
        ..Layers::default()
    };
    let mut laid = Laid::empty([1600, 900]);
    laid.app
        .insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))))
        .insert_resource(BindingsOfMenus(Some(bindings)))
        .insert_resource(Playing {
            game,
            ..Playing::default()
        });
    laid.set(MENU_FILES.name(), SettingValue::Text(face.to_owned()));
    laid.app.update();
    laid.menus().use_device(Device::Pad);
    (laid, folders)
}

impl Laid {
    fn opens(&mut self, menu: fn(&mut Menus, &Playing)) {
        let playing = self.app.world().resource::<Playing>().clone();
        menu(&mut self.app.world_mut().resource_mut::<Menus>(), &playing);
        self.settle();
    }

    fn uses(&mut self) {
        self.menus().activate();
        self.settle();
    }

    /// Whether the menu has the face of its file, so that the engine draws none of its entries.
    fn is_from_a_file(&mut self) -> bool {
        let shown = self.menus().shown().unwrap();
        let placed = &shown.arrangement.unwrap().placed;
        placed
            .get(&"settings".into())
            .is_some_and(|placed| placed.hollow)
    }

    fn close(&mut self) {
        let menu = self.menus().top().unwrap().1.clone();
        let close = UiRequest::Close(menu);
        self.menus().handle(&Owner::Engine, close).unwrap();
        self.settle();
    }

    /// Everything that the directions lead to on the page that is shown.
    fn all_around(&mut self) -> BTreeSet<String> {
        let mut all = BTreeSet::from([self.go(&[])]);
        for way in [Direction::Up, Direction::Down] {
            for side in [Direction::Left, Direction::Right] {
                all.extend(self.far(way));
                all.insert(self.go(&[side]));
            }
        }
        for way in [Direction::Up, Direction::Down] {
            all.extend(self.far(way));
        }
        all
    }

    fn on_this_page(&mut self) -> BTreeSet<String> {
        let shown = self.menus().shown().unwrap();
        let parts = shown.tree.parts().iter().enumerate();
        let parts = parts.filter(|(at, part)| part.is_used() && shown.tree.is_shown(*at));
        parts.map(|(_, part)| part.id.to_string()).collect()
    }
}

const GAMES: [(Game, Hand); 2] = [(Game::NewVegas, Hand::Right), (Game::Fallout3, Hand::Left)];

#[test]
fn a_controller_reaches_every_part_of_the_menus_out_of_files() {
    for (game, hand) in GAMES {
        let (mut laid, _folders) = made_up(game, hand, "game", &[]);
        for (menu, stays) in [(open_start as fn(&mut _, &_), false), (open_pause, true)] {
            laid.opens(menu);
            assert!(laid.is_from_a_file(), "{game:?}");
            assert_eq!(laid.all_around(), laid.on_this_page(), "{game:?}");
            let left = laid.place("settings").left;
            assert_eq!(left > 500.0, hand == Hand::Right, "{left}");
            if !stays {
                laid.close();
            }
        }
        laid.to("settings");
        laid.uses();
        laid.goes_to_the_names();
        assert_eq!(laid.go(&[]), "page play");
        // The page is shown whose name has the focus, and its options are at the other side.
        let names = laid.far(Direction::Down);
        assert!(names.contains("back") && names.len() > 4, "{names:?}");
        let into = match hand {
            Hand::Right => Direction::Left,
            Hand::Left => Direction::Right,
        };
        for page in names.iter().filter(|name| name.starts_with("page ")) {
            laid.to(page);
            let list = laid.place(&page.replace("page", "list"));
            let mut options = laid.on_this_page();
            options.retain(|part| !names.contains(part) && part != "page play");
            // Up to the first option and down to the last one, and each is all in sight when it has the focus.
            let is_out = |focus: &String| names.contains(focus) || focus == "page play";
            for way in [Direction::Up, Direction::Down] {
                let mut focus = laid.go(&[]);
                if is_out(&focus) {
                    laid.to(page);
                    focus = laid.step(into);
                }
                let mut stays = 0;
                // A step can also read on, so it has to stay twice. A step at an end can lead out of the list.
                while stays < 2 && !is_out(&focus) {
                    let place = laid.place(&focus);
                    let is_seen = place.width > 100.0 && place.height > 20.0;
                    assert!(
                        is_seen && is_in(&list, &place),
                        "{focus}: {place:?} in {list:?}"
                    );
                    options.remove(&focus);
                    let next = laid.step(way);
                    stays = if next == focus { stays + 1 } else { 0 };
                    focus = next;
                }
            }
            assert_eq!(options, BTreeSet::new(), "{page} of {game:?}");
        }
    }
}

#[test]
fn the_mouse_and_its_wheel_work_in_a_menu_out_of_a_file() {
    let (mut laid, _folders) = made_up(Game::NewVegas, Hand::Right, "game", &[]);
    laid.opens(open_start);
    laid.menus().use_device(Device::Mouse);
    let at = middle(laid.place("settings"));
    laid.menus().press(at);
    laid.menus().release();
    laid.settle();
    let at = middle(laid.place("page controls"));
    laid.menus().press(at);
    laid.menus().release();
    laid.settle();
    let list = laid.place("list controls");
    let first = laid.on_this_page().into_iter();
    let first = first.filter(|part| part.starts_with("input."));
    let first: Vec<_> = first.collect();
    let places = |laid: &mut Laid| {
        let tops = first.iter().map(|part| laid.place(part).top);
        tops.collect::<Vec<_>>()
    };
    let before = places(&mut laid);
    laid.menus().wheel(middle(list), 60.0);
    laid.settle();
    for (before, after) in before.iter().zip(places(&mut laid)) {
        assert!((before - after - 60.0).abs() < 2.0, "{before} {after}");
    }
    laid.menus().wheel(middle(list), 100_000.0);
    laid.settle();
    let after = places(&mut laid);
    let lowest = after.iter().copied().fold(f32::MIN, f32::max);
    assert!(
        lowest < list.bottom() && lowest > list.bottom() - 100.0,
        "{lowest} {list:?}"
    );
    laid.menus().wheel(middle(list), -100_000.0);
    laid.settle();
    let after = places(&mut laid);
    assert!(
        before
            .iter()
            .zip(after)
            .all(|(one, other)| (one - other).abs() < 2.0)
    );
}

#[test]
fn a_mod_adds_a_button_and_another_one_replaces_a_menu() {
    let button = screens::button_of_a_mod("Ring").bytes();
    let (mut laid, _folders) = made_up(
        Game::NewVegas,
        Hand::Right,
        "mods",
        &[(screens::OF_A_MOD, button)],
    );
    for menu in [open_start, open_pause] {
        laid.opens(menu);
        let mut added = laid.on_this_page();
        added.retain(|part| part.starts_with("tile "));
        let added: Vec<_> = added.into_iter().collect();
        assert_eq!(added.len(), 1);
        laid.to(&added[0]);
        let said = spoken(&laid.menus().shown().unwrap()).unwrap();
        assert!(said.starts_with("Ring"), "{said}");
        let boxes = |laid: &Laid| laid.app.world().resource::<Drawing>().there.len();
        let before = boxes(&laid);
        laid.menus().activate();
        laid.app.update();
        let clicked = boxes(&laid);
        assert!(
            clicked > before,
            "its answer is seen for a frame: {before} {clicked}"
        );
        laid.settle();
        assert_eq!(boxes(&laid), before);
        // The menu has its buttons now, and is not made anew in each frame.
        let menus = laid.app.world().resource::<Menus>();
        for menu in ["start", "pause"] {
            assert!(!menus.has_other_buttons(&menu.into()));
        }
        laid.close();
    }
    // The player takes the files away while the menu is open.
    laid.opens(open_start);
    laid.app.insert_resource(GameFiles::default());
    laid.settle();
    let left = laid.on_this_page();
    assert_eq!(left.len(), 7, "{left:?}");
    assert!(laid.menus().shown().unwrap().arrangement.is_some());
    assert_eq!(laid.all_around(), left);
}

#[test]
fn an_option_in_a_menu_out_of_a_file_changes_its_setting() {
    let (mut laid, _folders) = made_up(Game::NewVegas, Hand::Right, "game", &[]);
    laid.opens(open_start);
    laid.to("settings");
    laid.uses();
    laid.to("page interface");
    laid.step(Direction::Left);
    laid.goes_to(&[Direction::Down], LESS_MOTION.name());
    for on in [true, false] {
        laid.uses();
        let settings = laid.app.world().resource::<Settings>();
        assert_eq!(settings.get(LESS_MOTION), on);
        let shown = laid.menus().shown().unwrap();
        let all = shown.arrangement.unwrap();
        let place = all.placed[&LESS_MOTION.name().into()].rect;
        let is_in_the_row = |decor: &&Decor| {
            let top = decor.rect.top;
            top >= place.top && top < place.bottom()
        };
        let says = all.decor.iter().filter(is_in_the_row);
        let says: Vec<_> = says
            .filter_map(|decor| match &decor.what {
                Drawn::Words(text, _) => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert!(says.contains(&if on { "On" } else { "Off" }), "{says:?}");
    }
}

#[test]
fn the_player_chooses_between_our_menus_and_those_of_files() {
    let other = screens::start(Hand::Left);
    let files = [(other.file, other.part.bytes())];
    // The mod replaces the first screen, and everything stands at the left there. The pause is that of the game.
    let cases = [
        ("mods", [true, false]),
        ("ours", [false, false]),
        ("game", [true, true]),
    ];
    let (mut laid, _folders) = made_up(Game::NewVegas, Hand::Right, "mods", &files);
    // Our own has its entries at the right in this look.
    laid.set(LOOK.name(), SettingValue::Text("original".to_owned()));
    for (face, [start, pause]) in cases {
        laid.set(MENU_FILES.name(), SettingValue::Text(face.to_owned()));
        laid.opens(open_start);
        assert_eq!(laid.is_from_a_file(), start, "{face}");
        assert_eq!(laid.place("end").left < 200.0, start, "{face}");
        assert_eq!(laid.all_around(), laid.on_this_page(), "{face}");
        laid.close();
        laid.opens(open_pause);
        assert_eq!(laid.is_from_a_file(), pause, "{face}");
        // It is another one while the menu is open, too.
        let word = if pause { "ours" } else { "game" };
        laid.set(MENU_FILES.name(), SettingValue::Text(word.to_owned()));
        laid.settle();
        assert_eq!(laid.is_from_a_file(), !pause, "{face} and then {word}");
        laid.close();
    }
}

#[test]
fn a_shade_behind_the_display_is_a_part_of_its_pictures_and_no_box_more() {
    let (mut laid, _folders) = made_up(Game::NewVegas, Hand::Right, "game", &[]);
    laid.app
        .insert_resource(OnDisplay(Some(super::display::plays())));
    laid.settle();
    let count = |laid: &mut Laid| {
        let world = laid.app.world_mut();
        let mut all = world.query::<&Shows>();
        let shaded = all.iter(world).filter(|shows| shows.shaded).count();
        [all.iter(world).count(), shaded]
    };
    let [pictures, shaded] = count(&mut laid);
    assert!(pictures > 2, "{pictures}");
    assert_eq!(shaded, 0);
    let boxes = laid.boxes().0.len();
    laid.set(SHADE.name(), SettingValue::Bool(true));
    laid.settle();
    assert_eq!(count(&mut laid), [pictures, pictures]);
    assert_eq!(laid.boxes().0.len(), boxes);
}

#[test]
fn a_damaged_menu_is_there_all_the_same() {
    let other = screens::start(Hand::Left);
    let files = [(other.file, b"<menu name=\"half".to_vec())];
    let (mut laid, _folders) = made_up(Game::Fallout3, Hand::Left, "mods", &files);
    laid.opens(open_start);
    assert!(!laid.is_from_a_file());
    assert_eq!(laid.all_around(), laid.on_this_page());
}

fn middle(place: Rect) -> [f32; 2] {
    [
        place.left + place.width / 2.0,
        place.top + place.height / 2.0,
    ]
}
