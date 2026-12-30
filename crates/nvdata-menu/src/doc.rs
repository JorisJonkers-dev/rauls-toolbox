// SPDX-License-Identifier: GPL-3.0-only

//! A menu file that was read, with the files that it puts in.

use std::fmt;

use crate::names::{Object, Operator};
use crate::problem::{Length, MenuProblem, Note, Short};
use crate::read::{self, Includes};
use crate::{Limits, Source};

/// What an element is `[documented]` (C3). The place decides: a name of an operator directly in an object is a trait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// It puts a thing into the menu.
    Object(Object),
    /// It says something about the object that it is in.
    Trait,
    /// It works a trait out.
    Operator(Operator),
    /// It stands in a trait or an operator and is no operator. A note names it, and nothing uses it.
    Unknown,
}

/// What stands in an element before the elements in it.
#[derive(Clone, Copy, PartialEq)]
pub enum Content<'a> {
    /// Nothing, or only blanks.
    Empty,
    /// A number, and how the file writes it.
    Number(f32, &'a str),
    /// A text, without the blanks around it.
    Text(&'a str),
    /// A word of the program, without its marks.
    Entity(&'a str),
}

impl fmt::Debug for Content<'_> {
    /// Without the text, so that no text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("Empty"),
            Self::Number(number, text) => write!(f, "Number({number}, {:?})", Length(text)),
            Self::Text(text) => write!(f, "Text({:?})", Length(text)),
            Self::Entity(name) => write!(f, "Entity({:?})", Length(name)),
        }
    }
}

/// A place in the text of a document.
pub(crate) type Span = (u32, u32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ContentAt {
    Empty,
    Number(f32, Span),
    Text(Span),
    Entity(Span),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Node {
    pub kind: Kind,
    pub name: Span,
    pub called: Option<Span>,
    pub src: Option<Span>,
    pub of_trait: Option<Span>,
    pub content: ContentAt,
    /// The place after the last element in this one: the elements stand in the order of the file.
    pub end: u32,
    pub line: u32,
    pub file: u16,
}

/// One file of a menu. `Display` gives its name as one line, however the file that puts it in writes it.
#[derive(Clone, PartialEq, Eq)]
pub struct FileOfMenu {
    /// The name under which it was opened.
    pub name: String,
    /// The path under which it was opened: the file itself, and not the name as the file that puts it in writes it.
    /// A file that is not there has none.
    pub path: String,
    /// How large it is.
    pub bytes: usize,
    /// The place of the file that puts it in; the menu file itself has none.
    pub from: Option<usize>,
    /// How deep it lies in other files; the menu file itself has 0.
    pub nested: usize,
    /// It was left out; a note says why.
    pub left_out: bool,
}

/// A file that somebody added to a menu, whose own files do not name it (C71).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    /// What whoever added it calls it.
    pub number: usize,
    /// Its place in [`MenuDoc::files`]. One that was refused before anybody looked for it has none, and this is the place that
    /// it would have.
    pub file: usize,
    /// Why it was left out.
    pub why: Option<MenuProblem>,
}

impl fmt::Display for FileOfMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", Short(&self.name))
    }
}

impl fmt::Debug for FileOfMenu {
    /// Without the name, so that no text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            name,
            path: _,
            bytes,
            from,
            nested,
            left_out,
        } = self;
        let name = Length(name);
        write!(
            f,
            "FileOfMenu(name {name:?}, {bytes} bytes, from {from:?}, nested {nested}, left out {left_out})"
        )
    }
}

/// A menu file with the files that it puts in, or a piece that a script puts into a menu.
#[derive(Clone, PartialEq)]
pub struct MenuDoc {
    pub(crate) nodes: Vec<Node>,
    pub(crate) text: String,
    pub(crate) menu: Option<u32>,
    pub(crate) files: Vec<FileOfMenu>,
    pub(crate) added: Vec<Added>,
    pub(crate) notes: Vec<Note>,
    pub(crate) more_notes: usize,
    pub(crate) other_attributes: usize,
    pub(crate) deepest: usize,
}

impl fmt::Debug for MenuDoc {
    /// Only how much there is, so that no text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "MenuDoc({} elements, {} files, {} notes, text {:?})",
            self.nodes.len(),
            self.files.len(),
            self.notes.len() + self.more_notes,
            Length(&self.text)
        )
    }
}

impl MenuDoc {
    /// Reads the menu file `name`. It has one element at the top, the menu `[documented]` (C1, C4).
    ///
    /// # Errors
    ///
    /// The file, the line and the reason, when the file is refused.
    pub fn read(
        name: &str,
        bytes: &[u8],
        includes: &mut dyn Includes,
        limits: &Limits,
    ) -> Result<Self, MenuProblem> {
        read::read(name, bytes, includes, limits, true)
    }

    /// Reads what a script puts into a menu (C27). Any number of objects and traits may stand at the top.
    ///
    /// # Errors
    ///
    /// As [`read`](Self::read).
    pub fn read_piece(
        name: &str,
        bytes: &[u8],
        includes: &mut dyn Includes,
        limits: &Limits,
    ) -> Result<Self, MenuProblem> {
        read::read(name, bytes, includes, limits, false)
    }

    /// The menu, when the document is one and no piece.
    #[must_use]
    pub fn menu(&self) -> Option<Element<'_>> {
        self.menu.map(|at| Element { doc: self, at })
    }

    /// The elements at the top, in the order of the file. In a menu they include those beside it, which belong to
    /// nothing: begin at [`menu`](Self::menu) there.
    pub fn top(&self) -> impl Iterator<Item = Element<'_>> + Clone {
        self.between(0, self.size())
    }

    /// Every element, each before those in it.
    pub fn elements(&self) -> impl Iterator<Item = Element<'_>> + Clone {
        (0..self.size()).map(|at| Element { doc: self, at })
    }

    /// How many elements there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether there is no element.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// How deep elements lie in each other at most.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.deepest
    }

    /// The menu file, and then every file that was put in, in the order in which they were asked for.
    #[must_use]
    pub fn files(&self) -> &[FileOfMenu] {
        &self.files
    }

    /// The files that [`Includes::more`] added, in the order in which they were put in, those that were left out too.
    #[must_use]
    pub fn added(&self) -> &[Added] {
        &self.added
    }

    /// What was wrong and did not stop the reading, at most as many as the limit says.
    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    /// How many more notes there were.
    #[must_use]
    pub fn more_notes(&self) -> usize {
        self.more_notes
    }

    /// How many attributes other than `name`, `src` and `trait` there are. They are not kept.
    #[must_use]
    pub fn other_attributes(&self) -> usize {
        self.other_attributes
    }

    fn size(&self) -> u32 {
        u32::try_from(self.nodes.len()).unwrap_or(u32::MAX)
    }

    fn between(&self, first: u32, end: u32) -> impl Iterator<Item = Element<'_>> + Clone {
        let mut at = first;
        std::iter::from_fn(move || {
            (at < end).then(|| {
                let element = Element { doc: self, at };
                at = element.node().end;
                element
            })
        })
    }

    fn at(&self, (from, to): Span) -> &str {
        &self.text[from as usize..to as usize]
    }
}

/// One element of a document.
#[derive(Clone, Copy)]
pub struct Element<'a> {
    doc: &'a MenuDoc,
    at: u32,
}

impl fmt::Debug for Element<'_> {
    /// Without names and texts, so that no text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let node = self.node();
        write!(
            f,
            "Element({}, {:?}, line {})",
            self.at, node.kind, node.line
        )
    }
}

impl PartialEq for Element<'_> {
    /// Whether it is the same element of the same document.
    fn eq(&self, other: &Self) -> bool {
        self.at == other.at && std::ptr::eq(self.doc, other.doc)
    }
}

impl<'a> Element<'a> {
    fn node(self) -> &'a Node {
        &self.doc.nodes[self.at as usize]
    }

    /// What it is.
    #[must_use]
    pub fn kind(self) -> Kind {
        self.node().kind
    }

    /// The name of the element itself, such as the name of a trait.
    #[must_use]
    pub fn name(self) -> &'a str {
        self.doc.at(self.node().name)
    }

    /// The attribute `name`: how others name this element (C5).
    #[must_use]
    pub fn called(self) -> Option<&'a str> {
        self.node().called.map(|span| self.doc.at(span))
    }

    /// The attribute `src` as it is written.
    #[must_use]
    pub fn src(self) -> Option<&'a str> {
        self.node().src.map(|span| self.doc.at(span))
    }

    /// The attribute `src` as one of its forms (C20).
    #[must_use]
    pub fn source(self) -> Option<Source<'a>> {
        self.src().map(Source::of)
    }

    /// The attribute `trait`: which trait of the source is meant (C19).
    #[must_use]
    pub fn of_trait(self) -> Option<&'a str> {
        self.node().of_trait.map(|span| self.doc.at(span))
    }

    /// What stands in it before the first element in it.
    #[must_use]
    pub fn content(self) -> Content<'a> {
        match self.node().content {
            ContentAt::Empty => Content::Empty,
            ContentAt::Number(value, span) => Content::Number(value, self.doc.at(span)),
            ContentAt::Text(span) => Content::Text(self.doc.at(span)),
            ContentAt::Entity(span) => Content::Entity(self.doc.at(span)),
        }
    }

    /// The elements directly in it.
    pub fn children(self) -> impl Iterator<Item = Element<'a>> + Clone {
        self.doc.between(self.at + 1, self.node().end)
    }

    /// Whether `other` lies in it, at any depth.
    #[must_use]
    pub fn holds(self, other: Self) -> bool {
        self.at < other.at && other.at < self.node().end
    }

    /// The line in which it begins.
    #[must_use]
    pub fn line(self) -> u32 {
        self.node().line
    }

    /// The place of the file that it stands in, in [`MenuDoc::files`].
    #[must_use]
    pub fn file(self) -> usize {
        usize::from(self.node().file)
    }
}

/// The number that a whole text is, or nothing. Words such as `inf` are no numbers, and neither is a number that is too
/// large to be one.
#[must_use]
pub fn number(text: &str) -> Option<f32> {
    text.bytes()
        .next()
        .filter(|byte| byte.is_ascii_digit() || matches!(byte, b'-' | b'+' | b'.'))?;
    text.parse()
        .ok()
        .filter(|number: &f32| number.is_finite() && !text.ends_with(['f', 'F', 'y', 'Y']))
}

#[cfg(test)]
mod tests {
    use super::number;

    #[test]
    fn a_number_is_a_number_as_a_hand_writes_it() {
        for (text, is) in [
            ("0", 0.0),
            ("-12", -12.0),
            ("+5", 5.0),
            (".5", 0.5),
            ("5.", 5.0),
            ("1e2", 100.0),
        ] {
            assert_eq!(number(text), Some(is), "{text}");
        }
    }

    #[test]
    fn what_only_looks_like_a_number_is_a_text() {
        for text in [
            "",
            "inf",
            "-inf",
            "+infinity",
            "nan",
            "1e99",
            "5px",
            "0x10",
            "1,5",
            "1 2",
            "-",
            ".",
        ] {
            assert_eq!(number(text), None, "{text}");
        }
    }
}
