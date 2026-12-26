// SPDX-License-Identifier: GPL-3.0-only

//! Random menus that use everything the format has, wrong references and circles included.

use super::{Inside, Part};
use crate::rng::Rng;

/// The names of the parts of a made-up menu. They are few, so that several parts have one name.
pub const MADE_UP_NAMES: [&str; 8] = [
    "frame",
    "row",
    "label",
    "mark",
    "side",
    "Top",
    "inner box",
    "last",
];

const OBJECTS: [&str; 6] = ["rect", "image", "text", "hotrect", "nif", "template"];
const TRAITS: [&str; 24] = [
    "x",
    "y",
    "width",
    "height",
    "depth",
    "visible",
    "locus",
    "alpha",
    "systemcolor",
    "string",
    "filename",
    "zoom",
    "target",
    "id",
    "clips",
    "clipwindow",
    "wrapwidth",
    "red",
    "user0",
    "user1",
    "_step",
    "_value",
    "_shown",
    "_Other",
];
const OPERATORS: [&str; 20] = [
    "copy",
    "add",
    "sub",
    "mul",
    "div",
    "mod",
    "rand",
    "min",
    "max",
    "lt",
    "lte",
    "gt",
    "gte",
    "eq",
    "neq",
    "and",
    "or",
    "not",
    "onlyif",
    "onlyifnot",
];

/// A menu of about `elements` elements, at least one. The same seed gives the same menu.
#[must_use]
pub fn made_up(seed: u64, elements: usize) -> Part {
    let mut maker = Maker {
        rng: Rng::new(seed),
        left: elements.max(1) - 1,
    };
    let mut menu = Part::called("menu", "MadeUp").with("class", 1);
    while maker.left > 0 {
        let part = if maker.rng.below(3) == 0 {
            maker.of_trait()
        } else {
            maker.object(1)
        };
        menu = menu.put(part);
    }
    menu
}

struct Maker {
    rng: Rng,
    left: usize,
}

impl Maker {
    fn one_of(&mut self, list: &[&'static str]) -> &'static str {
        list[self.rng.below(u32::try_from(list.len()).unwrap_or(1)) as usize]
    }

    fn take(&mut self) {
        self.left = self.left.saturating_sub(1);
    }

    fn object(&mut self, depth: u32) -> Part {
        self.take();
        let kind = self.one_of(&OBJECTS);
        let mut part = Part::new(kind);
        if self.rng.below(5) > 0 {
            part = part.attribute("name", self.one_of(&MADE_UP_NAMES));
        }
        let inside = self.rng.below(9);
        for _ in 0..inside {
            if self.left == 0 {
                break;
            }
            part = part.put(if depth < 7 && self.rng.below(4) == 0 {
                self.object(depth + 1)
            } else {
                self.of_trait()
            });
        }
        part
    }

    fn of_trait(&mut self) -> Part {
        self.take();
        let part = Part::new(self.one_of(&TRAITS));
        match self.rng.below(3) {
            0 => part.holds(self.value()),
            _ => self.steps(part, 1),
        }
    }

    fn steps(&mut self, mut part: Part, depth: u32) -> Part {
        for _ in 0..=self.rng.below(4) {
            self.take();
            let step = Part::new(self.one_of(&OPERATORS));
            part = part.put(match self.rng.below(8) {
                0 if depth < 4 => self.steps(step, depth + 1),
                0..=3 => step.holds(self.value()),
                _ => {
                    let src = self.src();
                    step.attribute("src", &src)
                        .attribute("trait", self.one_of(&TRAITS))
                }
            });
        }
        part
    }

    fn src(&mut self) -> String {
        let name = self.one_of(&MADE_UP_NAMES);
        match self.rng.below(12) {
            0..=2 => name.into(),
            3 | 4 => "me()".into(),
            5 | 6 => "parent()".into(),
            7 => "sibling()".into(),
            8 => format!("sibling({name})"),
            9 => format!("child({name})"),
            10 => "screen()".into(),
            _ => "io()".into(),
        }
    }

    fn value(&mut self) -> Inside {
        match self.rng.below(10) {
            0 => Inside::Word("true".into()),
            1 => Inside::Word("false".into()),
            2 => Inside::Word(self.one_of(&["left", "center", "a_word"]).into()),
            3 => Inside::Text(
                self.one_of(&["made up", "a & b < c", "7 of 9", "\u{e9}\u{4e2d}"])
                    .into(),
            ),
            4 => Inside::Text(format!("{}.5", self.rng.below(40))),
            5 => Inside::Text("0".into()),
            _ => Inside::Text((i64::from(self.rng.below(400)) - 100).to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::made_up;

    #[test]
    fn a_seed_gives_one_menu_of_about_the_size_that_was_asked_for() {
        assert_eq!(made_up(7, 200), made_up(7, 200));
        assert_ne!(made_up(7, 200), made_up(8, 200));
        for seed in 0..20 {
            let elements = made_up(seed, 300).elements();
            assert!((290..340).contains(&elements), "{elements}");
        }
    }

    #[test]
    fn many_menus_together_have_every_kind_of_thing() {
        let all: String = (0..40).map(|seed| made_up(seed, 300).xml()).collect();
        for word in super::OPERATORS
            .iter()
            .chain(&super::OBJECTS)
            .chain(&super::TRAITS)
        {
            assert!(all.contains(&format!("<{word}")), "{word}");
        }
        for form in [
            "sibling()",
            "child(",
            "io()",
            "screen()",
            "parent()",
            "me()",
        ] {
            assert!(all.contains(form), "{form}");
        }
    }
}
