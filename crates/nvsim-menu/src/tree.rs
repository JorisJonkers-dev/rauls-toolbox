// SPDX-License-Identifier: GPL-3.0-only

//! The tiles of one menu: how they are made, how rows come and go, and how values are set.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use nvdata_menu::{MenuDoc, Object};

use crate::look::{Around, Seen};
use crate::names::{NameId, Names, TraitList, standard};
use crate::pattern;
use crate::pattern::{Maker, Pattern, TraitPattern, Wanted, Words, Work};
use crate::settle::{Mark, Settled};
use crate::value::Value;

/// How large a tree may become and how long it may work. The numbers are aims of this engine and say nothing about the
/// original games.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeLimits {
    /// Tiles, traits and steps together, rows included. What templates hold is counted by itself, up to the same number:
    /// a file or a piece that would go beyond it is refused, and a row never is for it.
    /// A trait that a step reads and that nobody gave comes on top, so there can be twice as many at most.
    pub parts: usize,
    /// Rows from one template at one time.
    pub rows: usize,
    /// How deep tiles may lie in each other.
    pub depth: usize,
    /// How often a trait that depends on itself is worked out in one settle.
    pub rounds: usize,
    /// Steps in one settle. What is left over then is done in the next one. A trait that was begun is worked out to its
    /// end, and so are traits that depend on each other, with all their rounds.
    pub steps: usize,
}

impl Default for TreeLimits {
    fn default() -> Self {
        Self {
            parts: 200_000,
            rows: 2_000,
            depth: 128,
            rounds: 8,
            steps: 200_000,
        }
    }
}

/// What a tree is made with, beside the file.
#[derive(Clone, PartialEq)]
pub struct Setup {
    /// The width and the height of the screen in the units of menu files (C28). Which they are for a window is not known
    /// yet, so the standard size is only one to begin with.
    pub screen: (f32, f32),
    /// Where the random numbers begin. The same number gives the same ones.
    pub seed: u64,
    /// Numbers for words of the program, by the name of the word. True and false have theirs already.
    pub words: Words,
    /// The numbers of the fonts that there are. Any other number is font 1 `[documented]` (C15, C31).
    pub fonts: Vec<u16>,
    /// The number of the first child in a path such as `list/*:0`. Its pages count both from 0 and from 1
    /// (`specs/script/xnvse-ui.md`, C5); 0 is `[hypothesis]`.
    pub first_child: usize,
    /// The limits.
    pub limits: TreeLimits,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            screen: (1280.0, 960.0),
            seed: 1,
            words: Words::new(),
            fonts: (1..=8).collect(),
            first_child: 0,
            limits: TreeLimits::default(),
        }
    }
}

impl fmt::Debug for Setup {
    /// The words by their number: here and in the other types of this crate `Debug` gives numbers and lengths, so that no
    /// text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            screen,
            seed,
            words,
            fonts,
            first_child,
            limits,
        } = self;
        let words = words.len();
        write!(
            f,
            "Setup(screen {screen:?}, seed {seed}, {words} words, fonts {fonts:?}, first child {first_child}, {limits:?})"
        )
    }
}

/// A tile of one tree. When the tile is taken away, its id names nothing any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TileId {
    pub(crate) slot: u32,
    generation: u32,
}

/// Why nothing was put into a tree. The tree is as it was before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeProblem {
    /// The document is a piece and no menu.
    NoMenu,
    /// The tile is not there, or not any more.
    NoTile,
    /// No template has this name.
    NoTemplate,
    /// The template holds nothing that can be shown.
    EmptyTemplate,
    /// The template has as many rows as it may have.
    TooManyRows,
    /// The tree would have more tiles, traits and steps than it may have.
    TooManyParts,
    /// Tiles would lie deeper in each other than they may.
    TooDeep,
}

impl std::error::Error for TreeProblem {}

impl fmt::Display for TreeProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoMenu => "the file holds a piece and no menu",
            Self::NoTile => "the tile is not there",
            Self::NoTemplate => "no template has this name",
            Self::EmptyTemplate => "the template holds nothing that can be shown",
            Self::TooManyRows => "the template has as many rows as it may have",
            Self::TooManyParts => "the menu would have too many parts",
            Self::TooDeep => "tiles would lie too deep in each other",
        })
    }
}

/// The place that stands for no tile and no trait.
pub(crate) const NONE: u32 = u32::MAX;
/// The tile that has the size of the screen as its traits (C20).
pub(crate) const SCREEN: u32 = 0;
/// The tile that has the values that scripts set as its traits (C20).
pub(crate) const IO: u32 = 1;
/// The menu itself.
pub(crate) const MENU: u32 = 2;

pub(crate) const WIDTH: NameId = NameId::of_format("width");
pub(crate) const HEIGHT: NameId = NameId::of_format("height");

#[derive(Debug, Clone)]
pub(crate) struct Tile {
    generation: u32,
    pub alive: bool,
    pub kind: Object,
    pub name: Option<NameId>,
    pub parent: u32,
    pub children: Vec<u32>,
    pub traits: TraitList,
    /// The name of the template that it is a row of.
    row_of: Option<NameId>,
    /// The other tiles that the template made beside it. They go with the row.
    with_it: Vec<TileId>,
    /// How many parts it counts for, without the tiles in it.
    parts: usize,
    /// Its place when all tiles are counted in the order of the file, each before those in it.
    pub order: u32,
    /// The place after the last tile in it.
    pub end: u32,
    /// Its place among the tiles beside it.
    pub place: u32,
    /// What is seen of it.
    pub seen: Option<Seen>,
    /// What holds for the tiles in it.
    pub around: Around,
    /// What is seen of it has to be worked out again.
    pub stale: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct Trait {
    pub tile: u32,
    pub name: NameId,
    /// Its place among the traits of the tile.
    pub place: usize,
    pub value: Value,
    /// Somebody gave it: the file, a script or the program. Otherwise it is only there because another trait reads it.
    pub given: bool,
    pub work: Option<Arc<Work>>,
    pub links: Vec<Link>,
    /// Something that it is worked out from has changed.
    pub touched: bool,
    /// It was already named as part of a circle.
    pub named: bool,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Link {
    pub wanted: Wanted,
    /// The trait that is meant, or [`NONE`].
    pub to: u32,
}

#[derive(Debug, Clone)]
struct Template {
    content: Arc<Pattern>,
    rows: usize,
}

/// The tiles of one menu.
///
/// It is made from a [`MenuDoc`]. Values are set, rows come and go, and [`settle`](Self::settle) works out what depends
/// on a change and says which tiles look different now. It belongs to what one player sees and not to the simulation: it
/// is never saved, hashed or sent.
#[derive(Clone)]
pub struct TileTree {
    pub(crate) names: Names,
    pub(crate) tiles: Vec<Tile>,
    free_tiles: Vec<u32>,
    pub(crate) traits: Vec<Trait>,
    free_traits: Vec<u32>,
    templates: HashMap<NameId, Template>,
    /// How many parts the templates hold.
    template_parts: usize,
    pub(crate) words: Words,
    pub(crate) fonts: Vec<u16>,
    pub(crate) first_child: usize,
    pub(crate) limits: TreeLimits,
    pub(crate) chance: u64,
    parts: usize,
    /// Tiles came or went since the links were made.
    pub(crate) links_old: bool,
    /// For each trait the place in `users` where those begin that read it.
    pub(crate) users_from: Vec<u32>,
    pub(crate) users: Vec<u32>,
    /// Traits that may have to be worked out, among others that no longer have to.
    pub(crate) touched: Vec<u32>,
    pub(crate) stale: Vec<u32>,
    pub(crate) marks: Vec<Mark>,
    pub(crate) search: u32,
    /// What the next settle will say.
    pub(crate) settled: Settled,
    pub(crate) pointed: Option<TileId>,
    pub(crate) clicked: Vec<TileId>,
    /// The tile with the values that all menus share.
    pub(crate) globals: Option<u32>,
    /// A tile for each other menu of which this one reads something. They are in no tile, and nobody sees them.
    beside: Vec<u32>,
}

impl fmt::Debug for TileTree {
    /// Only how much there is, so that no text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tiles = self.tiles.iter().filter(|tile| tile.alive).count();
        let traits = self.traits.len() - self.free_traits.len();
        write!(
            f,
            "TileTree({tiles} tiles, {traits} traits, {} parts, {} templates of {} parts, {} names, {} traits touched)",
            self.parts,
            self.templates.len(),
            self.template_parts,
            self.names.len(),
            self.touched.len()
        )
    }
}

impl TileTree {
    /// Makes the tiles of a menu. Nothing is worked out before the first [`settle`](Self::settle).
    ///
    /// # Errors
    ///
    /// The document is no menu, or it or its templates have more parts than a tree may have.
    pub fn build(doc: &MenuDoc, setup: &Setup) -> Result<Self, TreeProblem> {
        Self::build_with(doc, None, setup)
    }

    /// Makes the tiles of a menu, and puts the values into it that all menus share, out of the file that has them. Tiles read
    /// them with `globals()` (C45). They are those of its first tile.
    ///
    /// # Errors
    ///
    /// Those of [`build`](Self::build), for either document.
    pub fn build_with(
        doc: &MenuDoc,
        globals: Option<&MenuDoc>,
        setup: &Setup,
    ) -> Result<Self, TreeProblem> {
        let menu = doc.menu().ok_or(TreeProblem::NoMenu)?;
        let mut tree = Self {
            names: Names::new(),
            tiles: Vec::new(),
            free_tiles: Vec::new(),
            traits: Vec::new(),
            free_traits: Vec::new(),
            templates: HashMap::new(),
            template_parts: 0,
            words: setup.words.clone(),
            fonts: setup.fonts.clone(),
            first_child: setup.first_child,
            limits: setup.limits.clone(),
            chance: setup.seed.max(1),
            parts: 0,
            links_old: true,
            users_from: Vec::new(),
            users: Vec::new(),
            touched: Vec::new(),
            stale: Vec::new(),
            marks: Vec::new(),
            search: 0,
            settled: Settled::default(),
            pointed: None,
            clicked: Vec::new(),
            globals: None,
            beside: Vec::new(),
        };
        for place in [SCREEN, IO] {
            let slot = tree.new_tile(Object::Rect, None, NONE);
            debug_assert_eq!(slot, place);
        }
        tree.set_screen(setup.screen.0, setup.screen.1);
        // They come first, because a step finds one of a series (C55) among the names that are known.
        let globals = globals.map(|doc| tree.maker().content(doc.top(), Object::Rect));
        let pattern = tree.maker().tile(menu, Object::Menu);
        tree.check(pattern.parts, std::slice::from_ref(&pattern), NONE)?;
        tree.check_templates(&pattern)?;
        let slot = tree.put(&pattern, NONE);
        debug_assert_eq!(slot, MENU);
        if let Some(globals) = globals {
            let made = tree.put_in(MENU, &globals)?;
            tree.globals = made.first().and_then(|tile| tree.slot(*tile));
        }
        Ok(tree)
    }

    fn maker(&mut self) -> Maker<'_> {
        Maker {
            names: &mut self.names,
            words: &self.words,
        }
    }

    /// The tile of the menu itself.
    #[must_use]
    pub fn menu(&self) -> TileId {
        self.id(MENU)
    }

    /// Whether the tile is still there.
    #[must_use]
    pub fn is_there(&self, tile: TileId) -> bool {
        self.slot(tile).is_some()
    }

    /// What kind of thing the tile is.
    #[must_use]
    pub fn kind(&self, tile: TileId) -> Option<Object> {
        self.slot(tile).map(|slot| self.tile(slot).kind)
    }

    /// The name of the tile as the file writes it, without the blanks around it.
    #[must_use]
    pub fn name(&self, tile: TileId) -> Option<&str> {
        let name = self.tile(self.slot(tile)?).name?;
        Some(self.names.text(name))
    }

    /// The tile around this one; none for the menu.
    #[must_use]
    pub fn parent(&self, tile: TileId) -> Option<TileId> {
        let parent = self.tile(self.slot(tile)?).parent;
        (parent != NONE).then(|| self.id(parent))
    }

    /// The tiles directly in this one, in their order.
    pub fn children(&self, tile: TileId) -> impl Iterator<Item = TileId> {
        self.slot(tile)
            .into_iter()
            .flat_map(|slot| &self.tile(slot).children)
            .map(|child| self.id(*child))
    }

    /// How many tiles, traits and steps there are.
    #[must_use]
    pub fn parts(&self) -> usize {
        self.parts
    }

    /// Changes the size of the screen, in the units of menu files.
    pub fn set_screen(&mut self, width: f32, height: f32) {
        self.set_slot(SCREEN, WIDTH, width.into());
        self.set_slot(SCREEN, HEIGHT, height.into());
    }

    /// Sets another trait of the screen, such as `cropx`. The files of both games read some, and what gives them is the
    /// program (C48).
    ///
    /// Returns whether it was set: the tree has room for a trait that is new.
    pub fn set_of_the_screen(&mut self, name: &str, value: Value) -> bool {
        self.set_named(SCREEN, name, value)
    }

    /// Sets one of the values that all menus share, as the program does.
    ///
    /// Returns whether it was set: the tree was [built with](Self::build_with) them, and has room for one that is new.
    pub fn set_shared(&mut self, name: &str, value: Value) -> bool {
        self.globals
            .is_some_and(|globals| self.set_named(globals, name, value))
    }

    /// What this menu reads of other menus: the name of the menu and that of the trait, in lower case. The menus of a game
    /// stand beside each other, so `sibling(Name)` at the menu itself is another one (C73).
    #[must_use]
    pub fn reads_beside(&self) -> Vec<(String, String)> {
        let text = |name: NameId| self.names.text(name).to_ascii_lowercase();
        let of_the_menu = self.tile(MENU).traits.iter();
        let links = of_the_menu.flat_map(|(_, slot)| &self.traits[slot as usize].links);
        let mut all: Vec<_> = links
            .filter_map(|link| match link.wanted.tile {
                pattern::From::Sibling(name) => Some((text(name), text(link.wanted.of_trait))),
                _ => None,
            })
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// Sets a trait of another menu, for the traits of this one that read it (C73).
    ///
    /// Returns whether it was set: the tree has room for it.
    pub fn set_beside(&mut self, menu: &str, name: &str, value: Value) -> bool {
        let is_it = |tree: &Self, slot: u32| {
            let own = tree.tile(slot).name.map(|name| tree.names.text(name));
            own.is_some_and(|own| own.eq_ignore_ascii_case(menu))
        };
        let there = self.beside.iter().copied().find(|slot| is_it(self, *slot));
        let slot = match there {
            Some(slot) => slot,
            None if self.parts >= self.limits.parts => return false,
            None => {
                let own = self.new_name(menu);
                let slot = self.new_tile(Object::Rect, Some(own), NONE);
                self.beside.push(slot);
                slot
            }
        };
        self.set_named(slot, name, value)
    }

    /// Sets a value that files read with `io()` `[documented]` (C20). The file need not declare it.
    ///
    /// Returns whether it was set: the tree has room for a value that is new.
    pub fn set_io(&mut self, name: &str, value: Value) -> bool {
        self.set_named(IO, name, value)
    }

    /// Sets a trait of a tile, as the program does. It is there afterwards also when the file does not have it. Whatever
    /// reads it follows at the next [`settle`](Self::settle).
    ///
    /// A trait that operators work out keeps the value until something that it is worked out from changes
    /// `[hypothesis]`.
    ///
    /// Returns whether it was set: the tile is there, and the tree has room for a trait that is new.
    pub fn set(&mut self, tile: TileId, name: &str, value: Value) -> bool {
        self.slot(tile)
            .is_some_and(|slot| self.set_named(slot, name, value))
    }

    fn set_named(&mut self, tile: u32, name: &str, value: Value) -> bool {
        let name = match self.find_name_on(tile, name) {
            Some(name) => name,
            // A name that finds no room is not kept either.
            None if self.parts >= self.limits.parts => return false,
            None => {
                self.forget_names();
                self.new_name(name)
            }
        };
        self.set_slot(tile, name, value)
    }

    /// The value of a trait that somebody gave, worked out if need be.
    #[must_use]
    pub fn value(&mut self, tile: TileId, name: &str) -> Option<Value> {
        self.work_out();
        let slot = self.slot(tile)?;
        let found = self.find_trait(slot, self.find_name_on(slot, name)?)?;
        let found = &self.traits[found as usize];
        found.given.then(|| found.value.clone())
    }

    /// Makes a tile from a template and puts it into `into`, after the tiles that are there `[documented]` (C24). It has
    /// the name that the template gives it, or `name`.
    ///
    /// When the template holds several objects, all are made. The first one is the row, and the others go with it when it
    /// is taken away `[hypothesis]`.
    ///
    /// # Errors
    ///
    /// Why no row was made.
    pub fn row(
        &mut self,
        template: &str,
        into: TileId,
        name: Option<&str>,
    ) -> Result<TileId, TreeProblem> {
        let into = self.slot(into).ok_or(TreeProblem::NoTile)?;
        self.forget_names();
        let key = self
            .names
            .find_folded(template.trim())
            .ok_or(TreeProblem::NoTemplate)?;
        let found = self.templates.get(&key).ok_or(TreeProblem::NoTemplate)?;
        if found.content.inside.is_empty() {
            return Err(TreeProblem::EmptyTemplate);
        }
        if found.rows >= self.limits.rows {
            return Err(TreeProblem::TooManyRows);
        }
        let content = Arc::clone(&found.content);
        self.check(content.parts, &content.inside, into)?;
        for (name, template) in &content.templates {
            self.keep_template(*name, template);
        }
        let made: Vec<_> = content
            .inside
            .iter()
            .map(|inside| self.put(inside, into))
            .collect();
        let row = made[0];
        self.tile_mut(row).with_it = made[1..].iter().map(|slot| self.id(*slot)).collect();
        // Traits that stand in the template itself are for the row, which can have its own instead [hypothesis].
        for of_trait in &content.traits {
            if self.find_trait(row, of_trait.name).is_none() {
                self.add_trait(row, of_trait);
            }
        }
        if let Some(name) = name {
            let name = self.names.id(name.trim());
            self.tile_mut(row).name = Some(name);
        }
        self.tile_mut(row).row_of = Some(key);
        if let Some(template) = self.templates.get_mut(&key) {
            template.rows += 1;
        }
        Ok(self.id(row))
    }

    /// Puts a piece into a tile, as the functions of scripts do `[documented]` (C27). Traits at its top become traits of
    /// that tile, and count instead of those that it has.
    ///
    /// # Errors
    ///
    /// Why nothing was put in.
    pub fn insert(&mut self, into: TileId, piece: &MenuDoc) -> Result<Vec<TileId>, TreeProblem> {
        let into = self.slot(into).ok_or(TreeProblem::NoTile)?;
        self.forget_names();
        let content = self.maker().content(piece.top(), Object::Rect);
        self.put_in(into, &content)
    }

    fn put_in(&mut self, into: u32, content: &Pattern) -> Result<Vec<TileId>, TreeProblem> {
        self.check(content.parts, &content.inside, into)?;
        self.check_templates(content)?;
        for (name, template) in &content.templates {
            self.keep_template(*name, template);
        }
        for of_trait in &content.traits {
            self.change_trait(into, of_trait);
        }
        let made: Vec<_> = content
            .inside
            .iter()
            .map(|inside| self.put(inside, into))
            .collect();
        Ok(made.into_iter().map(|slot| self.id(slot)).collect())
    }

    /// Takes a tile away with everything in it. The menu itself stays.
    ///
    /// Returns whether the tile was there.
    pub fn remove(&mut self, tile: TileId) -> bool {
        let Some(slot) = self.slot(tile).filter(|slot| *slot != MENU) else {
            return false;
        };
        let mut gone = vec![slot];
        let with_it = std::mem::take(&mut self.tile_mut(slot).with_it);
        gone.extend(with_it.into_iter().filter_map(|tile| self.slot(tile)));
        for slot in &gone {
            self.tile_mut(*slot).alive = false;
        }
        let parent = self.tile(slot).parent;
        let mut beside = std::mem::take(&mut self.tile_mut(parent).children);
        beside.retain(|child| self.tile(*child).alive);
        self.tile_mut(parent).children = beside;
        while let Some(slot) = gone.pop() {
            let id = self.id(slot);
            let tile = self.tile_mut(slot);
            tile.alive = false;
            tile.generation = tile.generation.wrapping_add(1);
            gone.append(&mut tile.children);
            let traits = std::mem::take(&mut tile.traits);
            let (parts, row_of) = (tile.parts, tile.row_of.take());
            if tile.seen.take().is_some() {
                self.settled.changed.push(id);
                self.settled.order = true;
            }
            self.parts -= parts;
            for (_, of_trait) in traits.iter() {
                self.free_trait(of_trait);
            }
            if let Some(template) = row_of.and_then(|name| self.templates.get_mut(&name)) {
                template.rows = template.rows.saturating_sub(1);
            }
            self.free_tiles.push(slot);
        }
        self.links_old = true;
        true
    }

    /// Whether tiles have room in the tile `into`, with so many parts together.
    fn check(&self, parts: usize, tiles: &[Pattern], into: u32) -> Result<(), TreeProblem> {
        fn depth(tiles: &[Pattern]) -> usize {
            let depths = tiles.iter().map(|tile| 1 + depth(&tile.inside));
            depths.max().unwrap_or(0)
        }
        if self.parts + parts > self.limits.parts {
            return Err(TreeProblem::TooManyParts);
        }
        if self.ancestors(into).count() + depth(tiles) > self.limits.depth {
            return Err(TreeProblem::TooDeep);
        }
        Ok(())
    }

    /// Whether there is room for the templates of a pattern, before any of them is kept.
    fn check_templates(&self, pattern: &Pattern) -> Result<(), TreeProblem> {
        /// The templates that are kept with the pattern: of two with one name the last one.
        fn list<'p>(pattern: &'p Pattern, into: &mut HashMap<NameId, &'p Pattern>) {
            let templates = pattern.templates.iter();
            into.extend(templates.map(|(name, template)| (*name, &**template)));
            for inside in &pattern.inside {
                list(inside, into);
            }
        }
        let mut new = HashMap::new();
        if pattern.template_parts > 0 {
            list(pattern, &mut new);
        }
        let more: usize = new.values().map(|template| template.all_parts()).sum();
        let old = new.keys().filter_map(|name| self.templates.get(name));
        let less: usize = old.map(|old| old.content.all_parts()).sum();
        if more > 0 && self.template_parts - less + more > self.limits.parts {
            return Err(TreeProblem::TooManyParts);
        }
        Ok(())
    }

    /// Lets the names go that nothing uses any more, when so many came that it is worth the search. No name may be held
    /// outside the tree then.
    fn forget_names(&mut self) {
        if !self.names.are_many() {
            return;
        }
        let mut used = Vec::new();
        for tile in self.tiles.iter().filter(|tile| tile.alive) {
            used.extend(tile.name);
            used.extend(tile.row_of);
        }
        for found in self.traits.iter().filter(|found| found.tile != NONE) {
            used.push(found.name);
            for link in &found.links {
                used.push(link.wanted.of_trait);
                used.extend(link.wanted.tile.name());
            }
        }
        for (name, template) in &self.templates {
            used.push(*name);
            template.content.names(&mut used);
        }
        self.names.keep(&used);
    }

    /// The tile itself, the one around it, and so on up to the menu.
    pub(crate) fn ancestors(&self, slot: u32) -> impl Iterator<Item = u32> {
        std::iter::successors((slot != NONE).then_some(slot), |slot| {
            let parent = self.tile(*slot).parent;
            (parent != NONE).then_some(parent)
        })
    }

    /// Makes the tiles of a pattern. The caller has checked the limits.
    fn put(&mut self, pattern: &Pattern, into: u32) -> u32 {
        let slot = self.new_tile(pattern.kind, pattern.name, into);
        for of_trait in &pattern.traits {
            self.add_trait(slot, of_trait);
        }
        for (name, template) in &pattern.templates {
            self.keep_template(*name, template);
        }
        for inside in &pattern.inside {
            self.put(inside, slot);
        }
        slot
    }

    /// Keeps a template by its name. Of two with one name the last one counts, as of two tiles (C20) `[hypothesis]`.
    ///
    /// One that stands in another template is kept with the first row of that one. It is counted there and here, which is
    /// more than it holds and never less.
    fn keep_template(&mut self, name: NameId, content: &Arc<Pattern>) {
        let old = self.templates.get(&name);
        self.template_parts -= old.map_or(0, |old| old.content.all_parts());
        self.template_parts += content.all_parts();
        self.templates
            .entry(name)
            .and_modify(|template| template.content = Arc::clone(content))
            .or_insert_with(|| Template {
                content: Arc::clone(content),
                rows: 0,
            });
    }

    fn new_tile(&mut self, kind: Object, name: Option<NameId>, parent: u32) -> u32 {
        let mut tile = Tile {
            generation: 0,
            alive: true,
            kind,
            name,
            parent,
            children: Vec::new(),
            traits: TraitList::default(),
            row_of: None,
            with_it: Vec::new(),
            parts: 1,
            order: 0,
            end: 0,
            place: 0,
            seen: None,
            around: Around::default(),
            stale: true,
        };
        let slot = if let Some(slot) = self.free_tiles.pop() {
            tile.generation = self.tile(slot).generation;
            *self.tile_mut(slot) = tile;
            slot
        } else {
            self.tiles.push(tile);
            u32::try_from(self.tiles.len() - 1).unwrap_or(NONE)
        };
        if parent != NONE {
            self.tile_mut(parent).children.push(slot);
        }
        self.parts += 1;
        self.links_old = true;
        self.stale.push(slot);
        slot
    }

    /// Gives a tile a trait of a pattern, beside those that it has.
    fn add_trait(&mut self, tile: u32, pattern: &TraitPattern) {
        let slot = self.new_trait(tile, pattern.name, pattern.value.clone(), true);
        self.follow_pattern(slot, pattern);
    }

    /// Gives a tile a trait of a pattern instead of the one that it has by this name.
    pub(crate) fn change_trait(&mut self, tile: u32, pattern: &TraitPattern) {
        let Some(place) = self.tile(tile).traits.find(pattern.name, &self.names) else {
            return self.add_trait(tile, pattern);
        };
        let traits = &mut self.tile_mut(tile).traits;
        traits.rename(place, pattern.name);
        let slot = traits.at(place);
        self.touch_users(slot);
        let found = &mut self.traits[slot as usize];
        found.name = pattern.name;
        found.value.clone_from(&pattern.value);
        found.given = true;
        found.touched = false;
        found.named = false;
        let steps = found.work.take().map_or(0, |work| work.size());
        self.parts -= steps;
        self.tile_mut(tile).parts -= steps;
        self.follow_pattern(slot, pattern);
    }

    /// Gives a trait the steps of a pattern.
    fn follow_pattern(&mut self, slot: u32, pattern: &TraitPattern) {
        let steps = pattern.work.as_ref().map_or(0, |work| work.size());
        let links = pattern.sources.iter().map(|wanted| Link {
            wanted: *wanted,
            to: NONE,
        });
        let made = &mut self.traits[slot as usize];
        made.work.clone_from(&pattern.work);
        made.links = links.collect();
        let tile = made.tile;
        if pattern.work.is_some() {
            self.touch(slot);
        }
        self.parts += steps;
        self.tile_mut(tile).parts += steps;
        self.links_old = true;
        self.look_again(tile, pattern.name);
    }

    pub(crate) fn new_trait(&mut self, tile: u32, name: NameId, value: Value, given: bool) -> u32 {
        let free = self.free_traits.pop();
        let slot = free.unwrap_or_else(|| u32::try_from(self.traits.len()).unwrap_or(NONE));
        let of = &mut self.tiles[tile as usize];
        of.parts += 1;
        let place = of.traits.push(name, slot, &self.names);
        self.parts += 1;
        let made = Trait {
            tile,
            name,
            place,
            value,
            given,
            work: None,
            links: Vec::new(),
            touched: false,
            named: false,
        };
        match self.traits.get_mut(slot as usize) {
            Some(free) => *free = made,
            None => self.traits.push(made),
        }
        slot
    }

    fn free_trait(&mut self, slot: u32) {
        self.touch_users(slot);
        let gone = &mut self.traits[slot as usize];
        gone.tile = NONE;
        gone.links = Vec::new();
        gone.work = None;
        gone.touched = false;
        gone.value = Value::ZERO;
        self.free_traits.push(slot);
    }

    fn set_slot(&mut self, tile: u32, name: NameId, value: Value) -> bool {
        // Whoever makes a value by hand can put anything into it.
        let value = match value {
            Value::Number(number) => number.into(),
            value => value,
        };
        let Some(slot) = self.find_trait(tile, name) else {
            if self.parts >= self.limits.parts {
                return false;
            }
            // Nothing can read it yet: a link to it would have made it.
            self.new_trait(tile, name, value, true);
            self.look_again(tile, name);
            return true;
        };
        if self.traits[slot as usize].work.is_some() {
            // A change that came before this one counts before it.
            self.work_out();
        }
        let found = &mut self.traits[slot as usize];
        found.given = true;
        found.touched = false;
        if found.value != value {
            found.value = value;
            self.touch_users(slot);
        }
        self.look_again(tile, name);
        true
    }

    /// Marks a trait as one that has to be worked out.
    pub(crate) fn touch(&mut self, slot: u32) {
        let found = &mut self.traits[slot as usize];
        if !found.touched && found.tile != NONE {
            found.touched = true;
            self.touched.push(slot);
        }
    }

    /// Marks every trait that reads this one, as far as links are made.
    fn touch_users(&mut self, slot: u32) {
        for at in self.users_of(slot) {
            self.touch(self.users[at]);
        }
    }

    /// The places in the list of users of a trait.
    pub(crate) fn users_of(&self, slot: u32) -> std::ops::Range<usize> {
        let slot = slot as usize;
        match (self.users_from.get(slot), self.users_from.get(slot + 1)) {
            (Some(from), Some(to)) => *from as usize..*to as usize,
            _ => 0..0,
        }
    }

    /// Marks a tile whose look may be another one, because one of the traits that the program knows changed. It finds one
    /// also when the file writes the name in upper case.
    pub(crate) fn look_again(&mut self, tile: u32, name: NameId) {
        if self.names.folded(name).is_of_format() {
            self.make_stale(tile);
        }
    }

    /// Marks a tile whose look has to be worked out again.
    pub(crate) fn make_stale(&mut self, tile: u32) {
        if !self.tile(tile).stale {
            self.tile_mut(tile).stale = true;
            self.stale.push(tile);
        }
    }

    pub(crate) fn tile(&self, slot: u32) -> &Tile {
        &self.tiles[slot as usize]
    }

    pub(crate) fn tile_mut(&mut self, slot: u32) -> &mut Tile {
        &mut self.tiles[slot as usize]
    }

    pub(crate) fn id(&self, slot: u32) -> TileId {
        TileId {
            slot,
            generation: self.tile(slot).generation,
        }
    }

    pub(crate) fn slot(&self, tile: TileId) -> Option<u32> {
        let found = self.tiles.get(tile.slot as usize)?;
        (found.alive && found.generation == tile.generation).then_some(tile.slot)
    }

    /// The trait of a tile with this name, as [`TraitList::find`] finds it.
    pub(crate) fn find_trait(&self, tile: u32, name: NameId) -> Option<u32> {
        let traits = &self.tile(tile).traits;
        traits.find(name, &self.names).map(|place| traits.at(place))
    }

    /// The value of a trait, or its standard value.
    pub(crate) fn worth(&self, tile: u32, name: NameId) -> Value {
        self.find_trait(tile, name).map_or_else(
            || standard(name),
            |slot| self.traits[slot as usize].value.clone(),
        )
    }

    /// The name of a trait that a tile does not have yet: one of the format has the name of the format, however a script
    /// writes it.
    fn new_name(&mut self, name: &str) -> NameId {
        let name = self.names.id(name);
        let folded = self.names.folded(name);
        if folded.is_of_format() { folded } else { name }
    }

    /// The name under which a tile has a trait.
    pub(crate) fn find_name_on(&self, tile: u32, name: &str) -> Option<NameId> {
        let name = self
            .names
            .find(name)
            .or_else(|| self.names.find_folded(name))?;
        self.find_trait(tile, name)
            .map(|slot| self.traits[slot as usize].name)
    }
}
