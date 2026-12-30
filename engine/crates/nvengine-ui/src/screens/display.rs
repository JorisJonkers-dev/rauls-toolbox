// SPDX-License-Identifier: GPL-3.0-only

//! What is on the screen while the player plays: health and action points, the compass, the crosshair, what he can use, and
//! short messages.
//!
//! It is a menu like the others, made of the same parts, so the menu file of the game or of a mod shows it as any other
//! ([`tiles`](crate::tiles)), and [`stand_ins`] says where it stands without a file. But nothing in it can have the focus and
//! the player plays on, so it is not for the [`UiHost`](crate::UiHost): whatever draws it shows it as long as no menu is open.
//!
//! It holds only what somebody knows. What the simulation cannot say yet, such as the ammunition, is not on the screen, and the
//! binding of the file names it (`src/bindings/display/`).
//!
//! The direction in which the player looks changes in nearly every frame and is in no part: the arrangement has the compass as a
//! [`Band`](crate::Band), and what draws moves it.

#[path = "display/ours.rs"]
mod ours;

use crate::model::{Branch, MenuId, UiModel};
use crate::parts::{Look, bar, column, text};
use crate::stand_in::StandIns;
use crate::texts::{Texts, short};

/// The name of the display.
#[must_use]
pub fn id() -> MenuId {
    "display".into()
}

/// Where it stands when no file says it.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), ours::stand_in);
}

/// What there is to show now. What nobody knows is not there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Display {
    /// How much health the player has, and how much he can have.
    pub health: Option<[i64; 2]>,
    /// The same for action points.
    pub action_points: Option<[i64; 2]>,
    /// Whether somebody knows in which direction he looks.
    pub has_compass: bool,
    /// Whether there is a crosshair.
    pub has_crosshair: bool,
    /// What he can use now.
    pub line: Option<Line>,
    /// What happened just now, the oldest first.
    pub messages: Vec<String>,
}

/// What the player can do with the thing in front of him.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line {
    /// The name of the key. It can be empty.
    pub key: String,
    /// What the key does.
    pub does: String,
    /// The name of the thing. It can be empty.
    pub name: String,
    /// Whether it belongs to somebody else, so that using it is a crime.
    pub is_owned: bool,
}

/// The most messages at once. The newest stay.
const MESSAGES: usize = 3;
/// What stands for the crosshair in a text.
const CROSSHAIR: &str = "+";

/// The display.
#[must_use]
pub fn menu(texts: &Texts, display: &Display) -> UiModel {
    let amount = |id: &str, name: &str, amount: Option<[i64; 2]>| {
        amount.map(|[now, most]| bar(id, name, now, most))
    };
    let line = display.line.as_ref();
    let look = if line.is_some_and(|line| line.is_owned) {
        Look::Warning
    } else {
        Look::Plain
    };
    let crosshair = display.has_crosshair.then(|| {
        let crosshair = text("crosshair", look, CROSSHAIR);
        if line.is_some() {
            crosshair
        } else {
            crosshair.off()
        }
    });
    let of_the_line = line.into_iter().flat_map(|line| {
        // The original has the key so, and a sign after it `[documented]`: the picture on page 6 of its manual.
        let key = Some(&line.key).filter(|key| !key.is_empty());
        let key = key.map(|key| text("key", look, &format!("{key})")));
        let name = short(&line.name);
        let name = (!name.is_empty()).then(|| text("name", look, &name));
        [key, Some(text("use", look, &line.does)), name]
    });
    let first = display.messages.len().saturating_sub(MESSAGES);
    let messages = display.messages[first..].iter();
    let in_one_line = |text: &String| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let messages: Vec<_> = messages.map(in_one_line).collect();
    let messages = (!messages.is_empty()).then(|| messages.join("\n"));
    let all: Vec<Branch> = [
        amount("health", texts.health_short, display.health),
        amount(
            "action-points",
            texts.action_points_short,
            display.action_points,
        ),
        (display.has_compass).then(|| text("compass", Look::Plain, texts.compass)),
        crosshair,
    ]
    .into_iter()
    .chain(of_the_line)
    .chain([messages.map(|messages| text("messages", Look::Plain, &messages))])
    .flatten()
    .collect();
    UiModel::new(id(), column("display", all))
}

#[cfg(test)]
#[path = "display/tests.rs"]
mod tests;
