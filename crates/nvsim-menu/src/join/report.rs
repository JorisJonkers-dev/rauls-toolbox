// SPDX-License-Identifier: GPL-3.0-only

//! What became of the pieces of a menu that was read: those that are not in it, and the tiles that two mods change.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvdata_menu::{Kind, MenuDoc};

use super::{Goes, Joined, Joining, PieceOfMod};

/// Why a piece of a mod is not in its menu.
#[derive(Clone, PartialEq, Eq)]
pub enum WhyNot {
    /// Its condition does not hold: another mod is there, or is not.
    Condition(String),
    /// This part of its condition is of a kind that nobody knows here.
    NotKnown(String),
    /// Its list has no line with a condition under it.
    NoCondition,
    /// The list of this mod, which comes later, names the same piece for the same place.
    NamedAgain(Arc<str>),
    /// The files of the menu put it in by themselves.
    InTheMenu,
    /// No tile of the menu has the name that the list says.
    NoTile(String),
    /// The file that it goes into is not there.
    NoFile,
    /// It is for a menu that is not drawn out of its file.
    NotDrawn,
    /// None of the menus that are drawn puts the file in that it goes into.
    NotPutIn,
    /// Its file is missing or damaged, or the menu would be too large with it: the kind, and the line in it.
    File(&'static str, u32),
}

impl fmt::Display for WhyNot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Condition(text) => write!(f, "its condition does not hold: {text}"),
            Self::NotKnown(part) => write!(f, "its condition is not known here: {part}"),
            Self::NoCondition => f.write_str("the list says no condition for it"),
            Self::NamedAgain(of) => write!(f, "the list of {of} names it again"),
            Self::InTheMenu => f.write_str("the menu file has it already"),
            Self::NoTile(tile) => write!(f, "the menu has no tile {tile}"),
            Self::NoFile => f.write_str("that file is not there"),
            Self::NotDrawn => {
                f.write_str("this engine does not draw that menu out of its file yet")
            }
            Self::NotPutIn => f.write_str("no menu that this engine draws puts that file in"),
            Self::File(kind, 0) => write!(f, "its file: {kind}"),
            Self::File(kind, line) => write!(f, "its file is damaged: {kind}, line {line}"),
        }
    }
}

impl fmt::Debug for WhyNot {
    /// Without any text of a mod.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Condition(_) => "Condition",
            Self::NotKnown(_) => "NotKnown",
            Self::NoCondition => "NoCondition",
            Self::NamedAgain(_) => "NamedAgain",
            Self::InTheMenu => "InTheMenu",
            Self::NoTile(_) => "NoTile",
            Self::NoFile => "NoFile",
            Self::NotDrawn => "NotDrawn",
            Self::NotPutIn => "NotPutIn",
            Self::File(kind, line) => return write!(f, "File({kind}, line {line})"),
        })
    }
}

/// A piece that a mod names and that is not in the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    /// The piece.
    pub piece: PieceOfMod,
    /// Why it is not there.
    pub why: WhyNot,
}

/// A tile that the pieces of several mods change in the same place.
#[derive(Clone, PartialEq, Eq)]
pub struct Both {
    /// The tile, by its name. One without a name has that of the element.
    pub tile: String,
    /// The trait that they all set.
    pub of_trait: String,
    /// The mods, in the order in which their pieces are in the menu: what the last one says counts.
    pub mods: Vec<Arc<str>>,
}

impl fmt::Debug for Both {
    /// Without any text of a mod.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Both({} mods)", self.mods.len())
    }
}

impl Joining<'_> {
    /// The pieces for this menu that are not in it, once it was read. Those of [`Joined::left_out`] are not among them.
    #[must_use]
    pub fn left_out(&self, menu: &MenuDoc) -> Vec<LeftOut> {
        let joined = self.joined;
        let name = menu.menu().and_then(nvdata_menu::Element::called);
        let name = name.unwrap_or_default().to_lowercase();
        let is_done = |number| self.done.iter().any(|(done, _)| *done == number);
        let left = |number: usize, why| LeftOut {
            piece: joined.pieces[number].clone(),
            why,
        };
        let mut out = Vec::new();
        for (number, piece) in joined.pieces.iter().enumerate() {
            if self.in_the_menu.contains(&number) {
                out.push(left(number, WhyNot::InTheMenu));
            } else if piece.into == Goes::Menu(name.clone()) && !is_done(number) {
                let tile = piece.tile.clone().unwrap_or_default();
                out.push(left(number, WhyNot::NoTile(tile)));
            }
        }
        for added in menu.added() {
            if let Some(why) = &added.why {
                let why = WhyNot::File(why.why.kind(), why.line);
                let left = left(added.number, why);
                if !out.contains(&left) {
                    out.push(left);
                }
            }
        }
        out
    }
}

impl Joined {
    /// The tiles of a menu of which the pieces of several mods set the same trait, in the order of the menu.
    #[must_use]
    pub fn both(&self, menu: &MenuDoc) -> Vec<Both> {
        if self.is_empty() {
            return Vec::new();
        }
        // The piece that each file came with. A file that a piece puts in belongs to that piece.
        let mut of: Vec<Option<usize>> = Vec::with_capacity(menu.files().len());
        let mut added = menu.added().iter().filter(|added| added.why.is_none());
        let added: BTreeMap<_, _> = added
            .by_ref()
            .map(|added| (added.file, added.number))
            .collect();
        for (place, file) in menu.files().iter().enumerate() {
            let own = added.get(&place).copied();
            of.push(own.or_else(|| of[file.from?]));
        }
        let mut all = Vec::new();
        for tile in menu.elements() {
            if !matches!(tile.kind(), Kind::Object(_)) {
                continue;
            }
            let mut mods: BTreeMap<String, Vec<Arc<str>>> = BTreeMap::new();
            for inside in tile
                .children()
                .filter(|inside| inside.kind() == Kind::Trait)
            {
                let Some(number) = of[inside.file()] else {
                    continue;
                };
                let of = &self.pieces[number].of;
                let mods = mods.entry(inside.name().to_lowercase()).or_default();
                mods.retain(|other| other != of);
                mods.push(Arc::clone(of));
            }
            let mods = mods.into_iter().filter(|(_, mods)| mods.len() > 1);
            all.extend(mods.map(|(of_trait, mods)| Both {
                tile: tile.called().unwrap_or(tile.name()).to_owned(),
                of_trait,
                mods,
            }));
        }
        all
    }
}
