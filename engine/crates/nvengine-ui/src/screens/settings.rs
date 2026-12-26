// SPDX-License-Identifier: GPL-3.0-only

//! The settings: four pages with the options of the original in its order, and then what this engine adds.
//!
//! Both games have a page for play, one for the display, one for the sound and one for the controls: `[documented]`, claim
//! C24 of `specs/menus/start-pause-settings.md`. What is on them is in C25 to C29, and where that is a `[hypothesis]` in
//! C32, C33 and C36.
//!
//! An option that the engine has is the setting of the engine, at the place of the original. One that it does not have yet
//! stays at its place, shows how it is in an unchanged game, can have the focus, and says that nothing happens with it
//! (P26). A setting of ours comes after them on the page to which the first word of its name belongs, and below a line that
//! says where ours begin (P27).
//!
//! This knows no setting of the engine. Whoever does gives each of them as an [`Option`] with its part.

use std::time::Duration;

use nvplay_contract::game::Game;

use super::pause::May;
use crate::arrange::{
    Around, Arrangement, Asked, Decor, Drawn, Font, Letters, Paint, Placed, Side, Tint,
};
use crate::looks::{DisplayColour, GameLook, REST, page_for_play};
use crate::model::{Branch, MenuId, NodeId, UiAction, UiModel};
use crate::parts::{Kind, Look, button, choice, column, list, page, slider, switch, tabs, text};
use crate::picture::{self, Is};
use crate::places::Rect;
use crate::question;
use crate::stand_in::{self, Shares, StandIns, letters};
use crate::texts::Texts;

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

/// The other three pages, the same in both: C27 to C29 and C32.
const OTHERS: &[Original] = &[
    original!("display", "render.brightness", brightness, Starts::Of(50)),
    original!("display", "ui.colour.wrist", wrist_colour, Starts::Colour),
    original!(
        "display",
        "ui.colour.display",
        display_colour,
        Starts::Colour
    ),
    original!("display", "ui.display-solid", display_solid, Starts::Of(80)),
    original!(
        "display",
        "ui.subtitles.talks",
        subtitles_of_talks,
        Starts::At(true)
    ),
    original!(
        "display",
        "ui.subtitles.others",
        subtitles_of_others,
        Starts::At(false)
    ),
    original!("display", "ui.crosshair", crosshair, Starts::At(true)),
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
    match name.split('.').next().unwrap_or_default() {
        "game" | "sim" | "save" => "play",
        "ui" | "render" | "sky" | "window" => "display",
        "audio" => "sound",
        "input" => "controls",
        "session" | "net" => "session",
        _ => "engine",
    }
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
    let known = text("lost", Look::Plain, texts.use_defaults_about);
    let answers = [
        ("stay", texts.keep_settings, stay.clone()),
        ("reset", texts.use_defaults, reset),
    ];
    let title = texts.use_defaults_question;
    question::menu(id_of_question(), title, [known], answers, stay, open_for)
}

/// The settings. `actions` are what happens with the entry that gives every setting of a page its default, for the name of a
/// page, and with the one that leads back.
#[must_use]
pub fn menu(
    texts: &Texts,
    game: Game,
    mut settings: Vec<Setting>,
    actions: (impl Fn(&str) -> UiAction, UiAction),
) -> UiModel {
    let play = page_for_play(game).iter();
    let play = play.filter_map(|is| PLAY.iter().find(|option| option.is == *is));
    let ours = [
        ("play", texts.page_play),
        ("display", texts.page_display),
        ("sound", texts.page_sound),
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
        let of_page = play.clone().chain(OTHERS);
        for option in of_page.filter(|option| option.page == name) {
            let before = rows.len();
            rows.extend(take(&|setting| setting == option.is));
            if rows.len() == before {
                rows.push(option.not_built(texts, game));
            }
        }
        if name == "controls" {
            rows.extend(take(&|setting| setting.starts_with(KEYS)));
        }
        // The id of a mod can be longer than the name of a part.
        let id = name_of_part(&name);
        let added: Vec<_> = take(&|setting| page_of(setting) == name).collect();
        if !rows.is_empty() && !added.is_empty() {
            let id = format!("additions {id}");
            rows.push(text(&id, Look::Heading, texts.additions));
        }
        rows.extend(added);
        if rows.is_empty() {
            return None;
        }
        let defaults = button(&format!("reset {id}"), texts.use_defaults, reset(&name));
        // It is the last row, so the way down the page leads to it.
        rows.push(defaults.about(texts.use_defaults_about));
        let rows = [list(&format!("list {id}"), rows)];
        let page = page(&format!("page {id}"), &title, rows);
        // The names of the pages are where one begins, as in the column that was there before.
        Some(if name == "play" { page.starts() } else { page })
    });
    let all = [
        text("title", Look::Plain, texts.settings),
        tabs("pages", pages).with("steps", true),
        button("back", texts.back, back),
    ];
    UiModel::new(id(), column("all", all).with("wide", true)).drawn_by(PICTURE)
}

impl Original {
    /// The option as it is in an unchanged game. Nothing happens with it.
    fn not_built(&self, texts: &Texts, game: Game) -> Branch {
        let id = name_of_part(self.is);
        let label = (self.text)(texts);
        let of_these = |all: &[fn(&Texts) -> &'static str], chosen: usize| {
            let all: Vec<_> = all.iter().map(|text| text(texts).to_owned()).collect();
            choice(&id, label, &all, &all[chosen])
        };
        let part = match &self.starts {
            Starts::At(on) => switch(&id, label, *on),
            Starts::Of(share) => slider(&id, label, *share, [0, 100, 5]),
            Starts::One(all, chosen) => of_these(all, *chosen),
            Starts::Colour => {
                let is_green = GameLook::from(game).colour() == DisplayColour::Green;
                of_these(COLOURS, usize::from(is_green))
            }
        };
        May::NotBuilt.entry(part, texts, "")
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
}

/// The pages at the right, where the entries of the first screen and of the pause are, and the rows of the page that is
/// chosen in the left two thirds.
fn stand_in(menu: &Asked<'_>) -> Arrangement {
    /// The letters of an option.
    const ROW: f32 = 25.0;
    /// No row is wider than this, as a share of the height, so that a value is not far from its word.
    const WIDEST: f32 = 1.3;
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
            Kind::Text { .. } if part.parent == Some(0) => {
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
    all.decor.push(stand_in::dark(shares, 215));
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

#[cfg(test)]
#[path = "settings/tests.rs"]
mod tests;
