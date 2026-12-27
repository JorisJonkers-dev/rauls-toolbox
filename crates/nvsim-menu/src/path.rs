// SPDX-License-Identifier: GPL-3.0-only

//! The paths by which scripts and mods name a tile or a trait.
//!
//! `[documented]` (`specs/script/xnvse-ui.md`, C1 to C3): the name of the menu, the names of the tiles on the way down,
//! and for a trait its name, with slashes between them. A lone asterisk is any tile, and a colon with a number takes
//! that one of several. `specs/script/jip-ui-1.md` adds the short form `Menu#5`, the tile whose id is 5, and the slash
//! in the other direction. Upper and lower case do not matter (`specs/mcm/menu-protocol.md`).

use crate::names::{NameId, Names};
use crate::tree::{MENU, TileId, TileTree};
use crate::value::{Value, equal};

/// The longest path that is looked at, and the longest name of a trait at its end.
const LONGEST: usize = 1024;

const ID: NameId = NameId::of_format("id");

/// One step on the way down.
struct Segment<'a> {
    /// The whole segment, for a tile whose name has a colon.
    whole: &'a str,
    /// The name; none for an asterisk.
    name: Option<&'a str>,
    /// Which one of those with the name, when the path says it.
    number: Option<usize>,
}

impl<'a> Segment<'a> {
    fn of(whole: &'a str) -> Self {
        let numbered = whole
            .rsplit_once(':')
            .and_then(|(name, number)| Some((name, number.parse().ok()?)));
        let (name, number) = match numbered {
            Some((name, number)) => (name, Some(number)),
            None => (whole, None),
        };
        Self {
            whole,
            name: (name != "*").then_some(name),
            number,
        }
    }
}

impl TileTree {
    /// The tile that a path names, such as `Menu/list/*:2` or `Menu#5`.
    ///
    /// Where several tiles fit, the first one is taken from which the rest of the path can be followed `[hypothesis]`.
    #[must_use]
    pub fn find(&self, path: &str) -> Option<TileId> {
        self.find_below(path).map(|slot| self.id(slot))
    }

    /// Reads the trait that a path names, such as `Menu/list/*:2/string`, worked out if need be. Nothing when the path
    /// names no trait that somebody gave; what a function of a script answers then is its own rule
    /// (`specs/script/xnvse-ui.md`, C7).
    #[must_use]
    pub fn read(&mut self, path: &str) -> Option<Value> {
        let (tile, name) = path.rsplit_once(['/', '\\'])?;
        let tile = self.find(tile)?;
        self.value(tile, name.trim())
    }

    /// Sets the trait that a path names, as a script does.
    ///
    /// A trait of the format, and one whose name begins with an underscore, is made when the tile does not have it. Any
    /// other is taken for a slip of the hand `[hypothesis]`.
    ///
    /// Returns whether it was set. A wrong path is no error; it does nothing `[documented]`
    /// (`specs/mcm/menu-protocol.md`).
    pub fn write(&mut self, path: &str, value: Value) -> bool {
        let Some((tile, name)) = path.rsplit_once(['/', '\\']) else {
            return false;
        };
        let name = name.trim();
        let Some(tile) = self.find(tile).filter(|_| name.len() <= LONGEST) else {
            return false;
        };
        let known = name.starts_with('_')
            || self
                .names
                .find_folded(name)
                .is_some_and(NameId::is_of_format)
            || self.find_name_on(tile.slot, name).is_some();
        known && self.set(tile, name, value)
    }

    /// The tile whose id is `number`; of several the first one in the file (C34). A word of the program without a number is no
    /// id that can be asked for: the files of the games have such words there (C52).
    #[must_use]
    pub fn by_id(&self, number: f32) -> Option<TileId> {
        let mut open = vec![MENU];
        while let Some(slot) = open.pop() {
            let id = self.given(slot, ID).and_then(Value::whole_number);
            if id.is_some_and(|id| equal(id, number)) {
                return Some(self.id(slot));
            }
            open.extend(self.tile(slot).children.iter().rev());
        }
        None
    }

    /// The path of a tile, in the form that [`find`](Self::find) takes. A tile that shares its name with others beside it
    /// has its number, and one that no name leads to has its number among all.
    ///
    /// None when the tile is gone, and when no path leads to it: the menu has no name, or the path would be too long.
    #[must_use]
    pub fn path(&self, tile: TileId) -> Option<String> {
        let mut segments = Vec::new();
        for slot in self.ancestors(self.slot(tile)?) {
            let name = self.tile(slot).name;
            if slot == MENU {
                segments.push(self.names.text(name?).to_string());
                break;
            }
            segments.push(self.segment(slot, name)?);
        }
        segments.reverse();
        let path = segments.join("/");
        (self.find(&path) == Some(tile)).then_some(path)
    }

    /// The segment that means a tile and no other one beside it.
    fn segment(&self, slot: u32, name: Option<NameId>) -> Option<String> {
        let parent = self.tile(slot).parent;
        let beside = &self.tile(parent).children;
        let means = |text: &String| {
            let mut fitting = Vec::new();
            self.fitting(parent, &Segment::of(text), &mut fitting);
            fitting == [slot] && !text.contains(['/', '\\'])
        };
        let named = name.and_then(|name| {
            let (text, folded) = (self.names.text(name), self.names.folded(name));
            let mut same = beside.iter().filter(|other| self.has_name(**other, folded));
            let number = same.position(|other| *other == slot)? + self.first_child;
            let mut forms = [text.to_string(), format!("{text}:{number}")].into_iter();
            forms.find(means)
        });
        named.or_else(|| {
            let number = beside.iter().position(|other| *other == slot)? + self.first_child;
            Some(format!("*:{number}")).filter(means)
        })
    }

    fn find_below(&self, path: &str) -> Option<u32> {
        if path.len() > LONGEST {
            return None;
        }
        let mut segments = path.split(['/', '\\']);
        let first = segments.next()?.trim();
        let segments: Vec<_> = segments.map(|text| Segment::of(text.trim())).collect();
        if let Some((menu, number)) = first.rsplit_once('#')
            && let Ok(number) = number.trim().parse()
            && self.is_menu(menu.trim())
        {
            return self.follow_path(self.slot(self.by_id(number)?)?, &segments);
        }
        self.is_menu(first)
            .then(|| self.follow_path(MENU, &segments))?
    }

    fn is_menu(&self, name: &str) -> bool {
        let menu = self.tile(MENU).name;
        menu.is_some_and(|menu| self.names.text(menu).eq_ignore_ascii_case(name))
    }

    /// Follows the segments down from a tile. Each tile stands at one depth, so each is looked at once.
    fn follow_path(&self, from: u32, segments: &[Segment<'_>]) -> Option<u32> {
        let mut open = vec![(from, 0_usize)];
        let mut fitting = Vec::new();
        while let Some((slot, depth)) = open.pop() {
            let Some(segment) = segments.get(depth) else {
                return Some(slot);
            };
            self.fitting(slot, segment, &mut fitting);
            open.extend(fitting.drain(..).rev().map(|child| (child, depth + 1)));
        }
        None
    }

    /// The tiles directly in one that a segment can mean.
    fn fitting(&self, slot: u32, segment: &Segment<'_>, fitting: &mut Vec<u32>) {
        let children = &self.tile(slot).children;
        let named = |name: &str| {
            let name = self.names.find_folded(name);
            children
                .iter()
                .copied()
                .filter(move |child| name.is_some_and(|name| self.has_name(*child, name)))
        };
        // A row can have a name with a colon and a number of its own (specs/script/johnnyguitar-ui.md).
        fitting.extend(named(segment.whole));
        if !fitting.is_empty() {
            return;
        }
        match segment.name {
            None => fitting.extend(children),
            Some(name) => fitting.extend(named(name)),
        }
        if let Some(number) = segment.number {
            // Of those that have the name the one with this number: the entries of a list have one name [hypothesis].
            let one = number
                .checked_sub(self.first_child)
                .and_then(|at| fitting.get(at).copied());
            fitting.clear();
            fitting.extend(one);
        }
    }

    fn has_name(&self, slot: u32, folded: NameId) -> bool {
        let names: &Names = &self.names;
        self.tile(slot)
            .name
            .is_some_and(|name| names.folded(name) == folded)
    }
}
