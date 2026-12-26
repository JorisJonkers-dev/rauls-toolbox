// SPDX-License-Identifier: GPL-3.0-only

//! What swings in the wind: whether a model moves, how, which of its parts, and where it is fastened.
//!
//! [`what_moves`] answers from the files of the player ([`Facts`]) and from the files with marks that players and mods bring
//! ([`Marks`]). It gives a [`Reason`] with every answer. The design is `docs/design/wind-and-plants.md`. How a thing moves in
//! the picture is not decided here, and nothing of it is in a hash, in a save or on the way to another player.
//!
//! No page says which models of the games swing. So the whole rule is a `[hypothesis]`, and so is each of its numbers, but for
//! what a file says of itself: the material of a solid, the number for the wind, the joints and the controllers are
//! `[documented]` (`specs/nif/solid-shapes.md`, C3, C12, C39 and C40). The rule was set right by the counts
//! of `wind-model-counts` over every model of the two games.

mod facts;
mod fastened;
mod marks;
mod rule;
mod words;

use std::fmt;

use nvsim_core::{FormKind, FormKinds};

pub use facts::{Facts, can_be_pushed};
pub use fastened::Fastened;
pub use marks::{Mark, MarkFile, MarkProblem, Marks, VERSION, Won};
pub use rule::what_moves;

/// Adds the forms of this kind: there are none, because the rule reads models and no records. The build calls it.
pub const fn register(_: &mut FormKinds) {}

/// How something moves in the wind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Moves {
    /// Each blade bends from its root.
    Grass,
    /// The whole bends a little from its foot, and the leaves flutter.
    Bush,
    /// The trunk sways, the branches follow, and the leaves flutter.
    Tree,
    /// A wave runs from the fastened edge to the free one.
    Cloth,
    /// It swings about the point from which it hangs.
    Hanging,
    /// It sways in its middle, between two fixed ends.
    Line,
    /// Its file moves it, so the wind does not.
    OwnMovement,
    /// The wind does not move it.
    Nothing,
}

impl Moves {
    /// Every kind.
    pub const ALL: [Self; 8] = [
        Self::Grass,
        Self::Bush,
        Self::Tree,
        Self::Cloth,
        Self::Hanging,
        Self::Line,
        Self::OwnMovement,
        Self::Nothing,
    ];

    /// The word for it, as in a file with marks.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Grass => "grass",
            Self::Bush => "bush",
            Self::Tree => "tree",
            Self::Cloth => "cloth",
            Self::Hanging => "hanging",
            Self::Line => "line",
            Self::OwnMovement => "own movement",
            Self::Nothing => "still",
        }
    }
}

/// What kind of record names a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Record {
    /// A grass record.
    Grass,
    /// A tree record.
    Tree,
    /// Any other, or none.
    #[default]
    Other,
}

impl From<FormKind> for Record {
    fn from(kind: FormKind) -> Self {
        match kind {
            _ if kind == FormKind::new(*b"GRAS") => Self::Grass,
            _ if kind == FormKind::new(*b"TREE") => Self::Tree,
            _ => Self::Other,
        }
    }
}

/// Whether and how a model moves in the wind.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// How.
    pub moves: Moves,
    /// Where it is held. Nothing when the wind does not move it.
    pub fastened: Option<Fastened>,
    /// From 0 for silk to 1 for a board.
    pub stiff: f32,
    /// Which parts move, by their numbers in [`Figure::parts`](nvdata_nif::figure::Figure::parts). None when the wind does not
    /// move the model.
    pub parts: Vec<usize>,
    /// Why.
    pub reason: Reason,
}

/// Why a model moves or does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// A file with marks says so.
    Mark {
        /// The name of the file.
        from: String,
        /// The line of the mark.
        line: usize,
    },
    /// A file with marks names parts of it, and the model has none of them.
    LostParts {
        /// The name of the file.
        from: String,
        /// The line of the mark.
        line: usize,
    },
    /// Its file moves it.
    OwnMovement,
    /// A grass record names it.
    GrassRecord,
    /// A tree record names it.
    TreeRecord,
    /// A solid part of it is of cloth.
    Cloth,
    /// It hangs from a joint, and its body says that the wind moves it.
    Wind,
    /// It hangs from a joint.
    Joint,
    /// Its solid is in the layer of the trees, and it stands as a tree does.
    TreeLayer,
    /// Its surface is cut out of a texture, its solid is of wood, and this word for a plant is in a name.
    Trunk(&'static str),
    /// Its surface is that of leaves or of tall grass.
    Leaves,
    /// Its surface is cut out of a texture, nothing hard is in it, and this word for a plant is in a name.
    Cards(&'static str),
    /// This word of our own list is in the name of the model or of its parts.
    Word(&'static str),
    /// It is of cloth, but thick.
    ThickCloth,
    /// It is of cloth, but lies flat and is seen from above only.
    FlatCloth,
    /// It is of cloth, but lies loose.
    LooseCloth,
    /// It has joints, but nothing that stays where it is holds one.
    LooseJoint,
    /// What its joint holds turns about an upright line.
    Upright,
    /// What its joint holds stands on it, or slides.
    NotHanging,
    /// Its surface is cut out of a texture, but something hard is in it.
    HardCards,
    /// Its surface is cut out of a texture, but it lies loose.
    LooseCards,
    /// Its surface is cut out of a texture, but is one flat card.
    OneCard,
    /// Its surface is cut out of a texture, but it is low for its length, as a branch on the ground.
    LyingCards,
    /// Its surface is cut out of a texture, but no name says that it is a plant.
    OnlyCards,
    /// Nothing in the file says so.
    NoSign,
}

impl Reason {
    /// The reason in words of this program. Nothing of a file is in it.
    #[must_use]
    pub const fn words(&self) -> &'static str {
        match self {
            Self::Mark { .. } => "a file with marks says so",
            Self::LostParts { .. } => "a file with marks names parts that it does not have",
            Self::OwnMovement => "its file has a movement of its own",
            Self::GrassRecord => "a grass record names it",
            Self::TreeRecord => "a tree record names it",
            Self::Cloth => "a solid part of it is of cloth",
            Self::Wind => "it hangs from a joint, and its file says that the wind moves it",
            Self::Joint => "it hangs from a joint",
            Self::TreeLayer => "it stands, and its solid is in the layer of the trees",
            Self::Trunk(_) => {
                "it is made of cut-out cards around wood, and a name is that of a plant"
            }
            Self::Leaves => "its surface is that of leaves or of tall grass",
            Self::Cards(_) => "it is made of cut-out cards, and a name is that of a plant",
            Self::Word(_) => "a word in a name says so",
            Self::ThickCloth => "it is of cloth, but thick, as a chair is",
            Self::FlatCloth => "it is of cloth, but lies flat, as a carpet does",
            Self::LooseCloth => "it is of cloth, but lies loose and can be pushed",
            Self::LooseJoint => "it has joints, but nothing that stays holds them",
            Self::Upright => "its hinge is upright, as that of a door",
            Self::NotHanging => "it has a joint, but does not hang from it",
            Self::HardCards => "it is made of cut-out cards, but something hard is in it",
            Self::LooseCards => "it is made of cut-out cards, but lies loose and can be pushed",
            Self::OneCard => "it is one flat cut-out card",
            Self::LyingCards => "it is made of cut-out cards, but is low, as what lies",
            Self::OnlyCards => "it is made of cut-out cards, but no name is that of a plant",
            Self::NoSign => "nothing in its file says that it moves",
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.words())?;
        match self {
            Self::Word(word) | Self::Trunk(word) | Self::Cards(word) => write!(f, ": {word}"),
            Self::Mark { from, line } | Self::LostParts { from, line } => {
                write!(f, ": {from}, line {line}")
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
