// SPDX-License-Identifier: GPL-3.0-only

//! The tiles of one menu that is open: they get the values of the parts of ours, and are worked out.

mod draw;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use nvdata_menu::MenuDoc;
use nvsim_menu::{Settled, Setup, TileId, TileTree, TreeProblem, Value, What, Zoom};

use super::art::Art;
use super::{find, letters};
use crate::arrange::Asked;
use crate::bindings::{Binding, Bound, Row, Rows, Sets, word_of};
use crate::model::NodeId;
use crate::parts::Kind;
use crate::texts::Texts;

pub use draw::Placing;

/// How high the screen is in the units of a menu file. That it is the same on every screen, and that the width follows the
/// shape, is a `[hypothesis]` (C29 of `specs/menus/menu-files.md`).
const HIGH: f32 = 960.0;
/// How often a menu is worked out until nothing in it changes any more: the size of a text follows the text, and other
/// tiles follow the size.
const ROUNDS: usize = 8;

/// The words with which the parts begin that are tiles of the file and no parts of ours.
pub const TILE: &str = "tile ";

/// A tile that the player can click and that no part of ours is bound to, such as one that a mod adds.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    /// The name of the button for it in the menu of ours.
    pub node: NodeId,
    /// What is on it.
    pub text: String,
    /// The list whose entries it stands between. It is one of them then, because the way down in a list leads past everything
    /// else.
    pub list: Option<NodeId>,
    tile: TileId,
}

/// The rows of a list.
#[derive(Debug)]
struct Made {
    into: TileId,
    /// The parts that they are for, each with its template.
    of: Vec<(NodeId, String)>,
    rows: Vec<TileId>,
    /// Whether the template says nothing about where a row stands, so that each goes below the one before.
    stacks: bool,
    /// How far they are up from where they would stand.
    down: f32,
}

/// A part of ours and its tile.
#[derive(Debug, Clone)]
struct Held<'b> {
    /// Nothing for a tile whose part the menu does not have now. It is not seen then.
    part: Option<usize>,
    tile: TileId,
    sets: &'b Sets,
}

/// A list of ours and what is seen of it.
#[derive(Debug, Clone, Copy)]
struct Area {
    list: usize,
    into: TileId,
}

/// What came of joining the parts with the tiles.
#[derive(Debug, Default)]
pub struct Filled<'b> {
    held: Vec<Held<'b>>,
    areas: Vec<Area>,
    /// The parts of the binding that have no tile in the file although the binding names one, and whether each is needed.
    pub missing: Vec<(String, bool)>,
}

/// Whether a tile was clicked, for as long as the file has to know it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Clicked {
    #[default]
    No,
    /// Nobody has seen yet what follows from it.
    Now,
    Seen,
}

/// The tiles of a menu that is open.
#[derive(Debug)]
pub struct Face {
    tree: TileTree,
    binding: Arc<Binding>,
    rows: BTreeMap<NodeId, Made>,
    /// The tiles whose size this engine gives, because it is that of their letters.
    measured: HashSet<(TileId, &'static str)>,
    /// The tiles that know the size of their picture.
    sized: HashMap<TileId, [u32; 2]>,
    /// The part that has the focus, and whether the file shows that by itself.
    lit: Option<(NodeId, bool)>,
    /// What can be clicked and is no part of ours.
    added: Vec<Added>,
    /// The tile of each part of the last arrangement.
    tiles: BTreeMap<NodeId, TileId>,
    clicked: Clicked,
}

/// The screen in the units of a menu file, and how many of them one of the theme is.
pub fn units(screen: [f32; 2]) -> ([f32; 2], f32) {
    let [wide, high] = screen.map(|length| length.max(1.0));
    ([HIGH * wide / high, HIGH], HIGH / high)
}

impl Face {
    pub fn new(doc: &MenuDoc, binding: Arc<Binding>) -> Result<Self, TreeProblem> {
        Ok(Self {
            tree: TileTree::build(doc, &Setup::default())?,
            binding,
            rows: BTreeMap::new(),
            measured: HashSet::new(),
            sized: HashMap::new(),
            lit: None,
            added: Vec::new(),
            tiles: BTreeMap::new(),
            clicked: Clicked::No,
        })
    }

    pub const fn tree(&self) -> &TileTree {
        &self.tree
    }

    /// How many rows the lists have.
    pub fn rows(&self) -> usize {
        self.rows.values().map(|made| made.rows.len()).sum()
    }

    /// What can be clicked and is no part of ours, as the last arrangement found it.
    pub fn added(&self) -> &[Added] {
        &self.added
    }

    /// Gives the tiles the values of the parts, makes the rows of the lists, and works everything out.
    pub fn fill<'b>(
        &mut self,
        binding: &'b Binding,
        asked: &Asked<'_>,
        art: &mut Art<'_>,
    ) -> Filled<'b> {
        let (screen, unit) = units(asked.screen);
        self.tree.set_screen(screen[0], screen[1]);
        let mut filled = Filled::default();
        for bound in &binding.parts {
            self.bind(bound, asked, &mut filled);
        }
        for rows in &binding.lists {
            let parts = asked.tree.parts().iter().enumerate();
            let lists = parts.filter(|(_, part)| {
                matches!(part.kind, Kind::List { .. } | Kind::Tabs { .. })
                    && rows.is(part.id.as_str())
            });
            let mut is_there = false;
            for (list, _) in lists.filter(|(list, _)| asked.tree.is_shown(*list)) {
                is_there = true;
                if !self.make(rows, list, asked, &mut filled) {
                    filled.missing.push((rows.part.clone(), rows.needed));
                }
            }
            if !is_there && rows.into.is_none() {
                filled.missing.push((rows.part.clone(), rows.needed));
            }
        }
        // The rows of a page that is not shown any more would be seen beside the others, or behind them.
        let parts = asked.tree.parts();
        let is_shown = |list: &NodeId| {
            let mut areas = filled.areas.iter();
            areas.any(|area| parts[area.list].id == *list)
        };
        let gone: Vec<_> = self
            .rows
            .keys()
            .filter(|list| !is_shown(list))
            .cloned()
            .collect();
        for list in gone {
            self.take_away(&list);
        }
        self.settle(art);
        self.stand_the_rows(asked, unit);
        self.settle(art);
        self.point(asked, &filled, art);
        filled
    }

    fn bind<'b>(&mut self, bound: &'b Bound, asked: &Asked<'_>, filled: &mut Filled<'b>) {
        let part = asked.tree.find(&bound.part.as_str().into());
        let menu = self.tree.menu();
        let tile = bound.tile.as_deref();
        let Some(tile) = tile.and_then(|path| find::tile(&self.tree, menu, path)) else {
            filled.missing.push((bound.part.clone(), bound.needed));
            return;
        };
        if let Some(part) = part {
            self.give(asked, part, tile, &bound.sets);
        }
        filled.held.push(Held {
            part,
            tile,
            sets: &bound.sets,
        });
    }

    /// Makes the rows of a list, or takes those that are there. Says whether the file has everything for it.
    fn make<'b>(
        &mut self,
        rows: &'b Rows,
        list: usize,
        asked: &Asked<'_>,
        filled: &mut Filled<'b>,
    ) -> bool {
        let menu = self.tree.menu();
        let into = rows.into.as_deref();
        let Some(into) = into.and_then(|path| find::tile(&self.tree, menu, path)) else {
            return false;
        };
        let parts = asked.tree.parts();
        let id = &parts[list].id;
        let mut of: Vec<(usize, &Row)> = Vec::new();
        for &child in &parts[list].children {
            let word = word_of(&parts[child].kind);
            let Some(row) = rows.rows.get(word).or_else(|| rows.rows.get("any")) else {
                return false;
            };
            of.push((child, row));
        }
        let names = of
            .iter()
            .map(|(child, row)| (parts[*child].id.clone(), row.template.clone()));
        let names: Vec<_> = names.collect();
        let is_as_before = self
            .rows
            .get(id)
            .is_some_and(|made| made.into == into && made.of == names);
        if !is_as_before && !self.make_again(id, into, names) {
            return false;
        }
        let Some(made) = self.rows.get(id) else {
            return false;
        };
        for (row, (child, of)) in made.rows.clone().into_iter().zip(of) {
            let Some(tile) = find::tile(&self.tree, row, &of.tile) else {
                return false;
            };
            self.give(asked, child, tile, &of.sets);
            filled.held.push(Held {
                part: Some(child),
                tile,
                sets: &of.sets,
            });
        }
        filled.areas.push(Area { list, into });
        true
    }

    fn take_away(&mut self, list: &NodeId) {
        for row in self
            .rows
            .remove(list)
            .into_iter()
            .flat_map(|made| made.rows)
        {
            self.tree.remove(row);
        }
        self.measured.retain(|(tile, _)| self.tree.is_there(*tile));
        self.sized.retain(|tile, _| self.tree.is_there(*tile));
        self.lit = None;
    }

    fn make_again(&mut self, list: &NodeId, into: TileId, of: Vec<(NodeId, String)>) -> bool {
        self.take_away(list);
        let mut rows = Vec::with_capacity(of.len());
        for (_, template) in &of {
            let Ok(row) = self.tree.row(template, into, None) else {
                for row in rows {
                    self.tree.remove(row);
                }
                return false;
            };
            rows.push(row);
        }
        let first = rows.first().copied();
        let stacks = first.is_some_and(|row| self.tree.value(row, "y").is_none());
        let made = Made {
            into,
            of,
            rows,
            stacks,
            down: 0.0,
        };
        self.rows.insert(list.clone(), made);
        true
    }

    /// Gives a tile the values of its part.
    fn give(&mut self, asked: &Asked<'_>, at: usize, tile: TileId, sets: &Sets) {
        let part = &asked.tree.parts()[at];
        let tree = &mut self.tree;
        let mut set = |path: &Option<String>, value: Value| {
            if let Some(path) = path {
                find::set(tree, tile, path, value);
            }
        };
        let yes = |is: bool| Value::Number(if is { 1.0 } else { 0.0 });
        set(&sets.text, part.kind.text().into());
        let writing = asked.writing.filter(|_| asked.focus == Some(at));
        set(
            &sets.value,
            said(&part.kind, asked.texts, writing).as_str().into(),
        );
        set(&sets.amount, amount(&part.kind).into());
        set(
            &sets.on,
            yes(matches!(part.kind, Kind::Switch { on: true, .. })),
        );
        set(&sets.off, yes(part.off || part.locked));
        let chosen = part
            .parent
            .is_some_and(|tabs| asked.tree.is_shown_in(tabs, at));
        set(&sets.chosen, yes(chosen));
    }

    /// Works everything out until it comes to rest, and gives the tiles that changed. The letters and the pictures say how
    /// large they are.
    fn settle(&mut self, art: &mut Art<'_>) -> Vec<TileId> {
        let mut all = Vec::new();
        for _ in 0..ROUNDS {
            let Settled {
                changed,
                unfinished,
                ..
            } = self.tree.settle();
            let mut again = unfinished;
            for &tile in &changed {
                again |= self.measure(tile, art);
            }
            all.extend(changed);
            if !again {
                break;
            }
        }
        all
    }

    /// Tells a tile how large its text or its picture is, and says whether that is new to it.
    fn measure(&mut self, tile: TileId, art: &mut Art<'_>) -> bool {
        let Some(seen) = self.tree.seen(tile) else {
            return false;
        };
        match &seen.what {
            What::Words(words) => {
                let is = [seen.rect.width, seen.rect.height];
                let [wide, high] = letters::extent(words);
                let mut again = false;
                for (name, is, size) in [("width", is[0], wide), ("height", is[1], high)] {
                    // The file can say it by itself.
                    let is_ours = self.measured.contains(&(tile, name))
                        || self.tree.value(tile, name).is_none();
                    if is_ours && (is - size).abs() > 0.01 {
                        self.measured.insert((tile, name));
                        again |= self.tree.set(tile, name, size.into());
                    }
                }
                again
            }
            What::Picture(picture) if matches!(picture.zoom, Zoom::Percent(_)) => {
                let Some(size) = art.size(picture) else {
                    return false;
                };
                if self.sized.insert(tile, size) == Some(size) {
                    return false;
                }
                #[expect(clippy::cast_precision_loss, reason = "no picture is so large")]
                let [wide, high] = size.map(|length| length as f32);
                self.tree.picture_size(tile, wide, high)
            }
            _ => false,
        }
    }

    /// Puts rows that have no place of their own below each other, and moves those of a list that is scrolled.
    fn stand_the_rows(&mut self, asked: &Asked<'_>, unit: f32) {
        for (list, made) in &mut self.rows {
            let scroll = asked.scroll.get(list).copied().unwrap_or_default();
            let down = scroll.down * unit;
            if made.stacks {
                let mut y = -down;
                for &row in &made.rows {
                    let high = high(&self.tree, row);
                    self.tree.set(row, "y", y.into());
                    y += high;
                }
            } else if (made.down - down).abs() > 0.01 {
                // One row can follow the one before it, or say its place by itself.
                let places: Vec<_> = made
                    .rows
                    .iter()
                    .map(|row| self.tree.value(*row, "y").map_or(0.0, |y| y.number()))
                    .collect();
                for (row, y) in made.rows.iter().zip(places) {
                    self.tree.set(*row, "y", (y + made.down - down).into());
                }
            }
            made.down = down;
        }
    }

    /// Puts the pointer on the tile of the part with the focus, and finds out whether the file shows that.
    fn point(&mut self, asked: &Asked<'_>, filled: &Filled<'_>, art: &mut Art<'_>) {
        let focus = asked.focus.map(|part| &asked.tree.parts()[part].id);
        if self.lit.as_ref().map(|(part, _)| part) == focus {
            return;
        }
        for held in filled.held.iter().filter(|held| held.part.is_some()) {
            if let Some(path) = &held.sets.focus {
                find::set(&mut self.tree, held.tile, path, 0.0.into());
            }
        }
        self.tree.point(None);
        self.settle(art);
        self.lit = focus.map(|focus| {
            let held = filled.held.iter().find(|held| held.part == asked.focus);
            let tile = if let Some(held) = held {
                if let Some(path) = &held.sets.focus {
                    find::set(&mut self.tree, held.tile, path, 1.0.into());
                }
                Some(held.tile)
            } else {
                let mut added = self.added.iter();
                added
                    .find(|added| added.node == *focus)
                    .map(|added| added.tile)
            };
            // The tile that hears the pointer can lie in the one that is the part.
            let tile = tile.and_then(|tile| hears(&mut self.tree, tile));
            self.tree.point(tile);
            (focus.clone(), !self.settle(art).is_empty())
        });
    }

    /// The player used a part. Its tile knows it until [`tick`](Self::tick), as the file expects.
    pub fn press(&mut self, part: &NodeId) {
        let tile = self.tiles.get(part).copied();
        let tile = tile.and_then(|tile| hears(&mut self.tree, tile));
        if tile.is_some_and(|tile| self.tree.click(tile).is_some()) {
            self.clicked = Clicked::Now;
        }
    }

    /// Begins a frame. Says whether the menu has to be drawn again.
    pub fn tick(&mut self) -> bool {
        match self.clicked {
            Clicked::No => false,
            Clicked::Now => true,
            Clicked::Seen => {
                self.tree.next_frame();
                self.clicked = Clicked::No;
                true
            }
        }
    }
}

/// The tile that hears the pointer: this one, or the first one in it that does.
fn hears(tree: &mut TileTree, tile: TileId) -> Option<TileId> {
    if is_target(tree, tile) {
        return Some(tile);
    }
    let inside: Vec<_> = tree.children(tile).collect();
    inside.into_iter().find_map(|tile| hears(tree, tile))
}

fn is_target(tree: &mut TileTree, tile: TileId) -> bool {
    tree.value(tile, "target")
        .is_some_and(|value| value.holds())
}

/// How high a row is: as its tile says, or as what is in it.
fn high(tree: &TileTree, row: TileId) -> f32 {
    fn end(tree: &TileTree, tile: TileId) -> f32 {
        let own = tree.seen(tile).map_or(f32::NEG_INFINITY, |seen| {
            if seen.rect.height > 0.0 {
                seen.rect.y + seen.rect.height
            } else {
                f32::NEG_INFINITY
            }
        });
        tree.children(tile)
            .map(|tile| end(tree, tile))
            .fold(own, f32::max)
    }
    let Some(seen) = tree.seen(row) else {
        return 0.0;
    };
    if seen.rect.height > 0.0 {
        seen.rect.height
    } else {
        (end(tree, row) - seen.rect.y).max(0.0)
    }
}

/// The value of a part as the player reads it.
fn said(kind: &Kind, texts: &Texts, writing: Option<&str>) -> String {
    match kind {
        Kind::Switch { on, .. } => if *on { texts.on } else { texts.off }.to_owned(),
        Kind::Slider { value, .. } => value.to_string(),
        Kind::Choice {
            options, chosen, ..
        } => options.get(*chosen).cloned().unwrap_or_default(),
        Kind::Field { value, .. } => match writing {
            Some(writing) => format!("{writing}|"),
            None if value.is_empty() => texts.empty.to_owned(),
            None => value.clone(),
        },
        Kind::Bar { value, most, .. } => format!("{value} / {most}"),
        _ => String::new(),
    }
}

/// How far a number is on its way, from 0 to 1.
fn amount(kind: &Kind) -> f32 {
    let (value, least, most) = match kind {
        Kind::Slider {
            value, least, most, ..
        } => (*value, *least, *most),
        Kind::Bar { value, most, .. } => (*value, 0, *most),
        _ => return 0.0,
    };
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "it is the length of a line on the screen"
    )]
    let share = ((value - least) as f64 / (most - least).max(1) as f64) as f32;
    share.clamp(0.0, 1.0)
}
