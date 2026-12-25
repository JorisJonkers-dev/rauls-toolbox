// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of the screens share.

use std::collections::BTreeMap;

use crate::model::UiModel;
use crate::plain::PlainText;
use crate::renderer::{Shown, UiRenderer};
use crate::texts::ENGLISH;
use crate::theme::Theme;
use crate::tree::{Limits, UiTree};

/// A menu as lines of text, without a focus.
pub fn as_text(menu: &UiModel) -> String {
    let tree = UiTree::check(menu, &Limits::OF_THE_ENGINE).unwrap();
    let mut screen = PlainText::default();
    let shown = Shown {
        tree: &tree,
        of_mod: None,
        focus: None,
        writing: None,
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
    };
    screen.draw(Some(&shown), &Theme::CALM);
    screen.text().to_owned()
}
