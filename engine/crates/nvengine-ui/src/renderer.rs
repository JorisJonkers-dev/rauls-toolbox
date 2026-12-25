// SPDX-License-Identifier: GPL-3.0-only

//! What shows the menus.

use std::collections::BTreeMap;

use crate::model::NodeId;
use crate::places::{Places, Scroll};
use crate::texts::Texts;
use crate::theme::Theme;
use crate::tree::UiTree;

/// What is on the screen.
#[derive(Debug, Clone, Copy)]
pub struct Shown<'a> {
    /// The menu on top. Those below it are not seen.
    pub tree: &'a UiTree,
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
}

/// Something that shows menus, such as a graphics library or plain text.
///
/// It exists so that the tree and what moves the focus know none of them.
pub trait UiRenderer {
    /// Shows this in place of what was shown before, or nothing. It is called only when something is
    /// other than before.
    fn draw(&mut self, shown: Option<&Shown<'_>>, theme: &Theme);

    /// Where the parts are of what was drawn last. Nothing as long as that is not known, and nothing when
    /// it was told already.
    fn places(&mut self) -> Option<Places>;
}
