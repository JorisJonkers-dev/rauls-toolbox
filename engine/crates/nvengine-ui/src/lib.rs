// SPDX-License-Identifier: GPL-3.0-only

//! Every menu as one tree of parts.
//!
//! Everything on the screen that is not the world goes this way: the menus of the engine, those of
//! mods and later the menu files of mods. An owner describes a menu as a [`UiModel`], a list of parts
//! with a name each, and asks for it with a [`UiRequest`]. [`UiTree::check`] refuses what is none, with
//! the reason. The [`UiHost`] knows what is open and what has the focus, moves it, and gives back what
//! the player did as [`UiAnswer`]s. A [`UiRenderer`] shows it.
//!
//! So how large it is, the way of a controller and what a screen reader says are the same for all of
//! them, and no owner of a menu does anything for it.
//!
//! The [`screens`] of the engine say what its menus are. Each is a pure function: what the simulation says
//! and what the player chose go in, and the parts come out.
//!
//! Where the parts stand says a [`Faces`]: the [`StandIns`] of this engine, or [`tiles::FileMenus`], which goes by the menu
//! files of the player and by the [`bindings`].
//!
//! This crate knows no engine and no device, and it reads and writes nothing. [`PlainText`] shows a
//! menu as text.

#![forbid(unsafe_code)]

mod arrange;
pub mod bindings;
pub mod contrast;
mod host;
mod keyboard;
mod keys;
pub mod looks;
mod model;
mod moment;
mod outfit;
pub mod parts;
mod picture;
mod places;
mod plain;
mod question;
mod renderer;
mod stand_in;
#[cfg(test)]
mod testing;
mod texts;
mod theme;
pub mod tiles;
mod tree;
mod value;

pub use arrange::{
    AboutBox, Around, Arrangement, Asked, Band, Cut, Decor, Drawn, Dress, Faces, Font, Hint,
    Letters, Paint, Picture, Placed, Side, Source, Tint, Within,
};
pub use host::{Device, Did, UiAnswer, UiHost};
pub use keys::Keys;
pub use looks::{DisplayColour, GameLook};
pub use model::{
    Branch, MenuId, Node, NodeId, NodeKind, Owner, PlayerId, UiAction, UiChange, UiModel, UiPatch,
    UiRequest,
};
pub use moment::{Moon, When};
pub use nvplay_contract::game::Game;
pub use outfit::{Numbers, Outfit, Worn};
pub use parts::{Kind, Look};
pub use places::{Direction, Places, Rect, Scroll};
pub use plain::{PlainText, spoken};
pub use renderer::{Below, Shown, UiRenderer};
pub use stand_in::StandIns;
pub use texts::{ENGLISH, Texts, filled};
pub use theme::{Colour, Palette, TONE_AT, Theme, Tones};
pub use tree::{Limits, Part, UiProblem, UiTree};
pub use value::{Value, Values};

/// The screens of the engine: one module per file of `src/screens/`, which the build finds.
///
/// Each has a function that makes the menu, and one that reads from a [`UiAnswer`] what the player
/// wants. Whoever owns the menu calls the first one in every frame, gives the [`UiHost`] what is other than
/// before, and does what the second one says. A screen holds no state of the game, and it does nothing itself.
pub mod screens {
    use std::time::Duration;

    /// How long something is on the screen before a press on it counts. A player who presses in the moment
    /// in which it changes means what was there before. The original waits this long before an answer in a
    /// conversation can be chosen: `[documented]`, claim C3 of `specs/tweaks/settings-dialogue-quests.md`.
    pub const MOMENT: Duration = Duration::from_millis(500);

    include!(concat!(env!("OUT_DIR"), "/screens.rs"));
}
