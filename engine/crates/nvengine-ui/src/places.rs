// SPDX-License-Identifier: GPL-3.0-only

//! Where the parts of a menu are on the screen, and which one is next in a direction.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::NodeId;
use crate::parts::Kind;
use crate::tree::UiTree;

/// A rectangle. Its unit is whatever the renderer uses, as long as it is the same for all.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    /// How far the left side is from that of the screen.
    pub left: f32,
    /// How far the top is from that of the screen.
    pub top: f32,
    /// From the left side to the right one.
    pub width: f32,
    /// From the top to the bottom.
    pub height: f32,
}

impl Rect {
    /// How far the right side is from the left one of the screen.
    #[must_use]
    pub fn right(&self) -> f32 {
        self.left + self.width
    }

    /// How far the bottom is from the top of the screen.
    #[must_use]
    pub fn bottom(&self) -> f32 {
        self.top + self.height
    }

    /// Whether a point is in it.
    #[must_use]
    pub fn has(&self, [x, y]: [f32; 2]) -> bool {
        (self.left..self.right()).contains(&x) && (self.top..self.bottom()).contains(&y)
    }

    /// What this one and the other have in common.
    fn common(&self, other: &Self) -> Option<Self> {
        let (left, top) = (self.left.max(other.left), self.top.max(other.top));
        let common = Self {
            left,
            top,
            width: self.right().min(other.right()) - left,
            height: self.bottom().min(other.bottom()) - top,
        };
        (common.width > 0.0 && common.height > 0.0).then_some(common)
    }

    /// The same one, seen so that what lies in the direction lies to the right.
    fn towards(self, direction: Direction) -> Self {
        let Self {
            left,
            top,
            width,
            height,
        } = self;
        let (along, across) = match direction {
            Direction::Right => ([left, width], [top, height]),
            Direction::Left => ([-self.right(), width], [top, height]),
            Direction::Down => ([top, height], [left, width]),
            Direction::Up => ([-self.bottom(), height], [left, width]),
        };
        Self {
            left: along[0],
            width: along[1],
            top: across[0],
            height: across[1],
        }
    }
}

/// How far a list is scrolled, in the unit of the [`Places`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Scroll {
    /// How much of it is above what is seen.
    pub down: f32,
    /// How much of it is seen.
    pub view: f32,
    /// How much there is.
    pub all: f32,
}

/// Where to go from the part that has the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Up.
    Up,
    /// Down.
    Down,
    /// To the left.
    Left,
    /// To the right.
    Right,
}

impl Direction {
    /// The word of it, as it stands in the value that names where a direction leads.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Where the parts of the menu on top are, as the renderer put them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Places {
    /// The part itself, also when it is scrolled out of its list. Of a page that is its name above.
    pub parts: BTreeMap<NodeId, Rect>,
    /// The line of a slider on which its knob goes.
    pub lines: BTreeMap<NodeId, Rect>,
    /// The arrow of a choice that leads to the word before.
    pub before: BTreeMap<NodeId, Rect>,
    /// How far each list was scrolled when they were there.
    pub scroll: BTreeMap<NodeId, f32>,
}

impl Places {
    /// None is known.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            parts: BTreeMap::new(),
            lines: BTreeMap::new(),
            before: BTreeMap::new(),
            scroll: BTreeMap::new(),
        }
    }

    /// Moves everything in a list down.
    pub(crate) fn shift(&mut self, tree: &UiTree, list: usize, down: f32) {
        if down.abs() < 0.001 {
            return;
        }
        for part in tree.moved_by(list) {
            for places in [&mut self.parts, &mut self.lines, &mut self.before] {
                if let Some(rect) = places.get_mut(&tree.parts()[part].id) {
                    rect.top += down;
                }
            }
        }
    }

    /// The part of a rectangle that can be seen: a list hides what is scrolled out of it. The lists
    /// around the part `within` hide nothing.
    fn seen(&self, tree: &UiTree, part: usize, within: Option<usize>) -> Option<Rect> {
        let parts = tree.parts();
        let mut rect = *self.parts.get(&parts[part].id)?;
        for outer in tree.scrolled_by(part) {
            let same =
                within.is_some_and(|within| tree.scrolled_by(within).any(|one| one == outer));
            if !same {
                rect = rect.common(self.parts.get(&parts[outer].id)?)?;
            }
        }
        Some(rect)
    }

    /// Whether nothing of a part can be seen, because it is scrolled out of its list.
    pub(crate) fn is_hidden(&self, tree: &UiTree, part: usize) -> bool {
        self.parts.contains_key(&tree.parts()[part].id) && self.seen(tree, part, None).is_none()
    }

    /// Whether all of a part can be seen.
    pub(crate) fn is_seen(&self, tree: &UiTree, part: usize) -> bool {
        let rect = self.parts.get(&tree.parts()[part].id);
        rect.is_some_and(|rect| self.seen(tree, part, None).as_ref() == Some(rect))
    }

    /// The part that a player can use at a point.
    pub(crate) fn at(&self, tree: &UiTree, point: [f32; 2]) -> Option<usize> {
        let used = usable(tree).filter(|&part| {
            let rect = self.seen(tree, part, None);
            rect.is_some_and(|rect| rect.has(point))
        });
        // The innermost one comes last.
        used.last()
    }

    /// What can scroll at a point, the innermost one first.
    pub(crate) fn lists_at(&self, tree: &UiTree, point: [f32; 2]) -> Vec<usize> {
        let lists = (0..tree.parts().len()).filter(|&part| {
            let rect = || self.seen(tree, part, None);
            matches!(
                tree.parts()[part].kind,
                Kind::List { .. } | Kind::Tabs { .. }
            ) && tree.is_shown(part)
                && rect().is_some_and(|rect| rect.has(point))
        });
        lists.rev().collect()
    }

    /// Whether the names of these pages stand below each other. Then the way down from a name leads to the next one, and
    /// otherwise into the page.
    pub(crate) fn is_column(&self, tree: &UiTree, tabs: usize) -> bool {
        let place = |part: &usize| self.parts.get(&tree.parts()[*part].id);
        let mut names = tree.parts()[tabs].children.iter().filter_map(place);
        let (first, second) = (names.next(), names.next());
        first
            .zip(second)
            .is_some_and(|(first, second)| second.top >= first.top + first.height / 2.0)
    }

    /// Whether a part begins above another one. When it is in a list, that is what counts, wherever the part is scrolled to.
    pub(crate) fn is_above(&self, tree: &UiTree, part: usize, other: usize) -> bool {
        let top = |part: usize| Some(self.parts.get(&tree.parts()[part].id)?.top);
        // A menu file can have a tile for each name of a page and none around them.
        let area = tree.scrolled_by(part).filter_map(top).last();
        area.or_else(|| top(part))
            .zip(top(other))
            .is_some_and(|(area, other)| area < other)
    }

    /// The part that is next to this one in a direction. What is in the same list comes first, however
    /// far it is scrolled away. When the renderer has not said yet where the parts are, it is the next
    /// one or the one before in the order of reading.
    pub(crate) fn next(&self, tree: &UiTree, from: usize, direction: Direction) -> Option<usize> {
        // A part names the part that a direction leads to, when that is not where it stands.
        let named = tree.parts()[from]
            .leads
            .iter()
            .find(|[way, _]| way.as_str() == direction.word());
        if let Some([_, to]) = named
            && let Some(part) = tree.find(&NodeId::from(to.as_str()))
            && usable(tree).any(|one| one == part)
        {
            return Some(part);
        }
        let Some(mut start) = self.parts.get(&tree.parts()[from].id).copied() else {
            return match direction {
                Direction::Down | Direction::Right => usable(tree).find(|&part| part > from),
                Direction::Up | Direction::Left => {
                    usable(tree).take_while(|&part| part < from).last()
                }
            };
        };
        // From one of the names of pages that stand below each other, up and down lead only to what is straight above or below:
        // the page itself is beside them.
        let parent = tree.parts()[from].parent;
        let is_name = matches!(tree.parts()[from].kind, Kind::Page { .. });
        let is_straight = matches!(direction, Direction::Up | Direction::Down)
            && is_name
            && parent.is_some_and(|tabs| self.is_column(tree, tabs));
        let lists = tree.scrolled_by(from);
        let list_of = |part: usize| tree.scrolled_by(part).next();
        let in_view = usable(tree).filter(|&part| self.seen(tree, part, Some(from)).is_some());
        let shows: BTreeSet<_> = in_view.filter_map(list_of).collect();
        // A list that shows only text now, because its other parts are scrolled away, is there all the
        // same. The one of them that is nearest to what is seen stands for it.
        let scrolled_away = |part: usize| {
            let list = list_of(part).filter(|list| !shows.contains(list))?;
            let view = self.seen(tree, list, Some(from))?;
            let rect = self.parts.get(&tree.parts()[part].id)?;
            let away = (rect.top - view.bottom()).max(view.top - rect.bottom());
            Some((view, 0.001 * away.max(0.0)))
        };
        // The first part of the menu is around all others.
        lists.chain([0]).find_map(|outer| {
            let towards = start.towards(direction);
            let ahead = usable(tree).filter_map(|part| {
                let inside = outer == 0 || tree.scrolled_by(part).any(|one| one == outer);
                if part == from || !inside {
                    return None;
                }
                let seen = self.seen(tree, part, Some(from)).map(|rect| (rect, 0.0));
                let (rect, away) = seen.or_else(|| scrolled_away(part))?;
                if is_straight && (rect.left >= start.right() || rect.right() <= start.left) {
                    return None;
                }
                let away = how_far(&towards, &rect.towards(direction))? + away;
                // To the sides what stands in the same line comes before what is nearer but higher or lower.
                let is_aside = matches!(direction, Direction::Left | Direction::Right)
                    && (rect.top >= start.bottom() || rect.bottom() <= start.top);
                Some((part, is_aside, away))
            });
            let nearest = ahead
                .min_by(|(_, one, near), (_, other, far)| one.cmp(other).then(near.total_cmp(far)));
            // The way out of a list begins at what is seen of the part, or else of the list.
            if let Some(view) = self.parts.get(&tree.parts()[outer].id) {
                start = start.common(view).unwrap_or(*view);
            }
            nearest.map(|(part, ..)| part)
        })
    }
}

/// The parts that can have the focus now, in the order of reading.
pub fn usable(tree: &UiTree) -> impl Iterator<Item = usize> {
    let parts = tree.parts().iter().enumerate();
    parts.filter_map(|(at, _)| (tree.is_used(at) && tree.is_shown(at)).then_some(at))
}

/// How far one rectangle is from another that lies to the right of it, or nothing when it does not. A
/// way to the side counts more than a way ahead, so the focus goes down in a column and does not jump
/// into the one beside it.
fn how_far(from: &Rect, to: &Rect) -> Option<f32> {
    let middle = |rect: &Rect| rect.left + rect.width / 2.0;
    let is_ahead = middle(to) > middle(from) && to.left >= middle(from);
    let ahead = (to.left - from.right()).max(0.0);
    let beside = (to.top - from.bottom())
        .max(from.top - to.bottom())
        .max(0.0);
    // Among those that are straight ahead, the one that begins where this one begins.
    let shifted = (to.top - from.top).abs();
    is_ahead.then_some(ahead + 3.0 * beside + 0.01 * shifted)
}
