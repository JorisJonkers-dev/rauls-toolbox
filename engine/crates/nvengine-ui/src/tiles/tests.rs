// SPDX-License-Identifier: GPL-3.0-only

//! Made-up menu files in front of a player with a controller: what stands where, what he reaches, and what is said when a
//! file is of no use.

use std::collections::BTreeSet;

use nvdata_testkit::menu::Part;
use nvdata_testkit::menu::screens::{self, Hand, MadeUpMenu};

mod display;
mod grounds;
mod joined;
mod lists;
mod outfits;
mod previews;
mod wrist;

use super::*;
use crate::arrange::{Cut, Drawn, Source};
use crate::bindings::Binding;
use crate::looks::DisplayColour;
use crate::model::{PlayerId, UiChange, UiPatch, UiRequest};
use crate::places::{Direction, Places, Scroll};
use crate::renderer::{Shown, UiRenderer};
use crate::screens::pause::{self, Company};
use crate::screens::settings::Setting;
use crate::screens::{settings, start};
use crate::texts::ENGLISH;
use crate::{GameLook, StandIns, UiAnswer, UiHost, parts};

/// The files of a player, and which of them were opened.
#[derive(Debug, Default)]
pub(crate) struct Folder {
    all: Mutex<BTreeMap<String, Vec<u8>>>,
    /// The files whose winning copy a mod brings.
    of_a_mod: Mutex<BTreeSet<String>>,
    opened: Mutex<Vec<String>>,
    /// The lists of pieces, each with its mod.
    lists: Mutex<Vec<(String, String)>>,
    /// The files that mods bring whole.
    mods: Mutex<BTreeMap<String, Vec<String>>>,
}

impl Folder {
    pub(crate) fn put(&self, path: &str, bytes: Vec<u8>) {
        self.all.lock().unwrap().insert(path.to_lowercase(), bytes);
    }

    /// A mod brings this file, and its copy wins.
    pub(crate) fn put_as_a_mod(&self, path: &str, bytes: Vec<u8>) {
        self.of_a_mod.lock().unwrap().insert(path.to_lowercase());
        self.put(path, bytes);
    }

    fn times(&self, path: &str) -> usize {
        let opened = self.opened.lock().unwrap();
        opened.iter().filter(|one| *one == path).count()
    }

    /// The made-up menus of a game.
    pub(crate) fn of(menus: &[MadeUpMenu]) -> Arc<Self> {
        let folder = Self::default();
        for menu in menus {
            folder.put(menu.file, menu.part.bytes());
        }
        for (path, bytes) in screens::pictures() {
            folder.put(path, bytes);
        }
        Arc::new(folder)
    }
}

impl MenuFiles for Folder {
    fn open(&self, path: &str) -> Result<Vec<u8>, NoFile> {
        let path = path.to_lowercase();
        let all = self.all.lock().unwrap();
        let bytes = all.get(&path).cloned().ok_or(NoFile::Missing);
        self.opened.lock().unwrap().push(path);
        bytes
    }

    fn is_of_a_mod(&self, path: &str) -> bool {
        self.of_a_mod.lock().unwrap().contains(&path.to_lowercase())
    }

    fn lists(&self) -> Vec<(String, String)> {
        self.lists.lock().unwrap().clone()
    }

    fn mods_with(&self, path: &str) -> Vec<String> {
        let mods = self.mods.lock().unwrap();
        mods.get(&path.to_lowercase()).cloned().unwrap_or_default()
    }

    fn picture_size(&self, path: &str) -> Option<[u32; 2]> {
        let bytes = self.open(path).ok()?;
        let at = |from: usize| {
            Some(u32::from_le_bytes(
                bytes.get(from..from + 4)?.try_into().ok()?,
            ))
        };
        Some([at(16)?, at(12)?])
    }
}

pub(crate) fn bindings(menus: &[MadeUpMenu]) -> Bindings {
    let mut all = Bindings::default();
    for menu in menus {
        all = all.with(menu.menu.into(), Binding::read(&menu.binding).unwrap());
    }
    all
}

/// A screen that puts every part where its arrangement says.
#[derive(Debug, Default)]
struct Glass {
    places: Option<Places>,
    seen: Option<Arrangement>,
}

const SCREEN: [f32; 2] = [1600.0, 900.0];

impl UiRenderer for Glass {
    fn screen(&self) -> Option<[f32; 2]> {
        Some(SCREEN)
    }

    fn draw(&mut self, shown: Option<&Shown<'_>>, _: &crate::Theme) {
        self.seen = shown.and_then(|shown| shown.arrangement.cloned());
        let mut places = Places::new();
        if let (Some(shown), Some(all)) = (shown, &self.seen) {
            let unit = SCREEN[1] / all.units[1];
            for (id, placed) in &all.placed {
                let at = shown.tree.find(id);
                let at = at.unwrap_or_else(|| panic!("{id} is not in the menu"));
                if !shown.tree.is_shown(at) {
                    continue;
                }
                let place = Rect {
                    left: placed.rect.left * unit,
                    top: placed.rect.top * unit,
                    width: placed.rect.width * unit,
                    height: placed.rect.height * unit,
                };
                places.parts.insert(id.clone(), place);
                let down = shown
                    .scroll
                    .get(id)
                    .map_or(0.0, |scroll: &Scroll| scroll.down);
                places.scroll.insert(id.clone(), down);
            }
        }
        self.places = Some(places);
    }

    fn places(&mut self) -> Option<Places> {
        self.places.take()
    }
}

/// A player in front of the menus of a made-up game.
struct Front {
    host: UiHost,
    glass: Glass,
    own: Arc<FileMenus>,
    theme: crate::Theme,
}

impl Front {
    fn new(game: Game, files: Arc<Folder>, menus: &[MadeUpMenu]) -> Self {
        let ours = Arc::new(StandIns::default());
        let own = Arc::new(FileMenus::new(game, files, bindings(menus), ours));
        own.choose(WhichFace::Files);
        let mut host = UiHost::new(PlayerId(1));
        host.use_faces(Arc::clone(&own) as Arc<dyn Faces>);
        Self {
            host,
            glass: Glass::default(),
            own,
            theme: GameLook::from(game).theme(DisplayColour::OfTheLook, false),
        }
    }

    fn draw(&mut self) {
        for _ in 0..3 {
            if self.own.tick() {
                self.host.use_faces(Arc::clone(&self.own) as Arc<dyn Faces>);
            }
            self.host.show(&mut self.glass, &self.theme);
        }
    }

    /// The player chooses this in the settings.
    fn choose(&mut self, which: WhichFace) {
        if self.own.choose(which) {
            self.host.use_faces(Arc::clone(&self.own) as Arc<dyn Faces>);
        }
        self.draw();
    }

    /// Whether the menu on top has the face of its file.
    fn has_the_file(&self) -> bool {
        let first = self.usable().into_iter().next().unwrap();
        self.seen()
            .placed
            .get(&first.as_str().into())
            .is_some_and(|placed| placed.hollow)
    }

    /// Opens a menu, or changes it when it is open, as its owner does.
    fn open(&mut self, menu: &UiModel) {
        self.own.opens(&menu.id);
        self.put(menu);
        self.draw();
        if self.own.has_other_buttons(&menu.id) {
            self.put(menu);
            self.draw();
        }
        assert!(!self.own.has_other_buttons(&menu.id));
    }

    fn put(&mut self, menu: &UiModel) {
        let menu = self.own.with_added(menu.clone());
        let request = if self.host.has(&Owner::Engine, &menu.id) {
            UiRequest::Update(menu.id, UiPatch(vec![UiChange::Put(menu.nodes)]))
        } else {
            UiRequest::Open(PlayerId(1), menu)
        };
        self.host.handle(&Owner::Engine, request).unwrap();
    }

    fn seen(&self) -> &Arrangement {
        self.glass.seen.as_ref().expect("something is seen")
    }

    fn focus(&self) -> String {
        let focus = self.host.focus();
        focus.expect("something has the focus").to_string()
    }

    /// Goes to the name of the page that is shown.
    fn goes_to_the_names(&mut self) {
        self.host.turn(true);
        self.host.turn(false);
        self.host.back();
        self.draw();
    }

    fn go(&mut self, way: Direction) -> String {
        self.host.navigate(way);
        self.draw();
        self.focus()
    }

    fn press(&mut self) -> Vec<UiAnswer> {
        self.host.activate();
        let answers = self.host.answers();
        for answer in &answers {
            if let crate::Did::Used { node, .. } = &answer.did {
                self.own.press(&answer.menu, node);
            }
        }
        answers
    }

    /// Every part that the directions alone lead to.
    fn reached(&mut self) -> BTreeSet<String> {
        use Direction::{Down, Left, Right, Up};
        let mut all = BTreeSet::from([self.focus()]);
        for _ in 0..4 {
            for way in [Up, Left, Down, Right, Down, Up] {
                let mut before = String::new();
                for _ in 0..200 {
                    let now = self.go(way);
                    all.insert(now.clone());
                    if now == before {
                        break;
                    }
                    before = now;
                }
            }
        }
        all
    }

    fn usable(&self) -> BTreeSet<String> {
        let shown = self.host.shown().unwrap();
        crate::places::usable(shown.tree)
            .map(|part| shown.tree.parts()[part].id.to_string())
            .collect()
    }

    fn words(&self) -> Vec<&str> {
        let words = self
            .seen()
            .decor
            .iter()
            .filter_map(|decor| match &decor.what {
                Drawn::Words(text, _) => Some(text.as_str()),
                _ => None,
            });
        words.collect()
    }

    fn notes(&self) -> Vec<String> {
        self.own.notes().iter().map(ToString::to_string).collect()
    }
}

/// With an entry for the content that was bought in addition: a game has a tile for it.
fn start_menu() -> UiModel {
    let start = start::Start {
        name: "Nine Bells",
        can: start::Can {
            added_content: pause::May::Yes,
            ..start::Can::default()
        },
        ..start::Start::default()
    };
    start::menu(&ENGLISH, &start)
}

/// With that entry too.
fn pause_of(company: Company) -> UiModel {
    let pause = pause::Pause {
        company,
        can: pause::Can {
            added_content: pause::May::Yes,
            ..pause::Can::default()
        },
        ..pause::Pause::default()
    };
    pause::menu(&ENGLISH, &pause)
}

fn pause_menu() -> UiModel {
    pause_of(Company::Alone)
}

/// The settings with more options on a page than the window of the made-up menu has room for.
fn settings_menu(game: Game) -> UiModel {
    let setting = |number: usize| {
        let name = format!("render.made-up-{number}");
        let part = match number % 4 {
            0 => parts::switch(&name, "Ring", number.is_multiple_of(8)),
            1 => parts::slider(&name, "Loud", 40, [0, 100, 5]),
            2 => parts::choice(
                &name,
                "Tone",
                &["low".to_owned(), "high".to_owned()],
                "high",
            ),
            _ => parts::field(&name, "Ringer", "Ada"),
        };
        let part = part.does(UiAction::new("set"));
        let is_locked = number == 5;
        Setting {
            name,
            parts: vec![if is_locked {
                part.locked("Broken")
            } else {
                part
            }],
        }
    };
    let settings = (0..12).map(setting).collect();
    let actions = (UiAction::new, UiAction::new("back"));
    settings::menu(&ENGLISH, game, settings, actions)
}

fn games() -> [(Game, Hand); 2] {
    [(Game::NewVegas, Hand::Right), (Game::Fallout3, Hand::Left)]
}

#[test]
fn what_a_binding_gives_stays_when_the_file_works_out_something_else() {
    let mut menus = screens::screens(Hand::Right);
    // The file says that this picture is as wide as the screen, which it learns after the menu is made.
    menus[0].binding += "\n[[given]]\ntile = \"sky\"\nsets = { width = 5 }\n";
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    front.open(&start_menu());
    let seen = front.seen();
    let widths = seen.decor.iter().filter_map(|decor| match &decor.what {
        Drawn::Picture(picture) => match &picture.from {
            Source::Game(path) if path.contains("sky") => Some(decor.rect.width),
            _ => None,
        },
        _ => None,
    });
    assert_eq!(widths.collect::<Vec<_>>(), [5.0]);
}

#[test]
fn a_controller_reaches_every_entry_of_a_menu_out_of_a_file() {
    for (game, hand) in games() {
        let menus = screens::screens(hand);
        let mut front = Front::new(game, Folder::of(&menus), &menus);
        for menu in [start_menu(), pause_menu()] {
            front.open(&menu);
            assert_eq!(front.reached(), front.usable(), "{} of {game:?}", menu.id);
            let seen = front.seen().clone();
            for part in front.usable() {
                // The made-up files have no tile for it, so it stands beside them.
                if part == "multiplayer" {
                    continue;
                }
                let placed = seen.placed[&part.as_str().into()];
                assert!(placed.hollow && placed.rect.width > 400.0, "{part}");
            }
            // The words are ours, and nothing that the file says in their place is seen.
            let words = front.words();
            assert!(words.contains(&ENGLISH.go_on) || words.contains(&ENGLISH.resume));
            assert!(!words.contains(&"made up"), "{words:?}");
            front.host.back();
        }
        let left = front.seen().placed[&"settings".into()].rect.left;
        assert_eq!(left > 700.0, hand == Hand::Right);
        let notes = front.notes();
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(notes[0].ends_with("comes from menus/made up/made_up_start.xml"));
    }
}

#[test]
fn the_line_with_the_focus_is_lit_by_the_file() {
    let menus = screens::screens(Hand::Right);
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    front.open(&start_menu());
    let plate_of = |front: &Front, part: &str| {
        let place = front.seen().placed[&part.into()].rect;
        let plates = front
            .seen()
            .decor
            .iter()
            .filter(|decor| decor.rect == place);
        let solid = plates.filter_map(|decor| match &decor.what {
            Drawn::Picture(picture) => Some(picture.solid),
            _ => None,
        });
        solid.collect::<Vec<_>>()
    };
    while front.focus() != "go-on" {
        front.go(Direction::Up);
    }
    // Nothing happens with it yet, so all of it is less solid.
    assert_eq!(plate_of(&front, "go-on"), [81]);
    while front.focus() != "settings" {
        front.go(Direction::Down);
    }
    assert_eq!(plate_of(&front, "go-on"), [13]);
    assert_eq!(plate_of(&front, "settings"), [180]);
    let has_a_frame = |front: &Front| {
        let mut decor = front.seen().decor.iter();
        decor.any(|decor| matches!(decor.what, Drawn::Frame(..)))
    };
    assert!(!has_a_frame(&front), "the file shows it by itself");
    front.theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, true);
    front.draw();
    assert!(has_a_frame(&front), "the player wants to see it well");
}

#[test]
fn the_settings_are_filled_from_templates_and_scroll() {
    for (game, hand) in games() {
        let menus = screens::screens(hand);
        let mut front = Front::new(game, Folder::of(&menus), &menus);
        front.open(&settings_menu(game));
        front.goes_to_the_names();
        assert_eq!(front.focus(), "page play");
        while front.focus() != "page display" {
            front.go(Direction::Down);
        }
        front.press();
        front.draw();
        let window = front.seen().placed[&"list display".into()].rect;
        assert_eq!(window.height, 520.0);
        let all = front.usable();
        assert!(all.len() > 18, "{all:?}");
        let mut rows = BTreeSet::new();
        let mut lowest = 0.0_f32;
        for _ in 0..60 {
            let focus = front.focus();
            let place = front.seen().placed[&focus.as_str().into()];
            if focus.starts_with("render.") {
                // It is inside of the window whenever it has the focus.
                assert!(place.rect.top >= window.top - 1.0, "{focus} {place:?}");
                assert!(
                    place.rect.bottom() <= window.bottom() + 1.0,
                    "{focus} {place:?}"
                );
                assert_eq!(place.clip, Some(window));
                lowest = lowest.max(place.rect.top);
                rows.insert(focus);
            }
            front.go(Direction::Down);
        }
        assert!(lowest > window.top + 400.0, "{lowest}");
        let mut options = front.usable();
        options.retain(|part| part.starts_with("render."));
        assert!(options.len() == 12 && rows == options, "{rows:?}");
        for part in &options {
            let placed = &front.seen().placed[&part.as_str().into()];
            assert_eq!(placed.clip, Some(window), "{part}");
        }
        // A slider is drawn by the engine in its row, because the mouse takes hold of its line.
        let seen = front.seen();
        let slider =
            |number: usize| seen.placed[&format!("render.made-up-{number}").as_str().into()];
        let [one, locked] = [1, 5].map(slider);
        assert!(!one.hollow);
        // Its words begin below those of the other rows, and a dim one is made dim by the engine and not here as well.
        let row = seen.placed[&"render.made-up-0".into()].rect;
        assert_eq!(one.rect.left, row.left + 16.0);
        assert_eq!(one.rect.right(), row.right() - 16.0);
        assert_eq!(one.letters.unwrap().paint, locked.letters.unwrap().paint);
        assert!(seen.placed[&"render.made-up-0".into()].hollow);
        assert!(seen.about.is_some_and(|about| about.rect.top > 720.0));
    }
}

#[test]
fn a_file_says_values_and_which_page_is_shown() {
    let menus = screens::screens(Hand::Right);
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    let menu = |on: bool| {
        let part = parts::switch("render.ring", "Ring", on).does(UiAction::new("set"));
        let name = "render.ring".to_owned();
        let parts = vec![part];
        let actions = (UiAction::new, UiAction::new("back"));
        settings::menu(
            &ENGLISH,
            Game::NewVegas,
            vec![Setting { name, parts }],
            actions,
        )
    };
    front.open(&menu(false));
    let marks = |front: &Front| {
        let decor = front.seen().decor.iter();
        decor
            .filter(|decor| (decor.rect.width - 8.0).abs() < 0.1)
            .count()
    };
    assert_eq!(marks(&front), 1, "one page is shown");
    let count =
        |front: &Front, word: &str| front.words().iter().filter(|one| **one == word).count();
    front.goes_to_the_names();
    front.go(Direction::Down);
    front.press();
    front.draw();
    let before = [ENGLISH.on, ENGLISH.off].map(|word| count(&front, word));
    front.put(&menu(true));
    front.draw();
    let after = [ENGLISH.on, ENGLISH.off].map(|word| count(&front, word));
    assert_eq!(after, [before[0] + 1, before[1] - 1]);
}

#[test]
fn a_tile_that_a_mod_adds_is_a_button_and_hears_the_press() {
    for (game, hand) in games() {
        let menus = screens::screens(hand);
        let folder = Folder::of(&menus);
        let mut front = Front::new(game, Arc::clone(&folder), &menus);
        front.open(&start_menu());
        let without = front.usable();
        folder.put(screens::OF_A_MOD, screens::button_of_a_mod("Ring").bytes());
        let mut front = Front::new(game, folder, &menus);
        front.open(&start_menu());
        let with = front.usable();
        let added: Vec<_> = with.difference(&without).cloned().collect();
        assert_eq!(added.len(), 1, "{added:?}");
        assert_eq!(front.reached(), with, "{game:?}");
        while front.focus() != added[0] {
            let way = if hand == Hand::Right {
                Direction::Left
            } else {
                Direction::Down
            };
            front.go(way);
        }
        let spoken = crate::spoken(&front.host.shown().unwrap()).unwrap();
        assert!(spoken.starts_with("Ring"), "{spoken}");

        // The file shows for one frame that it was clicked.
        let dings = |front: &Front| front.words().iter().filter(|word| **word == "ding").count();
        assert_eq!(dings(&front), 0);
        let answers = front.press();
        assert_eq!(answers.len(), 1);
        assert_eq!(
            start::Wish::of(&answers[0]),
            None,
            "it is none of our entries"
        );
        assert!(front.own.tick());
        front
            .host
            .use_faces(Arc::clone(&front.own) as Arc<dyn Faces>);
        front.host.show(&mut front.glass, &front.theme);
        assert_eq!(dings(&front), 1);
        front.draw();
        assert_eq!(dings(&front), 0);
        assert!(!front.own.tick(), "nothing is left to do");
    }
}

#[test]
fn a_mod_replaces_a_menu_and_what_it_takes_out_is_said() {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    // The file that wins is that of the mod, with everything at the other side.
    folder.put(menus[0].file, screens::start(Hand::Left).part.bytes());
    let mut front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
    front.open(&start_menu());
    assert_eq!(front.seen().placed[&"end".into()].rect.left, 80.0);

    let mut menu = screens::start(Hand::Left).part;
    let is_column = |inside: &nvdata_testkit::menu::Inside| {
        matches!(inside, nvdata_testkit::menu::Inside::Part(part)
            if part.attributes.iter().any(|(_, name)| name == "entries"))
    };
    menu.inside.retain(|inside| !is_column(inside));
    folder.put(menus[0].file, menu.bytes());
    let mut front = Front::new(Game::NewVegas, folder, &menus);
    front.open(&start_menu());
    let notes = front.notes();
    assert_eq!(notes.len(), 1);
    assert!(
        notes[0].contains("no tile for the part `go-on`"),
        "{notes:?}"
    );
    assert_eq!(front.reached(), front.usable(), "our own face is there");
}

#[test]
fn a_file_of_no_use_gives_our_own_face_and_one_line() {
    let menus = screens::screens(Hand::Right);
    let whole = menus[1].part.bytes();
    let half = whole[..whole.len() / 2].to_vec();
    let mut deep = Part::called("rect", "deep");
    for _ in 0..70 {
        deep = Part::called("rect", "deep").put(deep);
    }
    let deep = Part::called("menu", "Deep").put(deep).bytes();
    let cases: [(Option<Vec<u8>>, &str); 5] = [
        (None, "file missing"),
        (Some(half), "is damaged"),
        (Some(deep), "is damaged: too deep"),
        (Some(b"no menu at all".to_vec()), "is damaged: no menu"),
        (Some(vec![0; 3 << 20]), "is damaged: too large"),
    ];
    for (bytes, says) in cases {
        let folder = Folder::of(&menus[..1]);
        if let Some(bytes) = bytes {
            folder.put(menus[1].file, bytes);
        }
        let mut front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
        for _ in 0..3 {
            front.open(&pause_menu());
            assert_eq!(front.reached(), front.usable(), "{says}");
            assert!(!front.has_the_file(), "{says}");
            front.host.back();
            front.host.answers();
        }
        let notes = front.notes();
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(notes[0].contains(says), "{notes:?}");
        assert_eq!(folder.times(menus[1].file), 1);
    }
}

#[test]
fn a_menu_that_opens_again_is_not_read_again_and_begins_anew() {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    let mut front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
    front.open(&start_menu());
    let first = front.seen().clone();
    let opened = folder.opened.lock().unwrap().len();
    front.go(Direction::Down);
    let closes = UiRequest::Close(start::id());
    front.host.handle(&Owner::Engine, closes).unwrap();
    front.draw();
    front.open(&start_menu());
    assert_eq!(folder.opened.lock().unwrap().len(), opened);
    assert_eq!(*front.seen(), first);
}

#[test]
fn a_picture_out_of_a_larger_one_is_only_its_part() {
    let menus = screens::screens(Hand::Right);
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    front.open(&start_menu());
    let pictures = front
        .seen()
        .decor
        .iter()
        .filter_map(|decor| match &decor.what {
            Drawn::Picture(picture) => Some(picture),
            _ => None,
        });
    let pictures: Vec<_> = pictures.collect();
    assert_eq!(pictures.len(), 8);
    let whole = Source::Game("textures/interface/made up/sky.dds".to_owned());
    assert_eq!((&pictures[0].from, pictures[0].cut), (&whole, Cut::Whole));
    let atlas = Source::Game("textures/interface/made up/plates0.dds".to_owned());
    for plate in &pictures[1..] {
        let part = Cut::Share([0.0, 0.0, 0.25, 1.0], crate::Within::Whole);
        assert_eq!((&plate.from, plate.cut), (&atlas, part));
    }
}

/// The made-up menus as those of the game, with what a mod brings.
fn with_a_mod(files: &[(&str, Vec<u8>)]) -> (Front, Arc<Folder>) {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    for (path, bytes) in files {
        folder.put_as_a_mod(path, bytes.clone());
    }
    let front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
    (front, folder)
}

#[test]
fn by_itself_a_menu_has_the_face_of_its_file_only_when_a_mod_brings_it() {
    let other = screens::start(Hand::Left);
    let piece = screens::button_of_a_mod("Ring").bytes();
    let picture = screens::pictures().swap_remove(0);
    let cases = [
        (Vec::new(), [false, false]),
        // It replaces the first screen, and the pause is still that of the game.
        (vec![(other.file, other.part.bytes())], [true, false]),
        // It adds something to each menu that puts its piece in.
        (vec![(screens::OF_A_MOD, piece)], [true, true]),
        // It makes a picture anew. Our own menu has none of those.
        (vec![picture], [false, false]),
    ];
    for (number, (files, expected)) in cases.into_iter().enumerate() {
        let (mut front, _) = with_a_mod(&files);
        front.choose(WhichFace::Auto);
        let has = [start_menu(), pause_menu()].map(|menu| {
            front.open(&menu);
            assert_eq!(front.reached(), front.usable());
            front.has_the_file()
        });
        assert_eq!(has, expected, "case {number}");
        // Nothing is wrong with a file that nobody wants to see, so nothing is said about it.
        let said = expected.iter().filter(|has| **has).count();
        assert_eq!(front.notes().len(), said, "case {number}");
    }
}

#[test]
fn a_damaged_file_of_a_mod_gives_our_own_face_and_one_line() {
    let start = screens::start(Hand::Left).file;
    let (mut front, folder) = with_a_mod(&[(start, b"<menu".to_vec())]);
    front.choose(WhichFace::Auto);
    front.open(&start_menu());
    assert!(!front.has_the_file());
    let notes = front.notes();
    assert!(
        notes.len() == 1 && notes[0].contains("is damaged"),
        "{notes:?}"
    );
    // The same file of the game itself is one that nobody asked for.
    folder.of_a_mod.lock().unwrap().clear();
    let mut front = Front::new(Game::NewVegas, folder, &screens::screens(Hand::Right));
    front.choose(WhichFace::Auto);
    front.open(&start_menu());
    assert!(!front.has_the_file());
    assert_eq!(front.notes(), Vec::<String>::new());
}

#[test]
fn a_mod_that_replaces_a_menu_with_one_that_lacks_a_part_is_named_in_the_log() {
    let files = Arc::new(Folder::default());
    let menu = screens::start(Hand::Right).part.bytes();
    files.put_as_a_mod("menus/options/start_menu.xml", menu);
    let mut front = Front::new(Game::NewVegas, Arc::default(), &[]);
    let ours = Arc::new(StandIns::default());
    let bindings = Bindings::of(Game::NewVegas);
    front.own = Arc::new(FileMenus::new(Game::NewVegas, files, bindings, ours));
    front
        .host
        .use_faces(Arc::clone(&front.own) as Arc<dyn Faces>);
    front.open(&start_menu());
    assert!(!front.has_the_file());
    let notes = front.notes();
    assert!(
        notes.len() == 1 && notes[0].contains("no tile for the part `entries`"),
        "{notes:?}"
    );
}

#[test]
fn a_mod_that_adds_to_a_menu_of_which_nobody_knows_the_tiles_is_named_too() {
    let mut menus = screens::screens(Hand::Right);
    menus[0].binding = menus[0].binding.replace("tile = \"#107\"", "");
    let folder = Folder::of(&menus);
    let piece = screens::button_of_a_mod("Ring").bytes();
    folder.put_as_a_mod(screens::OF_A_MOD, piece);
    let mut front = Front::new(Game::NewVegas, folder, &menus);
    front.choose(WhichFace::Auto);
    front.open(&start_menu());
    assert!(!front.has_the_file());
    let notes = front.notes();
    assert!(
        notes.len() == 1 && notes[0].contains("not built yet"),
        "{notes:?}"
    );
}

#[test]
fn the_player_chooses_the_face_and_what_a_mod_adds_goes_and_comes_with_it() {
    let piece = screens::button_of_a_mod("Ring").bytes();
    let (mut front, _) = with_a_mod(&[(screens::OF_A_MOD, piece)]);
    let menu = start_menu();
    front.open(&menu);
    for (which, has_the_file) in [
        (WhichFace::Ours, false),
        (WhichFace::Files, true),
        (WhichFace::Ours, false),
        (WhichFace::Auto, true),
    ] {
        front.choose(which);
        if front.own.has_other_buttons(&menu.id) {
            front.put(&menu);
            front.draw();
        }
        assert_eq!(front.has_the_file(), has_the_file, "{which:?}");
        assert_eq!(front.usable().len(), if has_the_file { 9 } else { 8 });
        assert_eq!(front.reached(), front.usable(), "{which:?}");
        assert!(!front.own.has_other_buttons(&menu.id));
    }
    // The look is that of our own menus, and a file has its own.
    front.theme = GameLook::Plain.theme(DisplayColour::OfTheLook, false);
    front.draw();
    assert!(front.has_the_file());
}

#[test]
fn a_menu_of_a_mod_with_the_name_of_ours_does_not_get_our_file() {
    let (mut front, _) = with_a_mod(&[]);
    let of_a_mod = Owner::Mod("made-up".parse().unwrap());
    let menu = UiRequest::Open(PlayerId(1), start_menu());
    front.host.handle(&of_a_mod, menu).unwrap();
    front.draw();
    assert_eq!(front.seen().placed.len(), 1, "{:?}", front.seen());
}

#[test]
fn what_catches_the_clicks_behind_our_entries_is_no_button() {
    let mut made = screens::start(Hand::Right);
    let catcher = |name: &str, depth: i32| {
        let image = Part::called("image", name)
            .with("filename", "a.dds")
            .with("depth", depth);
        let image = image.with("target", "&true;").with("zoom", -1);
        image
            .with("x", 1_100)
            .with("width", 500)
            .with("height", 900)
    };
    made.part = made.part.put(catcher("behind", -5));
    let mut front = Front::new(
        Game::NewVegas,
        Folder::of(std::slice::from_ref(&made)),
        &[made.clone()],
    );
    front.open(&start_menu());
    assert_eq!(front.usable().len(), 8);
    // One in front of them is what the player sees and means.
    made.part = made.part.put(catcher("in front", 50));
    let mut front = Front::new(
        Game::NewVegas,
        Folder::of(std::slice::from_ref(&made)),
        &[made],
    );
    front.open(&start_menu());
    assert_eq!(front.usable().len(), 9);
    // The directions go by the middles, so they lead past one that covers several entries, and only the mouse gets it. But it
    // does not keep anybody from ours.
    let mut ours = front.usable();
    ours.retain(|part| !part.starts_with(TILE));
    assert!(front.reached().is_superset(&ours));
}

#[test]
fn what_the_file_does_not_have_stands_beside_it() {
    let mut menus = screens::screens(Hand::Right);
    menus[1].binding = menus[1].binding.replace(
        "tile = \"bell ropes/more bells\"",
        "tile = \"bell ropes/gone\"\nneeded = false",
    );
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    let known = pause::Here {
        place: Some("Saltwell".to_owned()),
        health: Some([10, 20]),
        ..pause::Here::default()
    };
    let pause = pause::Pause {
        company: Company::Host,
        can: pause::Can {
            added_content: pause::May::Yes,
            ..pause::Can::default()
        },
        here: &known,
        ..pause::Pause::default()
    };
    front.open(&pause::menu(&ENGLISH, &pause));
    // What our own menu says about the game beside its entries is not in the way there.
    for id in ["place", "health", "saved"] {
        assert!(!front.seen().placed.contains_key(&id.into()), "{id}");
    }
    assert_eq!(front.reached(), front.usable());
    let seen = front.seen();
    let ours = seen.placed[&"added-content".into()];
    assert!(!ours.hollow && ours.rect.left < 100.0);
    // That the others play on is a line of this engine, and no file has it.
    let line = seen.placed[&"world".into()];
    assert!(!line.hollow && line.rect.bottom() <= ours.rect.top + 0.1);
    // The tile of the entry that nothing is bound to now is one that can be clicked, so it is a button.
    let added = front
        .usable()
        .into_iter()
        .filter(|part| part.starts_with(TILE));
    assert_eq!(added.count(), 1);
}

#[test]
fn an_entry_that_a_file_has_out_of_sight_is_seen_where_the_focus_is() {
    let mut menus = screens::screens(Hand::Right);
    let far = Part::called("rect", "far away").with("target", "&true;");
    let far = far.with("x", 9_000).with("width", 90).with("height", 40);
    menus[1].part = menus[1].part.clone().put(far);
    menus[1].binding = menus[1]
        .binding
        .replace("bell ropes/more bells", "far away");
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    front.open(&pause_menu());
    assert!(front.notes()[0].contains("comes from"));
    assert_eq!(front.reached(), front.usable());
    let entry = front.seen().placed[&"added-content".into()];
    assert!(!entry.hollow && entry.rect.right() < 1_600.0, "{entry:?}");
}

#[test]
fn a_tile_that_its_window_hides_is_no_button() {
    let bell = |name: &str, y: i32| {
        let bell = Part::called("rect", name).with("target", "&true;");
        let bell = bell.with("clips", "&true;").with("y", y);
        bell.with("width", 200).with("height", 40)
    };
    let window = Part::called("rect", "window").with("clipwindow", "&true;");
    let window = window.with("locus", "&true;").with("width", 300);
    let window = window.with("height", 100).with("y", 100);
    let window = window.put(bell("seen", 20)).put(bell("hidden", 300));
    let (mut front, _) = with_a_mod(&[(screens::OF_A_MOD, window.bytes())]);
    front.open(&start_menu());
    let mut added = front.usable();
    added.retain(|part| part.starts_with(TILE));
    assert_eq!(added.len(), 1, "{added:?}");
    assert_eq!(front.reached(), front.usable());
}

#[test]
fn what_stands_beside_a_file_goes_above_its_entries_where_they_leave_no_room() {
    let place = |with_a_wide_one: bool| {
        let wide = Part::called("rect", "wide").with("target", "&true;");
        let wide = wide.with("y", 500).with("width", 1_100).with("height", 400);
        let of_mod = if with_a_wide_one {
            wide
        } else {
            Part::called("rect", "nothing")
        };
        let (mut front, _) = with_a_mod(&[(screens::OF_A_MOD, of_mod.bytes())]);
        front.open(&start_menu());
        front.seen().placed[&"multiplayer".into()].rect
    };
    let [without, with] = [false, true].map(place);
    assert!(without.bottom() > 500.0, "{without:?}");
    assert!(with.bottom() <= 500.0 && with.top > 0.0, "{with:?}");
}

#[test]
fn the_rows_of_a_page_go_with_it_when_each_page_has_a_window_of_its_own() {
    let mut menus = screens::screens(Hand::Right);
    let other = Part::called("rect", "other options").with("locus", "&true;");
    let other = other.with("x", 90).with("y", 190);
    let other = other.with("width", 760).with("height", 520);
    menus[2].part = menus[2].part.clone().put(other);
    let binding = menus[2].binding.clone();
    let (before, rows) = binding
        .split_once("[[list]]\npart = \"list *\"\ninto = \"options\"")
        .unwrap();
    let list = |page: &str, into: &str| {
        format!("[[list]]\npart = \"list {page}\"\ninto = \"{into}\"{rows}\n")
    };
    let others = ["display", "sound", "interface", "controls"].map(|page| list(page, "options"));
    menus[2].binding = format!(
        "{before}{}{}",
        list("play", "other options"),
        others.concat()
    );
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    front.open(&settings_menu(Game::NewVegas));
    assert!(front.notes()[0].contains("comes from"));
    let words = |front: &Front| -> BTreeSet<String> {
        front.words().into_iter().map(ToOwned::to_owned).collect()
    };
    let before = words(&front);
    front.goes_to_the_names();
    while front.focus() != "page display" {
        front.go(Direction::Down);
    }
    let now = words(&front);
    assert!(now.contains("Tone") && !before.contains("Tone"), "{now:?}");
    let gone = before.difference(&now).count();
    assert!(
        gone > 4,
        "the options of the first page are still there: {now:?}"
    );
    assert!(front.usable().iter().all(|part| !part.starts_with(TILE)));
}

#[test]
fn a_text_is_as_large_as_its_letters_and_a_picture_as_its_file() {
    let menu = Part::called("menu", "Sizes")
        .put(
            Part::called("text", "word")
                .with("string", "Four")
                .with("font", 1),
        )
        .put(
            Part::called("image", "beside")
                .with("filename", "a.dds")
                .with("zoom", 200)
                .works("x", [Part::from("copy", "word", "width")])
                .works("width", [Part::from("copy", "me()", "filewidth")])
                .works("height", [Part::from("copy", "me()", "fileheight")]),
        );
    let made = MadeUpMenu {
        menu: "start",
        file: "menus/sizes.xml",
        part: menu,
        binding: "file = \"menus/sizes.xml\"\n".to_owned(),
    };
    let folder = Folder::of(std::slice::from_ref(&made));
    folder.put("textures/a.dds", {
        let mut dds = vec![0; 128];
        (dds[12], dds[16]) = (7, 30);
        dds
    });
    let mut front = Front::new(Game::NewVegas, folder, &[made]);
    front.open(&start_menu());
    let decor = front.seen().decor.iter();
    let picture = decor.filter(|decor| matches!(decor.what, Drawn::Picture(_)));
    let places: Vec<_> = picture.map(|decor| decor.rect).collect();
    let [place] = places[..] else {
        panic!("{places:?}")
    };
    assert!((place.width - 60.0).abs() < 0.1 && (place.height - 14.0).abs() < 0.1);
    assert!((place.left - 4.0 * 0.48 * 30.0).abs() < 0.1, "{place:?}");
    assert_eq!(front.usable().len(), 8, "all of ours stand beside it");
}

#[test]
fn the_largest_menu_is_arranged() {
    let made = screens::full(nvdata_menu::Limits::default().elements);
    let mut front = Front::new(
        Game::NewVegas,
        Folder::of(std::slice::from_ref(&made)),
        &[made],
    );
    front.open(&start_menu());
    assert!(front.notes()[0].contains("comes from"));
    assert!(
        front.seen().decor.len() > 2_500,
        "{}",
        front.seen().decor.len()
    );
    assert_eq!(front.usable().len(), 8);
}

#[test]
fn a_file_with_too_many_buttons_keeps_the_first_ones() {
    let mut made = screens::start(Hand::Right);
    for number in 0..1_500 {
        let tile = Part::called("rect", &format!("bell {number}"))
            .with("target", "&true;")
            .with("x", (number % 50) * 20)
            .with("y", (number / 50) * 12)
            .with("width", 18)
            .with("height", 10);
        made.part = made.part.put(tile);
    }
    let mut front = Front::new(
        Game::NewVegas,
        Folder::of(std::slice::from_ref(&made)),
        &[made],
    );
    front.open(&start_menu());
    assert_eq!(front.usable().len(), 8 + 500);
}
