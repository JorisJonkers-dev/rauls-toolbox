// SPDX-License-Identifier: GPL-3.0-only

//! What the menu files of an installation are made of, as numbers.
//!
//! It answers the observation request `menu-folder-inventory`. What comes out is counts and words that stand in this
//! crate: a name that is on no list here is only counted, and no text, name or path of a file is given out.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use crate::doc::{Content, Element, Kind, MenuDoc};
use crate::names::{Object, TRAITS, WORDS};
use crate::problem::{Fault, MenuProblem, Why};
use crate::read::Includes;
use crate::{Limits, Source};

/// What a counted name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// An object element.
    Object,
    /// A trait.
    Trait,
    /// An operator.
    Operator,
    /// The element that puts a file in.
    Include,
    /// An attribute.
    Attribute,
}

impl Role {
    fn word(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::Trait => "trait",
            Self::Operator => "operator",
            Self::Include => "include",
            Self::Attribute => "attribute",
        }
    }
}

/// How often a name is used, and what stands in the elements with it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NameUse {
    /// How often.
    pub uses: u64,
    /// In how many files.
    pub files: u64,
    /// How many of them hold a number.
    pub numbers: u64,
    /// How many hold an entity.
    pub entities: u64,
    /// How many hold a text.
    pub texts: u64,
    /// How many hold operators, or read another trait themselves.
    pub operators: u64,
    /// How many hold nothing.
    pub empty: u64,
}

/// A form of the attribute `src`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SourceForm {
    /// The name of an element.
    Name,
    /// The element itself.
    Me,
    /// The element around it.
    Parent,
    /// An element beside it.
    Sibling,
    /// An element inside it.
    Child,
    /// The screen.
    Screen,
    /// The values that scripts set.
    Io,
    /// The element around the one around it.
    Grandparent,
    /// The values that all menus share.
    Globals,
    /// None of them.
    Other,
}

/// What a trait names a file for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NamedFile {
    /// A picture, below the folder of textures.
    Picture,
    /// A file that holds several pictures.
    Atlas,
    /// A model.
    Model,
}

/// A trait with `user` and a number in its name.
const NUMBERED: &str = "user and a number";
/// A trait whose name begins with an underscore.
const OWN: &str = "of the file's own";
/// Notes that the document did not keep, so that nobody knows what they say.
const NOT_KEPT: &str = "beyond the limit of notes";
/// Whatever is on no list.
const UNKNOWN: &str = "on no list";

/// The numbers of an installation. Add every file of the folder of menus, the menus before the pieces that they put in:
/// what a piece holds is known only from where it stands, and a file is counted once.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Inventory {
    /// The files that were counted.
    pub files: u64,
    /// How many of them are menus.
    pub menus: u64,
    /// The size of the largest file.
    pub file_bytes_max: usize,
    /// The elements of the largest menu with the files that it puts in.
    pub elements_max: usize,
    /// How deep elements lie in each other at most.
    pub depth_max: usize,
    /// How deep files lie in each other at most.
    pub includes_depth: usize,
    /// All templates, each in the file in which it stands.
    pub templates: u64,
    /// The templates of the menu with the most of them, those in the files that it puts in counted too.
    pub templates_max: u64,
    /// How often each word is used.
    pub names: BTreeMap<(Role, &'static str), NameUse>,
    /// How often each entity is used.
    pub entities: BTreeMap<&'static str, u64>,
    /// How often each form of `src` is used.
    pub sources: BTreeMap<SourceForm, u64>,
    /// Different pictures that are named, and how many of them are there.
    pub pictures: (u64, u64),
    /// Different files with several pictures that are named, and how many of them are there.
    pub atlases: (u64, u64),
    /// Different models that are named, and how many of them are there.
    pub models: (u64, u64),
    /// Menus that name a model.
    pub menus_with_a_model: u64,
    /// Traits that name a sound.
    pub sounds: u64,
    /// Files that were refused, by the reason.
    pub refused: BTreeMap<&'static str, u64>,
    /// What was wrong in files that were not refused, by its kind.
    pub faults: BTreeMap<&'static str, u64>,
    /// Files that a strict reader of XML refuses and this one does not.
    pub against_xml: u64,
    seen: HashSet<String>,
    named: HashSet<String>,
    /// Which names the files of the document have that is being counted.
    used: HashSet<(Role, &'static str, u64)>,
}

impl Inventory {
    /// Nothing counted yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Counts the file `name`, as a menu or, when it holds none, as a piece. `is_there` says whether a file exists that
    /// a trait names; the inventory keeps only the answer.
    pub fn add(
        &mut self,
        name: &str,
        bytes: &[u8],
        includes: &mut dyn Includes,
        limits: &Limits,
        is_there: &mut dyn FnMut(NamedFile, &str) -> bool,
    ) {
        let doc = match MenuDoc::read(name, bytes, includes, limits) {
            Err(MenuProblem {
                why: Why::NoMenu, ..
            }) => MenuDoc::read_piece(name, bytes, includes, limits),
            read => read,
        };
        match doc {
            Ok(doc) => self.count(&doc, is_there),
            Err(problem) => {
                if self.seen.insert(name.to_ascii_lowercase()) {
                    self.files += 1;
                    self.file_bytes_max = self.file_bytes_max.max(bytes.len());
                    *self.refused.entry(problem.why.kind()).or_default() += 1;
                }
            }
        }
    }

    fn count(&mut self, doc: &MenuDoc, is_there: &mut dyn FnMut(NamedFile, &str) -> bool) {
        // The number of each file that is counted here for the first time.
        let mut new = Vec::with_capacity(doc.files().len());
        for file in doc.files() {
            let first = !file.left_out && self.seen.insert(file.name.to_ascii_lowercase());
            if first {
                self.files += 1;
                self.file_bytes_max = self.file_bytes_max.max(file.bytes);
            }
            self.includes_depth = self.includes_depth.max(file.nested);
            new.push(first.then_some(self.files));
        }
        for file in doc.files() {
            if let Some(number) = file.from.and_then(|from| new[from]) {
                self.use_of(Role::Include, "include", number);
            }
        }
        self.elements_max = self.elements_max.max(doc.len());
        self.depth_max = self.depth_max.max(doc.depth());

        let mut templates = 0;
        let mut model = false;
        // What stands in an element that is not used has no meaning, so only the outer one is counted.
        let mut unused: Option<Element<'_>> = None;
        // The objects around the element, to know whose trait a trait is: the place after the last one in it, and it.
        let mut around: Vec<Element<'_>> = Vec::new();
        for element in doc.elements() {
            while around.last().is_some_and(|open| !open.holds(element)) {
                around.pop();
            }
            if unused.is_some_and(|outer| outer.holds(element)) {
                continue;
            }
            unused = (element.kind() == Kind::Unknown).then_some(element);
            if let Kind::Object(object) = element.kind() {
                let template = u64::from(object == Object::Template);
                templates += template;
                self.templates += template * u64::from(new[element.file()].is_some());
                model |= object == Object::Nif;
                around.push(element);
            }
            let Some(number) = new[element.file()] else {
                continue;
            };
            self.element(element, number);
            if element.kind() == Kind::Trait {
                self.named_file(element, around.last().copied(), is_there);
            }
        }
        if doc.menu().is_some() && new.first().is_some_and(Option::is_some) {
            self.menus += 1;
            self.templates_max = self.templates_max.max(templates);
            self.menus_with_a_model += u64::from(model);
        }
        let mut strict = HashSet::new();
        for note in doc.notes() {
            // A file that is left out has its own reason, and the piece may be added by itself later.
            if new[note.file].is_none() {
                continue;
            }
            *self.faults.entry(note.what.kind()).or_default() += 1;
            if let Fault::LeftOut(problem) = &note.what {
                *self.refused.entry(problem.why.kind()).or_default() += 1;
            }
            if note.what.is_against_xml() {
                strict.insert(note.file);
            }
        }
        self.against_xml += strict.len() as u64;
        if doc.more_notes() > 0 {
            *self.faults.entry(NOT_KEPT).or_default() += doc.more_notes() as u64;
        }
        self.used.clear();
    }

    fn use_of(&mut self, role: Role, name: &'static str, file: u64) -> &mut NameUse {
        let of = self.names.entry((role, name)).or_default();
        of.uses += 1;
        of.files += u64::from(self.used.insert((role, name, file)));
        of
    }

    fn element(&mut self, element: Element<'_>, file: u64) {
        let (role, name) = match element.kind() {
            Kind::Object(object) => (Role::Object, object.name()),
            Kind::Operator(operator) => (Role::Operator, operator.name()),
            Kind::Trait => (Role::Trait, trait_word(element.name())),
            Kind::Unknown => (Role::Operator, UNKNOWN),
        };
        let works = element.src().is_some()
            || element
                .children()
                .any(|child| matches!(child.kind(), Kind::Operator(_)));
        let of = self.use_of(role, name, file);
        match element.content() {
            _ if works => of.operators += 1,
            Content::Empty => of.empty += 1,
            Content::Number(..) => of.numbers += 1,
            Content::Text(_) => of.texts += 1,
            Content::Entity(_) => of.entities += 1,
        }
        if let Content::Entity(word) = element.content() {
            *self.entities.entry(on_list(WORDS, word)).or_default() += 1;
        }
        for (attribute, value) in [
            ("name", element.called()),
            ("src", element.src()),
            ("trait", element.of_trait()),
        ] {
            if value.is_some() {
                self.use_of(Role::Attribute, attribute, file);
            }
        }
        if let Some(source) = element.source() {
            *self.sources.entry(form(source)).or_default() += 1;
        }
        if role == Role::Trait && name == "clicksound" {
            self.sounds += 1;
        }
    }

    fn named_file(
        &mut self,
        element: Element<'_>,
        around: Option<Element<'_>>,
        is_there: &mut dyn FnMut(NamedFile, &str) -> bool,
    ) {
        let Content::Text(path) = element.content() else {
            return;
        };
        let of_model = around.is_some_and(|object| object.kind() == Kind::Object(Object::Nif));
        let kind = match element.name() {
            "filename" if of_model => NamedFile::Model,
            "filename" => NamedFile::Picture,
            "texatlas" => NamedFile::Atlas,
            _ => return,
        };
        let key = format!("{kind:?}/{}", path.replace('\\', "/").to_ascii_lowercase());
        if self.named.insert(key) {
            let (named, there) = match kind {
                NamedFile::Picture => &mut self.pictures,
                NamedFile::Atlas => &mut self.atlases,
                NamedFile::Model => &mut self.models,
            };
            *named += 1;
            *there += u64::from(is_there(kind, path));
        }
    }
}

fn on_list(list: &[&'static str], word: &str) -> &'static str {
    list.binary_search(&word).map_or(UNKNOWN, |at| list[at])
}

fn trait_word(name: &str) -> &'static str {
    let numbered = name
        .strip_prefix("user")
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()));
    if numbered {
        NUMBERED
    } else if name.starts_with('_') {
        OWN
    } else {
        on_list(TRAITS, name)
    }
}

fn form(source: Source<'_>) -> SourceForm {
    match source {
        Source::Named(_) => SourceForm::Name,
        Source::Me => SourceForm::Me,
        Source::Parent => SourceForm::Parent,
        Source::Sibling(_) => SourceForm::Sibling,
        Source::Child(_) => SourceForm::Child,
        Source::Screen => SourceForm::Screen,
        Source::Io => SourceForm::Io,
        Source::Grandparent => SourceForm::Grandparent,
        Source::Globals => SourceForm::Globals,
        Source::Other(_) => SourceForm::Other,
    }
}

impl fmt::Debug for Inventory {
    /// The same as [`Display`](fmt::Display), so that a log has no names of files either.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for Inventory {
    /// One line for each number: words of this crate, a tab and digits.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (what, number) in [
            ("files", self.files),
            ("menus", self.menus),
            ("file_bytes_max", self.file_bytes_max as u64),
            ("elements_max", self.elements_max as u64),
            ("depth_max", self.depth_max as u64),
            ("includes_depth", self.includes_depth as u64),
            ("templates", self.templates),
            ("templates_max", self.templates_max),
            ("pictures_named", self.pictures.0),
            ("pictures_there", self.pictures.1),
            ("atlases_named", self.atlases.0),
            ("atlases_there", self.atlases.1),
            ("models_named", self.models.0),
            ("models_there", self.models.1),
            ("menus_with_a_model", self.menus_with_a_model),
            ("sounds_named", self.sounds),
            ("against_xml", self.against_xml),
        ] {
            writeln!(f, "{what}\t{number}")?;
        }
        for ((role, name), of) in &self.names {
            writeln!(
                f,
                "{}\t{name}\tuses {}\tfiles {}\tnumber {}\tentity {}\ttext {}\toperators {}\tempty {}",
                role.word(),
                of.uses,
                of.files,
                of.numbers,
                of.entities,
                of.texts,
                of.operators,
                of.empty
            )?;
        }
        for (what, counts) in [
            ("entity", &self.entities),
            ("refused", &self.refused),
            ("fault", &self.faults),
        ] {
            for (word, number) in counts {
                writeln!(f, "{what}\t{word}\t{number}")?;
            }
        }
        for (form, number) in &self.sources {
            let word = match form {
                SourceForm::Name => "name",
                SourceForm::Me => "me",
                SourceForm::Parent => "parent",
                SourceForm::Sibling => "sibling",
                SourceForm::Child => "child",
                SourceForm::Screen => "screen",
                SourceForm::Io => "io",
                SourceForm::Grandparent => "grandparent",
                SourceForm::Globals => "globals",
                SourceForm::Other => "other",
            };
            writeln!(f, "src\t{word}\t{number}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
