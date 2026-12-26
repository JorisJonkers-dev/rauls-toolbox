// SPDX-License-Identifier: GPL-3.0-only

//! Menu files with made-up names and values.
//!
//! A [`Part`] is one element. It is built up in code, compared with what a reader found, and written as the text of a
//! file by [`Part::xml`]. The names of the elements are those of the public tutorial (`specs/menus/menu-files.md`).

mod large;
mod made_up;
pub mod screens;

use std::fmt::Write as _;

pub use large::{display, largest, list_of};
pub use made_up::{MADE_UP_NAMES, made_up};

/// One element of a menu file with everything in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// The name of the element.
    pub name: String,
    /// Its attributes in the order of the file.
    pub attributes: Vec<(String, String)>,
    /// What stands in it, in the order of the file.
    pub inside: Vec<Inside>,
}

/// Something that stands in an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inside {
    /// Another element.
    Part(Part),
    /// A text or a number.
    Text(String),
    /// A word of the program, which is written between an ampersand and a semicolon.
    Word(String),
    /// Anything, written as it is: for comments and for faults.
    Raw(String),
}

impl From<&str> for Inside {
    /// A word when it has the marks of one, else a text.
    fn from(text: &str) -> Self {
        text.strip_prefix('&')
            .and_then(|text| text.strip_suffix(';'))
            .map_or_else(|| Self::Text(text.into()), |word| Self::Word(word.into()))
    }
}

impl From<i32> for Inside {
    fn from(number: i32) -> Self {
        Self::Text(number.to_string())
    }
}

impl From<f32> for Inside {
    fn from(number: f32) -> Self {
        Self::Text(number.to_string())
    }
}

impl Part {
    /// An element with nothing in it.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            attributes: Vec::new(),
            inside: Vec::new(),
        }
    }

    /// An element with a name by which others find it.
    #[must_use]
    pub fn called(kind: &str, name: &str) -> Self {
        Self::new(kind).attribute("name", name)
    }

    /// An operator with a number, a text or a word: `step("add", 5)`.
    #[must_use]
    pub fn step(operator: &str, with: impl Into<Inside>) -> Self {
        Self::new(operator).holds(with)
    }

    /// An operator that reads a trait of another element.
    #[must_use]
    pub fn from(operator: &str, src: &str, of_trait: &str) -> Self {
        Self::new(operator)
            .attribute("src", src)
            .attribute("trait", of_trait)
    }

    /// An operator, or a trait, that is worked out by the operators in it.
    #[must_use]
    pub fn of(name: &str, steps: impl IntoIterator<Item = Self>) -> Self {
        let mut part = Self::new(name);
        part.inside.extend(steps.into_iter().map(Inside::Part));
        part
    }

    /// The element that puts the file `src` in.
    #[must_use]
    pub fn include(src: &str) -> Self {
        Self::new("include").attribute("src", src)
    }

    /// One more attribute.
    #[must_use]
    pub fn attribute(mut self, name: &str, value: &str) -> Self {
        self.attributes.push((name.into(), value.into()));
        self
    }

    /// One more element in it.
    #[must_use]
    pub fn put(mut self, part: Self) -> Self {
        self.inside.push(Inside::Part(part));
        self
    }

    /// Text, a number, a word or something raw in it.
    #[must_use]
    pub fn holds(mut self, what: impl Into<Inside>) -> Self {
        self.inside.push(what.into());
        self
    }

    /// One more trait with a plain value: `with("x", 5)`, `with("visible", "&true;")`.
    #[must_use]
    pub fn with(self, of_trait: &str, value: impl Into<Inside>) -> Self {
        self.put(Self::new(of_trait).holds(value))
    }

    /// One more trait that operators work out.
    #[must_use]
    pub fn works(self, of_trait: &str, steps: impl IntoIterator<Item = Self>) -> Self {
        self.put(Self::of(of_trait, steps))
    }

    /// How many elements it is, itself counted.
    #[must_use]
    pub fn elements(&self) -> usize {
        1 + self
            .inside
            .iter()
            .map(|inside| match inside {
                Inside::Part(part) => part.elements(),
                _ => 0,
            })
            .sum::<usize>()
    }

    /// The text of a file with this element at the top. An element that holds others stands on lines of its own.
    #[must_use]
    pub fn xml(&self) -> String {
        let mut into = String::new();
        self.write(0, &mut into);
        into
    }

    /// The bytes of [`xml`](Self::xml).
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        self.xml().into_bytes()
    }

    fn write(&self, depth: usize, into: &mut String) {
        let margin = "  ".repeat(depth.min(20));
        into.push_str(&margin);
        into.push('<');
        into.push_str(&self.name);
        for (name, value) in &self.attributes {
            let _ = write!(into, " {name}=\"{}\"", safe(value));
        }
        if self.inside.is_empty() {
            into.push_str("/>\n");
            return;
        }
        into.push('>');
        let mut lines = false;
        for inside in &self.inside {
            match inside {
                Inside::Part(part) => {
                    if !lines {
                        into.push('\n');
                    }
                    lines = true;
                    part.write(depth + 1, into);
                }
                Inside::Text(text) => into.push_str(&safe(text)),
                Inside::Word(word) => {
                    let _ = write!(into, "&{word};");
                }
                Inside::Raw(raw) => into.push_str(raw),
            }
        }
        if lines {
            into.push_str(&margin);
        }
        let _ = writeln!(into, "</{}>", self.name);
    }
}

/// A text without the marks that XML gives a meaning.
fn safe(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::{Inside, Part};

    #[test]
    fn a_part_is_written_as_the_text_of_a_file() {
        let menu = Part::called("menu", "Made\"Up")
            .with("x", 5)
            .with("visible", "&true;")
            .with("string", "a < b")
            .works(
                "width",
                [
                    Part::from("copy", "screen()", "width"),
                    Part::step("sub", 1.5),
                ],
            )
            .put(Part::include("made up.xml"))
            .put(Part::new("depth").holds(Inside::Raw("<!-- - -->".into())));
        assert_eq!(
            menu.xml(),
            "<menu name=\"Made&quot;Up\">\n  <x>5</x>\n  <visible>&true;</visible>\n  <string>a &lt; b</string>\n  \
             <width>\n    <copy src=\"screen()\" trait=\"width\"/>\n    <sub>1.5</sub>\n  </width>\n  \
             <include src=\"made up.xml\"/>\n  <depth><!-- - --></depth>\n</menu>\n"
        );
        assert_eq!(menu.elements(), 9);
    }
}
