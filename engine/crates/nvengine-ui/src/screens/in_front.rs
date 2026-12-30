// SPDX-License-Identifier: GPL-3.0-only

//! What the player can use: one line with what he does to the thing in front of him, and its name.
//!
//! It is no menu. Nothing in it can have the focus, and the player plays on, so it is not for the
//! [`UiHost`](crate::UiHost): whatever draws it shows it beside the world, as long as no menu is open and the
//! world does not rest.
//!
//! The original names the thing under the crosshair, in red when it belongs to somebody else: `[documented]`, pages 5
//! and 20 of its manual (`docs/research/engine-map-interface-and-mods-2026-12-24.md`, `ui_menus.hud`). That the action
//! comes first and both are in one line is a `[hypothesis]`.

use nvdata_resolve::FormId;

use crate::arrange::{Arrangement, Asked, Letters, Paint, Placed, Side, Tint};
use crate::model::{MenuId, UiModel};
use crate::parts::{Kind, Look, text};
use crate::picture::{Is, Picture};
use crate::places::Rect;
use crate::stand_in::{self, Shares, StandIns};
use crate::texts::{Texts, filled, short};

/// Where it stands and how it looks. That it is below the middle of the screen is a `[hypothesis]`.
const PICTURE: &Picture = &[
    (
        "line",
        &[("across", Is::Word("middle")), ("down", Is::Word("end"))],
    ),
    (
        "owned",
        &[
            ("across", Is::Word("middle")),
            ("down", Is::Word("end")),
            ("look", Is::Word("warning")),
        ],
    ),
];

/// The name of the line.
#[must_use]
pub fn id() -> MenuId {
    "in front".into()
}

/// Where it stands in the look of a game.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
}

/// Letters at the lower end in the middle, as in the plain look. It has no box, and the world around it is as light as before.
fn stand_in(menu: &Asked<'_>) -> Arrangement {
    let shares = Shares::of(menu);
    let mut all = shares.arrangement();
    let height = 3.0 * stand_in::line(menu, stand_in::ENTRY);
    let rect = Rect {
        left: shares.side(),
        top: shares.high - shares.end() - height,
        width: shares.wide - 2.0 * shares.side(),
        height,
    };
    let line = &menu.tree.parts()[0];
    let is_owned = matches!(
        line.kind,
        Kind::Text {
            look: Look::Warning,
            ..
        }
    );
    let tint = if is_owned {
        Tint::Own(menu.theme.warning)
    } else {
        Tint::Main
    };
    let letters = Letters {
        paint: Paint::new(tint, 100),
        ..stand_in::letters(stand_in::ENTRY, 100, Side::Middle)
    };
    let placed = Placed::at(rect).with(letters).snug(Side::End);
    all.placed.insert(line.id.clone(), placed);
    all
}

/// How much of the reach a thing has to be within before the line comes. It goes only at the end of the reach.
/// So it does not flicker for a player who stands at the border, and what it says can always be done.
const COMES_WITHIN: f32 = 0.9;

/// What a player does to a thing when he uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Using {
    /// Talks to somebody.
    Talk,
    /// Takes something that lies there.
    Take,
    /// Opens something: a door or a box.
    Open,
    /// Anything else.
    Use,
}

/// The thing at which the player looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InFront<'a> {
    /// Which one it is.
    pub thing: FormId,
    /// Its name. It can be empty.
    pub name: &'a str,
    /// What using it does.
    pub using: Using,
    /// Whether it belongs to somebody else, so that using it is a crime.
    pub is_owned: bool,
    /// How far away it is.
    pub distance: f32,
    /// How far away it can be used, in the same unit.
    pub reach: f32,
}

/// What using the thing in front of the player does and its name, or nothing when nothing there can be used. The name can be
/// empty. `before` is the thing that this was about in the frame before.
#[must_use]
pub fn using(
    texts: &Texts,
    in_front: Option<&InFront<'_>>,
    before: Option<FormId>,
) -> Option<(&'static str, String)> {
    let thing = in_front?;
    let within = if before == Some(thing.thing) {
        thing.reach
    } else {
        thing.reach * COMES_WITHIN
    };
    // A distance that is no number is not within anything.
    let can_be_used = thing.distance <= within;
    if !can_be_used {
        return None;
    }
    let does = match thing.using {
        Using::Talk => texts.use_talk,
        Using::Take => texts.use_take,
        Using::Open => texts.use_open,
        Using::Use => texts.use_it,
    };
    Some((does, short(thing.name)))
}

/// The line about the thing in front of the player, or nothing when nothing there can be used. `before` is the
/// thing that the line was about in the frame before.
#[must_use]
pub fn menu(
    texts: &Texts,
    in_front: Option<&InFront<'_>>,
    before: Option<FormId>,
) -> Option<UiModel> {
    let thing = in_front?;
    let (does, name) = using(texts, in_front, before)?;
    let line = if name.is_empty() {
        does.to_owned()
    } else {
        filled(texts.use_it_on, &[("does", does), ("name", &name)])
    };
    let part = if thing.is_owned { "owned" } else { "line" };
    let line = text(part, Look::Plain, &line);
    Some(UiModel::new(id(), line).drawn_by(PICTURE))
}

#[cfg(test)]
#[path = "in_front/tests.rs"]
mod tests;
