// SPDX-License-Identifier: GPL-3.0-only

//! What the questions of the engine share: a title, what there is to know, and the answers below each other.

use std::time::Duration;

use crate::model::{Branch, MenuId, UiAction, UiModel};
use crate::parts::{Look, button, list, text};
use crate::picture::{Is, Picture};
use crate::screens::MOMENT;

/// How it looks. The words at the top have no box, and the title is that of a menu.
const PICTURE: &Picture = &[
    ("title", &[("look", Is::Word("title"))]),
    ("lost", &[("look", Is::Word("plain"))]),
    ("world", &[("look", Is::Word("quiet"))]),
    ("ends", &[("look", Is::Word("warning"))]),
];

/// The question. The first answer has the focus: `[hypothesis]`, claim C38 of `specs/menus/start-pause-settings.md`. The
/// answers count only after it was open for a [`MOMENT`], so whoever presses twice does not answer it. A step back counts
/// at once and is `back`.
///
/// All of it is in a list, so on a small screen with large letters nothing is out of reach.
pub fn menu<'a>(
    id: MenuId,
    title: &str,
    known: impl IntoIterator<Item = Branch>,
    answers: impl IntoIterator<Item = (&'a str, &'a str, UiAction)>,
    back: UiAction,
    open_for: Duration,
) -> UiModel {
    let answers = answers.into_iter().map(|(id, on_it, action)| {
        if open_for < MOMENT {
            Branch::new(id, "button", on_it)
        } else {
            button(id, on_it, action)
        }
    });
    let title = [text("title", Look::Plain, title)];
    let all = title.into_iter().chain(known).chain(answers);
    UiModel::new(id, list("all", all).does(back)).drawn_by(PICTURE)
}
