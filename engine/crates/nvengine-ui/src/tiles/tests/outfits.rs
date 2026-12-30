// SPDX-License-Identifier: GPL-3.0-only

//! The settings in our arrangement and in the look of the file: its letters, its colour, its bars, arrows and lines.

use nvdata_testkit::font::FontMaker;

use super::*;
use crate::contrast::{self, READABLE};
use crate::outfit::THIN;
use crate::screens::loading::Loading;
use crate::screens::{MOMENT, load, loading};
use crate::tiles::FontFiles;
use crate::{Colour, Font, Letters, Outfit};

/// What the settings wear, in the words of a binding.
const WEARS: &str = r#"
[outfit]
fonts = { title = 2, names = 1, text = 1, filled = 1 }
notch = "bar/notch"
arrows = ["back", "on"]
line = "frame/top"
"#;
const FILE: &str = "menus/made up/made_up_settings.xml";

/// The made-up settings with a bar, with arrows and with a line in it.
fn made_up() -> MadeUpMenu {
    let mut menu = screens::settings(Hand::Right);
    let picture = |name: &str| {
        Part::called("image", name)
            .with("filename", "made up\\rope.dds")
            .with("texatlas", "interface\\made up\\plates.tai")
            .with("zoom", -1)
            .with("height", 20)
    };
    let words = |name: &str| {
        Part::called("text", name)
            .with("string", "made up")
            .with("font", 1)
    };
    let row = |name: &str| {
        Part::called("rect", name)
            .with("width", 760)
            .with("height", 52)
            .put(words("name"))
            .put(words("value"))
    };
    let notch = Part::called("image", "notch")
        .with("filename", "interface\\made up\\sky.dds")
        .with("tile", 1)
        .with("height", 30)
        .works(
            "width",
            [
                Part::from("copy", "parent()", "_full"),
                Part::step("mul", 200),
            ],
        );
    let bar = Part::called("rect", "bar").with("_full", 0).put(notch);
    let arrows = row("arrows")
        .put(picture("back").with("width", 10))
        .put(picture("on").with("width", 40));
    let line = Part::called("image", "top")
        .with("filename", "made up\\shade.dds")
        .with("texatlas", "interface\\made up\\plates.tai")
        .with("zoom", -1)
        .with("width", 700)
        .with("height", 2);
    let template = |name: &str, part: Part| Part::called("template", name).put(part);
    menu.part = menu
        .part
        .put(Part::called("rect", "frame").put(line))
        .put(template("with a bar", row("option").put(bar)))
        .put(template("with arrows", arrows));
    let rows = r#"rows.choice = { template = "with arrows", sets = { text = "name/string", value = "value/string" } }
rows.slider = { template = "with a bar", sets = { text = "name/string", amount = "bar/_full" } }"#;
    let plain =
        r#"rows.slider = { template = "option with a line", sets = { text = "name/string" } }"#;
    assert!(menu.binding.contains(plain));
    menu.binding = format!("{}{WEARS}", menu.binding.replace(plain, rows));
    menu
}

/// A player with these files, of which a mod can bring the one of the settings, and with fonts of these numbers.
fn front(menu: &MadeUpMenu, of_a_mod: bool, fonts: &[u8]) -> Front {
    let menus = [menu.clone()];
    let folder = Folder::of(&menus);
    let maker = FontMaker::new("made_up");
    folder.put("textures/fonts/made_up.fnt", maker.table());
    folder.put("textures/fonts/made_up.tex", maker.sheet());
    if of_a_mod {
        folder.put_as_a_mod(FILE, menu.part.bytes());
    }
    let mut files = FontFiles::default();
    for number in 1..=8 {
        let file = if fonts.contains(&number) {
            "made_up"
        } else {
            "none"
        };
        files = files.with(number, &format!("textures/fonts/{file}.fnt"));
    }
    let ours = Arc::new(StandIns::default());
    let own = FileMenus::new(Game::NewVegas, folder, bindings(&menus), ours);
    let own = Arc::new(own.with_fonts(files, |_, _| 0.5));
    own.choose(WhichFace::Files);
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    front.host.use_faces(Arc::clone(&own) as Arc<dyn Faces>);
    front.own = own;
    front.open(&settings_menu(Game::NewVegas));
    front
}

fn outfit(front: &Front) -> Option<&Arc<Outfit>> {
    front.seen().outfit.as_ref()
}

#[test]
fn the_settings_keep_our_arrangement_and_wear_what_the_file_has() {
    let mut front = front(&made_up(), false, &[1]);
    let theme = front.theme;
    let line = format!("the menu `settings` is arranged by us in the look of {FILE}");
    assert_eq!(front.notes(), [line]);
    let worn = Arc::clone(outfit(&front).expect("they wear it"));
    // The title gives way to the font that is there.
    assert_eq!((worn.numbers.title, worn.numbers.names), (1, 1));
    let notch = worn.notch.as_ref().expect("the file has a bar");
    assert_eq!(
        (notch.size, &notch.picture.cut),
        ([256.0, 128.0], &Cut::Repeat)
    );
    let [back, on] = worn.arrows.each_ref().map(|arrow| arrow.as_ref().unwrap());
    assert_eq!([back.size, on.size], [[10.0, 20.0], [40.0, 20.0]]);
    let line = worn.line.as_ref().expect("the file has a line");
    // The shade is a quarter of its file as wide and a half as high, and the line is out of its middle.
    let Cut::Share([left, top, wide, high], _) = line.cut else {
        panic!("{:?} is no share", line.cut);
    };
    let middle = [left + wide / 2.0, top + high / 2.0];
    assert_eq!(middle, [0.625 + 0.125, 0.25 + 0.25]);
    assert!(wide < 0.25 && high < 0.5);
    // The same places as without the outfit, but for the names of the pages, which begin where the title ends.
    let dressed = front.seen().clone();
    front.choose(WhichFace::Ours);
    assert!(outfit(&front).is_none());
    let ours = front.seen();
    let ids = |all: &Arrangement| all.placed.keys().cloned().collect::<Vec<_>>();
    assert_eq!(ids(&dressed), ids(ours));
    let list = |all: &Arrangement| {
        let mut lists = all.placed.iter();
        let list = lists.find(|(id, _)| id.as_str().starts_with("list "));
        list.expect("the page has options").1.rect
    };
    assert_eq!(list(&dressed), list(ours));
    // Every letter of it is one of the game.
    let is_of_the_game = |letters: Letters| matches!(letters.font, Font::Game(1));
    let words = dressed.placed.values().filter_map(|placed| placed.letters);
    let about = dressed.about_box.iter().flat_map(|about| about.letters);
    assert!(words.chain(about).all(is_of_the_game));
    assert!(worn.dress(&theme).worn && !theme.worn);
}

#[test]
fn the_saved_games_a_question_and_the_wait_wear_it_too() {
    let ada = load::Character {
        name: "Ada".to_owned(),
        saves: vec![load::Save::default()],
        ..load::Character::default()
    };
    let wait = Loading {
        place: "Saltwell".to_owned(),
        tip: "The well is deep.".to_owned(),
        ..Loading::default()
    };
    let menus = [
        load::characters(&ENGLISH, std::slice::from_ref(&ada)),
        load::saves(&ENGLISH, &ada),
        load::save(&ENGLISH, &ada, &ada.saves[0], None, MOMENT),
        load::new_character(&ENGLISH, "Ada", MOMENT),
        loading::menu(&ENGLISH, &wait),
    ];
    // Also when a mod brings the settings themselves.
    for (menu, of_a_mod) in menus.iter().flat_map(|menu| [(menu, false), (menu, true)]) {
        let mut front = front(&made_up(), of_a_mod, &[1]);
        front.open(menu);
        assert!(outfit(&front).is_some(), "{}", menu.id);
        let seen = front.seen();
        let words = seen.placed.values().filter_map(|placed| placed.letters);
        let about = seen.about_box.iter().flat_map(|about| about.letters);
        let is_of_the_game = |letters: Letters| matches!(letters.font, Font::Game(1));
        assert!(words.chain(about).all(is_of_the_game), "{}", menu.id);
        front.choose(WhichFace::Ours);
        assert!(outfit(&front).is_none());
    }
}

#[test]
fn what_the_file_lacks_is_no_reason_to_lose_the_rest() {
    let menu = made_up();
    let mut binding = menu.clone();
    binding.binding = binding
        .binding
        .replace("bar/notch", "bar/none")
        .replace("frame/top", "none")
        .replace("\"on\"", "\"none\"");
    let front = front(&binding, false, &[1, 2]);
    let worn = outfit(&front).expect("they wear the rest");
    assert_eq!(worn.numbers.title, 2);
    assert!(worn.notch.is_none() && worn.line.is_none());
    assert!(worn.arrows[0].is_some() && worn.arrows[1].is_none());
}

#[test]
fn a_mod_that_brings_the_file_and_the_look_of_the_original_get_the_file_itself() {
    let menu = made_up();
    let of_a_mod = front(&menu, true, &[1]);
    assert!(outfit(&of_a_mod).is_none() && of_a_mod.seen().is_of_a_file);
    let mut front = front(&menu, false, &[1]);
    assert!(outfit(&front).is_some());
    let modern = front.theme;
    front.theme = GameLook::Original(Game::NewVegas).theme(DisplayColour::OfTheLook, false);
    front.draw();
    assert!(outfit(&front).is_none() && front.seen().is_of_a_file);
    // And back again. Nothing that can be clicked in the file is left in the menu.
    front.theme = modern;
    front.open(&settings_menu(Game::NewVegas));
    assert!(outfit(&front).is_some());
    assert!(!front.usable().iter().any(|part| part.starts_with(TILE)));
}

#[test]
fn without_the_letters_of_the_game_the_settings_look_as_ours() {
    let front = front(&made_up(), false, &[]);
    let seen = front.seen();
    assert!(seen.outfit.is_none() && seen.fonts == GameFonts::default());
}

#[test]
fn every_letter_of_an_outfit_is_read_over_white() {
    let white = Colour::solid(0xFF_FF_FF);
    for game in [Game::NewVegas, Game::Fallout3] {
        let colours = [
            DisplayColour::OfTheLook,
            DisplayColour::Amber,
            DisplayColour::Green,
            DisplayColour::Blue,
            DisplayColour::White,
        ];
        for (colour, clear) in colours
            .into_iter()
            .flat_map(|one| [(one, false), (one, true)])
        {
            let theme = GameLook::from(game).theme(colour, clear);
            let front = front(&made_up(), false, &[1]);
            let dressed = outfit(&front).unwrap().dress(&theme);
            let veil = Outfit::veil(&theme);
            let behind = 1.0 - f32::from(veil.solid) / 255.0;
            // The row with the focus is a little lighter than the others, and the accent has dark letters on it.
            let share = f32::from(dressed.focus.0[3]) / 255.0;
            let below_the_focus = behind * (1.0 - share) + share * contrast::light(dressed.focus);
            let accent = contrast::light(dressed.accent);
            let pairs = [
                (dressed.letters, behind),
                (dressed.quiet_letters, behind),
                (dressed.faint, behind),
                (dressed.accent, behind),
                (dressed.bright, below_the_focus),
                (dressed.on_accent, accent),
            ];
            let pairs = pairs.map(|(letters, ground)| (contrast::light(letters), ground));
            // The letters of a row that cannot be used are thin, and a start picture may be white behind them.
            let thin = (THIN * contrast::light(dressed.faint), behind);
            for (letters, ground) in pairs.into_iter().chain([thin]) {
                let contrast = contrast::between(letters, ground);
                assert!(
                    contrast >= READABLE,
                    "{game:?} {colour:?} {clear}: {contrast}"
                );
            }
            // What is behind the menu is still seen.
            assert!(
                contrast::light(white) - behind > 0.9 && veil.solid < 250,
                "{veil:?}"
            );
        }
    }
}

#[test]
fn a_white_picture_is_as_dark_behind_the_menu_in_every_look() {
    let veil = |game: Game, clear| {
        let theme = GameLook::from(game).theme(DisplayColour::OfTheLook, clear);
        Outfit::veil(&theme).solid
    };
    let one = veil(Game::NewVegas, false);
    let others = [
        veil(Game::Fallout3, false),
        veil(Game::NewVegas, true),
        veil(Game::Fallout3, true),
    ];
    assert_eq!(others, [one; 3]);
}
