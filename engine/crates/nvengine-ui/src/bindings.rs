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
//! ground = true                    # a dark ground with soft edges lies behind everything that is read
//! veil = true                      # everything behind it is as dark as behind a page of ours that fills the screen
//! only = true                      # a part without a tile is left out, because whoever made the file wanted it so
//! about = "help/line"              # the tile in whose place the sentence about the part with the focus stands
//! behind = ["interface/made/up.dds"] # the picture behind everything: the first of these that is there
//!
//! pad = ["user5"]                  # what is 1 while the player has a controller in the hand, by its path from the menu
//!
//! [[given]]
//! tile = "#3"                      # a tile that the program of the game shows
//! sets = { alpha = 255 }           # what that program gives it, and this engine in its place
//!
//! [[put]]
//! template = "a frame"             # what the program of the game makes in a tile that the file leaves empty
//! into = "corner"                  # that tile. The piece keeps its name; the third one of the same name is `name:2`
//! gives = { visible = 1 }          # what it gets
//! takes = { filename = "user1" }   # what it gets from another trait of its own
//!
//! [[stand]]
//! tile = "corner"                  # a tile for which the file has no place, because the program gives it one
//! across = { from = "end", by = -400 } # from the "start", the "middle" or the "end" of the screen
//! down = { from = "start", by = 30 }
//!
//! [[absent]]
//! name = "ammunition"              # what the file shows and this engine cannot say yet, in a word of ours
//! tile = "corner/label"
//!
//! [[part]]
//! part = "go-on"                   # a part of ours
//! tile = "#7"                      # its tile, by its id or by the names on the way to it
//! needed = false                   # the menu is shown also without it
//! sets = { text = "label/string" } # which value goes into which trait, counted from the tile, or from the menu with a / before it
//!                                  # `there` is whether the menu has the part now, for what the file shows with it
//!
//! [[ours]]
//! part = "sort"                    # a part that the engine draws, in the letters of the game, because the file has no tile for it
//! across = { from = "end", by = -300 }
//! down = { from = "end", by = -60 }
//! width = 280
//! like = "corner"                  # the tile whose colour it has
//! set = "end"                      # at which end its words begin; "start" when nothing says so
//!
//! [[number]]
//! pages = "pages"                  # the number of the page that is shown, from 0 on
//! into = "#13/current"             # goes into this trait, counted from the menu
//!
//! [[list]]
//! part = "entries"                 # a list, or the pages of a menu; `list *` is every list whose name begins so
//! into = "rows"                    # the tile in which the rows go
//! box = "all"                      # it is made with the list of the games, and as high as all its rows, or as its file says
//! beside = { place = "x", gap = "line" } # its rows stand beside each other instead, with gaps of one width around them
//! rows.any = { template = "row", sets = { text = "name/string" } }
//! rows.slider = { template = "row with a bar", gives = { user3 = 25 }, sets = { text = "name/string", most = 25 } }
//!
//! [outfit]                         # the menu keeps our arrangement and takes only its look from the file
//! fonts = { title = 8, names = 1, text = 3, filled = 2 } # the numbers of the fonts of the game
//! notch = "bar/full"               # the picture of a bar, counted from the row of a slider
//! arrows = ["left", "right"]       # those of a choice, counted from its row
//! line = "rows/frame/top"          # a line around something, counted from the menu
//! ```

mod survey;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvplay_contract::game::Game;
use serde::Deserialize;

use crate::arrange::{Around, Side};
use crate::looks::binding_files;
use crate::model::MenuId;
use crate::outfit::Numbers;
use crate::parts::Kind;

pub use survey::{Survey, survey, survey_of};

/// Where the values of a part go. Each is a path to a trait, counted from the tile of the part.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Sets {
    /// What is on the part: the text of a button, or what a setting is called.
    pub text: Option<String>,
    /// Its value as a text: on or off, the word that is chosen, a number, what is written. A part whose binding has none is
    /// drawn by this engine in the place of its tile.
    pub value: Option<String>,
    /// How far a number is on its way from the least to the most, from 0 to 1.
    pub amount: Option<String>,
    /// What stands for the most of [`amount`](Self::amount) when that is not 1.
    pub most: Option<f32>,
    /// The tile that is the line of a slider, for the mouse. A slider whose binding has none is drawn by this engine in the
    /// place of its tile.
    pub line: Option<String>,
    /// How far the arrows of a choice are from the middle of its value. The engine makes it as much as the widest value needs.
    pub aside: Option<String>,
    /// How wide the place at the right end of a row is in which this engine writes the number of a slider, because the games
    /// have only a line for it.
    pub number: Option<f32>,
    /// The amount is a whole number of these, such as the marks of which a bar is made. As long as there is any, one is there.
    pub step: Option<f32>,
    /// It fills from the right to the left: the trait for where it begins, and where its right end stays.
    pub back: Option<Back>,
    /// Which ways a value can still go: 0 for only down, 1 for both, 2 for only up.
    pub ways: Option<String>,
    /// Whether it is on.
    pub on: Option<String>,
    /// Whether nothing happens with it now. Without this it is drawn less solid.
    pub off: Option<String>,
    /// The other way round: whether something happens with it now.
    pub usable: Option<String>,
    /// Whether it is the page that is shown.
    pub chosen: Option<String>,
    /// Whether it has the focus, for a file that does not go by `mouseover`.
    pub focus: Option<String>,
    /// The word for its colour: that of something wrong where it warns of something, and otherwise that of the display.
    pub tint: Option<String>,
    /// Whether it is there at all, for what else in the file goes by that: a line below a picture is there with the picture.
    pub there: Option<String>,
    /// Its picture is a band that goes past as the player turns.
    pub turns: Option<Turns>,
    /// The file of its picture, for a part that is one.
    pub picture: Option<String>,
    /// Another picture where there is nothing left of its value.
    pub pictures: Option<Pictures>,
    /// It is a place on a picture that is larger than its window, and pulls the picture so that it is in the middle of that.
    pub pulls: Option<Pulls>,
}

/// How a picture is pulled, in the units of a menu file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pulls {
    /// The trait that says how far it is pulled to the right.
    pub across: String,
    /// The one that says how far it is pulled down.
    pub down: String,
    /// The middle of the window.
    pub middle: [f32; 2],
    /// How wide and how high the picture is.
    pub whole: [f32; 2],
}

/// The two pictures of something that can be broken.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pictures {
    /// The trait for the picture.
    pub into: String,
    /// That for as long as there is some of the value.
    pub some: String,
    /// That where there is none.
    pub none: String,
}

/// Where an amount is that fills from the right to the left.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Back {
    /// The trait that says where it begins.
    pub begins: String,
    /// Where its right end is.
    pub ends: f32,
}

/// How a picture goes past as the player turns, in the units of a menu file.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turns {
    /// How wide all of it is, which is once around.
    pub whole: f32,
    /// How far from the left end of its tile the direction is in which he looks.
    pub ahead: f32,
}

/// A part that is a tile of the file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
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

/// A value that is the same for as long as the menu is open.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Plain {
    /// A number. Yes is 1 and no is 0.
    Number(f32),
    /// A text.
    Text(String),
}

/// What the program of the game gives a tile that is no part of ours. A menu file leaves such a trait empty, or has in it what
/// is so before the program does something. Such a value stays, also in a trait that the file works out by itself.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Given {
    /// The tile.
    pub tile: String,
    /// The value of each trait, by its path from the tile.
    pub sets: BTreeMap<String, Plain>,
}

/// What the program of the game makes from a template in a tile that the file leaves empty.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Put {
    /// The template of the file.
    pub template: String,
    /// The tile in which it goes. One that was put in before it can be that too.
    pub into: String,
    /// What it gets, by the path from it.
    #[serde(default)]
    pub gives: BTreeMap<String, Plain>,
    /// What it gets from another trait of its own, so that a mod that changes that one is followed.
    #[serde(default)]
    pub takes: BTreeMap<String, String>,
}

/// From where on the screen a tile is counted, and how far it is from there.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hangs {
    /// The left or upper end of the screen, its middle, or the other end.
    #[serde(deserialize_with = "side")]
    pub from: Side,
    /// How far from there it begins, in the units of a menu file.
    pub by: f32,
}

impl Hangs {
    /// Where that is on a screen of this length.
    #[must_use]
    pub const fn on(self, length: f32) -> f32 {
        let from = match self.from {
            Side::Start => 0.0,
            Side::Middle => length / 2.0,
            Side::End => length,
        };
        from + self.by
    }
}

/// A place that the program of the game gives a tile. One that the file says by itself counts more.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    /// The tile.
    pub tile: String,
    /// From the left to the right.
    pub across: Hangs,
    /// From the top to the bottom.
    pub down: Hangs,
}

/// A part that the engine draws at a place of its own, because the file has no tile for it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ours {
    /// The part of ours.
    pub part: String,
    /// From the left to the right.
    pub across: Hangs,
    /// From the top to the bottom.
    pub down: Hangs,
    /// How wide it is, in the units of a menu file. It is one line high.
    pub width: f32,
    /// The tile whose colour it has.
    pub like: String,
    /// The number of its font, where it is not the usual one of what is ours.
    #[serde(default)]
    pub font: Option<u8>,
    /// At which end its words are.
    #[serde(default, deserialize_with = "side")]
    pub set: Side,
}

/// The number of a page, for a file that shows its pages by themselves.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Number {
    /// The pages of ours.
    pub pages: String,
    /// The trait that gets the number of the one that is shown, by its path from the menu. The first one is 0.
    pub into: String,
}

/// How the rows of a list stand beside each other, as the names of the pages do in the files of both games: with gaps of one width
/// between them and at both ends, which the file fills with a line.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beside {
    /// The trait of a row that says where it begins.
    pub place: String,
    /// The trait of the tile around them that gets the width of a gap.
    pub gap: String,
}

/// Something that a file shows and that this engine cannot say yet.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Absent {
    /// What it is, in a word of ours.
    pub name: String,
    /// The tile that would show it.
    pub tile: String,
}

/// How a list that is made with the list of the games follows its rows. Both games have that list in the file
/// `menus/prefabs/list_box.xml`, and a row of it in `list_box_template.xml`: `[observed]`, claim C49 of
/// `specs/menus/menu-files.md`. Which of its traits the program fills with what is there too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ListBox {
    /// It is as high as all its rows.
    All,
    /// So many rows are seen as its file says, and the others are reached with its scroll bar.
    Some,
}

/// What a list makes for one of the parts in it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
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
    /// What every such row has, by the path from the row.
    #[serde(default)]
    pub gives: BTreeMap<String, Plain>,
}

/// A list whose parts are rows made from templates.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rows {
    /// The list of ours, or the pages. With a `*` at its end it is every list whose name begins so.
    pub part: String,
    /// The tile in which the rows go. Its place is what is seen of the list. Nothing: nobody knows yet which one it is.
    pub into: Option<String>,
    /// Whether it is made with the list of the games. Nothing: its rows stand where their template says, or below each other.
    #[serde(rename = "box")]
    pub list_box: Option<ListBox>,
    /// How its rows stand beside each other. Nothing: they are below each other.
    pub beside: Option<Beside>,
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

/// What a menu that keeps our arrangement takes of the look of its file. It does so as long as the file is the one of the game
/// itself and the player did not ask for the menus of the original: a mod that brings the file wants the menu to be like that.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wears {
    /// The numbers of the fonts of the game.
    pub fonts: Numbers,
    /// The tile with the picture of a bar that is full, counted from the row of a slider.
    pub notch: String,
    /// The tiles with the arrows to the value before and to the next, counted from the row of a choice.
    pub arrows: [String; 2],
    /// The tile with a line of the frame around the row with the focus, counted from the menu.
    pub line: String,
}

/// How a menu of ours comes from a menu file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    /// The menu file, by its path in the data folder.
    pub file: String,
    /// What is seen of the menus below.
    #[serde(default, deserialize_with = "around")]
    pub around: Around,
    /// Whether a dark ground with soft edges lies behind everything that is read, so that one can read it over any picture. It is
    /// for a file whose texts stand on the picture or on the world itself.
    #[serde(default)]
    pub ground: bool,
    /// Whether the world and the menus behind it are as dark as behind a page of ours that fills the screen.
    #[serde(default)]
    pub veil: bool,
    /// Whether a part that the file has no tile for is left out. Otherwise the engine draws its own beside the file.
    #[serde(default)]
    pub only: bool,
    /// The tile in whose place the sentence about the part with the focus stands. Nothing: at the lower left end.
    pub about: Option<String>,
    /// The pictures of which the first one that is there fills the screen behind everything, below the folder of textures.
    #[serde(default)]
    pub behind: Vec<String>,
    /// The traits that are 1 while the player has a controller in the hand, and 0 else, by their paths from the menu. What all
    /// menus share says it too.
    #[serde(default)]
    pub pad: Vec<String>,
    /// What the program of the game makes in tiles that the file leaves empty, in this order.
    #[serde(default, rename = "put")]
    pub puts: Vec<Put>,
    /// What the program of the game gives tiles that are no part of ours.
    #[serde(default)]
    pub given: Vec<Given>,
    /// The places of tiles for which the file has none.
    #[serde(default, rename = "stand")]
    pub stands: Vec<Stand>,
    /// What the file shows and this engine cannot say yet.
    #[serde(default)]
    pub absent: Vec<Absent>,
    /// The parts that the engine draws at a place of their own.
    #[serde(default)]
    pub ours: Vec<Ours>,
    /// Where the numbers of the pages go that are shown.
    #[serde(default, rename = "number")]
    pub numbers: Vec<Number>,
    /// What it takes of the look of the file while it keeps our arrangement. Nothing: it has the arrangement of the file.
    pub outfit: Option<Wears>,
    /// Its parts.
    #[serde(default, rename = "part")]
    pub parts: Vec<Bound>,
    /// Its lists.
    #[serde(default, rename = "list")]
    pub lists: Vec<Rows>,
}

fn side<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Side, D::Error> {
    let word = String::deserialize(from)?;
    match word.as_str() {
        "start" => Ok(Side::Start),
        "middle" => Ok(Side::Middle),
        "end" => Ok(Side::End),
        _ => Err(serde::de::Error::unknown_variant(
            &word,
            &["start", "middle", "end"],
        )),
    }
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
            .chain(binding.ours.iter().map(|ours| &ours.part))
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

impl Bindings {
    /// What is known of the menu files of a game. An installation of both games in one is played as New Vegas; that its menu
    /// files are those of New Vegas is a `[hypothesis]`.
    ///
    /// # Panics
    ///
    /// Never: a test reads every file.
    #[must_use]
    pub fn of(game: Game) -> Self {
        let mut all = Self::default();
        for (menu, text) in binding_files(game) {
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

    /// The menus with their bindings.
    pub fn iter(&self) -> impl Iterator<Item = (&MenuId, &Arc<Binding>)> {
        self.all.iter().map(|(menu, binding)| (menu, binding))
    }

    /// The menu files that they are for.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.all.iter().map(|(_, binding)| binding.file.as_str())
    }

    /// The menus that have one.
    pub fn menus(&self) -> impl Iterator<Item = &MenuId> {
        self.all.iter().map(|(menu, _)| menu)
    }
}

#[cfg(test)]
mod tests;
