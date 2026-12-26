// SPDX-License-Identifier: GPL-3.0-only

//! From the bytes of a file to a document, with the files that it puts in.

use std::collections::{BTreeMap, HashSet};

use crate::Limits;
use crate::doc::{ContentAt, FileOfMenu, Kind, MenuDoc, Node, Span, number};
use crate::names::{Object, Operator};
use crate::problem::{Fault, MenuProblem, Notes, Why};
use crate::scan::{self, Attributes, Piece, Scanner, blank};

/// The files that a menu can put into itself (C23). What reads the player's files implements it.
pub trait Includes {
    /// The bytes of the file `name`, as the element names it, or nothing when it is not there. `from` is the name of the
    /// file in which the element stands: where the path counts from is not published. More than `most` bytes are
    /// refused, so a reader may stop after one more.
    fn open(&mut self, name: &str, from: &str, most: usize) -> Option<Vec<u8>>;
}

/// No file can be put in.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoIncludes;

impl Includes for NoIncludes {
    fn open(&mut self, _: &str, _: &str, _: usize) -> Option<Vec<u8>> {
        None
    }
}

/// Files by their names, for tests and for pieces that are in memory.
impl Includes for BTreeMap<String, Vec<u8>> {
    fn open(&mut self, name: &str, _: &str, _: usize) -> Option<Vec<u8>> {
        self.get(name).cloned()
    }
}

const INCLUDE: &str = "include";

pub(crate) fn read(
    name: &str,
    bytes: &[u8],
    includes: &mut dyn Includes,
    limits: &Limits,
    menu: bool,
) -> Result<MenuDoc, MenuProblem> {
    let mut reader = Reader {
        includes,
        limits: limits.held(),
        nodes: Vec::new(),
        text: String::new(),
        notes: Notes {
            most: limits.notes,
            ..Notes::default()
        },
        files: Vec::new(),
        chain: Vec::new(),
        bytes: 0,
        other_attributes: 0,
        deepest: 0,
    };
    reader.file(name, bytes, Around::Object, 0)?;
    let menu = if menu {
        Some(reader.the_menu().ok_or_else(|| MenuProblem {
            file: name.to_owned(),
            line: 0,
            why: Why::NoMenu,
        })?)
    } else {
        None
    };
    Ok(MenuDoc {
        nodes: reader.nodes,
        text: reader.text,
        menu,
        files: reader.files,
        notes: reader.notes.list,
        more_notes: reader.notes.more,
        other_attributes: reader.other_attributes,
        deepest: reader.deepest,
    })
}

/// What an element stands in, which decides what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Around {
    /// An object, or the top of a file.
    Object,
    /// A trait or an operator.
    Trait,
    /// Something that is not used, or an element that puts a file in.
    Nothing,
}

fn kind_of(name: &str, around: Around) -> Kind {
    match around {
        Around::Object => Object::of(name).map_or(Kind::Trait, Kind::Object),
        Around::Trait => Operator::of(name).map_or(Kind::Unknown, Kind::Operator),
        Around::Nothing => Kind::Unknown,
    }
}

/// An element that is open.
struct Open<'t> {
    name: &'t str,
    line: u32,
    around: Around,
    /// Its place, or nothing for one that puts a file in.
    node: Option<usize>,
    /// Where its text begins, as long as its text can go on.
    text: Option<usize>,
}

struct Reader<'l> {
    includes: &'l mut dyn Includes,
    limits: Limits,
    nodes: Vec<Node>,
    text: String,
    notes: Notes,
    files: Vec<FileOfMenu>,
    /// The files that are being read, each in the one before it.
    chain: Vec<usize>,
    /// The bytes that were read, also those of files that were left out.
    bytes: usize,
    other_attributes: usize,
    deepest: usize,
}

impl Reader<'_> {
    /// Reads one file to its end. What it holds stands `depth` elements deep.
    fn file(
        &mut self,
        name: &str,
        bytes: &[u8],
        around: Around,
        depth: usize,
    ) -> Result<(), MenuProblem> {
        let problem = |line, why| MenuProblem {
            file: name.to_owned(),
            line,
            why,
        };
        let file = self.files.len();
        self.files.push(FileOfMenu {
            name: name.to_owned(),
            bytes: bytes.len(),
            from: self.chain.last().copied(),
            nested: self.chain.len(),
            left_out: false,
        });
        // What was read is spent, whatever becomes of it. Of a file that is too large no more than one byte beyond the
        // limit had to be read.
        self.bytes += bytes.len().min(self.limits.file_bytes.saturating_add(1));
        if bytes.len() > self.limits.file_bytes {
            return Err(problem(
                0,
                Why::TooLarge {
                    bytes: bytes.len(),
                    most: self.limits.file_bytes,
                },
            ));
        }
        if self.bytes > self.limits.all_bytes {
            let most = self.limits.all_bytes;
            return Err(problem(0, Why::TooLargeTogether { most }));
        }
        // A file that is no UTF-8 is read in the code page of the game's time, so no letter makes a file unreadable
        // [hypothesis].
        let text = nvdata_text::decode(bytes);
        let mut scanner = Scanner::new(&text, file);
        self.chain.push(file);
        let read = self.elements(&mut scanner, around, depth);
        self.chain.pop();
        read.map_err(|why| problem(scanner.line, why))
    }

    fn elements(
        &mut self,
        scanner: &mut Scanner<'_>,
        around: Around,
        depth: usize,
    ) -> Result<(), Why> {
        let mut open: Vec<Open<'_>> = Vec::new();
        while let Some(piece) = scanner.next(&mut self.notes)? {
            match piece {
                Piece::Text(text) => self.add_text(open.last(), text, scanner, false),
                Piece::Plain(text) => self.add_text(open.last(), text, scanner, true),
                Piece::Close { name } => {
                    let Some(last) = open.pop() else {
                        return Err(Why::NeverOpened { name: name.into() });
                    };
                    if last.name != name {
                        return Err(Why::Crossed {
                            closed: name.into(),
                            open: last.name.into(),
                            line: last.line,
                        });
                    }
                    self.close(last);
                }
                Piece::Open {
                    name,
                    attributes,
                    empty,
                } => {
                    let around = match open.last_mut() {
                        Some(last) => {
                            Self::end_text(&mut self.nodes, &mut self.text, last);
                            last.around
                        }
                        None => around,
                    };
                    let depth = depth + open.len() + 1;
                    if depth > self.limits.depth {
                        let most = self.limits.depth;
                        return Err(Why::TooDeep { most });
                    }
                    let element = if name == INCLUDE && around != Around::Nothing {
                        self.include(attributes, around, depth - 1, scanner)
                    } else {
                        self.element(name, attributes, around, depth, scanner)?
                    };
                    if empty {
                        self.close(element);
                    } else {
                        open.push(element);
                    }
                }
            }
        }
        match open.pop() {
            Some(last) => {
                scanner.line = last.line;
                Err(Why::NotClosed {
                    name: last.name.into(),
                })
            }
            None => Ok(()),
        }
    }

    fn element<'t>(
        &mut self,
        name: &'t str,
        attributes: &str,
        around: Around,
        depth: usize,
        scanner: &Scanner<'_>,
    ) -> Result<Open<'t>, Why> {
        if self.nodes.len() >= self.limits.elements {
            let most = self.limits.elements;
            return Err(Why::TooManyElements { most });
        }
        self.deepest = self.deepest.max(depth);
        let kind = kind_of(name, around);
        if kind == Kind::Unknown && around == Around::Trait {
            let fault = Fault::NoOperator(name.into());
            self.notes.add(scanner.file, scanner.line, fault);
        }
        let mut node = Node {
            kind,
            name: self.keep(name),
            called: None,
            src: None,
            of_trait: None,
            content: ContentAt::Empty,
            end: 0,
            line: scanner.line,
            file: u16::try_from(scanner.file).unwrap_or(u16::MAX),
        };
        for (key, value) in self.attributes(attributes, scanner) {
            let place = match key {
                "name" => &mut node.called,
                "src" => &mut node.src,
                "trait" => &mut node.of_trait,
                _ => {
                    self.other_attributes += 1;
                    continue;
                }
            };
            let start = self.text.len();
            scan::letters(value, &mut self.text);
            // The last one counts, as of two traits (C6) [hypothesis].
            *place = Some(span(start, self.text.len()));
        }
        let start = self.text.len();
        self.nodes.push(node);
        Ok(Open {
            name,
            line: scanner.line,
            around: match kind {
                Kind::Object(_) => Around::Object,
                Kind::Trait | Kind::Operator(_) => Around::Trait,
                Kind::Unknown => Around::Nothing,
            },
            node: Some(self.nodes.len() - 1),
            text: matches!(kind, Kind::Trait | Kind::Operator(_)).then_some(start),
        })
    }

    /// The attributes of a tag, with a note for each that is written otherwise than XML has it.
    fn attributes<'a>(&mut self, text: &'a str, scanner: &Scanner<'_>) -> Vec<(&'a str, &'a str)> {
        let mut names = HashSet::new();
        Attributes(text)
            .map(|(name, value, quoted)| {
                if !name.is_empty() && !names.insert(name) {
                    let fault = Fault::TwiceGiven(name.into());
                    self.notes.add(scanner.file, scanner.line, fault);
                }
                if !quoted {
                    let fault = Fault::BareAttribute(name.into());
                    self.notes.add(scanner.file, scanner.line, fault);
                }
                (name, value)
            })
            .collect()
    }

    /// Puts the content of another file in the place of the element `[documented]` (C23). What is wrong with that file
    /// costs the menu this one piece.
    fn include(
        &mut self,
        attributes: &str,
        around: Around,
        depth: usize,
        scanner: &Scanner<'_>,
    ) -> Open<'static> {
        let mut name = String::new();
        for (key, value) in self.attributes(attributes, scanner) {
            match key {
                "src" => {
                    name.clear();
                    scan::letters(value.trim_matches(blank), &mut name);
                }
                "name" | "trait" => {}
                _ => self.other_attributes += 1,
            }
        }
        if name.is_empty() {
            self.notes
                .add(scanner.file, scanner.line, Fault::NoFileName);
        } else {
            let before = (
                self.nodes.len(),
                self.text.len(),
                self.notes.list.len(),
                self.notes.more,
                self.other_attributes,
                self.deepest,
            );
            let file = self.files.len();
            if let Err(problem) = self.put_in(&name, around, depth, scanner.file) {
                self.nodes.truncate(before.0);
                self.text.truncate(before.1);
                self.notes.list.truncate(before.2);
                self.notes.more = before.3;
                self.other_attributes = before.4;
                self.deepest = before.5;
                for file in &mut self.files[file..] {
                    file.left_out = true;
                }
                let fault = Fault::LeftOut(Box::new(problem));
                self.notes.add(scanner.file, scanner.line, fault);
            }
        }
        Open {
            name: INCLUDE,
            line: scanner.line,
            around: Around::Nothing,
            node: None,
            text: None,
        }
    }

    fn put_in(
        &mut self,
        name: &str,
        around: Around,
        depth: usize,
        from: usize,
    ) -> Result<(), MenuProblem> {
        let problem = |why| MenuProblem {
            file: name.to_owned(),
            line: 0,
            why,
        };
        let same = |file: &usize| self.files[*file].name.eq_ignore_ascii_case(name);
        if self.chain.iter().any(same) {
            return Err(problem(Why::Circle));
        }
        if self.chain.len() > self.limits.nested {
            let most = self.limits.nested;
            return Err(problem(Why::TooNested { most }));
        }
        if self.files.len() > self.limits.files {
            let most = self.limits.files;
            return Err(problem(Why::TooManyFiles { most }));
        }
        let from = &self.files[from].name;
        let left = self.limits.all_bytes.saturating_sub(self.bytes);
        let most = self.limits.file_bytes.min(left);
        let bytes = self.includes.open(name, from, most);
        let Some(bytes) = bytes else {
            self.files.push(FileOfMenu {
                name: name.to_owned(),
                bytes: 0,
                from: self.chain.last().copied(),
                nested: self.chain.len(),
                left_out: true,
            });
            return Err(problem(Why::Missing));
        };
        self.file(name, &bytes, around, depth)
    }

    /// Text belongs to the trait or operator that it stands in, up to the first element in that.
    fn add_text(
        &mut self,
        open: Option<&Open<'_>>,
        text: &str,
        scanner: &Scanner<'_>,
        plain: bool,
    ) {
        if open.is_some_and(|open| open.text.is_some()) {
            if plain {
                // Its marks have no meaning, and the text as a whole is read for entities at its end.
                self.text.push_str(&text.replace('&', "&amp;"));
            } else {
                self.text.push_str(text);
            }
        } else if !text.trim_matches(blank).is_empty()
            && open.is_none_or(|open| open.around != Around::Nothing)
        {
            self.notes.add(scanner.file, scanner.line, Fault::LooseText);
        }
    }

    fn close(&mut self, mut open: Open<'_>) {
        Self::end_text(&mut self.nodes, &mut self.text, &mut open);
        if let Some(node) = open.node {
            self.nodes[node].end = u32::try_from(self.nodes.len()).unwrap_or(u32::MAX);
        }
    }

    /// Makes the text of an element its content. The blanks around it do not count `[hypothesis]`.
    fn end_text(nodes: &mut [Node], text: &mut String, open: &mut Open<'_>) {
        let (Some(start), Some(node)) = (open.text.take(), open.node) else {
            return;
        };
        let written = text.split_off(start);
        let written = written.trim_matches(blank);
        if written.is_empty() {
            return;
        }
        let word = scan::entity(written)
            .filter(|(name, length)| *length == written.len() && scan::letter_of(name).is_none());
        nodes[node].content = if let Some((word, _)) = word {
            text.push_str(word);
            ContentAt::Entity(span(start, text.len()))
        } else {
            scan::letters(written, text);
            let span = span(start, text.len());
            match number(&text[start..]) {
                Some(number) => ContentAt::Number(number, span),
                None => ContentAt::Text(span),
            }
        };
    }

    fn keep(&mut self, text: &str) -> Span {
        let start = self.text.len();
        self.text.push_str(text);
        span(start, self.text.len())
    }

    /// The first menu at the top. Whatever stands beside it is left out, with a note.
    fn the_menu(&mut self) -> Option<u32> {
        let mut menu = None;
        let mut at = 0;
        while let Some(node) = self.nodes.get(at) {
            if menu.is_none() && node.kind == Kind::Object(Object::Menu) {
                menu = u32::try_from(at).ok();
            } else {
                let name = self.text[node.name.0 as usize..node.name.1 as usize].to_owned();
                self.notes
                    .add(usize::from(node.file), node.line, Fault::BesideMenu(name));
            }
            at = node.end as usize;
        }
        menu
    }
}

/// The limits keep every text far below what 32 bits can count.
fn span(from: usize, to: usize) -> Span {
    let at = |place| u32::try_from(place).unwrap_or(u32::MAX);
    (at(from), at(to))
}

#[cfg(test)]
mod tests;
