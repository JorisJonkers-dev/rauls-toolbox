// SPDX-License-Identifier: GPL-3.0-only

//! A menu that was checked.

use std::collections::BTreeMap;
use std::fmt;

use crate::model::{MenuId, NodeId, Owner, UiAction, UiModel};
use crate::parts::{ABOUT, BESIDE, CHANGED, FACTS, Kind, LEADS, LOCKED, NOTE, OFF, clean};
use crate::value::{Value, Values};

/// How much a menu can be. A stranger writes the menus of a mod, and none of them stops the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The most parts in a menu.
    pub parts: usize,
    /// The most parts of which each is in the one before.
    pub depth: usize,
    /// The most bytes in one text.
    pub text: usize,
    /// The most bytes in all texts and names of a menu.
    pub all: usize,
    /// The most menus that one owner has open.
    pub menus: usize,
}

impl Limits {
    /// The most bytes in the name of a menu, of a part or of a value.
    pub const NAME: usize = 100;

    /// For the menus of a mod.
    pub const OF_A_MOD: Self = Self {
        parts: 1_000,
        depth: 16,
        text: 4_000,
        all: 200_000,
        menus: 8,
    };

    /// For the menus of the engine. They have rows for the settings of every mod.
    pub const OF_THE_ENGINE: Self = Self {
        parts: 50_000,
        all: 10_000_000,
        ..Self::OF_A_MOD
    };

    /// Those for the menus of this owner.
    #[must_use]
    pub const fn of(owner: &Owner) -> &'static Self {
        match owner {
            Owner::Engine => &Self::OF_THE_ENGINE,
            Owner::Mod(_) => &Self::OF_A_MOD,
        }
    }
}

/// Why something that an owner asked for was not done. What was open stays as it was.
///
/// It is for the run log and not for the mod: in a session only the machine of one player has the menu,
/// so a mod that asks on every machine gets no answer that it could go by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiProblem {
    /// The menu has no parts.
    Empty,
    /// It has more parts than this.
    TooManyParts(usize),
    /// Each of so many parts is in the one before, and this is the first one too many.
    TooDeep(NodeId, usize),
    /// A text or a name in this part is longer than this many bytes.
    TooLong(NodeId, usize),
    /// All texts together have more bytes than this.
    TooMuchText(usize),
    /// This is empty, or it has a letter that cannot be seen.
    BadName(String),
    /// Two parts have this name.
    Twice(NodeId),
    /// The part contains itself.
    ContainsItself(NodeId),
    /// The part is in two others, or twice in one.
    InTwoPlaces(NodeId),
    /// The first one names the second one, and there is none.
    NoSuchPart(NodeId, NodeId),
    /// The part is in no other.
    Loose(NodeId),
    /// A value of this part is missing or wrong.
    BadValue(NodeId, String),
    /// Tabs hold pages and nothing else, and pages are in nothing else.
    PageAndTabs(NodeId),
    /// No menu of this owner with this name is open here.
    NotOpen(MenuId),
    /// The owner has this many menus open, and no more are allowed.
    TooManyMenus(usize),
    /// There is no part with this name to change.
    NothingToChange(NodeId),
}

impl fmt::Display for UiProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("the menu has no parts"),
            Self::TooManyParts(most) => write!(f, "the menu has more than {most} parts"),
            Self::TooDeep(id, most) => {
                write!(f, "part `{id}` is more than {most} parts deep")
            }
            Self::TooLong(id, most) => {
                write!(f, "part `{id}` has a text of more than {most} bytes")
            }
            Self::TooMuchText(most) => write!(f, "the menu has more than {most} bytes of text"),
            Self::BadName(name) => {
                write!(f, "{name:?} is no name: it is empty or cannot be printed")
            }
            Self::Twice(id) => write!(f, "two parts are called `{id}`"),
            Self::ContainsItself(id) => write!(f, "part `{id}` contains itself"),
            Self::InTwoPlaces(id) => write!(f, "part `{id}` is in more than one place"),
            Self::NoSuchPart(id, child) => {
                write!(f, "part `{id}` holds `{child}`, and there is no such part")
            }
            Self::Loose(id) => write!(f, "part `{id}` is in no other part"),
            Self::BadValue(id, why) => write!(f, "part `{id}`: {why}"),
            Self::PageAndTabs(id) => write!(
                f,
                "part `{id}` is a page outside of tabs, or it is in tabs and is no page"
            ),
            Self::NotOpen(menu) => write!(f, "no menu `{menu}` is open"),
            Self::TooManyMenus(most) => write!(f, "{most} menus are open, and that is the most"),
            Self::NothingToChange(id) => write!(f, "there is no part `{id}` to change"),
        }
    }
}

impl std::error::Error for UiProblem {}

/// A part of a [`UiTree`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // each is true or not without the others
pub struct Part {
    /// Its name.
    pub id: NodeId,
    /// What it is.
    pub kind: Kind,
    /// What it is for, for a player who looks at it.
    pub about: Option<String>,
    /// A few letters beside its text, such as how many there are of what it leads to. For a bar they are its value in other
    /// words, such as a share in percent.
    pub note: Option<String>,
    /// Whether its value is another one than at first, so that the player can put it back.
    pub changed: bool,
    /// What else there is to know about it: names with their values.
    pub facts: Vec<[String; 2]>,
    /// The part that a direction leads to, when that is not where it stands: for each way the
    /// word of the direction and the name of the part.
    pub leads: Vec<[String; 2]>,
    /// Whether it is left out where everything is below each other.
    pub beside: bool,
    /// Whether it cannot be used now, and nobody gets to it.
    pub off: bool,
    /// Whether nothing happens with it now, although it can have the focus. So a player hears why.
    pub locked: bool,
    /// What happens when a player uses it.
    pub action: Option<UiAction>,
    /// The part that it is in. The first part has none.
    pub parent: Option<usize>,
    /// The parts in it, in their order.
    pub children: Vec<usize>,
}

impl Part {
    /// Whether it can have the focus. A text cannot, and neither can what is off. Whether a goal can is
    /// asked of the tree, which knows what it stands in: [`UiTree::is_used`].
    #[must_use]
    pub const fn is_used(&self) -> bool {
        !self.off
            && match self.kind {
                Kind::Column { .. }
                | Kind::Row { .. }
                | Kind::List { .. }
                | Kind::Tabs { .. }
                | Kind::Text { .. }
                | Kind::Goal { .. }
                | Kind::Moon { .. }
                | Kind::Spot { .. }
                | Kind::Picture { .. }
                | Kind::Spinner { .. }
                | Kind::Bar { .. } => false,
                Kind::Page { .. }
                | Kind::Button { .. }
                | Kind::Switch { .. }
                | Kind::Slider { .. }
                | Kind::Choice { .. }
                | Kind::Field { .. } => true,
                Kind::Unknown { .. } => self.action.is_some(),
            }
    }
}

/// A menu that was checked: every part is there once and in one other, none is in itself, and every
/// part that this engine knows has its values.
///
/// The parts are numbered in the order in which they are read: each one before those that are in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UiTree {
    parts: Vec<Part>,
}

impl UiTree {
    /// Checks a menu.
    ///
    /// # Errors
    ///
    /// Returns the first [`UiProblem`] that it finds. However large or tangled the menu is, that takes
    /// no more time than a menu at the limits.
    pub fn check(model: &UiModel, limits: &Limits) -> Result<Self, UiProblem> {
        let nodes = &model.nodes;
        if nodes.is_empty() {
            return Err(UiProblem::Empty);
        }
        if nodes.len() > limits.parts {
            return Err(UiProblem::TooManyParts(limits.parts));
        }
        name(model.id.as_str())?;
        let mut left = limits.all;
        let mut at = BTreeMap::new();
        for (index, node) in nodes.iter().enumerate() {
            name(node.id.as_str())?;
            if at.insert(&node.id, index).is_some() {
                return Err(UiProblem::Twice(node.id.clone()));
            }
            let mut weigh = |text: &str| {
                if text.len() > limits.text {
                    return Err(UiProblem::TooLong(node.id.clone(), limits.text));
                }
                // The size of an empty text counts too, or a list of them would weigh nothing.
                let rest = left.checked_sub(text.len() + size_of::<String>());
                left = rest.ok_or(UiProblem::TooMuchText(limits.all))?;
                Ok(())
            };
            weigh(&node.fallback)?;
            weigh(&node.kind.name)?;
            weigh_values(&node.kind.values, &mut weigh)?;
            if let Some(action) = &node.action {
                weigh(&action.target)?;
                weigh_values(&action.args, &mut weigh)?;
            }
        }
        let mut parts: Vec<Part> = Vec::with_capacity(nodes.len());
        // Which nodes have a place. The first one is the menu itself.
        let mut placed = vec![false; nodes.len()];
        placed[0] = true;
        // Which node comes next, in which part, and how many are around it.
        let mut next = vec![(0, None, 1)];
        while let Some((index, parent, depth)) = next.pop() {
            let node = &nodes[index];
            if depth > limits.depth {
                return Err(UiProblem::TooDeep(node.id.clone(), limits.depth));
            }
            let bad = |why| UiProblem::BadValue(node.id.clone(), why);
            let mut kind = Kind::read(node).map_err(bad)?;
            let in_tabs =
                parent.is_some_and(|at: usize| matches!(parts[at].kind, Kind::Tabs { .. }));
            if let (true, Kind::Unknown { text }) = (in_tabs, &kind) {
                let title = text.clone();
                kind = Kind::Page { title };
            }
            if in_tabs != matches!(kind, Kind::Page { .. }) {
                return Err(UiProblem::PageAndTabs(node.id.clone()));
            }
            if let (Kind::Tabs { .. }, None) = (&kind, node.children.first()) {
                return Err(bad("it has no page".to_owned()));
            }
            let part = parts.len();
            if let Some(parent) = parent {
                parts[parent].children.push(part);
            }
            parts.push(Part {
                id: node.id.clone(),
                kind,
                about: node.kind.values.text(ABOUT).map(clean),
                // What is in a part that is off is off too.
                off: node.kind.values.get(OFF) == Some(&Value::Bool(true))
                    || parent.is_some_and(|at| parts[at].off),
                locked: node.kind.values.get(LOCKED) == Some(&Value::Bool(true)),
                note: node.kind.values.text(NOTE).map(clean),
                changed: node.kind.values.get(CHANGED) == Some(&Value::Bool(true)),
                beside: node.kind.values.get(BESIDE) == Some(&Value::Bool(true)),
                facts: pairs(node.kind.values.get(FACTS)),
                leads: pairs(node.kind.values.get(LEADS)),
                action: node.action.clone(),
                parent,
                children: Vec::new(),
            });
            // The last one that is put here is the next one.
            let before = next.len();
            for child in &node.children {
                let no_such = || UiProblem::NoSuchPart(node.id.clone(), child.clone());
                let index = *at.get(child).ok_or_else(no_such)?;
                if std::mem::replace(&mut placed[index], true) {
                    let mut around =
                        std::iter::successors(Some(part), |&at: &usize| parts[at].parent);
                    return Err(if around.any(|at| parts[at].id == *child) {
                        UiProblem::ContainsItself(child.clone())
                    } else {
                        UiProblem::InTwoPlaces(child.clone())
                    });
                }
                next.push((index, Some(part), depth + 1));
            }
            next[before..].reverse();
        }
        if let Some(loose) = placed.iter().position(|placed| !placed) {
            return Err(UiProblem::Loose(nodes[loose].id.clone()));
        }
        Ok(Self {
            parts: with_lists(parts),
        })
    }

    /// Gives a part a value that it has the name for, and reads it again.
    pub(crate) fn set(&mut self, model: &mut UiModel, part: usize, name: &str, value: Value) {
        let part = &mut self.parts[part];
        let node = model.nodes.iter_mut().find(|node| node.id == part.id);
        let node = node.expect("the tree was made from this model");
        let before = node.kind.values.clone();
        node.kind.values.set(name, value);
        match Kind::read(node) {
            Ok(kind) => part.kind = kind,
            Err(_) => node.kind.values = before,
        }
    }

    /// The parts, each before those that are in it.
    #[must_use]
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// The number of the part with this name.
    #[must_use]
    pub fn find(&self, id: &NodeId) -> Option<usize> {
        self.parts.iter().position(|part| part.id == *id)
    }

    /// The parts around this one, from the nearest to the first of the menu.
    pub fn around(&self, part: usize) -> impl Iterator<Item = usize> {
        let parent = |&at: &usize| self.parts[at].parent;
        std::iter::successors(parent(&part), parent)
    }

    /// The parts in this one, and those in them. They stand right after it.
    pub fn inside(&self, outer: usize) -> impl Iterator<Item = usize> {
        let is_in = move |part: &usize| self.around(*part).any(|one| one == outer);
        (outer + 1..self.parts.len()).take_while(is_in)
    }

    /// The parts that scroll this one, from the nearest on: the lists around it, and for the name of a page the tabs that
    /// it is in, because the names can stand below each other and be more than fit.
    pub(crate) fn scrolled_by(&self, part: usize) -> impl Iterator<Item = usize> {
        let parent = self.parts[part].parent;
        self.around(part)
            .filter(move |&outer| match self.parts[outer].kind {
                Kind::List { .. } => true,
                Kind::Tabs { .. } => Some(outer) == parent,
                _ => false,
            })
    }

    /// The parts that move when this one scrolls.
    pub(crate) fn moved_by(&self, outer: usize) -> impl Iterator<Item = usize> {
        self.inside(outer)
            .filter(move |&part| self.scrolled_by(part).any(|one| one == outer))
    }

    /// Whether a part is on the page that is shown. The name of a page that is not shown is there to
    /// see, so the page itself counts as shown.
    #[must_use]
    pub fn is_shown(&self, part: usize) -> bool {
        let mut inner = part;
        self.around(part).all(|outer| {
            let page = std::mem::replace(&mut inner, outer);
            page == part || self.is_shown_in(outer, page)
        })
    }

    /// Whether a part shows this one of those in it.
    #[must_use]
    pub fn is_shown_in(&self, outer: usize, inner: usize) -> bool {
        let outer = &self.parts[outer];
        match outer.kind {
            Kind::Tabs { shown, .. } => outer.children.get(shown) == Some(&inner),
            _ => true,
        }
    }

    /// Whether the part at `at` can have the focus. A goal can when it stands in a list: a list scrolls, so
    /// the directions alone reach every goal and move the list, and what has the focus is seen. In anything
    /// else a goal cannot: what is not in a list does not scroll, so a goal that has no room would have the
    /// focus without being seen.
    #[must_use]
    pub fn is_used(&self, at: usize) -> bool {
        let part = &self.parts[at];
        if let Kind::Goal { .. } = part.kind {
            let in_a_list = part
                .parent
                .is_some_and(|parent| matches!(self.parts[parent].kind, Kind::List { .. }));
            return !part.off && in_a_list;
        }
        part.is_used()
    }
}

/// Names with their values, out of a list in which each name comes before its value.
fn pairs(value: Option<&Value>) -> Vec<[String; 2]> {
    let Some(Value::Texts(all)) = value else {
        return Vec::new();
    };
    let (pairs, _) = all.as_chunks::<2>();
    pairs
        .iter()
        .map(|pair| pair.each_ref().map(clean))
        .collect()
}

/// A menu that says nothing about scrolling is all there all the same, on a small screen too. A page
/// without a list gets one around all that is on it, so that what is beside the pages stays in its place.
/// A menu that has no list after that is one.
fn with_lists(parts: Vec<Part>) -> Vec<Part> {
    let is_list = |part: &Part| matches!(part.kind, Kind::List { .. });
    let mut has_list = vec![false; parts.len()];
    for at in (1..parts.len()).rev() {
        if let Some(parent) = parts[at].parent {
            has_list[parent] |= has_list[at] || is_list(&parts[at]);
        }
    }
    let mut all: Vec<Part> = Vec::with_capacity(parts.len());
    // Where the parts that are in each one go.
    let mut holds = Vec::with_capacity(parts.len());
    for (part, has_list) in parts.into_iter().zip(has_list) {
        let parent = part.parent.map(|parent| holds[parent]);
        let mut around = std::iter::successors(parent, |&at: &usize| all[at].parent);
        let scrolls = has_list || around.any(|at| is_list(&all[at]));
        let is_page = matches!(part.kind, Kind::Page { .. }) && !part.children.is_empty();
        let list = Part {
            // No part of a menu can have such a name.
            id: format!("\0{}", part.id).into(),
            kind: Kind::List { wide: false },
            about: None,
            note: None,
            changed: false,
            facts: Vec::new(),
            leads: Vec::new(),
            beside: false,
            off: part.off,
            locked: false,
            action: None,
            parent: Some(all.len()),
            children: Vec::new(),
        };
        let part = Part {
            parent,
            children: Vec::new(),
            ..part
        };
        let list = (is_page && !scrolls).then_some(list);
        for part in [Some(part), list].into_iter().flatten() {
            if let Some(parent) = part.parent {
                let at = all.len();
                all[parent].children.push(at);
            }
            all.push(part);
        }
        holds.push(all.len() - 1);
    }
    if let (Kind::Column { wide }, false) = (&all[0].kind, all.iter().any(is_list)) {
        all[0].kind = Kind::List { wide: *wide };
    }
    all
}

fn weigh_values(
    values: &Values,
    weigh: &mut impl FnMut(&str) -> Result<(), UiProblem>,
) -> Result<(), UiProblem> {
    for (name, value) in values.iter() {
        weigh(name)?;
        match value {
            Value::Text(text) => weigh(text)?,
            Value::Texts(texts) => texts.iter().try_for_each(|text| weigh(text))?,
            Value::Bool(_) | Value::Int(_) => {}
        }
    }
    Ok(())
}

/// Checks the name of a menu or of a part.
fn name(name: &str) -> Result<(), UiProblem> {
    if name.trim().is_empty() || name.len() > Limits::NAME || name.contains(char::is_control) {
        let shown = name.chars().take(Limits::NAME).collect();
        return Err(UiProblem::BadName(shown));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
