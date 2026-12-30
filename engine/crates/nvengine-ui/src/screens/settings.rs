// SPDX-License-Identifier: GPL-3.0-only

//! The settings: four pages with the options of the original in its order, and then what this engine adds.
//!
//! Both games have a page for play, one for the display, one for the sound and one for the controls: `[documented]`, claim
//! C24 of `specs/menus/start-pause-settings.md`. What is on them is in C25 to C29, and where that is a `[hypothesis]` in
//! C32, C33 and C36.
//!
//! An option that the engine has is the setting of the engine, at the place of the original and with a name that players know.
//! One that it does not have yet stays at its place, can have the focus, and says that it is not there yet (P26). It has no
//! value, because none is in force, and says what it is in an unchanged game. A setting of ours comes after them on the page to
//! which the first word of its name belongs, and below a line that says where ours begin (P27).
//!
//! What the original has about the display while playing and about subtitles is on a page of ours, together with what concerns
//! the menus. Most games of today have such a page.
//!
//! This knows no setting of the engine. Whoever does gives each of them as an [`Option`] with its part.

use std::time::Duration;

use nvplay_contract::game::Game;

use crate::arrange::{
    AboutBox, Around, Arrangement, Asked, Cut, Decor, Drawn, Dress, Font, Letters, Paint, Picture,
    Placed, Side, Tint,
};
use crate::looks::{DisplayColour, GameLook, REST, drawn as px, page_for_play};
use crate::model::{Branch, MenuId, NodeId, UiAction, UiModel};
use crate::outfit::Outfit;
use crate::parts::{Kind, Look, button, column, list, page, slider, tabs, text};
use crate::picture::{self, Is};
use crate::places::Rect;
use crate::question;
use crate::stand_in::modern::{self, Page, quiet, strong};
use crate::stand_in::{self, Shares, StandIns, letters};
use crate::texts::{Texts, filled};

/// How it looks where its parts stand in a card.
const PICTURE: &picture::Picture = &[("title", &[("look", Is::Word("title"))])];

/// The name of the settings.
#[must_use]
pub fn id() -> MenuId {
    "settings".into()
}

/// What the name of a setting of a mod begins with, before the id of the mod.
const OF_A_MOD: &str = "mod.";

/// A setting of the engine, or of a mod.
#[derive(Debug, Clone)]
pub struct Setting {
    /// Its name.
    pub name: String,
    /// The part with which the player changes it, and what there is to say below it.
    pub parts: Vec<Branch>,
}

/// An option of the original.
struct Original {
    page: &'static str,
    /// The setting of the engine that is this option. As long as nobody declares it, the engine does not have the option.
    is: &'static str,
    text: fn(&Texts) -> &'static str,
    /// How it is in an unchanged game.
    starts: Starts,
}

/// The value of an option in an unchanged game. A number that no public page has is a `[hypothesis]`.
enum Starts {
    At(bool),
    /// A share of 100.
    Of(i64),
    One(&'static [fn(&Texts) -> &'static str], usize),
    /// The colour of the game that is played: amber or green. That each begins with it is a `[hypothesis]`.
    Colour,
}

macro_rules! original {
    ($page:literal, $is:literal, $text:ident, $starts:expr) => {
        Original {
            page: $page,
            is: $is,
            text: |texts| texts.$text,
            starts: $starts,
        }
    };
}

const STEPS: Starts = Starts::One(
    &[
        |texts| texts.very_easy,
        |texts| texts.easy,
        |texts| texts.normal,
        |texts| texts.hard,
        |texts| texts.very_hard,
    ],
    2,
);

const COLOURS: &[fn(&Texts) -> &'static str] = &[
    |texts| texts.amber,
    |texts| texts.green,
    |texts| texts.blue,
    |texts| texts.white,
];

/// What a page for play can have. Which of these it has, and in which order, says [`page_for_play`].
const PLAY: &[Original] = &[
    original!(
        "play",
        "game.kill-camera",
        kill_camera,
        Starts::One(
            &[
                |texts| texts.kill_camera_round,
                |texts| texts.kill_camera_own,
                |texts| texts.kill_camera_none,
            ],
            0
        )
    ),
    original!("play", "game.needs", needs, Starts::At(false)),
    original!("play", "game.difficulty", difficulty, STEPS),
    original!("play", "save.on-rest", save_on_rest, Starts::At(true)),
    original!("play", "save.on-wait", save_on_wait, Starts::At(true)),
    original!("play", "save.on-travel", save_on_travel, Starts::At(true)),
    original!(
        "play",
        "game.aim-along-sights",
        aim_along_sights,
        Starts::At(true)
    ),
];

/// The other pages, the same in both: C27 to C29 and C32.
const OTHERS: &[Original] = &[
    original!("display", "graphics.brightness", brightness, Starts::Of(50)),
    original!(
        "interface",
        "ui.colour.display",
        display_colour,
        Starts::Colour
    ),
    original!(
        "interface",
        "ui.display-solid",
        display_solid,
        Starts::Of(80)
    ),
    original!("interface", "ui.colour.wrist", wrist_colour, Starts::Colour),
    original!(
        "interface",
        "ui.subtitles.talks",
        subtitles_of_talks,
        Starts::At(true)
    ),
    original!(
        "interface",
        "ui.subtitles.others",
        subtitles_of_others,
        Starts::At(false)
    ),
    original!("interface", "ui.crosshair", crosshair, Starts::At(true)),
    original!("sound", "audio.volume", loudness, Starts::Of(100)),
    original!("sound", "audio.effects-volume", effects, Starts::Of(100)),
    original!("sound", "audio.steps-volume", steps, Starts::Of(100)),
    original!("sound", "audio.voices-volume", voices, Starts::Of(100)),
    original!("sound", "audio.music-volume", music, Starts::Of(100)),
    original!("sound", "audio.radio-volume", radio, Starts::Of(100)),
    original!("controls", "view.mouse-speed", look_speed, Starts::Of(50)),
    original!(
        "controls",
        "view.inverted",
        up_and_down_swapped,
        Starts::At(false)
    ),
];

/// What the names of the keys begin with. The list in which each action gets its key is the last thing on the page for the
/// controls of the original: `[documented]`, C29.
const KEYS: &str = "input.bind.";

/// The page on which a setting is. It is one of the original for an option of the original, and for a setting whose first
/// word belongs to one. That of a mod has the name of the mod.
#[must_use]
pub fn page_of(name: &str) -> &str {
    let all = [PLAY, OTHERS].into_iter().flatten();
    if let Some(option) = all.into_iter().find(|option| option.is == name) {
        return option.page;
    }
    if let Some(of_mod) = name.strip_prefix(OF_A_MOD) {
        let id = of_mod.split('.').next().unwrap_or_default();
        return &name[..OF_A_MOD.len() + id.len()];
    }
    let mut words = name.split('.');
    match words.next().unwrap_or_default() {
        "game" | "sim" | "save" => "play",
        "far" | "render" | "sky" | "window" | "world" => "display",
        // What one sees, and how one looks around.
        "view" if matches!(words.next(), Some("field-of-view" | "height-of-eyes")) => "display",
        "ui" => "interface",
        "audio" => "sound",
        "input" | "view" => "controls",
        "session" | "net" => "session",
        _ => "engine",
    }
}

/// The role of the picture with the value from before, and of the one with the new value. Whoever draws them gives them to
/// what draws the menus.
pub const BEFORE: &str = "preview before";
/// See [`BEFORE`].
pub const AFTER: &str = "preview after";

/// Whether an option changes what one sees of the world. Beside such a one is the real picture.
#[must_use]
pub fn is_seen(name: &str) -> bool {
    let first = name.split('.').next().unwrap_or_default();
    matches!(first, "graphics" | "render" | "sky")
        && name != "graphics.toggle-style"
        && page_of(name) != "interface"
        || matches!(
            name,
            "far.land"
                | "far.things"
                | "far.trees"
                | "view.field-of-view"
                | "view.height-of-eyes"
                | "world.cells-around"
        )
}

/// The preview beside an option of the picture, for the page.
#[derive(Debug, Clone)]
pub struct Preview {
    /// Where the line between the two pictures is, in percent from the left, and what happens when the player moves it.
    pub split: (i64, UiAction),
    /// How many times as large as on the screen of the game each pixel is. The page says so when it is more than once.
    pub enlarged: u32,
    /// Shows it on the whole screen.
    pub whole: UiAction,
}

/// The name of the line between the two pictures.
pub(crate) const SPLIT: &str = "preview split";
/// The name of the button that shows the preview on the whole screen, and of the one there that leads back. So one key does both.
pub const WHOLE: &str = "preview whole";
/// The name of the button that keeps what is tried.
pub const APPLY: &str = "preview apply";
/// The name of the words that say how much larger the preview is.
pub(crate) const ENLARGED: &str = "preview enlarged";

/// The name of the preview on the whole screen.
#[must_use]
pub fn id_of_the_preview() -> MenuId {
    "settings preview".into()
}

/// The preview on the whole screen. `name` is that of the option, and `actions` are what happens when the line is moved, and
/// with the way back.
#[must_use]
pub fn whole_preview(texts: &Texts, name: &str, split: i64, actions: [UiAction; 2]) -> UiModel {
    let [moved, back] = actions;
    let all = [
        text("title", Look::Plain, name),
        slider(SPLIT, texts.preview, split, [0, 100, 2])
            .does(moved)
            .starts(),
        button(WHOLE, texts.back, back),
    ];
    UiModel::new(id_of_the_preview(), column("all", all).with("wide", true)).drawn_by(PICTURE)
}

/// The name of the question before a page gets its defaults.
#[must_use]
pub fn id_of_question() -> MenuId {
    "settings question".into()
}

/// The question before every setting of a page gets its default. `actions` are what happens when they stay as they are, which a
/// step back does too, and when they do not. `open_for` is how long it is there, as with
/// [the one of the pause](super::pause::question).
#[must_use]
pub fn question(texts: &Texts, actions: [UiAction; 2], open_for: Duration) -> UiModel {
    let [stay, reset] = actions;
    let answers = [
        ("stay", texts.keep_settings, stay.clone()),
        ("reset", texts.reset, reset),
    ];
    let title = texts.use_defaults_question;
    question::menu(id_of_question(), title, [], answers, stay, open_for)
}

/// The settings. `actions` are what happens with the entry that gives every setting of a page its default, for the name of a
/// page, and with the one that leads back.
#[must_use]
pub fn menu(
    texts: &Texts,
    game: Game,
    settings: Vec<Setting>,
    actions: (impl Fn(&str) -> UiAction, UiAction),
) -> UiModel {
    menu_with_preview(texts, game, settings, (None, None), actions)
}

/// The same with the preview beside an option of the picture, and with the button that keeps what is tried when something is.
#[must_use]
pub fn menu_with_preview(
    texts: &Texts,
    game: Game,
    mut settings: Vec<Setting>,
    (preview, apply): (Option<Preview>, Option<UiAction>),
    actions: (impl Fn(&str) -> UiAction, UiAction),
) -> UiModel {
    let play = page_for_play(game).iter();
    let play = play.filter_map(|is| PLAY.iter().find(|option| option.is == *is));
    let ours = [
        ("play", texts.page_play),
        ("display", texts.page_display),
        ("sound", texts.page_sound),
        ("interface", texts.page_interface),
        ("controls", texts.page_controls),
        ("session", texts.page_session),
        ("engine", texts.page_engine),
    ];
    let mut pages: Vec<_> = ours
        .map(|(name, title)| (name.to_owned(), title.to_owned()))
        .to_vec();
    for setting in &settings {
        let name = page_of(&setting.name);
        if !pages.iter().any(|(page, _)| page == name) {
            let of_mod = name.strip_prefix(OF_A_MOD).unwrap_or(name);
            pages.push((name.to_owned(), format!("{}: {of_mod}", texts.of_mod)));
        }
    }
    let changed = settings.iter().flat_map(|setting| &setting.parts);
    let changed = changed.filter(|part| part.is_changed()).count();
    let changed = match changed {
        0 => None,
        1 => Some(texts.one_differs.to_owned()),
        many => Some(filled(texts.some_differ, &[("number", &many.to_string())])),
    };
    let (reset, back) = actions;
    let mut take = |is: &dyn Fn(&str) -> bool| {
        let (these, others): (Vec<_>, Vec<_>) = std::mem::take(&mut settings)
            .into_iter()
            .partition(|setting| is(&setting.name));
        settings = others;
        these.into_iter().flat_map(|setting| setting.parts)
    };
    let pages = pages.into_iter().filter_map(|(name, title)| {
        let mut rows = Vec::new();
        let mut is_built = false;
        let of_page = play.clone().chain(OTHERS);
        for option in of_page.filter(|option| option.page == name) {
            let mut here = take(&|setting| setting == option.is);
            match here.next() {
                Some(part) => {
                    is_built = true;
                    rows.push(part.called((option.text)(texts)));
                }
                None => rows.push(option.not_built(texts, game)),
            }
            rows.extend(here);
        }
        if name == "controls" {
            let keys: Vec<_> = take(&|setting| setting.starts_with(KEYS)).collect();
            is_built |= !keys.is_empty();
            rows.extend(keys);
        }
        // The id of a mod can be longer than the name of a part.
        let id = name_of_part(&name);
        // How far and how wide one sees is changed more often than the stars, which begin with an earlier letter.
        let is_usual = |setting: &str| page_of(setting) == name && !setting.starts_with("sky.");
        let mut added: Vec<_> = take(&is_usual).collect();
        added.extend(take(&|setting| page_of(setting) == name));
        if !rows.is_empty() && !added.is_empty() {
            let id = format!("additions {id}");
            rows.push(text(&id, Look::Heading, texts.additions));
        }
        is_built |= !added.is_empty();
        rows.extend(added);
        if rows.is_empty() {
            return None;
        }
        // It is the last row, so the way down the page leads to it.
        rows.push(defaults(texts, &id, reset(&name), is_built));
        let rows = [list(&format!("list {id}"), rows)];
        Some(page(&format!("page {id}"), &title, rows).about(about_page(texts, &name)))
    });
    let all = [
        text("title", Look::Plain, texts.settings),
        tabs("pages", pages).with("steps", true),
        button("back", texts.back, back),
    ];
    let changed = changed.map(|changed| text("changed", Look::Quiet, &changed).beside());
    let preview = preview.into_iter().flat_map(|preview| {
        let (split, moved) = preview.split;
        let line = slider(SPLIT, texts.preview, split, [0, 100, 2]).does(moved);
        let whole = button(WHOLE, texts.full_screen, preview.whole);
        let times = preview.enlarged.to_string();
        let words = filled(texts.enlarged, &[("times", &times)]);
        let enlarged = (preview.enlarged > 1).then(|| text(ENLARGED, Look::Quiet, &words));
        let all = [
            Some(line.about(texts.full_screen_about)),
            Some(whole.about(texts.full_screen_about)),
            enlarged,
        ];
        all.into_iter().flatten().map(Branch::beside)
    });
    let apply = apply.map(|apply| {
        let apply = button(APPLY, texts.apply, apply);
        apply.about(texts.apply_about).beside()
    });
    let all = all.into_iter().chain(changed).chain(preview).chain(apply);
    UiModel::new(id(), column("all", all).with("wide", true)).drawn_by(PICTURE)
}

/// The row that gives a page its defaults. As long as the engine has no option of this page, there is nothing to put back, and the
/// page begins with its first row and not here.
fn defaults(texts: &Texts, id: &str, reset: UiAction, is_built: bool) -> Branch {
    let row = button(&format!("reset {id}"), texts.use_defaults, reset);
    if is_built {
        row.about(texts.use_defaults_about)
    } else {
        row.locked(texts.not_now)
    }
}

/// What is on a page.
fn about_page<'a>(texts: &'a Texts, page: &str) -> &'a str {
    match page {
        "play" => texts.about_play,
        "display" => texts.about_display,
        "sound" => texts.about_sound,
        "interface" => texts.about_interface,
        "controls" => texts.about_controls,
        "session" => texts.about_session,
        "engine" => texts.about_engine,
        _ => texts.about_mod,
    }
}

impl Original {
    /// The option as long as the engine does not have it. It has no value, and says what it is in an unchanged game.
    fn not_built(&self, texts: &Texts, game: Game) -> Branch {
        let starts = match &self.starts {
            Starts::At(on) => if *on { texts.on } else { texts.off }.to_owned(),
            Starts::Of(share) => share.to_string(),
            Starts::One(all, chosen) => all[*chosen](texts).to_owned(),
            Starts::Colour => {
                let is_green = GameLook::from(game).colour() == DisplayColour::Green;
                COLOURS[usize::from(is_green)](texts).to_owned()
            }
        };
        let part = Branch::new(&*name_of_part(self.is), "button", (self.text)(texts));
        let part = part.noted(texts.not_yet).locked(texts.not_built);
        part.known(&[[texts.fact_at_first, &starts]])
    }
}

/// The name of a part for something with a name of any length. It has at most 50 bytes, so a word fits before it.
#[must_use]
pub fn name_of_part(name: &str) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    if name.len() <= 50 {
        return name.to_owned();
    }
    let mut hash = DefaultHasher::new();
    name.hash(&mut hash);
    // A letter can have four bytes.
    let start = &name[..name.floor_char_boundary(20)];
    format!("{start} {:x}", hash.finish())
}

/// Where they stand in the look of a game.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
    all.add(id_of_question(), stand_in::question);
    all.add(id_of_the_preview(), whole);
}

/// The pages at the right, where the entries of the first screen and of the pause are, and the rows of the page that is
/// chosen in the left two thirds.
///
/// That is the look like the original. The modern one is [`modern`].
fn stand_in(menu: &Asked<'_>) -> Arrangement {
    /// The letters of an option.
    const ROW: f32 = 25.0;
    /// No row is wider than this, as a share of the height, so that a value is not far from its word.
    const WIDEST: f32 = 1.3;
    if menu.theme.modern {
        return modern(menu);
    }
    let shares = Shares::of(menu);
    let mut all = shares.arrangement();
    let column = shares.column();
    let line = stand_in::line(menu, stand_in::ENTRY);
    // At the lower end is the way back, and above it are the pages.
    let back = Rect {
        top: column.bottom() - line,
        height: line,
        ..column
    };
    let pages = Rect {
        height: (column.height - 1.5 * line).max(line),
        ..column
    };
    let letters_of_entry = stand_in::of_an_entry();
    let in_column = |rect| Placed::at(rect).with(letters_of_entry).snug(Side::End);
    let beside = shares.beside_the_column();
    let beside = Rect {
        width: beside.width.min(WIDEST * shares.high),
        ..beside
    };
    let title = 0.075 * shares.high.min(0.62 * shares.wide);
    let about = stand_in::about(menu, 2.0);
    let top = beside.top + 1.5 * title;
    let rows = Rect {
        top,
        height: (about.rect.top - 1.5 * menu.theme.gap - top).max(line),
        ..beside
    };
    let parts = menu.tree.parts();
    let mut place = |id: &NodeId, placed: Placed| all.placed.insert(id.clone(), placed);
    for part in parts {
        let of_page = part
            .parent
            .is_some_and(|at| matches!(parts[at].kind, Kind::Page { .. }));
        match part.kind {
            Kind::Tabs { .. } => place(&part.id, in_column(pages)),
            Kind::List { .. } if of_page => {
                let letters = letters(ROW, REST + 4, Side::Start);
                place(&part.id, Placed::at(rows).with(letters))
            }
            Kind::Button { .. } if part.parent == Some(0) => place(&part.id, in_column(back)),
            Kind::Text { .. } if part.id.as_str() == "title" => {
                let letters = Letters {
                    font: Font::Heading,
                    ..letters(title, 100, Side::Start)
                };
                place(&part.id, Placed::at(beside).with(letters))
            }
            _ => None,
        };
    }
    all.about = Some(about);
    all.around = Around::Backdrop;
    all.decor.push(stand_in::veil(shares, Paint::dark(215)));
    // A thin line above the rows.
    let rule = Rect {
        top: top - 0.8 * menu.theme.gap,
        height: 2.0,
        ..beside
    };
    let paint = Paint::new(Tint::FirstScreen, 45);
    all.decor.push(Decor::below(rule, Drawn::Fill(paint)));
    all
}

/// The settings in our arrangement and in the look of a game: its letters and its colour, its bars, arrows and lines. What is
/// behind them stays in sight, evenly darker.
pub(crate) fn dressed(menu: &Asked<'_>, outfit: &Outfit) -> Arrangement {
    // How wide the title is says the font.
    let font = outfit.fonts.get(outfit.numbers.title);
    let wide = font.zip(Page::words(menu, "title")).map(|(font, title)| {
        let lacking = |letter| font.lacking(letter);
        let table = font.table();
        table.width(&title.to_uppercase(), &lacking) / table.height() * menu.theme.letter
    });
    let mut all = page_of_ours(menu, wide.unwrap_or(TITLE_OF_OURS));
    // Many a part is only there when somebody knows what it says.
    all.placed.retain(|id, _| menu.tree.find(id).is_some());
    all
}

/// How wide the title is in our letters, as they are high.
const TITLE_OF_OURS: f32 = 2.87;

/// The settings in our own look.
fn modern(menu: &Asked<'_>) -> Arrangement {
    page_of_ours(menu, TITLE_OF_OURS)
}

/// How the modern one stands: the names of the pages at the top, the rows of the one that is shown on the left, and on the right
/// a panel that says everything about the row with the focus. Without room for the panel there is only its sentence, below the
/// rows. The title is so wide as its letters are high.
fn page_of_ours(menu: &Asked<'_>, title: f32) -> Arrangement {
    let page = Page::of(menu);
    let theme = menu.theme;
    let mut all = page.arrangement();
    let places = Places::on(page, title);
    let shown = page_that_is_shown(menu);
    // Whoever tries something can apply it, also from an option without a preview, so that button has its place then too.
    let has = |id: &str| menu.tree.find(&id.into()).is_some();
    let beside = places.preview();
    all.preview = beside.map(|[picture, _]| picture);
    let beside = beside.filter(|_| has(SPLIT) || has(APPLY));
    if let Some([picture, about]) = beside {
        let box_below = panel(theme, page, about, shown);
        if has(SPLIT) {
            compare(menu, picture, &Compared::of_ours(menu), &mut all);
        } else {
            let photograph = crate::looks::beside_the_settings(shown);
            let photograph = Drawn::Picture(Picture::toned(photograph));
            all.decor.push(Decor::among(picture, photograph));
        }
        all.about_box = Some(AboutBox {
            picture: None,
            inside: px(24.0).min(box_below.inside),
            ..box_below
        });
    } else if places.panel.width > 0.0 {
        all.about_box = Some(panel(theme, page, places.panel, shown));
    } else {
        all.about = Some(modern::about(menu));
    }
    place_parts(menu, page, places, &mut all);
    all.around = Around::Backdrop;
    let keys = menu.keys;
    let is_changed = menu
        .focus
        .is_some_and(|focus| menu.tree.parts()[focus].changed);
    let put_back = is_changed.then_some(&keys.put_back);
    let preview = has(SPLIT).then_some(&keys.preview);
    let apply = has(APPLY).then_some(&keys.apply);
    all.decor.extend([
        modern::veil_of_a_page(menu),
        modern::hints(
            menu,
            &[
                (&[&keys.back], menu.texts.key_back),
                (&[&keys.left, &keys.right], menu.texts.key_change),
                (put_back.as_slice(), menu.texts.key_put_back),
                (preview.as_slice(), menu.texts.full_screen),
                (apply.as_slice(), menu.texts.apply),
            ],
        ),
    ]);
    all
}

/// How the two pictures of the preview and what is on them look: as the menus of this project, or as those of a game.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Compared {
    /// How many units of the arrangement a length in the drawings of the menus is.
    pub unit: f32,
    /// How deep all of it lies.
    pub depth: f32,
    /// The line between the two, without the focus and with it.
    pub line: [Paint; 2],
    /// The line around them.
    pub around: Paint,
    /// The letters of the words on them.
    pub letters: Letters,
    /// How high the dark ground of such a word is, and how far below its upper end the word begins.
    pub ground: [f32; 2],
    /// How wide the words for before and after are.
    pub wide: [f32; 2],
}

impl Compared {
    fn of_ours(menu: &Asked<'_>) -> Self {
        let theme = menu.theme;
        let wide = |word: &str| {
            let letters = u8::try_from(word.chars().count()).unwrap_or(20);
            px(12.5 * f32::from(letters))
        };
        Self {
            unit: px(1.0),
            depth: 0.0,
            line: [theme.letters, theme.accent].map(modern::ours),
            around: modern::ours(theme.line),
            letters: Letters {
                set: Side::Middle,
                ..strong(theme, 21.0)
            },
            // A line of a font of a game has room around its letters already.
            ground: if theme.worn { [36.0, 4.0] } else { [38.0, 5.0] }.map(px),
            wide: [menu.texts.before, menu.texts.after].map(wide),
        }
    }

    /// Something of it at this place.
    pub(crate) fn put(&self, rect: Rect, what: Drawn) -> Decor {
        Decor {
            depth: self.depth,
            ..Decor::among(rect, what)
        }
    }

    /// Dark ground for a word on a picture, so wide and with this corner of it here, and where the word goes on it.
    pub(crate) fn ground(&self, [left, top]: [f32; 2], wide: f32) -> (Decor, Rect) {
        let [high, begins] = self.ground;
        let ground = Rect {
            left,
            top,
            width: wide,
            height: high,
        };
        let inside = Rect {
            top: top + begins,
            ..ground
        };
        let ground = self.put(ground, Drawn::Fill(Paint::dark(190)));
        (ground, inside)
    }
}

/// The two pictures in one place, with the line between them. What the player moves is the line, all over the picture.
pub(crate) fn compare(menu: &Asked<'_>, at: Rect, how: &Compared, all: &mut Arrangement) {
    let parts = menu.tree.parts();
    let split = menu.tree.find(&SPLIT.into()).map(|part| &parts[part]);
    let Some(Kind::Slider { value, .. }) = split.map(|part| &part.kind) else {
        return;
    };
    #[allow(clippy::cast_precision_loss, reason = "it is at most 100")]
    let share = *value as f32 / 100.0;
    let line = at.left + at.width * share;
    let picture = |role: &str| {
        Drawn::Picture(Picture {
            cut: Cut::Whole,
            ..Picture::free(role)
        })
    };
    let left = Rect {
        width: line - at.left,
        ..at
    };
    all.decor.push(how.put(at, Drawn::Fill(Paint::dark(255))));
    all.decor.push(how.put(at, picture(AFTER)));
    // The one from before is as large as the other one, and seen only up to the line.
    all.decor.push(Decor {
        clip: Some(left),
        ..how.put(at, picture(BEFORE))
    });
    let has_focus = menu
        .focus
        .is_some_and(|focus| parts[focus].id.as_str() == SPLIT);
    let bright = how.line[usize::from(has_focus)];
    let wide = how.unit * if has_focus { 5.0 } else { 3.0 };
    let middle = at.top + at.height / 2.0;
    let knob = 36.0 * how.unit;
    let on_the_knob = Rect {
        left: line - knob,
        top: middle - 19.0 * how.unit,
        width: 2.0 * knob,
        height: knob,
    };
    let arrows = Letters {
        set: Side::Middle,
        paint: Paint::dark(255),
        font: Font::Strong,
        size: 25.0 * how.unit,
        lines: 1,
    };
    all.decor.extend([
        how.put(
            Rect {
                left: line - wide / 2.0,
                width: wide,
                ..at
            },
            Drawn::Fill(bright),
        ),
        how.put(
            Rect {
                left: line - knob / 2.0,
                top: middle - knob / 2.0,
                width: knob,
                height: knob,
            },
            Drawn::Fill(bright),
        ),
        how.put(on_the_knob, Drawn::Words("‹ ›".to_owned(), arrows)),
        how.put(at, Drawn::Frame(how.around, 1.0)),
    ]);
    names_of_the_sides(menu, at, line, how, all);
    let placed = Placed {
        depth: how.depth,
        ..Placed::shown_by_decor(at)
    };
    all.placed.insert(SPLIT.into(), placed);
}

/// What each side is, on dark ground so that it can be read on any picture. A side without room for its word has none.
fn names_of_the_sides(
    menu: &Asked<'_>,
    at: Rect,
    line: f32,
    how: &Compared,
    all: &mut Arrangement,
) {
    let words = [
        (menu.texts.before, line - at.left, false),
        (menu.texts.after, at.right() - line, true),
    ];
    for ((word, room, is_right), wide) in words.into_iter().zip(how.wide) {
        let wide = wide + 24.0 * how.unit;
        if room < wide + 28.0 * how.unit {
            continue;
        }
        let gap = 14.0 * how.unit;
        let left = if is_right {
            at.right() - wide - gap
        } else {
            at.left + gap
        };
        let (ground, inside) = how.ground([left, at.top + gap], wide);
        let word = Drawn::Words(word.to_owned(), how.letters);
        all.decor.extend([ground, how.put(inside, word)]);
    }
}

/// A button with its word, as large as this. A strong one is what the player most likely wants next.
fn button_at(
    theme: &crate::Theme,
    at: Rect,
    word: &str,
    [is_strong, has_focus]: [bool; 2],
    all: &mut Arrangement,
) {
    let (ground, paint) = if is_strong {
        (Drawn::Fill(modern::ours(theme.accent)), Paint::dark(255))
    } else {
        (Drawn::Panel(px(4.0)), modern::ours(theme.letters))
    };
    all.decor.push(Decor::among(at, ground));
    let (line, wide) = match (has_focus, is_strong) {
        (true, true) => (theme.letters, 3.0),
        (true, false) => (theme.accent, 2.0),
        _ => (theme.line, 1.0),
    };
    if has_focus || !is_strong {
        let frame = Drawn::Frame(modern::ours(line), px(wide));
        all.decor.push(Decor::among(at, frame));
    }
    let mut letters = Letters {
        set: Side::Middle,
        paint,
        ..strong(theme, 23.0)
    };
    if is_strong {
        letters.font = theme.filled;
    }
    let above = if theme.worn {
        (at.height - letters.size) / 2.0
    } else {
        px(8.0)
    };
    let inside = Rect {
        top: at.top + above,
        height: at.height - above,
        ..at
    };
    let word = Drawn::Words(word.to_owned(), letters);
    all.decor.push(Decor::among(inside, word));
}

/// The preview on the whole screen, with the name of the option and the keys at the lower end.
fn whole(menu: &Asked<'_>) -> Arrangement {
    let page = Page::of(menu);
    let theme = menu.theme;
    let mut all = page.arrangement();
    compare(menu, page.all(), &Compared::of_ours(menu), &mut all);
    let foot = Page::at(
        0.0,
        page.foot() - 18.0,
        page.wide,
        page.high - page.foot() + 18.0,
    );
    all.decor
        .push(Decor::among(foot, Drawn::Fill(Paint::dark(205))));
    let keys = menu.keys;
    all.decor.push(Decor {
        depth: 0.0,
        ..modern::hints(
            menu,
            &[
                (&[&keys.back], menu.texts.key_back),
                (&[&keys.left, &keys.right], menu.texts.move_line),
            ],
        )
    });
    let name = Page::at(
        page.wide - page.side - 700.0,
        page.foot() + 6.0,
        700.0,
        40.0,
    );
    let letters = Letters {
        set: Side::End,
        ..strong(theme, 26.0)
    };
    all.placed
        .insert("title".into(), Placed::at(name).with(letters));
    let back = Page::at(page.side - 8.0, page.foot() - 7.0, 150.0, 48.0);
    all.placed
        .insert(WHOLE.into(), Placed::shown_by_decor(back));
    all
}

/// The places of the modern settings.
#[derive(Clone, Copy)]
struct Places {
    /// How large the letters of the title are.
    size: f32,
    title: Rect,
    names: Rect,
    rows: Rect,
    /// Its width is 0 when there is no room for it.
    panel: Rect,
}

impl Places {
    /// The place of the preview, as wide as the panel and in the shape of a screen, and that of what is said below it. There is
    /// none where there is no room for both.
    fn preview(&self) -> Option<[Rect; 2]> {
        let high = self.panel.width * 9.0 / 16.0;
        let gap = px(14.0) + px(48.0);
        let left = self.panel.height - high - gap;
        (self.panel.width > 0.0 && left > px(210.0)).then(|| {
            let picture = Rect {
                height: high,
                ..self.panel
            };
            let about = Rect {
                top: self.panel.top + high + gap,
                height: left,
                ..self.panel
            };
            [picture, about]
        })
    }

    /// The title is so wide as its letters are high.
    fn on(page: Page, title: f32) -> Self {
        /// How high the letters of the title are.
        const TITLE: f32 = 88.0;
        /// How high the name of a page is.
        const NAME: f32 = 62.0;
        /// The room between the rows and the panel.
        const BETWEEN: f32 = 84.0;
        let size = TITLE * page.low;
        let top = 72.0 * page.low * page.low;
        let end = page.wide - page.side;
        // The title is about so wide.
        let wide = title * size;
        let beside = page.side + wide + 56.0;
        let is_wide = end - beside > 1200.0;
        let title = Page::at(page.side, top, wide + 0.33 * size, 0.95 * size);
        let names = if is_wide {
            let down = top + (0.95 * size - NAME) / 2.0;
            [beside, down, end - beside, NAME]
        } else {
            [page.side, top + size + 4.0, end - page.side, NAME]
        };
        let rows = if is_wide {
            top + 0.95 * size + 34.0
        } else {
            names[1] + NAME + 16.0
        };
        let [left, down, wide, high] = names;
        let names = Page::at(left, down, wide, high);
        let left = page.side - modern::INSIDE;
        let room = end - left;
        let panel = if room > 1040.0 && page.high > 700.0 {
            (0.38 * room).clamp(400.0, 660.0)
        } else {
            0.0
        };
        let below = page.foot() - if panel > 0.0 { 40.0 } else { 62.0 };
        let wide = if panel > 0.0 {
            (room - panel - BETWEEN).min(1180.0)
        } else {
            room
        };
        // It ends where a line ends, so none is cut there.
        let high = modern::ROW * ((below - rows) / modern::ROW).floor();
        let first = rows + if is_wide { 16.0 } else { 0.0 };
        Self {
            size,
            title,
            names,
            rows: Page::at(left, rows, wide, high),
            panel: Page::at(end - panel, first, panel, below - first),
        }
    }
}

/// The name of the page whose rows are seen.
fn page_that_is_shown<'a>(menu: &Asked<'a>) -> &'a str {
    let parts = menu.tree.parts();
    let of_tabs = parts.iter().find_map(|part| match part.kind {
        Kind::Tabs { shown, .. } => part.children.get(shown),
        _ => None,
    });
    let name = of_tabs.map(|page| parts[*page].id.as_str());
    let name = name.and_then(|name| name.strip_prefix("page "));
    name.unwrap_or_default()
}

/// The place of the title. A line of a font of a game is higher than its letters, which are in the middle of it.
fn place_of_the_title(theme: &crate::Theme, at: Places) -> Placed {
    let title = modern::title(theme, at.size);
    let high = if theme.worn {
        title.size
    } else {
        at.title.height
    };
    let rect = Rect {
        top: at.title.top - (high - at.title.height) / 2.0,
        height: high,
        ..at.title
    };
    Placed::at(rect).with(title)
}

/// Puts the parts where they belong, and says which page is shown.
fn place_parts(menu: &Asked<'_>, page: Page, at: Places, all: &mut Arrangement) {
    let theme = menu.theme;
    let title = place_of_the_title(theme, at);
    let names = Placed::at(at.names).with(strong(theme, 28.0));
    let parts = menu.tree.parts();
    for part in parts {
        let of_page = part
            .parent
            .filter(|one| matches!(parts[*one].kind, Kind::Page { .. }));
        let placed = match part.kind {
            Kind::Tabs { .. } => names,
            Kind::List { .. } if of_page.is_some() => {
                let letters = if theme.worn {
                    strong(theme, 24.0)
                } else {
                    modern::letters(theme, 24.0)
                };
                Placed::at(at.rows).with(Letters {
                    lines: 0,
                    ..letters
                })
            }
            // Below the preview, the one at its left end and the other one at its right end.
            Kind::Button { .. } if [WHOLE, APPLY].contains(&part.id.as_str()) => {
                let Some([picture, _]) = at.preview() else {
                    continue;
                };
                let wide = px(170.0);
                let is_apply = part.id.as_str() == APPLY;
                let rect = Rect {
                    left: if is_apply {
                        picture.right() - wide
                    } else {
                        picture.left
                    },
                    top: picture.bottom() + px(10.0),
                    width: wide,
                    height: px(42.0),
                };
                let word = if is_apply {
                    menu.texts.apply
                } else {
                    menu.texts.full_screen
                };
                let has_focus = menu.focus.is_some_and(|focus| parts[focus].id == part.id);
                button_at(theme, rect, word, [is_apply, has_focus], all);
                Placed::shown_by_decor(rect)
            }
            // On the lower end of the preview, on dark ground as the other words there.
            Kind::Text { .. } if part.id.as_str() == ENLARGED => {
                let Some([picture, _]) = at.preview() else {
                    continue;
                };
                let rect = Rect {
                    left: picture.left + px(14.0),
                    top: picture.bottom() - px(48.0),
                    width: px(150.0),
                    height: px(34.0),
                };
                all.decor
                    .push(Decor::among(rect, Drawn::Fill(Paint::dark(190))));
                let letters = Letters {
                    set: Side::Middle,
                    ..modern::letters(theme, 19.0)
                };
                let inside = Rect {
                    top: rect.top + px(4.0),
                    ..rect
                };
                Placed::at(inside).with(letters)
            }
            // It is drawn with the other keys.
            Kind::Button { .. } if part.parent == Some(0) => {
                let rect = Page::at(page.side - 8.0, page.foot() - 7.0, 150.0, 48.0);
                if menu.focus.is_some_and(|focus| parts[focus].id == part.id) {
                    let frame = Drawn::Frame(modern::ours(theme.accent), px(2.0));
                    all.decor.push(Decor::among(rect, frame));
                }
                Placed::shown_by_decor(rect)
            }
            Kind::Text { look, .. } if part.parent == Some(0) => {
                if look == Look::Quiet {
                    modern::at_the_foot(menu)
                } else {
                    title
                }
            }
            _ => continue,
        };
        if let Kind::List { .. } = part.kind {
            let close = Dress {
                letters: None,
                gap: Some(0.0),
            };
            all.dress.insert(part.id.clone(), close);
        }
        all.placed.insert(part.id.clone(), placed);
    }
}

/// The panel about the row with the focus, with the picture of the page that is shown.
fn panel(theme: &crate::Theme, page: Page, rect: Rect, shown: &str) -> AboutBox {
    let picture = Picture {
        round: if theme.worn { [0.0; 2] } else { [px(7.0), 0.0] },
        ..Picture::toned(crate::looks::beside_the_settings(shown))
    };
    let lines = |letters: Letters, lines| Letters { lines, ..letters };
    // On a screen of 4:3 the longest sentence needs every line that there is.
    let is_narrow = theme.worn && rect.width < px(560.0);
    // In the letters of a game, which are wider, it has room for as much.
    let [name, sentence, label, value] = match (theme.worn, is_narrow) {
        (false, _) => [34.0, 24.0, 20.0, 24.0],
        (true, false) => [28.0, 21.0, 20.0, 24.0],
        (true, true) => [26.0, 19.5, 18.0, 22.0],
    };
    AboutBox {
        rect,
        picture: (page.high > 800.0).then_some((picture, 0.564 * rect.width)),
        letters: [
            lines(strong(theme, name), 2),
            lines(quiet(theme, sentence), 7),
            quiet(theme, label),
            strong(theme, value),
        ],
        inside: px(if is_narrow { 20.0 } else { 32.0 }),
        round: px(8.0),
    }
}

#[cfg(test)]
#[path = "settings/tests.rs"]
mod tests;
