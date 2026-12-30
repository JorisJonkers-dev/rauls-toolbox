// SPDX-License-Identifier: GPL-3.0-only

//! Where the parts of a menu stand on the screen, and what else is drawn with them.
//!
//! The tree of parts says what is in a menu and knows no places. An [`Arrangement`] travels beside it. Whatever makes
//! one is a [`Faces`]: a stand-in of this engine, or the menu file of the player (group M4 of
//! `docs/design/menus-like-the-original.md`). What draws does not know which of the two it was.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use crate::keys::Keys;
use crate::model::{MenuId, NodeId, Owner};
use crate::moment::Moon;
use crate::outfit::Outfit;
use crate::places::{Rect, Scroll, usable};
use crate::screens::loading::spinner::Spinner;
use crate::texts::Texts;
use crate::theme::{Colour, Theme};
use crate::tiles::GameFonts;
use crate::tree::UiTree;

/// Which end, or the middle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Side {
    /// The left one, or the upper one.
    #[default]
    Start,
    /// Between the two.
    Middle,
    /// The right one, or the lower one.
    End,
}

/// One of the colours that the player and the game choose, or a colour of its own.
///
/// The interface of the game has the first five: `[documented]`, claim C30 of `specs/menus/menu-files.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tint {
    /// That of the display while playing, and of most menus.
    #[default]
    Main,
    /// The second one of the display.
    Second,
    /// That of computers.
    Computer,
    /// That of the wrist computer.
    Wrist,
    /// That of the first screen and of the pause.
    FirstScreen,
    /// This one, whatever the player chose.
    Own(Colour),
}

/// A tint, how bright and how solid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paint {
    /// Which one.
    pub tint: Tint,
    /// How much of its brightness is left, in percent.
    pub light: u8,
    /// How solid it is, from 0 to 255.
    pub solid: u8,
}

impl Paint {
    /// Nothing but dark, this solid.
    #[must_use]
    pub const fn dark(solid: u8) -> Self {
        Self {
            tint: Tint::Main,
            light: 0,
            solid,
        }
    }

    /// This tint with so much of its brightness.
    #[must_use]
    pub const fn new(tint: Tint, light: u8) -> Self {
        Self {
            tint,
            light,
            solid: 255,
        }
    }
}

/// Which letters. What draws has one table that says in which file each one is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Font {
    /// Those that have every letter, for whatever the others lack.
    #[default]
    Plain,
    /// Those of the display while playing, of entries and of longer texts.
    Display,
    /// Heavier ones of the same kind, for entries, names and values.
    Strong,
    /// Those of headings.
    Heading,
    /// Those of computers, all equally wide.
    Computer,
    /// The font with this number in the list of the game.
    Game(u8),
}

/// How a text is written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letters {
    /// Which letters.
    pub font: Font,
    /// How high they are, in the units of the arrangement.
    pub size: f32,
    /// Their colour while nothing else is said about the part, such as that it has the focus.
    pub paint: Paint,
    /// At which side of its place a line stands.
    pub set: Side,
    /// The most lines. The rest is cut. With 0 there are as many as it needs.
    pub lines: u16,
}

/// Where a part stands and how it looks there.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Placed {
    /// Its place.
    pub rect: Rect,
    /// The higher one of two that lie over each other is on top.
    pub depth: f32,
    /// Its letters, and those of all parts in it that have no place of their own. Nothing: those of the theme.
    pub letters: Option<Letters>,
    /// Whether it draws no box of its own, because the decoration around it is its look or because it has none.
    pub bare: bool,
    /// It is only as high as what is in it, never higher than its place, and stands at this end of it. Nothing: it is as
    /// high as its place.
    pub snug: Option<Side>,
    /// It is one of the buttons that stand beside each other, each as high as a row. A text among them is the one where the player
    /// is, and gets a frame.
    pub in_a_row: bool,
    /// What lies outside of this is not seen.
    pub clip: Option<Rect>,
    /// Nothing of it is drawn, because the decoration at its place is all there is to see of it, as in a menu file. The
    /// player reaches it and hears of it as of any other. A list whose rows have places of their own is only what is seen of
    /// them.
    pub hollow: bool,
}

impl Placed {
    /// A part without a box of its own at this place.
    #[must_use]
    pub fn at(rect: Rect) -> Self {
        Self {
            rect,
            bare: true,
            ..Self::default()
        }
    }

    /// A part that the decoration at this place shows.
    #[must_use]
    pub fn shown_by_decor(rect: Rect) -> Self {
        Self {
            hollow: true,
            ..Self::at(rect)
        }
    }

    /// A part in a box at this place.
    #[must_use]
    pub fn in_a_box(rect: Rect) -> Self {
        Self {
            rect,
            ..Self::default()
        }
    }

    /// The same one with these letters.
    #[must_use]
    pub const fn with(mut self, letters: Letters) -> Self {
        self.letters = Some(letters);
        self
    }

    /// The same one, only as high as what is in it, at this end of its place.
    #[must_use]
    pub const fn snug(mut self, at: Side) -> Self {
        self.snug = Some(at);
        self
    }
}

/// How a part looks that stands in the part around it, after the one before, and so has no place of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Dress {
    /// Its letters, and those of all parts in it that have none of their own.
    pub letters: Option<Letters>,
    /// The room between the parts in it, in the units of the arrangement.
    pub gap: Option<f32>,
}

/// A box that says everything about the part with the focus: a picture, its name, what it is for, its value now and what else
/// there is to know about it.
#[derive(Debug, Clone, PartialEq)]
pub struct AboutBox {
    /// Its place. It is only as high as what is in it, and never higher than this.
    pub rect: Rect,
    /// The picture at its upper end, and how high it is.
    pub picture: Option<(Picture, f32)>,
    /// The letters of the name, of the sentence, of the names of the values, and of the values.
    pub letters: [Letters; 4],
    /// How far what is in it stays away from its sides.
    pub inside: f32,
    /// How round its corners are.
    pub round: f32,
}

/// A key and what it does, as a player reads it at the lower end of a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    /// The names of the keys. Empty ones are left out, and without any there is no hint.
    pub keys: Vec<String>,
    /// What they do.
    pub does: String,
}

/// Where a picture comes from.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Source {
    /// A file of the player, by its path in the game. The game or a mod provides it.
    Game(String),
    /// A role that a picture of this project has, or one of a made-up world. What draws knows which file it is. While there
    /// is none, what lies below it is seen.
    Free(String),
}

/// How a picture gets into its place.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Cut {
    /// All of it, as wide and as high as the place, whatever its own shape is.
    #[default]
    Whole,
    /// It keeps its shape and fills the place. What does not fit is cut off, and this point of it stays in sight: from the
    /// left and from the top, as parts of 1.
    Cover([f32; 2]),
    /// The part of it that begins at this point, in its own pixels, and so many percent as large as it is.
    Part([f32; 2], f32),
    /// Only this part of it is the picture: where that begins from the left and from the top, its width and its height, as
    /// shares of 1. The rest are other pictures.
    Share([f32; 4], Within),
    /// It is there again and again until the place is full.
    Repeat,
}

/// How a picture that is part of a larger one gets into its place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Within {
    /// As with [`Cut::Whole`].
    Whole,
    /// As with [`Cut::Part`], counted from where the picture begins.
    Part([f32; 2], f32),
}

/// A picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// Where it comes from.
    pub from: Source,
    /// How it gets into its place.
    pub cut: Cut,
    /// The colour that it is multiplied with. Nothing: it has its own colours. A missing one is an empty frame in it.
    pub tint: Option<Paint>,
    /// How solid it is, from 0 to 255.
    pub solid: u8,
    /// Its light gets the tones of the look, from the darkest to the lightest, in place of its own colours. It counts for a
    /// picture of this project.
    pub toned: bool,
    /// How round its upper and its lower corners are.
    pub round: [f32; 2],
}

impl Picture {
    /// A picture of this project that fills its place in the tones of the look.
    #[must_use]
    pub fn toned(role: &str) -> Self {
        Self {
            toned: true,
            ..Self::free(role)
        }
    }

    /// A picture with a role that fills its place in its own colours.
    #[must_use]
    pub fn free(role: &str) -> Self {
        Self {
            from: Source::Free(role.to_owned()),
            cut: Cut::Cover([0.5, 0.5]),
            tint: None,
            solid: 255,
            toned: false,
            round: [0.0; 2],
        }
    }
}

/// Something that is drawn and is no part of the menu. A screen reader does not hear of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Decor {
    /// Its place.
    pub rect: Rect,
    /// As that of a part.
    pub depth: f32,
    /// What it is.
    pub what: Drawn,
    /// What lies outside of this is not seen.
    pub clip: Option<Rect>,
}

impl Decor {
    /// This at this place, below all parts.
    #[must_use]
    pub const fn below(rect: Rect, what: Drawn) -> Self {
        Self {
            rect,
            depth: -1.0,
            what,
            clip: None,
        }
    }

    /// This at this place, among the parts. It is not seen any more when another menu has only the picture behind this one.
    #[must_use]
    pub const fn among(rect: Rect, what: Drawn) -> Self {
        Self {
            rect,
            depth: 0.0,
            what,
            clip: None,
        }
    }
}

/// What a [`Decor`] is.
#[derive(Debug, Clone, PartialEq)]
pub enum Drawn {
    /// Its place is full of this.
    Fill(Paint),
    /// The same, so that a page over the whole screen can be read. Of several pages above each other only the upper one has it, or
    /// it would be darker behind each of them than behind the one before.
    Veil(Paint),
    /// It goes over from one into the other: from the top to the bottom, or from the left to the right.
    Fade {
        /// The upper one, or the left one.
        from: Paint,
        /// The other one.
        to: Paint,
        /// Whether it goes from the left to the right.
        across: bool,
    },
    /// It goes over from one to the next, each at its share of the way: from the top to the bottom, or from the left to the
    /// right.
    Shade {
        /// The paints, each with its share of the way, from 0 to 1.
        stops: Vec<(f32, Paint)>,
        /// Whether it goes from the left to the right.
        across: bool,
    },
    /// Its place is full of this, and beyond its ends that goes over into nothing over this length. At the ends of its place it
    /// is still nearly as solid as in the middle ([`EVEN`](crate::contrast::EVEN)). As a ground behind letters it goes with
    /// them: it is not seen when another menu has only the picture behind this one.
    Soft(Paint, f32),
    /// A line around its place, this wide.
    Frame(Paint, f32),
    /// A box as the theme has it, with corners this round.
    Panel(f32),
    /// A line that is full up to this share of its place, from 0 to 1.
    Track(f32),
    /// The moon, as large as its place.
    Moon(Moon),
    /// Something that turns while this much of a place is loaded, from 0 to 1.
    Spinner(Spinner, f32),
    /// Keys and what they do, beside each other, with letters of this size.
    Hints(Vec<Hint>, Letters),
    /// A picture.
    Picture(Picture),
    /// Several pictures, of which each stays for the first time and goes over into the next one in the second. With less motion
    /// the first one stays.
    Turns(Vec<Picture>, Duration, Duration),
    /// Words that belong to no part.
    Words(String, Letters),
    /// Things that go past as the player turns, such as the letters of a compass.
    Band(Band),
}

/// A band that goes around the player, seen through its place as through a window. What draws moves it by itself when he turns,
/// so that nothing is laid out anew for that.
#[derive(Debug, Clone, PartialEq)]
pub struct Band {
    /// What is on it. Each place is counted from where the band begins, in the north, and from the upper end of the window.
    pub things: Vec<(Rect, Drawn)>,
    /// How long it is once around. The window is never wider.
    pub whole: f32,
    /// How far from the left end of the window the direction is in which he looks.
    pub ahead: f32,
}

/// Where each part of a menu stands, how it looks, and what else is drawn.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Arrangement {
    /// How wide and how high the screen is in the numbers of this arrangement. A menu file has units of its own, and what
    /// draws makes them larger or smaller.
    pub units: [f32; 2],
    /// The parts that have a place. One without a place stands in the part around it, below the one before. When no part
    /// around it has a place either, it is not drawn.
    pub placed: BTreeMap<NodeId, Placed>,
    /// How parts look that have no place. One that is not here looks like the part around it.
    pub dress: BTreeMap<NodeId, Dress>,
    /// Everything that is no part. Of two at the same depth the later one is on top, and all are below a part at that depth.
    pub decor: Vec<Decor>,
    /// Where the sentence about the part with the focus stands. Nothing: at the lower end of the box of the menu.
    pub about: Option<Placed>,
    /// Where the player reads everything about the part with the focus, in place of only the sentence.
    pub about_box: Option<AboutBox>,
    /// What is seen around it of the menus below.
    pub around: Around,
    /// Whether it comes out of a file of the game, so that its tints are those of the game.
    pub is_of_a_file: bool,
    /// The line of each slider that decoration shows, on which its knob goes. The mouse takes hold of it.
    pub lines: BTreeMap<NodeId, Rect>,
    /// The fonts of the game that are in it. One that is not here has free letters in its place.
    pub fonts: GameFonts,
    /// What it wears of the game whose files the player has. Nothing: everything is as the theme says.
    pub outfit: Option<Arc<Outfit>>,
    /// The place in which the settings show what an option does to the picture. Nothing: there is no room for it. It is here
    /// also while nobody draws it, so that whoever does knows how large it has to be.
    pub preview: Option<Rect>,
}

/// What of the menus below is seen around the one on top. Nobody can use anything of it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Around {
    /// Nothing, so the world lies behind the menu.
    #[default]
    Nothing,
    /// What is drawn below their parts, such as the picture of the first screen.
    Backdrop,
    /// Everything.
    Everything,
}

impl Arrangement {
    /// How wide and how high the place of the preview is on a screen of this size, in the unit of that.
    #[must_use]
    pub fn size_of_the_preview(&self, screen: [f32; 2]) -> Option<[f32; 2]> {
        let shares = [0, 1].map(|axis| screen[axis] / self.units[axis].max(1.0));
        let unit = shares[0].min(shares[1]);
        let place = self.preview?;
        Some([place.width * unit, place.height * unit])
    }

    /// Whether a part is drawn: it has a place, or one around it has.
    #[must_use]
    pub fn draws(&self, tree: &UiTree, part: usize) -> bool {
        let mut all = std::iter::once(part).chain(tree.around(part));
        all.any(|part| self.placed.contains_key(&tree.parts()[part].id))
    }

    /// The parts that a player can use and would not see. A menu that lacks one is not to be shown like this: nobody finds the
    /// way out of it.
    pub fn lacks<'a>(&'a self, tree: &'a UiTree) -> impl Iterator<Item = &'a NodeId> {
        let hidden = usable(tree).filter(|&part| !self.draws(tree, part));
        hidden.map(|part| &tree.parts()[part].id)
    }
}

/// The menu for which an arrangement is asked.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// Whose menu it is.
    pub owner: &'a Owner,
    /// Its name.
    pub menu: &'a MenuId,
    /// Its parts.
    pub tree: &'a UiTree,
    /// How menus look now, and which look the player has.
    pub theme: &'a Theme,
    /// How wide and how high the screen is, in the unit of the sizes of the theme. It has fewer of them when the player
    /// makes the menus larger.
    pub screen: [f32; 2],
    /// Which part has the focus. It is nothing for a menu below the one on top.
    pub focus: Option<usize>,
    /// What the player is writing in the part with the focus.
    pub writing: Option<&'a str>,
    /// How far each list is scrolled, in the unit of `screen`.
    pub scroll: &'a BTreeMap<NodeId, Scroll>,
    /// What the engine says.
    pub texts: &'static Texts,
    /// The keys that do the steps in a menu.
    pub keys: &'a Keys,
}

/// Says where the parts of a menu stand.
pub trait Faces: fmt::Debug + Send + Sync {
    /// The arrangement of this menu, or nothing when its parts stand below each other in the middle of the screen.
    fn arrange(&self, menu: &Asked<'_>) -> Option<Arrangement>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{UiAction, UiModel};
    use crate::parts::{button, column, list};
    use crate::tree::Limits;

    #[test]
    fn a_part_that_can_be_used_and_has_no_place_is_named() {
        let press = |id: &str| button(id, id, UiAction::new(id));
        let all = [
            list("entries", [press("a"), press("b")]),
            press("back"),
            press("off").off(),
        ];
        let tree = UiTree::check(&UiModel::new("menu", column("all", all)), &Limits::OF_A_MOD);
        let tree = tree.unwrap();
        let mut arrangement = Arrangement::default();
        arrangement
            .placed
            .insert("entries".into(), Placed::default());
        let lacks: Vec<_> = arrangement.lacks(&tree).map(NodeId::as_str).collect();
        // What is in a part that has a place is drawn there, and nobody misses what is off.
        assert_eq!(lacks, ["back"]);
        arrangement.placed.insert("all".into(), Placed::default());
        assert_eq!(arrangement.lacks(&tree).count(), 0);
    }
}
