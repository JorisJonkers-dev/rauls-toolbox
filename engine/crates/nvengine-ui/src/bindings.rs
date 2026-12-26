// SPDX-License-Identifier: GPL-3.0-only

//! Which part of a menu of ours is which tile of a menu file: data, one small file for each menu and game.
//!
//! Nobody published which tile of a menu file the program of the game fills with what (claim C18 of
//! `specs/menus/menu-files.md`). So a file under `src/bindings/` names each part of ours, and has a tile for it only where
//! something public or something measured says which one it is. A part that a menu cannot do without and that has no tile
//! there makes the menu keep our own face. Request `menu-bound-traits` finds the missing ones, and then only these files
//! change.
//!
//! A binding is written like this:
//!
//! ```toml
//! file = "menus/made/up.xml"       # the menu file, in the data folder
//! around = "everything"            # what is seen of the menus below: "nothing", "backdrop" or "everything"
//! about = "help/line"              # the tile in whose place the sentence about the part with the focus stands
//!
//! [[part]]
//! part = "go-on"                   # a part of ours
//! tile = "#7"                      # its tile, by its id or by the names on the way to it
//! needed = false                   # the menu is shown also without it
//! sets = { text = "label/string" } # which value goes into which trait, counted from the tile
//!
//! [[list]]
//! part = "entries"                 # a list, or the pages of a menu; `list *` is every list whose name begins so
//! into = "rows"                    # the tile in which the rows go
//! rows.any = { template = "row", sets = { text = "name/string" } }
//! rows.slider = { template = "row with a bar", sets = { text = "name/string" } }
//! ```

mod survey;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvplay_contract::game::Game;
use serde::Deserialize;

use crate::arrange::Around;
use crate::model::MenuId;
use crate::parts::Kind;
use crate::screens::{pause, settings, start};

pub use survey::{Survey, survey, survey_of};

/// Where the values of a part go. Each is a path to a trait, counted from the tile of the part.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Sets {
    /// What is on the part: the text of a button, or what a setting is called.
    pub text: Option<String>,
    /// Its value as a text: on or off, the word that is chosen, a number, what is written. A part whose binding has none is
    /// drawn by this engine in the place of its tile.
    pub value: Option<String>,
    /// How far a number is on its way from the least to the most, from 0 to 1.
    pub amount: Option<String>,
    /// Whether it is on.
    pub on: Option<String>,
    /// Whether nothing happens with it now. Without this it is drawn less solid.
    pub off: Option<String>,
    /// Whether it is the page that is shown.
    pub chosen: Option<String>,
    /// Whether it has the focus, for a file that does not go by `mouseover`.
    pub focus: Option<String>,
}

/// A part that is a tile of the file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bound {
    /// The part of ours.
    pub part: String,
    /// Its tile. Nothing: nobody knows yet which one it is.
    pub tile: Option<String>,
    /// What goes into which trait.
    #[serde(default)]
    pub sets: Sets,
    /// Whether the menu cannot be used without it. Of one that is not needed the engine draws its own beside the file.
    #[serde(default = "yes")]
    pub needed: bool,
}

/// What a list makes for one of the parts in it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// The template of the file.
    pub template: String,
    /// The tile in the row that is the part. Nothing: the row itself.
    #[serde(default)]
    pub tile: String,
    /// What goes into which trait, counted from that tile.
    #[serde(default)]
    pub sets: Sets,
}

/// A list whose parts are rows made from templates.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rows {
    /// The list of ours, or the pages. With a `*` at its end it is every list whose name begins so.
    pub part: String,
    /// The tile in which the rows go. Its place is what is seen of the list. Nothing: nobody knows yet which one it is.
    pub into: Option<String>,
    /// The row for each kind of part, by the word of [`word_of`], and `any` for every other.
    #[serde(default)]
    pub rows: BTreeMap<String, Row>,
    /// Whether the menu cannot be used without it.
    #[serde(default = "yes")]
    pub needed: bool,
}

impl Rows {
    /// Whether a list of ours is this one.
    #[must_use]
    pub fn is(&self, part: &str) -> bool {
        match self.part.strip_suffix('*') {
            Some(start) => part.starts_with(start),
            None => part == self.part,
        }
    }
}

const fn yes() -> bool {
    true
}

/// How a menu of ours comes from a menu file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    /// The menu file, by its path in the data folder.
    pub file: String,
    /// What is seen of the menus below.
    #[serde(default, deserialize_with = "around")]
    pub around: Around,
    /// The tile in whose place the sentence about the part with the focus stands. Nothing: at the lower left end.
    pub about: Option<String>,
    /// Its parts.
    #[serde(default, rename = "part")]
    pub parts: Vec<Bound>,
    /// Its lists.
    #[serde(default, rename = "list")]
    pub lists: Vec<Rows>,
}

fn around<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Around, D::Error> {
    let word = String::deserialize(from)?;
    match word.as_str() {
        "nothing" => Ok(Around::Nothing),
        "backdrop" => Ok(Around::Backdrop),
        "everything" => Ok(Around::Everything),
        _ => Err(serde::de::Error::unknown_variant(
            &word,
            &["nothing", "backdrop", "everything"],
        )),
    }
}

/// Why a text is no binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BadBinding {
    /// It has another form.
    Form(String),
    /// A list has a row for a kind of part that there is not.
    NoKind(String),
    /// Something is named twice.
    Twice(String),
}

impl fmt::Display for BadBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Form(why) => f.write_str(why),
            Self::NoKind(word) => write!(f, "no part is a `{word}`"),
            Self::Twice(part) => write!(f, "the part `{part}` is there twice"),
        }
    }
}

impl std::error::Error for BadBinding {}

/// The words for the kinds of parts that can be rows, and the one for all others.
const WORDS: [&str; 8] = [
    "any", "text", "button", "switch", "slider", "choice", "field", "bar",
];

/// The word by which a list finds the row for a part.
#[must_use]
pub const fn word_of(kind: &Kind) -> &'static str {
    match kind {
        Kind::Text { .. } => "text",
        Kind::Button { .. } => "button",
        Kind::Switch { .. } => "switch",
        Kind::Slider { .. } => "slider",
        Kind::Choice { .. } => "choice",
        Kind::Field { .. } => "field",
        Kind::Bar { .. } => "bar",
        _ => "any",
    }
}

impl Binding {
    /// Reads a binding.
    ///
    /// # Errors
    ///
    /// Why the text is none.
    pub fn read(text: &str) -> Result<Self, BadBinding> {
        let binding: Self =
            toml::from_str(text).map_err(|why| BadBinding::Form(why.message().to_owned()))?;
        let words = binding.lists.iter().flat_map(|list| list.rows.keys());
        if let Some(word) = words.into_iter().find(|word| !WORDS.contains(&&***word)) {
            return Err(BadBinding::NoKind(word.clone()));
        }
        let parts = binding.parts.iter().map(|bound| &bound.part);
        let mut parts: Vec<_> = parts
            .chain(binding.lists.iter().map(|list| &list.part))
            .collect();
        parts.sort_unstable();
        if let Some(twice) = parts.windows(2).find(|two| two[0] == two[1]) {
            return Err(BadBinding::Twice(twice[0].clone()));
        }
        Ok(binding)
    }

    /// How many parts and lists that the menu needs have no tile here, because nobody knows it yet.
    #[must_use]
    pub fn unknown(&self) -> usize {
        let parts = self.parts.iter();
        let parts = parts.filter(|bound| bound.needed && bound.tile.is_none());
        let lists = self.lists.iter();
        let lists =
            lists.filter(|list| list.needed && (list.into.is_none() || list.rows.is_empty()));
        parts.count() + lists.count()
    }
}

/// The bindings of the menus of one game.
#[derive(Debug, Clone, Default)]
pub struct Bindings {
    all: Vec<(MenuId, Arc<Binding>)>,
}

/// The files of a game, by the menu.
macro_rules! files {
    ($game:literal) => {
        [
            (
                start::id(),
                include_str!(concat!("bindings/", $game, "/start.toml")),
            ),
            (
                pause::id(),
                include_str!(concat!("bindings/", $game, "/pause.toml")),
            ),
            (
                settings::id(),
                include_str!(concat!("bindings/", $game, "/settings.toml")),
            ),
        ]
    };
}

impl Bindings {
    /// What is known of the menu files of a game. An installation of both games in one is played as New Vegas; that its menu
    /// files are those of New Vegas is a `[hypothesis]`.
    ///
    /// # Panics
    ///
    /// Never: a test reads every file.
    #[must_use]
    pub fn of(game: Game) -> Self {
        let files = match game {
            Game::NewVegas => files!("new-vegas"),
            Game::Fallout3 => files!("fallout-3"),
        };
        let mut all = Self::default();
        for (menu, text) in files {
            all = all.with(menu, Binding::read(text).expect("a test reads this file"));
        }
        all
    }

    /// The same ones, and this one for a menu.
    #[must_use]
    pub fn with(mut self, menu: MenuId, binding: Binding) -> Self {
        self.all.retain(|(one, _)| *one != menu);
        self.all.push((menu, Arc::new(binding)));
        self
    }

    /// The binding of a menu.
    #[must_use]
    pub fn get(&self, menu: &MenuId) -> Option<&Arc<Binding>> {
        let mut all = self.all.iter();
        all.find(|(one, _)| one == menu).map(|(_, binding)| binding)
    }

    /// The menus that have one.
    pub fn menus(&self) -> impl Iterator<Item = &MenuId> {
        self.all.iter().map(|(menu, _)| menu)
    }
}

#[cfg(test)]
mod tests;
