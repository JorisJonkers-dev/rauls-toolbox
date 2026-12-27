// SPDX-License-Identifier: GPL-3.0-only

//! The saved games: first the characters, then the saves of one of them, and what the player can do with each. And the page on
//! which a new character gets its name.
//!
//! The same pages open from the first screen and from the pause. That the characters come first is our own: the original games
//! have one list of all saves, `[hypothesis]`.
//!
//! Whoever reads the saves gives them as [`Character`]s, in the order in which they are shown, and each with a key. The player
//! wants something with a key as a [`Wish`]. What is asked before something is lost or deleted is a menu of its own on top.

use std::borrow::Cow;
use std::time::Duration;

use super::pause::Saved;
use super::settings::name_of_part;
use super::start::LastSave;
use crate::arrange::{
    AboutBox, Around, Arrangement, Asked, Decor, Drawn, Dress, Font, Letters, Paint, Picture,
    Placed, Side, Source, Tint,
};
use crate::host::{Did, UiAnswer};
use crate::looks::{REST, drawn as px};
use crate::model::{Branch, MenuId, Owner, PlayerId, UiAction, UiModel};
use crate::parts::{self, Kind, Look, button, column, field, list, text};
use crate::picture::{self, Is};
use crate::places::Rect;
use crate::question;
use crate::stand_in::modern::{self, Page, quiet, strong};
use crate::stand_in::{self, Shares, StandIns, letters};
use crate::texts::{Texts, filled, how_long, short};
use crate::value::Value;

/// How it looks where its parts stand in a card.
const PICTURE: &picture::Picture = &[
    ("title", &[("look", Is::Word("title"))]),
    ("lost", &[("look", Is::Word("plain"))]),
    ("damage", &[("look", Is::Word("warning"))]),
    // Whoever does not care for the name presses once.
    ("begin", &[(parts::STARTS, Is::Yes)]),
    ("keep", &[(parts::STARTS, Is::Yes)]),
];

/// The most letters of a name.
const LETTERS: i64 = 40;

/// How high the name of a save is in the panel of the look like the original.
const ENTRY_ABOUT: f32 = 27.0;

/// The name of the page with the characters.
#[must_use]
pub fn id() -> MenuId {
    "load".into()
}

/// The name of the page with the saves of one.
#[must_use]
pub fn id_of_saves() -> MenuId {
    "saves".into()
}

/// The name of the menu that asks what to do with a save.
#[must_use]
pub fn id_of_save() -> MenuId {
    "save".into()
}

/// The name of the question before something is deleted.
#[must_use]
pub fn id_of_question() -> MenuId {
    "load question".into()
}

/// The name of the menu in which a save gets another name.
#[must_use]
pub fn id_of_name() -> MenuId {
    "save name".into()
}

/// The name of the page for a new character.
#[must_use]
pub fn id_of_new() -> MenuId {
    "new character".into()
}

/// A character with its saves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Character {
    /// What names it in a [`Wish`].
    pub key: String,
    /// What the player calls it. It is empty when nobody knows.
    pub name: String,
    /// Whether the game that runs is its game.
    pub is_played: bool,
    /// Its saves, the newest first.
    pub saves: Vec<Save>,
}

/// One saved game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Save {
    /// What names it in a [`Wish`].
    pub key: String,
    /// The name that the player gave it. It is empty until then.
    pub title: String,
    /// How it came to be.
    pub made: Made,
    /// Whether nobody can read it.
    pub is_damaged: bool,
    /// The names of the others who played in it.
    pub others: Vec<String>,
    /// What there is to know about it.
    pub about: LastSave,
}

/// How a save came to be, with its number.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Made {
    /// The player saved in the pause.
    ByHand(u32),
    /// He pressed the key for it.
    Quick(u32),
    /// The game did it by itself.
    Auto(u32),
    /// Nobody knows, so it is called like its file.
    #[default]
    Unknown,
}

impl Save {
    /// What it is called: by the player, or else by how it came to be.
    #[must_use]
    pub fn called(&self, texts: &Texts) -> String {
        let title = short(&self.title);
        if title.is_empty() {
            self.slot(texts)
        } else {
            title
        }
    }

    fn slot(&self, texts: &Texts) -> String {
        let (text, number) = match self.made {
            Made::ByHand(number) => (texts.save_by_hand, number),
            Made::Quick(number) => (texts.quicksave, number),
            Made::Auto(number) => (texts.autosave, number),
            Made::Unknown => return short(&self.key),
        };
        filled(text, &[("number", &number.to_string())])
    }
}

impl Character {
    /// What it is called.
    #[must_use]
    pub fn called(&self, texts: &Texts) -> String {
        called(texts, &self.name)
    }

    fn many(&self, texts: &Texts) -> String {
        match self.saves.len() {
            1 => texts.one_save.to_owned(),
            many => filled(texts.many_saves, &[("number", &many.to_string())]),
        }
    }
}

/// The name of a character, also when nobody knows it.
fn called(texts: &Texts, name: &str) -> String {
    let name = short(name);
    if name.is_empty() {
        texts.unknown_character.to_owned()
    } else {
        name
    }
}

/// What the player at this machine wants. A text in it is the key of a character or of a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wish {
    /// The saves of this character.
    Open(String),
    /// What he can do with this save.
    Choose(String),
    /// He goes on from this save.
    Load(String),
    /// This save shall get another name, so the menu for that comes up.
    AskName(String),
    /// Before this save is deleted he is asked.
    AskDelete(String),
    /// Before this character is deleted with all of its saves he is asked.
    AskDeleteCharacter(String),
    /// This is written as the name now.
    Written(String),
    /// This save has this name from now on. An empty one takes its name away.
    Name(String, String),
    /// This save is deleted.
    Delete(String),
    /// This character is deleted with all of its saves.
    DeleteCharacter(String),
    /// A new game begins with a character of this name.
    Begin(String),
    /// The menu on top goes, and nothing happens.
    Back,
}

impl Wish {
    /// What the player wanted with this answer of the host, or nothing when it is about another menu.
    #[must_use]
    pub fn of(answer: &UiAnswer) -> Option<Self> {
        let Did::Used { action, value, .. } = &answer.did else {
            return None;
        };
        if answer.owner != Owner::Engine {
            return None;
        }
        let text = |name: &str| action.args.text(name).unwrap_or_default().to_owned();
        let key = text("key");
        Some(match action.target.as_str() {
            "load.open" => Self::Open(key),
            "load.choose" => Self::Choose(key),
            "load.load" => Self::Load(key),
            "load.ask-name" => Self::AskName(key),
            "load.ask-delete" => Self::AskDelete(key),
            "load.ask-delete-character" => Self::AskDeleteCharacter(key),
            "load.written" => match value {
                Some(Value::Text(written)) => Self::Written(written.clone()),
                _ => return None,
            },
            "load.name" => Self::Name(key, text("name")),
            "load.delete" => Self::Delete(key),
            "load.delete-character" => Self::DeleteCharacter(key),
            "load.begin" => Self::Begin(text("name")),
            "load.back" => Self::Back,
            _ => return None,
        })
    }

    /// What the host says when this player wants this in a menu, for whoever has a key for the same.
    #[must_use]
    pub fn answer(&self, player: PlayerId) -> UiAnswer {
        UiAnswer {
            owner: Owner::Engine,
            player,
            menu: id_of_save(),
            did: Did::Used {
                node: "load".into(),
                action: self.action(),
                value: None,
            },
        }
    }

    fn action(&self) -> UiAction {
        let with = |target, key: &str| UiAction::new(target).with("key", key);
        match self {
            Self::Open(key) => with("load.open", key),
            Self::Choose(key) => with("load.choose", key),
            Self::Load(key) => with("load.load", key),
            Self::AskName(key) => with("load.ask-name", key),
            Self::AskDelete(key) => with("load.ask-delete", key),
            Self::AskDeleteCharacter(key) => with("load.ask-delete-character", key),
            Self::Written(_) => UiAction::new("load.written"),
            Self::Name(key, name) => with("load.name", key).with("name", name.as_str()),
            Self::Delete(key) => with("load.delete", key),
            Self::DeleteCharacter(key) => with("load.delete-character", key),
            Self::Begin(name) => UiAction::new("load.begin").with("name", name.as_str()),
            Self::Back => UiAction::new("load.back"),
        }
    }
}

/// The characters.
#[must_use]
pub fn characters(texts: &Texts, all: &[Character]) -> UiModel {
    // A damaged save says nothing, so what is known is that of the newest whole one.
    let whole = |of: &Character| of.saves.iter().position(|save| !save.is_damaged);
    let rows = all.iter().map(|character| {
        let newest = whole(character).map(|at| &character.saves[at]);
        let note = if character.is_played {
            texts.playing_now.to_owned()
        } else {
            let last = newest.or(character.saves.first());
            let last = last.and_then(|save| save.about.saved);
            last.map_or_else(|| character.many(texts), |last| last.day(texts))
        };
        let mut known = newest.map_or_else(Vec::new, |save| {
            facts(texts, &save.about, texts.fact_last_played)
        });
        known.push(fact(texts.fact_saves, character.saves.len().to_string()));
        let place = newest.map_or("", |save| &save.about.place);
        let action = Wish::Open(character.key.clone()).action();
        let id = row_of("character", &character.key);
        let row = button(&id, &character.called(texts), action).noted(&note);
        row_with(row, place, &known)
    });
    let pictures = all.iter().filter_map(|character| {
        let newest = &character.saves[whole(character)?];
        Some((row_of("character", &character.key), newest))
    });
    a_page(texts, id(), texts.load_game, rows, pictures)
}

/// The saves of a character.
#[must_use]
pub fn saves(texts: &Texts, of: &Character) -> UiModel {
    let rows = of.saves.iter().map(|save| {
        let action = Wish::Choose(save.key.clone()).action();
        let row = button(&row_of("save", &save.key), &save.called(texts), action);
        let saved = save.about.saved.map(|saved| saved.day(texts));
        if save.is_damaged {
            let known: Vec<_> = saved
                .map(|saved| fact(texts.fact_saved, saved))
                .into_iter()
                .collect();
            return row_with(row.noted(texts.damaged), texts.about_damaged, &known);
        }
        let mut known = facts(texts, &save.about, texts.fact_saved);
        if !save.title.trim().is_empty() {
            known.push(fact(texts.fact_file, save.slot(texts)));
        }
        if !save.others.is_empty() {
            let others = save.others.iter().map(|name| called(texts, name));
            let others: Vec<_> = others.collect();
            known.push(fact(texts.fact_players, short(&others.join(", "))));
        }
        let row = row.noted(saved.as_deref().unwrap_or_default());
        row_with(row, &save.about.place, &known)
    });
    let delete = Wish::AskDeleteCharacter(of.key.clone()).action();
    let about = filled(texts.delete_character_about, &[("saves", &of.many(texts))]);
    let delete = button("delete-character", texts.delete_character, delete).about(&about);
    let pictures = of
        .saves
        .iter()
        .map(|save| (row_of("save", &save.key), save));
    // It is no save, so it stands apart from them.
    let rows = rows.chain([text("apart", Look::Quiet, ""), delete]);
    a_page(texts, id_of_saves(), &of.called(texts), rows, pictures)
}

/// What is known about a save, in the order in which a player looks for it. The last one says when it was saved, by this name.
fn facts<'a>(texts: &'a Texts, save: &LastSave, when_saved: &'a str) -> Vec<[Cow<'a, str>; 2]> {
    let level = save.level.map(|level| level.to_string());
    let when = save.when.map(|when| when.date_and_clock(texts));
    let played = save.played.map(|played| how_long(texts, played));
    let saved = save.saved.map(|saved| saved.day(texts));
    let all = [
        (texts.fact_level, level),
        (texts.fact_date, when),
        (texts.fact_time_played, played),
        (when_saved, saved),
    ];
    let all = all.into_iter();
    all.filter_map(|(name, value)| Some(fact(name, value?)))
        .collect()
}

fn fact(name: &str, value: String) -> [Cow<'_, str>; 2] {
    [name.into(), value.into()]
}

/// The row with a sentence and with what is known.
fn row_with(row: Branch, about: &str, facts: &[[Cow<'_, str>; 2]]) -> Branch {
    let row = if about.is_empty() {
        row
    } else {
        row.about(about)
    };
    let facts: Vec<_> = facts
        .iter()
        .map(|[name, value]| [&**name, &**value])
        .collect();
    if facts.is_empty() {
        row
    } else {
        row.known(&facts)
    }
}

/// The name of the row of something with this key. The saves that say no character have an empty one.
fn row_of(kind: &str, key: &str) -> String {
    let key = if key.is_empty() { "nobody" } else { key };
    format!("{kind} {}", name_of_part(key))
}

/// A page with a title and rows. The pictures are for the rows with these names. They have no place of their own: the one of the
/// row with the focus is in the panel beside the rows.
fn a_page<'a>(
    texts: &Texts,
    id: MenuId,
    title: &str,
    rows: impl Iterator<Item = Branch>,
    pictures: impl Iterator<Item = (String, &'a Save)>,
) -> UiModel {
    let pictures = pictures.filter_map(|(row, save)| {
        let role = save.about.picture.as_deref()?;
        Some(parts::picture(&picture_of(&row), role))
    });
    let back = Wish::Back.action();
    let all = [
        text("title", Look::Plain, title),
        list("rows", rows),
        button("back", texts.back, back.clone()),
        column("pictures", pictures).beside(),
    ];
    let all = column("all", all).with("wide", true).does(back);
    UiModel::new(id, all).drawn_by(PICTURE)
}

/// The name of the picture that belongs to a row.
fn picture_of(row: &str) -> String {
    format!("picture of {row}")
}

/// What the player can do with a save. While a game runs, `saved` says how much of it is saved, because loading another save ends
/// it. `open_for` is how long it is there: its answers count only after a [`MOMENT`](super::MOMENT), and a step back counts at once.
#[must_use]
pub fn save(
    texts: &Texts,
    of: &Character,
    save: &Save,
    saved: Option<Saved>,
    open_for: Duration,
) -> UiModel {
    let name = save.called(texts);
    let mut known = Vec::new();
    if save.is_damaged {
        known.push(text("damage", Look::Plain, texts.about_damaged));
    } else {
        let when = save.about.saved.map(|saved| saved.day(texts));
        let known_of = [Some(of.called(texts)), when];
        let known_of: Vec<_> = known_of.into_iter().flatten().collect();
        known.push(text("whose", Look::Quiet, &known_of.join(" \u{b7} ")));
        known.extend(saved.map(|saved| text("lost", Look::Plain, &lost(texts, saved))));
    }
    let key = || save.key.clone();
    let load = ("load", texts.load_save, Wish::Load(key()).action());
    let load = (!save.is_damaged).then_some(load);
    let rename = ("rename", texts.rename, Wish::AskName(key()).action());
    let rename = (!save.is_damaged).then_some(rename);
    let delete = ("delete", texts.delete, Wish::AskDelete(key()).action());
    let back = Wish::Back.action();
    let cancel = ("back", texts.cancel, back.clone());
    let answers = load.into_iter().chain(rename).chain([delete, cancel]);
    question::menu(id_of_save(), &name, known, answers, back, open_for).drawn_by(PICTURE)
}

/// How much of the game that runs is lost.
fn lost(texts: &Texts, saved: Saved) -> String {
    match saved {
        Saved::All => texts.all_is_saved.to_owned(),
        Saved::Until(ago) => filled(texts.saved_until, &[("time", &how_long(texts, ago))]),
        Saved::Never => texts.never_saved.to_owned(),
    }
}

/// The question before a save is deleted.
#[must_use]
pub fn delete_save(texts: &Texts, save: &Save, open_for: Duration) -> UiModel {
    let title = filled(texts.delete_save_question, &[("name", &save.called(texts))]);
    let known = [text("kept", Look::Quiet, texts.deleted_are_kept)];
    let delete = Wish::Delete(save.key.clone());
    before_deleting(texts, &title, known, &delete, open_for)
}

/// The question before a character is deleted. It says how many saves go with it.
#[must_use]
pub fn delete_character(texts: &Texts, of: &Character, open_for: Duration) -> UiModel {
    let title = texts.delete_character_question;
    let title = filled(title, &[("name", &of.called(texts))]);
    let lost = filled(texts.delete_character_about, &[("saves", &of.many(texts))]);
    let known = [
        text("lost", Look::Plain, &lost),
        text("kept", Look::Quiet, texts.deleted_are_kept),
    ];
    let delete = Wish::DeleteCharacter(of.key.clone());
    before_deleting(texts, &title, known, &delete, open_for)
}

/// Staying is the first answer, so it has the focus.
fn before_deleting(
    texts: &Texts,
    title: &str,
    known: impl IntoIterator<Item = Branch>,
    delete: &Wish,
    open_for: Duration,
) -> UiModel {
    let back = Wish::Back.action();
    let answers = [
        ("back", texts.cancel, back.clone()),
        ("delete", texts.delete, delete.action()),
    ];
    question::menu(id_of_question(), title, known, answers, back, open_for).drawn_by(PICTURE)
}

/// The menu in which a save gets another name. `written` is what stands there now.
#[must_use]
pub fn name(texts: &Texts, save: &Save, written: &str, open_for: Duration) -> UiModel {
    let keep = Wish::Name(save.key.clone(), written.trim().to_owned());
    let keep = ("keep", texts.rename, keep.action());
    a_field(
        texts,
        id_of_name(),
        texts.rename_save,
        written,
        keep,
        open_for,
    )
}

/// The page for a new character. `written` is its name now, and a character without one is called as it was at first.
#[must_use]
pub fn new_character(texts: &Texts, written: &str, open_for: Duration) -> UiModel {
    let begin = Wish::Begin(written.trim().to_owned());
    let begin = ("begin", texts.start, begin.action());
    a_field(texts, id_of_new(), texts.new_game, written, begin, open_for)
}

/// The name of the next character until the player gives it one, when there are this many.
#[must_use]
pub fn next_name(texts: &Texts, there_are: usize) -> String {
    let number = there_are.saturating_add(1).to_string();
    filled(texts.character, &[("number", &number)])
}

/// A question with a field for a name.
fn a_field(
    texts: &Texts,
    id: MenuId,
    title: &str,
    written: &str,
    answer: (&str, &str, UiAction),
    open_for: Duration,
) -> UiModel {
    let field = field("name", texts.name, written).with("most", LETTERS);
    let field = field.does(Wish::Written(String::new()).action());
    let back = Wish::Back.action();
    let cancel = ("back", texts.cancel, back.clone());
    question::menu(id, title, [field], [answer, cancel], back, open_for).drawn_by(PICTURE)
}

/// Where they stand in the look of a game.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
    all.add(id_of_saves(), stand_in);
    for question in [id_of_save(), id_of_question(), id_of_name(), id_of_new()] {
        all.add(question, stand_in::question);
    }
}

/// The role of the picture that belongs to the row with the focus.
fn role_of<'a>(menu: &Asked<'a>) -> Option<&'a str> {
    let parts = menu.tree.parts();
    let row = parts[menu.focus?].id.as_str();
    let picture = menu.tree.find(&picture_of(row).as_str().into())?;
    match &parts[picture].kind {
        Kind::Picture {
            from: Source::Free(role),
            ..
        } => Some(role),
        _ => None,
    }
}

/// The places of such a page.
#[derive(Clone, Copy)]
struct Places {
    /// The title and how large its letters are.
    title: (Rect, f32),
    rows: Rect,
    /// Beside the rows is what is known about the one with the focus. Its width is 0 when there is no room for that.
    panel: Rect,
    /// Where the way back is.
    back: Rect,
}

/// How high the words in the panel of the look like the original are, when the names are not very long.
fn words_in(panel: Rect) -> f32 {
    /// The name, the place and the line below them, with the room around them.
    const NAME: f32 = 190.0;
    /// One line of facts.
    const FACTS: f32 = 67.0;
    /// So long are the facts beside each other.
    const ALL: f32 = 800.0;
    NAME + FACTS * (ALL / panel.width.max(1.0)).ceil()
}

/// The rows on the left, and beside them a panel with the picture and with what is known about the row that has the focus. When the
/// letters are large there is room for the words alone, and when they are very large only for a sentence below the rows.
///
/// That is the look like the original. The modern one is [`modern`], with the same in other places.
fn stand_in(menu: &Asked<'_>) -> Arrangement {
    /// The letters of a row.
    const ROW: f32 = 25.0;
    if menu.theme.modern {
        return modern(menu);
    }
    let shares = Shares::of(menu);
    let mut all = shares.arrangement();
    let column = shares.column();
    let line = stand_in::line(menu, stand_in::ENTRY);
    let beside = shares.beside_the_column();
    let size = 0.075 * shares.high.min(0.62 * shares.wide);
    let about = stand_in::about(menu, 2.0);
    let top = beside.top + 1.5 * size;
    let places = Places {
        title: (beside, size),
        rows: Rect {
            top,
            height: (about.rect.top - 1.5 * menu.theme.gap - top).max(line),
            ..beside
        },
        panel: Rect {
            top,
            height: column.bottom() - 1.2 * line - top,
            ..column
        },
        back: Rect {
            top: column.bottom() - line,
            height: line,
            ..column
        },
    };
    let title = Letters {
        font: Font::Heading,
        ..letters(size, 100, Side::Start)
    };
    let rows = letters(ROW, REST + 4, Side::Start);
    let back = Placed::at(places.back)
        .with(stand_in::of_an_entry())
        .snug(Side::End);
    place(&mut all, places, [title, rows], back);
    let lines = |letters: Letters, lines| Letters { lines, ..letters };
    let light = |size: f32, light: u8| letters(size, light, Side::Start);
    let left = places.panel.height - words_in(places.panel);
    if left >= 0.0 {
        let picture = picture_in(menu, places.panel, [0.0; 2]);
        all.about_box = Some(AboutBox {
            rect: places.panel,
            picture: picture.filter(|(_, high)| *high <= left),
            letters: [
                lines(light(ENTRY_ABOUT, 100), 2),
                lines(light(menu.theme.quiet, 78), 3),
                light(0.9 * menu.theme.quiet, 60),
                light(menu.theme.quiet, 92),
            ],
            inside: 0.45 * size,
            round: 0.0,
        });
    } else {
        all.about = Some(about);
    }
    all.decor.push(stand_in::veil(shares, Paint::dark(215)));
    // A thin line above the rows.
    let rule = Rect {
        top: top - 0.8 * menu.theme.gap,
        height: 2.0,
        ..beside
    };
    let paint = Paint::new(Tint::FirstScreen, 45);
    all.decor.push(Decor::below(rule, Drawn::Fill(paint)));
    all.around = Around::Backdrop;
    all
}

/// How the modern one stands: the title and the rows as on the page of the settings.
fn modern(menu: &Asked<'_>) -> Arrangement {
    /// How high the letters of the title are.
    const TITLE: f32 = 88.0;
    /// The room between the rows and the panel.
    const BETWEEN: f32 = 84.0;
    let page = Page::of(menu);
    let theme = menu.theme;
    let size = TITLE * page.low;
    let top = 72.0 * page.low * page.low;
    let left = page.side - modern::INSIDE;
    let end = page.wide - page.side;
    let room = end - left;
    let has_panel = room > 1040.0 && page.high > 700.0;
    let panel = if has_panel {
        (0.38 * room).clamp(400.0, 660.0)
    } else {
        0.0
    };
    let wide = if has_panel {
        (room - panel - BETWEEN).min(1180.0)
    } else {
        room
    };
    let first = top + 0.95 * size + 34.0;
    let below = page.foot() - if has_panel { 40.0 } else { 62.0 };
    // They end where a line ends, so none is cut there.
    let high = modern::ROW * ((below - first) / modern::ROW).floor();
    let places = Places {
        title: (Page::at(page.side, top, end - page.side, 0.95 * size), size),
        rows: Page::at(left, first, wide, high),
        panel: Page::at(end - panel, first, panel, below - first),
        back: Page::at(page.side - 8.0, page.foot() - 7.0, 150.0, 48.0),
    };
    let mut all = page.arrangement();
    let rows = Letters {
        lines: 0,
        ..modern::letters(theme, 26.0)
    };
    // It is drawn with the other keys.
    let back = Placed::shown_by_decor(places.back);
    let title = modern::title(theme, size);
    place(&mut all, places, [title, rows], back);
    let close = Dress {
        letters: None,
        gap: Some(0.0),
    };
    all.dress.insert("rows".into(), close);
    let focus = menu.focus.map(|focus| menu.tree.parts()[focus].id.as_str());
    if focus == Some("back") {
        let frame = Drawn::Frame(modern::ours(theme.accent), px(2.0));
        all.decor.push(Decor::among(places.back, frame));
    }
    let lines = |letters: Letters, lines| Letters { lines, ..letters };
    if has_panel {
        all.about_box = Some(AboutBox {
            rect: places.panel,
            picture: picture_in(menu, places.panel, [px(7.0), 0.0]),
            letters: [
                lines(strong(theme, 34.0), 2),
                lines(quiet(theme, 24.0), 3),
                quiet(theme, 20.0),
                strong(theme, 24.0),
            ],
            inside: px(32.0),
            round: px(8.0),
        });
    } else {
        all.about = Some(modern::about(menu));
    }
    all.around = Around::Backdrop;
    let keys = menu.keys;
    all.decor.extend([
        modern::veil_of_a_page(menu),
        modern::hints(
            menu,
            &[
                (&[&keys.back], menu.texts.key_back),
                (&[&keys.confirm], menu.texts.key_choose),
                (&[&keys.up, &keys.down], menu.texts.key_move),
            ],
        ),
    ]);
    all
}

/// Puts the parts of a page where they belong.
fn place(all: &mut Arrangement, places: Places, [title, rows]: [Letters; 2], back: Placed) {
    let title = Placed::at(places.title.0).with(title);
    let rows = Placed::at(places.rows).with(rows);
    for (id, placed) in [("title", title), ("rows", rows), ("back", back)] {
        all.placed.insert(id.into(), placed);
    }
}

/// The picture at the upper end of the panel, when the row with the focus has one. Its shape is that of a screen.
fn picture_in(menu: &Asked<'_>, panel: Rect, round: [f32; 2]) -> Option<(Picture, f32)> {
    let high = 0.5625 * panel.width;
    let picture = Picture {
        round,
        ..Picture::free(role_of(menu)?)
    };
    // What is known is more important than the picture.
    (high < 0.6 * panel.height).then_some((picture, high))
}

#[cfg(test)]
#[path = "load/tests.rs"]
mod tests;
