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

/// So many names may come before those that nothing uses are looked for.
const MORE_NAMES: usize = 1024;

/// Every name that a tree uses, once.
#[derive(Clone)]
pub(crate) struct Names {
    ids: HashMap<Arc<str>, NameId>,
    texts: Vec<Arc<str>>,
    /// The number of the same name in lower case.
    folded: Vec<NameId>,
    /// The numbers of names that went.
    free: Vec<NameId>,
    /// With so many names it is time to let those go that nothing uses.
    most: usize,
}

impl Names {
    pub fn new() -> Self {
        let mut names = Self {
            ids: HashMap::new(),
            texts: Vec::new(),
            folded: Vec::new(),
            free: Vec::new(),
            most: MORE_NAMES,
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
        let text: Arc<str> = name.into();
        let id = self.free.pop().unwrap_or_else(|| {
            let id = NameId(u32::try_from(self.texts.len()).unwrap_or(u32::MAX));
            self.texts.push(Arc::clone(&text));
            self.folded.push(id);
            id
        });
        self.texts[id.0 as usize] = Arc::clone(&text);
        self.folded[id.0 as usize] = folded.unwrap_or(id);
        self.ids.insert(text, id);
        id
    }

    /// How many names there are.
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// Whether so many names came that some may be of no use any more.
    pub fn are_many(&self) -> bool {
        self.len() >= self.most
    }

    /// Lets every name go that is none of these, except those of the format. One that stays keeps its form in lower
    /// case. The next time to look is when there are twice as many, so looking costs little for each name that comes.
    pub fn keep(&mut self, used: &[NameId]) {
        let mut stays = vec![false; self.texts.len()];
        stays[..TRAITS.len()].fill(true);
        for name in used {
            stays[name.0 as usize] = true;
            stays[self.folded(*name).0 as usize] = true;
        }
        let nothing: Arc<str> = "".into();
        self.free.clear();
        for (id, _) in (0..).map(NameId).zip(stays).filter(|(_, stays)| !stays) {
            let text = std::mem::replace(&mut self.texts[id.0 as usize], Arc::clone(&nothing));
            // One that went before has no text, and a name can be empty.
            if self.find(&text) == Some(id) {
                self.ids.remove(&text);
            }
            self.free.push(id);
        }
        self.most = 2 * self.len() + MORE_NAMES;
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

/// The traits of one tile by their names, in the order of the file.
#[derive(Debug, Clone, Default)]
pub(crate) struct TraitList {
    /// The name as it is written, and the trait.
    all: Vec<(NameId, u32)>,
    /// Where each stands, once there are too many to look at one after the other.
    places: Option<Box<Places>>,
}

/// The places of traits by their names.
#[derive(Debug, Clone, Default)]
struct Places {
    written: HashMap<NameId, usize>,
    /// The first one of those that differ only in upper and lower case.
    folded: HashMap<NameId, usize>,
}

impl TraitList {
    /// With more traits than this the places are kept.
    const FEW: usize = 32;

    pub fn iter(&self) -> impl Iterator<Item = (NameId, u32)> {
        self.all.iter().copied()
    }

    /// The place of the trait with this name: as it is written, else in upper and lower case alike.
    ///
    /// Elements are told apart by case (C1), and a path of a script does not
    /// (`specs/mcm/menu-protocol.md`), so the exact name goes first.
    pub fn find(&self, name: NameId, names: &Names) -> Option<usize> {
        let folded = names.folded(name);
        if let Some(places) = &self.places {
            let written = places.written.get(&name);
            return written.or_else(|| places.folded.get(&folded)).copied();
        }
        let mut all = self.all.iter();
        all.position(|(has, _)| *has == name).or_else(|| {
            let mut all = self.all.iter();
            all.position(|(has, _)| names.folded(*has) == folded)
        })
    }

    /// The trait at a place.
    pub fn at(&self, place: usize) -> u32 {
        self.all[place].1
    }

    /// Puts a trait at the end and says where that is.
    pub fn push(&mut self, name: NameId, slot: u32, names: &Names) -> usize {
        let place = self.all.len();
        self.all.push((name, slot));
        if place >= Self::FEW {
            let new = if self.places.is_some() { place } else { 0 };
            let places = self.places.get_or_insert_default();
            for (at, (name, _)) in self.all.iter().enumerate().skip(new) {
                places.written.insert(*name, at);
                places.folded.entry(names.folded(*name)).or_insert(at);
            }
        }
        place
    }

    /// Gives a trait a name that differs from its own at most in upper and lower case.
    pub fn rename(&mut self, place: usize, name: NameId) {
        let old = std::mem::replace(&mut self.all[place].0, name);
        if let Some(places) = &mut self.places {
            places.written.remove(&old);
            places.written.insert(name, place);
        }
    }
}

/// What a trait is worth that is not given: "mostly 0 or the empty text" `[documented]` (C6). That goes for the font too, and a
/// text with font 0 is drawn with font 1 (C15, C62). The ones that are not 0 are what a plain file needs to be seen at all: a tile is
/// shown, solid, white and in its own size `[hypothesis]`.
pub(crate) fn standard(name: NameId) -> Value {
    const VISIBLE: NameId = NameId::of_format("visible");
    const ALPHA: NameId = NameId::of_format("alpha");
    const RED: NameId = NameId::of_format("red");
    const GREEN: NameId = NameId::of_format("green");
    const BLUE: NameId = NameId::of_format("blue");
    const BRIGHTNESS: NameId = NameId::of_format("brightness");
    const ZOOM: NameId = NameId::of_format("zoom");
    const JUSTIFY: NameId = NameId::of_format("justify");
    const STRING: NameId = NameId::of_format("string");
    const FILE: NameId = NameId::of_format("filename");
    const ATLAS: NameId = NameId::of_format("texatlas");
    match name {
        VISIBLE => true.into(),
        ALPHA | RED | GREEN | BLUE | BRIGHTNESS => Value::Number(255.0),
        ZOOM => Value::Number(100.0),
        JUSTIFY => Value::Word(Word::Other("left".into(), None)),
        STRING | FILE | ATLAS => Value::nothing(),
        // Nobody says whether one of the file's own is a number or a text. The empty text counts as 0 too, and a text that copies
        // it shows nothing.
        name if !name.is_of_format() => Value::nothing(),
        _ => Value::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use super::{MORE_NAMES, NameId, Names, TraitList, standard};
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
    fn a_name_that_nothing_uses_goes_and_its_number_is_used_again() {
        let mut names = Names::new();
        let format = names.len();
        let kept = names.id("_Kept");
        let empty = names.id("");
        for at in 0..MORE_NAMES {
            names.id(&format!("_{at}"));
        }
        assert!(names.are_many());
        for used in [&[kept, empty][..], &[kept, empty], &[kept]] {
            names.keep(used);
            // The name, and the same one in lower case.
            assert_eq!(names.len(), format + used.len() + 1);
            assert!(!names.are_many());
            assert_eq!(names.find("_Kept"), Some(kept));
            assert_eq!(names.find_folded("_KEPT"), Some(names.folded(kept)));
            assert_eq!(names.find("").is_some(), used.contains(&empty));
            assert_eq!((names.find("_7"), names.find("x").is_some()), (None, true));
        }
        let all = names.texts.len();
        let new = names.id("_New");
        assert_eq!((&**names.text(new), names.texts.len()), ("_New", all));
        assert_eq!(names.text(names.folded(new)).as_ref(), "_new");
    }

    #[test]
    fn many_traits_are_found_like_few() {
        let mut names = Names::new();
        let mut list = TraitList::default();
        for at in 0..100_usize {
            for name in [format!("_Trait{at}"), format!("_trait{at}")] {
                let name = names.id(&name);
                let place = list.push(name, name.0, &names);
                assert_eq!(list.find(name, &names), Some(place));
            }
            for of in 0..=at {
                let written = names.id(&format!("_trait{of}"));
                assert_eq!(list.find(written, &names), Some(2 * of + 1));
                let other = names.id(&format!("_TRAIT{of}"));
                assert_eq!(list.find(other, &names), Some(2 * of));
            }
            let gone = names.id(&format!("_trait{}", at + 1));
            assert_eq!(list.find(gone, &names), None);
        }
        for at in 0..100 {
            let name = names.id(&format!("_TRAIT{at}"));
            let old = names.id(&format!("_Trait{at}"));
            list.rename(2 * at, name);
            assert_eq!(list.find(name, &names), Some(2 * at));
            assert_eq!(list.find(old, &names), Some(2 * at));
        }
    }

    #[test]
    fn a_trait_that_nobody_gave_is_mostly_nothing() {
        assert_eq!(standard(NameId::of_format("x")), Value::Number(0.0));
        assert_eq!(standard(NameId::of_format("string")), "".into());
        assert_eq!(standard(NameId::of_format("font")), Value::Number(0.0));
        assert!(standard(NameId::of_format("visible")).holds());
    }
}
