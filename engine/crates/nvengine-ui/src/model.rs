// SPDX-License-Identifier: GPL-3.0-only

//! A menu as its owner describes it. Nothing here is checked yet: that is what
//! [`UiTree`](crate::UiTree) is for.

use std::collections::BTreeSet;
use std::fmt;

use nvsim_core::ModId;

use crate::places::Direction;
use crate::value::{Value, Values};

macro_rules! name {
    ($(#[$about:meta])* $name:ident) => {
        $(#[$about])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// The id as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl<T: Into<String>> From<T> for $name {
            fn from(name: T) -> Self {
                Self(name.into())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

name! {
    /// The name of a menu. Two owners can use the same one: a menu is known by its owner and its name.
    MenuId
}

name! {
    /// The name of a part, once in each menu.
    NodeId
}

/// Whose menu it is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Owner {
    /// The engine's.
    Engine,
    /// That of a mod.
    Mod(ModId),
}

impl fmt::Display for Owner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Engine => f.write_str("the engine"),
            Self::Mod(id) => write!(f, "the mod {id}"),
        }
    }
}

/// One of the players of a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(pub u32);

/// What a part is: a name with values, and not one of a closed list. So a mod can use a part that an
/// older engine does not know. [`parts`](crate::parts) has those that this engine knows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NodeKind {
    /// Its name, such as `button`.
    pub name: String,
    /// Its values, such as the text on it.
    pub values: Values,
}

/// What happens when a player uses a part: a command or a row that the owner declared, with the values
/// for it. The engine hands it back in an [`Answer`](crate::Answer) and does nothing with it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UiAction {
    /// The name of the command or the row.
    pub target: String,
    /// Its values.
    pub args: Values,
}

impl UiAction {
    /// The action with this target and no values.
    #[must_use]
    pub fn new(target: &str) -> Self {
        Self {
            target: target.to_owned(),
            args: Values::default(),
        }
    }

    /// The action with one more value.
    #[must_use]
    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.args = self.args.with(name, value);
        self
    }
}

/// One part of a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// Its name in the menu.
    pub id: NodeId,
    /// What it is.
    pub kind: NodeKind,
    /// What an engine shows that does not know the kind.
    pub fallback: String,
    /// The parts in it, in their order.
    pub children: Vec<NodeId>,
    /// What happens when a player uses it.
    pub action: Option<UiAction>,
}

/// A menu: its name and its parts.
///
/// The parts are a list, and each says which others are in it. So the data has no depth of its own, and
/// it is the same whether it comes from this program or over the border of a mod, whose types cannot
/// contain themselves either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiModel {
    /// The name of the menu.
    pub id: MenuId,
    /// The parts. The first one holds all others. In a menu of the engine a step back does the action of
    /// that one, when it has any, and closes nothing: the owner decides. A menu of a mod always closes.
    pub nodes: Vec<Node>,
}

impl UiModel {
    /// The menu with this name and what is in it.
    #[must_use]
    pub fn new(id: impl Into<MenuId>, all: Branch) -> Self {
        Self {
            id: id.into(),
            nodes: all.0,
        }
    }

    /// Puts this into a part, after everything that is in it. When there is no such part it goes into the first one.
    pub(crate) fn put_in(&mut self, part: Option<&NodeId>, branch: Branch) {
        let at = self.nodes.iter().position(|node| Some(&node.id) == part);
        if let (Some(outer), Some(new)) = (self.nodes.get_mut(at.unwrap_or(0)), branch.0.first()) {
            outer.children.push(new.id.clone());
            self.nodes.extend(branch.0);
        }
    }

    /// The value of a part.
    pub(crate) fn value(&self, part: &NodeId, name: &str) -> Option<&Value> {
        let node = self.nodes.iter().find(|node| node.id == *part)?;
        node.kind.values.get(name)
    }

    /// The menu after these changes. A name that is not there changes nothing, and it is given back.
    pub(crate) fn changed(&self, patch: UiPatch) -> Result<Self, NodeId> {
        let mut model = self.clone();
        for change in patch.0 {
            match change {
                UiChange::Set(id, name, value) => {
                    let node = model.nodes.iter_mut().find(|node| node.id == id);
                    node.ok_or(id)?.kind.values.set(&name, value);
                }
                UiChange::Put(nodes) => model.put(nodes)?,
            }
        }
        Ok(model)
    }

    /// Puts these in the place of the part with the name of the first one, and of all that was in it.
    fn put(&mut self, nodes: Vec<Node>) -> Result<(), NodeId> {
        let Some(id) = nodes.first().map(|node| node.id.clone()) else {
            return Ok(());
        };
        let at = self.nodes.iter().position(|node| node.id == id);
        let at = at.ok_or_else(|| id.clone())?;
        // What came with a change before this one is not checked yet, so a part can be in itself here.
        let mut gone = BTreeSet::new();
        let mut next = vec![id];
        while let Some(id) = next.pop() {
            if let Some(node) = self.nodes.iter().find(|node| node.id == id)
                && gone.insert(id)
            {
                next.extend(node.children.iter().cloned());
            }
        }
        let rest = self.nodes.split_off(at);
        let stays = |node: &Node| !gone.contains(&node.id);
        // A part can stand in the list before the one that it is in.
        self.nodes.retain(stays);
        self.nodes.extend(nodes);
        self.nodes.extend(rest.into_iter().filter(stays));
        Ok(())
    }
}

/// A part with everything in it, as the list that a [`UiModel`] needs: the part itself comes first. The
/// functions in [`parts`](crate::parts) make them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch(Vec<Node>);

impl Branch {
    /// A part of any kind, with the text for an engine that does not know it.
    #[must_use]
    pub fn new(id: impl Into<NodeId>, kind: &str, fallback: &str) -> Self {
        Self(vec![Node {
            id: id.into(),
            kind: NodeKind {
                name: kind.to_owned(),
                values: Values::default(),
            },
            fallback: fallback.to_owned(),
            children: Vec::new(),
            action: None,
        }])
    }

    fn first(&mut self) -> &mut Node {
        &mut self.0[0]
    }

    /// The part with this value.
    #[must_use]
    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.first().kind.values.set(name, value.into());
        self
    }

    /// The part with these in it, after those that are in it already.
    #[must_use]
    pub fn holds(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        for child in children {
            let id = child.0[0].id.clone();
            self.first().children.push(id);
            self.0.extend(child.0);
        }
        self
    }

    /// The part, which does this when a player uses it.
    #[must_use]
    pub fn does(mut self, action: UiAction) -> Self {
        self.first().action = Some(action);
        self
    }

    /// The part with a sentence that says what it is for. It is shown while the part has the focus.
    #[must_use]
    pub fn about(self, about: &str) -> Self {
        self.with(crate::parts::ABOUT, about)
    }

    /// The part, which cannot be used now.
    #[must_use]
    pub fn off(self) -> Self {
        self.with(crate::parts::OFF, true)
    }

    /// The part, with which nothing happens now, although it can have the focus. This sentence says why.
    #[must_use]
    pub fn locked(self, why: &str) -> Self {
        self.with(crate::parts::LOCKED, true).about(why)
    }

    /// The part with a few letters beside its text.
    #[must_use]
    pub fn noted(self, note: &str) -> Self {
        self.with(crate::parts::NOTE, note)
    }

    /// The part with its value other than at first.
    #[must_use]
    pub fn changed(self) -> Self {
        self.with(crate::parts::CHANGED, true)
    }

    /// The part, which is left out where everything is below each other.
    #[must_use]
    pub fn beside(self) -> Self {
        self.with(crate::parts::BESIDE, true)
    }

    /// The part with what else there is to know about it: names with their values.
    #[must_use]
    pub fn known(self, facts: &[[&str; 2]]) -> Self {
        let facts = facts.as_flattened().iter();
        let facts: Vec<_> = facts.map(|fact| (*fact).to_owned()).collect();
        self.with(crate::parts::FACTS, facts)
    }

    /// The part with the name of the part that a direction leads to, when that is not where it
    /// stands.
    #[must_use]
    pub fn leads(mut self, way: Direction, to: &str) -> Self {
        let values = &mut self.first().kind.values;
        let mut leads = match values.get(crate::parts::LEADS) {
            Some(Value::Texts(texts)) => texts.clone(),
            _ => Vec::new(),
        };
        leads.push(way.word().to_owned());
        leads.push(to.to_owned());
        values.set(crate::parts::LEADS, Value::Texts(leads));
        self
    }

    /// The part with another text.
    #[must_use]
    pub(crate) fn called(mut self, text: &str) -> Self {
        text.clone_into(&mut self.first().fallback);
        self
    }

    /// Whether its value is other than at first.
    pub(crate) fn is_changed(&self) -> bool {
        self.0[0].kind.values.get(crate::parts::CHANGED) == Some(&Value::Bool(true))
    }

    /// The part, which has the focus when the menu opens.
    #[must_use]
    pub fn starts(self) -> Self {
        self.with(crate::parts::STARTS, true)
    }
}

/// Changes of a menu that is open, made one after the other. Either all of them count or none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UiPatch(pub Vec<UiChange>);

/// One change of a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiChange {
    /// The part with this name gets a value.
    Set(NodeId, String, Value),
    /// The first of these takes the place of the part with the same name, with everything that is in it.
    Put(Vec<Node>),
}

impl UiPatch {
    /// The change that gives a part another value.
    #[must_use]
    pub fn set(id: impl Into<NodeId>, name: &str, value: impl Into<Value>) -> Self {
        Self(vec![UiChange::Set(
            id.into(),
            name.to_owned(),
            value.into(),
        )])
    }

    /// How many changes and parts it has. The names of parts in others count too, because each of them is
    /// looked for. No menu has more of those than it has parts.
    pub(crate) fn size(&self) -> usize {
        let parts = |change: &UiChange| match change {
            UiChange::Set(..) => 1,
            UiChange::Put(nodes) => {
                let inside = nodes.iter().map(|node| node.children.len()).sum::<usize>();
                nodes.len().max(inside).max(1)
            }
        };
        self.0.iter().map(parts).sum()
    }

    /// The change that puts a part in the place of the one with the same name.
    #[must_use]
    pub fn put(branch: Branch) -> Self {
        Self(vec![UiChange::Put(branch.0)])
    }
}

/// What an owner asks for. It is not a command: it changes nothing in the game, and it is neither
/// saved nor hashed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiRequest {
    /// Shows a menu to this player. One with the same name that is open already goes.
    Open(PlayerId, UiModel),
    /// Changes a menu that is open.
    Update(MenuId, UiPatch),
    /// Closes a menu.
    Close(MenuId),
}
