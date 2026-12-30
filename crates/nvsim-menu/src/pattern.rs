// SPDX-License-Identifier: GPL-3.0-only

//! From the elements of a file to what tiles are made from.
//!
//! A pattern is made once. The menu is one tile from its pattern, and a template is a pattern from which every row is
//! made, so a thousand rows share the steps of their traits.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use nvdata_menu::{Content, Element, Kind, Object, Operator, Source};

use crate::names::{NameId, Names, standard};
use crate::value::{Value, Word};

/// One tile with everything in it.
#[derive(Debug)]
pub(crate) struct Pattern {
    pub kind: Object,
    /// The name as it is written.
    pub name: Option<NameId>,
    pub traits: Vec<TraitPattern>,
    pub inside: Vec<Pattern>,
    /// The templates that stand in it, by their names in lower case.
    pub templates: Vec<(NameId, Arc<Pattern>)>,
    /// How many tiles, traits and steps it makes.
    pub parts: usize,
    /// How many the templates in it have, those in templates too.
    pub template_parts: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct TraitPattern {
    pub name: NameId,
    /// Its value when nothing works it out, and until then.
    pub value: Value,
    pub work: Option<Arc<Work>>,
    pub sources: Arc<[Wanted]>,
}

/// How a trait is worked out: a value to begin with, and one step after the other (C19).
#[derive(Debug, PartialEq)]
pub(crate) struct Work {
    pub start: Operand,
    pub steps: Vec<(Operator, Operand)>,
}

/// What a step works with.
#[derive(Debug, PartialEq)]
pub(crate) enum Operand {
    /// The operator is empty.
    Nothing,
    Plain(Value),
    /// The trait of another tile: the place in the list of sources.
    Source(usize),
    /// Operators in the operator, which are worked out first (C19).
    Work(Box<Work>),
    /// One of the traits of another tile whose names differ in the number at their end: the value so far says which one
    /// (C55). Each number with its place in the list of sources.
    Series(Vec<(u16, usize)>),
}

/// A trait of another tile as the file names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Wanted {
    pub tile: From,
    pub of_trait: NameId,
}

/// The forms of a source (C20). Names are in lower case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum From {
    Named(NameId),
    Me,
    Parent,
    Before,
    /// The first tile directly inside.
    Inside,
    Sibling(NameId),
    Child(NameId),
    Screen,
    Io,
    Grandparent,
    Globals,
}

impl From {
    /// The name of the tile, for the forms that have one.
    pub fn name(self) -> Option<NameId> {
        match self {
            Self::Named(name) | Self::Sibling(name) | Self::Child(name) => Some(name),
            Self::Me
            | Self::Parent
            | Self::Before
            | Self::Inside
            | Self::Screen
            | Self::Io
            | Self::Grandparent
            | Self::Globals => None,
        }
    }
}

/// The traits that one trait reads, each once.
#[derive(Default)]
struct Sources {
    all: Vec<Wanted>,
    places: HashMap<Wanted, usize>,
}

impl Sources {
    /// The place of a source, a new one when it was not there.
    fn place(&mut self, wanted: Wanted) -> usize {
        *self.places.entry(wanted).or_insert_with(|| {
            self.all.push(wanted);
            self.all.len() - 1
        })
    }
}

/// The highest number at the end of a name that a step looks for. The files of the games go up to 26.
const MOST_IN_A_SERIES: u16 = 99;

/// The numbers that somebody gave to words of the program, by the name of the word.
pub(crate) type Words = HashMap<String, f32>;

pub(crate) struct Maker<'a> {
    pub names: &'a mut Names,
    pub words: &'a Words,
}

impl Maker<'_> {
    /// The pattern of an object and everything in it.
    pub fn tile(&mut self, element: Element<'_>, kind: Object) -> Pattern {
        let mut pattern = self.content(element.children(), kind);
        // The blanks around a name do not count, here and where a source or a path names the tile [hypothesis].
        pattern.name = element.called().map(|name| self.names.id(name.trim()));
        pattern
    }

    /// A pattern without a name from the elements that stand in it.
    pub fn content<'e>(
        &mut self,
        elements: impl Iterator<Item = Element<'e>> + Clone,
        kind: Object,
    ) -> Pattern {
        // A step finds those that end in a number by their names, and they may stand behind it.
        for element in elements.clone() {
            if element.name().ends_with(|last: char| last.is_ascii_digit()) {
                self.names.id(element.name());
            }
        }
        let mut pattern = Pattern {
            kind,
            name: None,
            traits: Vec::new(),
            inside: Vec::new(),
            templates: Vec::new(),
            parts: 1,
            template_parts: 0,
        };
        let mut places = HashMap::new();
        for element in elements {
            match element.kind() {
                Kind::Object(Object::Template) => {
                    // Without a name nothing can ask for it.
                    if let Some(name) = element.called() {
                        let name = self.names.id(name.trim());
                        let name = self.names.folded(name);
                        let content = self.content(element.children(), Object::Template);
                        pattern.template_parts += content.all_parts();
                        pattern.templates.push((name, Arc::new(content)));
                    }
                }
                Kind::Object(kind) => {
                    let inside = self.tile(element, kind);
                    pattern.parts += inside.parts;
                    pattern.template_parts += inside.template_parts;
                    pattern.inside.push(inside);
                }
                Kind::Trait => {
                    let (made, steps) = self.of_trait(element);
                    pattern.parts += 1 + steps;
                    // The last one counts (C6).
                    match places.entry(made.name) {
                        Entry::Occupied(old) => pattern.traits[*old.get()] = made,
                        Entry::Vacant(new) => {
                            new.insert(pattern.traits.len());
                            pattern.traits.push(made);
                        }
                    }
                }
                Kind::Operator(_) | Kind::Unknown => {}
            }
        }
        pattern
    }

    /// A trait, and how many steps work it out.
    fn of_trait(&mut self, element: Element<'_>) -> (TraitPattern, usize) {
        let name = self.names.id(element.name());
        let mut sources = Sources::default();
        let mut steps = 0;
        let operand = self.operand(element, &mut sources, &mut steps);
        let (value, work) = match operand {
            // An empty element says nothing, so the trait has its standard value.
            Operand::Nothing => (standard(name), None),
            Operand::Plain(value) => (value, None),
            Operand::Work(work) => (standard(name), Some(*work)),
            // A trait with the attributes of an operator reads the other one like a copy [hypothesis].
            source @ (Operand::Source(_) | Operand::Series(_)) => (
                standard(name),
                Some(Work {
                    start: source,
                    steps: Vec::new(),
                }),
            ),
        };
        let made = TraitPattern {
            name,
            value,
            work: work.map(Arc::new),
            sources: sources.all.into(),
        };
        (made, steps)
    }

    /// What an element is worth: a source or its content, and then the operators in it. An element with both a source
    /// and a content takes the source `[hypothesis]`.
    fn operand(
        &mut self,
        element: Element<'_>,
        sources: &mut Sources,
        count: &mut usize,
    ) -> Operand {
        let start = match self.source(element) {
            Some(wanted) => Operand::Source(sources.place(wanted)),
            None => self.value(element.content()),
        };
        let mut steps = Vec::new();
        for child in element.children() {
            let Kind::Operator(operator) = child.kind() else {
                continue;
            };
            *count += 1;
            let with = self.series(child, sources, count);
            let with = with.unwrap_or_else(|| self.operand(child, sources, count));
            let rounds = matches!(
                operator,
                Operator::Floor | Operator::Ceil | Operator::Round | Operator::Abs
            );
            let is_first = steps.is_empty() && matches!(start, Operand::Nothing);
            if rounds && is_first && !matches!(with, Operand::Nothing) {
                // Nothing is there yet that it could round, so it is its own content (C75).
                *count += 1;
                steps.push((Operator::Copy, with));
                steps.push((operator, Operand::Nothing));
            } else {
                steps.push((operator, with));
            }
        }
        if steps.is_empty() {
            start
        } else {
            Operand::Work(Box::new(Work { start, steps }))
        }
    }

    /// What a step reads whose trait ends in `_`: the traits with that name and a number behind it, of which the value so
    /// far chooses one `[observed]` (C55). They are looked for among the names of the step's own tile and of those around
    /// it, where the files of both games have them.
    fn series(
        &mut self,
        step: Element<'_>,
        sources: &mut Sources,
        count: &mut usize,
    ) -> Option<Operand> {
        let name = step.of_trait()?.trim();
        if name.len() < 2 || !name.ends_with('_') {
            return None;
        }
        let tile = self.source(step)?.tile;
        let name = name.to_ascii_lowercase();
        let mut series = Vec::new();
        for number in 0..=MOST_IN_A_SERIES {
            if let Some(of_trait) = self.names.find(&format!("{name}{number}")) {
                series.push((number, sources.place(Wanted { tile, of_trait })));
            }
        }
        *count += series.len();
        Some(Operand::Series(series))
    }

    /// The trait that an element reads. Without `src` it is one of the element itself `[hypothesis]`; without `trait`
    /// nothing says which one, so there is none.
    fn source(&mut self, element: Element<'_>) -> Option<Wanted> {
        let of_trait = element.of_trait().map(str::trim)?;
        if of_trait.is_empty() {
            return None;
        }
        let mut name = |name: &str| {
            let id = self.names.id(name);
            self.names.folded(id)
        };
        let tile = match element.source().unwrap_or(Source::Me) {
            Source::Named(tile) | Source::Other(tile) => From::Named(name(tile)),
            Source::Me => From::Me,
            Source::Parent => From::Parent,
            Source::Sibling(None) => From::Before,
            Source::Sibling(Some(tile)) => From::Sibling(name(tile)),
            Source::Child(None) => From::Inside,
            Source::Child(Some(tile)) => From::Child(name(tile)),
            Source::Screen => From::Screen,
            Source::Io => From::Io,
            Source::Grandparent => From::Grandparent,
            Source::Globals => From::Globals,
        };
        let of_trait = self.names.id(of_trait);
        Some(Wanted { tile, of_trait })
    }

    fn value(&self, content: Content<'_>) -> Operand {
        Operand::Plain(match content {
            Content::Empty => return Operand::Nothing,
            Content::Number(number, written) => {
                // A number that is written otherwise than it would be shown keeps its text: a name can be 007.
                let number = Value::Number(number);
                if *number.text() == *written {
                    number
                } else {
                    written.into()
                }
            }
            Content::Text(text) => text.into(),
            Content::Entity("true") => true.into(),
            Content::Entity("false") => false.into(),
            Content::Entity(name) => {
                let number = self.words.get(name).copied();
                let number = number.filter(|number| number.is_finite());
                Value::Word(Word::Other(name.into(), number))
            }
        })
    }
}

impl Pattern {
    /// How many parts it has with everything in the templates in it.
    pub fn all_parts(&self) -> usize {
        self.parts + self.template_parts
    }

    /// Lists every name that it uses.
    pub fn names(&self, into: &mut Vec<NameId>) {
        into.extend(self.name);
        for of_trait in &self.traits {
            into.push(of_trait.name);
            for wanted in &*of_trait.sources {
                into.push(wanted.of_trait);
                into.extend(wanted.tile.name());
            }
        }
        for inside in &self.inside {
            inside.names(into);
        }
        for (name, template) in &self.templates {
            into.push(*name);
            template.names(into);
        }
    }
}

impl Work {
    /// How many steps there are, those in steps included.
    pub fn size(&self) -> usize {
        let inside = |operand: &Operand| match operand {
            Operand::Work(work) => work.size(),
            _ => 0,
        };
        self.steps
            .iter()
            .map(|(_, operand)| 1 + inside(operand))
            .sum::<usize>()
            + inside(&self.start)
    }
}
