// SPDX-License-Identifier: GPL-3.0-only

//! Menus of a chosen size, for the limits and for measuring.

use super::Part;

/// A display with `tiles` parts, in groups of ten. Each group is a frame that holds a value of its own, `_value`, and
/// the other nine stand beside each other and follow it: bars that are as wide as the value says, and texts.
///
/// Group number `n` is called `group n`.
#[must_use]
pub fn display(tiles: usize) -> Part {
    let mut menu = menu();
    let mut left = tiles.saturating_sub(1);
    let mut number = 0;
    while left > 0 {
        let parts = left.min(10);
        menu = menu.put(group(number, parts - 1));
        left -= parts;
        number += 1;
    }
    menu
}

/// The menu with the most elements that a menu of `elements` elements can have, made of the groups of [`display`].
#[must_use]
pub fn largest(elements: usize) -> Part {
    let mut menu = menu();
    let mut left = elements.saturating_sub(menu.elements());
    let mut number = 0;
    while left > 0 {
        let group = group(number, 9);
        let size = group.elements();
        if size > left {
            break;
        }
        menu = menu.put(group);
        left -= size;
        number += 1;
    }
    for number in 0..left {
        menu = menu.with(&format!("_left{number}"), 1);
    }
    menu
}

/// A menu with a list, `rows`, and a template, `row`, whose copies stand below each other, are lit under the pointer
/// and have a text, `name`.
#[must_use]
pub fn list_of() -> Part {
    menu()
        .put(
            Part::called("rect", "rows")
                .with("locus", "&true;")
                .with("x", 40)
                .with("y", 100),
        )
        .put(
            Part::called("template", "row").put(
                Part::called("hotrect", "one row")
                    .with("locus", "&true;")
                    .with("target", "&true;")
                    .with("width", 300)
                    .with("height", 30)
                    .works(
                        "y",
                        [
                            Part::from("copy", "sibling()", "y"),
                            Part::from("add", "sibling()", "height"),
                        ],
                    )
                    .put(
                        Part::called("text", "name")
                            .with("x", 10)
                            .with("string", "made up")
                            .works(
                                "alpha",
                                [
                                    Part::from("copy", "parent()", "mouseover"),
                                    Part::step("mul", 100),
                                    Part::step("add", 155),
                                ],
                            ),
                    ),
            ),
        )
}

fn menu() -> Part {
    Part::called("menu", "MadeUp")
        .with("class", 1)
        .with("locus", "&true;")
        .works("width", [Part::from("copy", "screen()", "width")])
        .works("height", [Part::from("copy", "screen()", "height")])
}

fn group(number: usize, parts: usize) -> Part {
    let place = i32::try_from(number).unwrap_or(i32::MAX);
    let mut group = Part::called("rect", &format!("group {number}"))
        .with("locus", "&true;")
        .with("x", (place % 40) * 30)
        .with("y", (place / 40) * 30)
        .with("_value", 50);
    for part in 0..parts {
        let kind = if part % 3 == 2 { "text" } else { "image" };
        let named = Part::called(kind, &format!("part {part}"));
        // The first one has a place of its own: nothing stands before it.
        let named = if part == 0 {
            named.with("x", 0)
        } else {
            named.works(
                "x",
                [
                    Part::from("copy", "sibling()", "x"),
                    Part::from("add", "sibling()", "width"),
                ],
            )
        };
        group = group.put(named.works(
            "width",
            [
                Part::from("copy", "parent()", "_value"),
                Part::step("mul", 0.5),
                Part::step("max", 1),
            ],
        ));
    }
    group
}

#[cfg(test)]
mod tests {
    use super::{display, largest};
    use crate::menu::{Inside, Part};

    fn tiles(part: &Part) -> usize {
        1 + part
            .inside
            .iter()
            .map(|inside| match inside {
                Inside::Part(part) if ["rect", "image", "text"].contains(&&*part.name) => {
                    tiles(part)
                }
                _ => 0,
            })
            .sum::<usize>()
    }

    #[test]
    fn a_menu_has_exactly_the_size_that_was_asked_for() {
        for size in [1, 2, 11, 1000] {
            assert_eq!(tiles(&display(size)), size);
        }
        for size in [100, 101, 20_000] {
            assert_eq!(largest(size).elements(), size);
        }
    }
}
