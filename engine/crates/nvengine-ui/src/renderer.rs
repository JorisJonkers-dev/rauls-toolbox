// SPDX-License-Identifier: GPL-3.0-only

//! What shows the menus.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::arrange::Arrangement;
use crate::keys::Keys;
use crate::model::NodeId;
use crate::places::{Places, Scroll};
use crate::texts::Texts;
use crate::theme::Theme;
use crate::tree::UiTree;

/// What is on the screen.
#[derive(Debug, Clone, Copy)]
pub struct Shown<'a> {
    /// The menu on top.
    pub tree: &'a UiTree,
    /// Where its parts stand. Nothing when they stand below each other in the middle of the screen.
    pub arrangement: Option<&'a Arrangement>,
    /// The menus that are seen around this one, the lowest one first. Nobody can use them.
    pub below: &'a [Below],
    /// The mod whose menu it is, or nothing for a menu of the engine. It has to be seen, so that no mod
    /// passes its menu off as another one.
    pub of_mod: Option<&'a str>,
    /// The part that has the focus.
    pub focus: Option<usize>,
    /// What the player has written so far into the field with the focus, which does not count yet.
    pub writing: Option<&'a str>,
    /// How far each list is scrolled. One that is not here is at its start.
    pub scroll: &'a BTreeMap<NodeId, Scroll>,
    /// The engine's own texts.
    pub texts: &'static Texts,
    /// The keys that do the steps in a menu.
    pub keys: &'a Keys,
}

/// A menu that is seen around the one on top, as it was when that one was drawn.
#[derive(Debug, Clone)]
pub struct Below {
    /// Its parts.
    pub tree: Arc<UiTree>,
    /// Where they stand.
    pub arrangement: Arrangement,
    /// As that of [`Shown`].
    pub of_mod: Option<String>,
    /// How far each of its lists is scrolled.
    pub scroll: BTreeMap<NodeId, Scroll>,
    /// Whether all of it is seen, or only what is drawn below its parts.
    pub has_parts: bool,
}

/// Something that shows menus, such as a graphics library or plain text.
///
/// It exists so that the tree and what moves the focus know none of them.
pub trait UiRenderer {
    /// How wide and how high the screen is, in the unit of the sizes of the theme. Nothing when it draws no
    /// [`Arrangement`], or when it does not know yet.
    fn screen(&self) -> Option<[f32; 2]> {
        None
    }

    /// Shows this in place of what was shown before, or nothing. It is called only when something is
    /// other than before.
    fn draw(&mut self, shown: Option<&Shown<'_>>, theme: &Theme);

    /// Where the parts are of what was drawn last. Nothing as long as that is not known, and nothing when
    /// it was told already.
    fn places(&mut self) -> Option<Places>;
}
