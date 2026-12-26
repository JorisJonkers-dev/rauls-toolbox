// SPDX-License-Identifier: GPL-3.0-only

//! The names of tiles and traits as numbers, and what a trait is worth that nobody gave.

use std::collections::HashMap;
use std::sync::Arc;

use nvdata_menu::TRAITS;

use crate::value::{Value, Word};

/// The number of a name. The traits of the format come first, in the order of [`TRAITS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct NameId(u32);

impl NameId {
    /// The number of a trait of the format.
    pub const fn of_format(name: &str) -> Self {
        let mut at = 0;
        while at < TRAITS.len() {
            if same(TRAITS[at].as_bytes(), name.as_bytes()) {
                #[allow(clippy::cast_possible_truncation, reason = "the list is short")]
                return Self(at as u32);
            }
            at += 1;
        }
        panic!("no trait of the format has this name")
    }

    /// Whether the program knows the trait. Any other is only there for the file and for scripts (C8).
    pub fn is_of_format(self) -> bool {
        (self.0 as usize) < TRAITS.len()
    }
}

const fn same(one: &[u8], two: &[u8]) -> bool {
    if one.len() != two.len() {
        return false;
    }
    let mut at = 0;
    while at < one.len() {
        if one[at] != two[at] {
            return false;
        }
        at += 1;
    }
    true
}

/// Every name that a tree uses, once.
#[derive(Debug, Clone)]
pub(crate) struct Names {
    ids: HashMap<Arc<str>, NameId>,
    texts: Vec<Arc<str>>,
    /// The number of the same name in lower case.
    folded: Vec<NameId>,
}

impl Names {
    pub fn new() -> Self {
        let mut names = Self {
            ids: HashMap::new(),
            texts: Vec::new(),
            folded: Vec::new(),
        };
        for name in TRAITS {
            names.id(name);
        }
        names
    }

    /// The number of a name, a new one when it was not there.
    pub fn id(&mut self, name: &str) -> NameId {
        if let Some(id) = self.ids.get(name) {
            return *id;
        }
        let lower = name.to_ascii_lowercase();
        let folded = (lower != name).then(|| self.id(&lower));
        let id = NameId(u32::try_from(self.texts.len()).unwrap_or(u32::MAX));
        let text: Arc<str> = name.into();
        self.ids.insert(Arc::clone(&text), id);
        self.texts.push(text);
        self.folded.push(folded.unwrap_or(id));
        id
    }

    /// The number of a name in lower case, if any tile or trait has it.
    pub fn find_folded(&self, name: &str) -> Option<NameId> {
        self.ids.get(&*name.to_ascii_lowercase()).copied()
    }

    /// The number of a name exactly as it is written.
    pub fn find(&self, name: &str) -> Option<NameId> {
        self.ids.get(name).copied()
    }

    pub fn folded(&self, id: NameId) -> NameId {
        self.folded[id.0 as usize]
    }

    pub fn text(&self, id: NameId) -> &Arc<str> {
        &self.texts[id.0 as usize]
    }
}

/// What a trait is worth that is not given: "mostly 0 or the empty text" `[documented]` (C6), and font 1 (C15). The
/// others that are not 0 are what a plain file needs to be seen at all: a tile is shown, solid, white and in its own
/// size `[hypothesis]`.
pub(crate) fn standard(name: NameId) -> Value {
    const VISIBLE: NameId = NameId::of_format("visible");
    const ALPHA: NameId = NameId::of_format("alpha");
    const RED: NameId = NameId::of_format("red");
    const GREEN: NameId = NameId::of_format("green");
    const BLUE: NameId = NameId::of_format("blue");
    const ZOOM: NameId = NameId::of_format("zoom");
    const FONT: NameId = NameId::of_format("font");
    const JUSTIFY: NameId = NameId::of_format("justify");
    const STRING: NameId = NameId::of_format("string");
    const FILE: NameId = NameId::of_format("filename");
    const ATLAS: NameId = NameId::of_format("texatlas");
    match name {
        VISIBLE => true.into(),
        ALPHA | RED | GREEN | BLUE => Value::Number(255.0),
        ZOOM => Value::Number(100.0),
        FONT => Value::Number(1.0),
        JUSTIFY => Value::Word(Word::Other("left".into(), None)),
        STRING | FILE | ATLAS => "".into(),
        _ => Value::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use super::{NameId, Names, standard};
    use crate::value::Value;

    #[test]
    fn the_traits_of_the_format_have_fixed_numbers() {
        let names = Names::new();
        assert_eq!(names.find("x"), Some(NameId::of_format("x")));
        assert_eq!(names.find("alpha"), Some(NameId::of_format("alpha")));
        assert!(NameId::of_format("zoom").is_of_format());
    }

    #[test]
    fn a_name_is_found_as_written_and_in_lower_case() {
        let mut names = Names::new();
        let id = names.id("_Value");
        assert!(!id.is_of_format());
        assert_eq!(names.id("_Value"), id);
        assert_eq!(names.find("_VALUE"), None);
        assert_eq!(names.find_folded("_VALUE"), Some(names.folded(id)));
        assert_ne!(names.id("_value"), id);
        assert_eq!(&**names.text(id), "_Value");
    }

    #[test]
    fn a_trait_that_nobody_gave_is_mostly_nothing() {
        assert_eq!(standard(NameId::of_format("x")), Value::Number(0.0));
        assert_eq!(standard(NameId::of_format("string")), "".into());
        assert_eq!(standard(NameId::of_format("font")), Value::Number(1.0));
        assert!(standard(NameId::of_format("visible")).holds());
    }
}
