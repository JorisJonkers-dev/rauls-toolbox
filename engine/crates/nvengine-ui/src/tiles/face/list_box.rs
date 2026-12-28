// SPDX-License-Identifier: GPL-3.0-only

//! The list that the menus of both games share: what the program of the game gives it, given by this engine.
//!
//! The file of the list has a frame around the row with the focus, a scroll bar, and a template for rows. It leaves some
//! traits to the program: how many rows there are, where each stands, and which one the frame is around. Their names and how
//! the others are worked out from them is `[observed]` in the files of both games, claim C49 of `specs/menus/menu-files.md`;
//! that the program fills them so is a `[hypothesis]`.

use std::collections::HashMap;

use nvsim_menu::{TileId, TileTree, Value, What};

use super::{Made, find};
use crate::bindings::ListBox;

/// The scroll bar in the list.
const BAR: &str = "lb_scrollbar";
/// The height of a row where nothing says one.
const ROW: f32 = 46.0;
/// So much of a row can be missing, and it is still seen as a whole.
const SLACK: f32 = 1.0;

/// How far a list is scrolled, and what the player does in it.
#[derive(Debug, Clone, Copy)]
pub struct Now {
    /// How far it is scrolled down.
    pub down: f32,
    /// The row with the focus.
    pub lit: Option<usize>,
    /// Whether the focus is in another list.
    pub is_aside: bool,
}

/// The letters of a row that says no height of its own: its texts, and the room that it asks for around them.
fn high_of_its_letters(tree: &mut TileTree, row: TileId) -> f32 {
    let texts = tree.children(row).filter_map(|tile| {
        let seen = tree.seen(tile)?;
        matches!(seen.what, What::Words(_)).then_some(seen.rect.height)
    });
    let letters = texts.fold(0.0, f32::max);
    let around = tree.value(row, "_VerticalSpacing");
    let around = around.map_or(0.0, |around| around.number());
    if letters > 0.0 { letters + around } else { ROW }
}

/// Tells a list and its rows what the program would. The tree has to be settled before, and again after it. `say` keeps of each
/// list whether its file says how high it is: several pages can have their rows in one list, each with another number.
pub fn follow(
    tree: &mut TileTree,
    say: &mut HashMap<TileId, bool>,
    made: &mut Made,
    how: ListBox,
    now: Now,
) {
    let list = made.into;
    let says = *say.entry(list).or_insert_with(|| {
        let high = tree.value(list, "height");
        high.is_some_and(|high| high.number() > 0.0)
    });
    if made.says_its_height.len() != made.rows.len() {
        let rows = made.rows.iter();
        made.says_its_height = rows
            .map(|row| {
                tree.value(*row, "height")
                    .is_some_and(|high| high.number() > 0.0)
            })
            .collect();
    }
    let mut places = Vec::with_capacity(made.rows.len());
    let mut end = 0.0;
    for (number, (&row, says)) in made.rows.iter().zip(&made.says_its_height).enumerate() {
        let high = if *says {
            tree.value(row, "height").map_or(ROW, |high| high.number())
        } else {
            let high = high_of_its_letters(tree, row);
            tree.set(row, "height", high.into());
            high
        };
        tree.set(row, "_y", end.into());
        tree.set(row, "listindex", count(number));
        places.push((end, high));
        end += high;
    }
    let rows = made.rows.len();
    let seen = tree.value(list, "_number_of_visible_items");
    let seen = seen.map_or(0.0, |seen| seen.number());
    #[expect(clippy::cast_precision_loss, reason = "no list has so many rows")]
    let row = if rows == 0 { ROW } else { end / rows as f32 };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a file says a small number"
    )]
    let seen = match how {
        ListBox::Some if seen >= 1.0 => (seen as usize).min(rows),
        _ => rows,
    };
    if how == ListBox::All {
        tree.set(list, "_number_of_visible_items", count(rows));
    }
    // A file can work the height of the list out from these, so they come before it is read.
    for (name, value) in [
        ("_alpha", 255.0),
        ("_enabled", if now.is_aside { 0.0 } else { 1.0 }),
        ("_scroll_delta", row),
    ] {
        tree.set(list, name, value.into());
    }
    // A list without a height is as high as the rows that are seen.
    if !says && (rows > 0 || how == ListBox::Some) {
        let lowest = seen.checked_sub(1).and_then(|number| places.get(number));
        let high = lowest.map_or(0.0, |(top, high)| top + high);
        tree.set(list, "height", high.into());
    }
    // Only whole rows are seen: the list goes on from one row to the next, and what is left at its lower end stays empty.
    let window = tree.value(list, "height");
    let window = window.map_or(0.0, |high| high.number());
    let mut tops = places.iter().map(|(top, _)| *top);
    let down = tops.find(|top| *top + SLACK >= now.down);
    let down = down.unwrap_or(now.down);
    let whole = places.iter().map(|(top, high)| top + high - down);
    let whole = whole.filter(|end| *end <= window + SLACK);
    let whole = Some(whole.fold(0.0, f32::max)).filter(|whole| *whole > 0.0);
    // From here on the last row is seen. A list that stands further down, because it had less room before, says how much is seen
    // here, and so it comes back.
    let mut tops = places.iter().map(|(top, _)| *top);
    let at_end = tops.find(|top| end - *top <= window + SLACK);
    let is_beyond = at_end.filter(|at_end| down > *at_end);
    made.whole = is_beyond.map_or(whole, |at_end| Some(end - at_end));
    let frame = now.lit.and_then(|number| places.get(number));
    let (top, high) = frame.map_or((-1.0, 0.0), |(top, high)| (top - down, *high));
    tree.set(list, "_highlight_y", top.into());
    tree.set(list, "_selected_height", high.into());
    // Without a number in the file it is as many as have room. When there are more, the file shows its arrows.
    let have_room = places
        .iter()
        .filter(|(top, high)| top + high <= window + SLACK);
    let seen = seen.min(have_room.count());
    if let Some(bar) = find::tile(tree, list, BAR) {
        tree.set(bar, "_number_of_items", count(rows));
        tree.set(bar, "_number_of_visible_items", count(seen));
        tree.set(bar, "_current_value", (down / row).into());
        // Its mark then stands where this value says, and not where the mouse left it.
        tree.set(bar, "_SetInCode", 1.0.into());
    }
}

fn count(number: usize) -> Value {
    #[expect(clippy::cast_precision_loss, reason = "no list has so many rows")]
    let number = number as f32;
    number.into()
}
