// SPDX-License-Identifier: GPL-3.0-only

//! One menu that is open.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::model::{MenuId, NodeId, Owner, UiAction, UiModel};
use crate::parts::{Kind, STARTS};
use crate::places::{Scroll, usable};
use crate::tree::{Limits, UiProblem, UiTree};
use crate::value::Value;

/// A menu that is open.
#[derive(Debug, Clone)]
pub struct Open {
    pub owner: Owner,
    pub model: UiModel,
    /// Shared, because whoever looks through it changes the rest meanwhile.
    pub tree: Arc<UiTree>,
    pub focus: Option<usize>,
    /// How far each list is scrolled.
    pub scroll: BTreeMap<NodeId, Scroll>,
    /// A number that no other menu had.
    pub number: u64,
}

impl Open {
    pub fn new(owner: Owner, model: UiModel, number: u64) -> Result<Self, UiProblem> {
        let tree = Arc::new(UiTree::check(&model, Limits::of(&owner))?);
        let mut open = Self {
            owner,
            model,
            tree,
            focus: None,
            scroll: BTreeMap::new(),
            number,
        };
        open.settle();
        Ok(open)
    }

    pub fn is(&self, owner: &Owner, menu: &MenuId) -> bool {
        self.owner == *owner && self.model.id == *menu
    }

    /// The name of the first part and what a step back does instead of closing the menu, when it says so.
    /// Nobody can say so for the menu of a mod: a player always gets out of it.
    pub fn steps_back(&self) -> Option<(NodeId, UiAction)> {
        let first = &self.tree.parts()[0];
        let holds = matches!(first.kind, Kind::Column { .. } | Kind::List { .. });
        let action = first.action.clone();
        let action = action.filter(|_| holds && self.owner == Owner::Engine);
        action.map(|action| (first.id.clone(), action))
    }

    /// The name of the part with the focus.
    pub fn focused(&self) -> Option<&NodeId> {
        self.focus.map(|part| &self.tree.parts()[part].id)
    }

    /// Whether the part with the focus is still this one and a field, so that the player goes on writing.
    pub fn writes_on(&self, before: Option<&NodeId>) -> bool {
        let kind = self.focus.map(|part| &self.tree.parts()[part].kind);
        self.focused() == before && matches!(kind, Some(Kind::Field { .. }))
    }

    /// The parts in this one that can have the focus. The names of pages are left out as long as there
    /// is something else.
    fn inside(&self, outer: usize) -> Vec<usize> {
        let is_in = |part: &usize| self.tree.around(*part).any(|one| one == outer);
        let is_page = |part: usize| matches!(self.tree.parts()[part].kind, Kind::Page { .. });
        let mut inside: Vec<_> = usable(&self.tree).filter(is_in).collect();
        if !inside.iter().all(|&part| is_page(part)) {
            inside.retain(|&part| !is_page(part));
        }
        inside
    }

    /// Gives the focus to the part that says so, or else to the first one that can have it.
    fn settle(&mut self) {
        let starts = Some(&Value::Bool(true));
        let mut nodes = self.model.nodes.iter();
        let starts = nodes.find(|node| node.kind.values.get(STARTS) == starts);
        let starts = starts.and_then(|node| self.tree.find(&node.id));
        let starts = starts.filter(|starts| usable(&self.tree).any(|part| part == *starts));
        let first = usable(&self.tree).next().filter(|&part| part == 0);
        self.focus = starts.or(first).or(self.inside(0).first().copied());
    }

    /// The name of the page on which the focus is, when a step back leads there first.
    pub fn page_before(&self) -> Option<usize> {
        let parts = self.tree.parts();
        let is_page = |part: &usize| matches!(parts[*part].kind, Kind::Page { .. });
        let focus = self.focus.filter(|part| !is_page(part))?;
        self.tree.around(focus).find(|&part| {
            let tabs = parts[part].parent.map(|tabs| &parts[tabs].kind);
            matches!(tabs, Some(Kind::Tabs { steps: true, .. })) && parts[part].is_used()
        })
    }

    /// Takes another tree. The part with the focus keeps it when it is still there, and otherwise the
    /// one that stands in its place gets it.
    pub fn becomes(&mut self, model: UiModel, tree: Arc<UiTree>) {
        let name = |part: usize| self.tree.parts()[part].id.clone();
        let place = |outer: usize| {
            let before = self.inside(outer).into_iter();
            let before = before.take_while(|&part| Some(part) < self.focus);
            (name(outer), before.count())
        };
        let had = self.focus.map(name);
        let around = self
            .focus
            .into_iter()
            .flat_map(|part| self.tree.around(part));
        let around: Vec<_> = around.map(place).collect();
        let pages = std::mem::take(&mut self.tree);
        self.model = model;
        self.tree = tree;
        self.keep_pages(&pages);
        let same = had.and_then(|id| self.tree.find(&id));
        let same = same.filter(|same| usable(&self.tree).any(|part| part == *same));
        let near = around.into_iter().find_map(|(outer, before)| {
            let inside = self.inside(self.tree.find(&outer)?);
            inside.get(before).or(inside.last()).copied()
        });
        match same.or(near) {
            Some(part) => self.focus = Some(part),
            None => self.settle(),
        }
        let tree = &self.tree;
        self.scroll.retain(|list, _| tree.find(list).is_some());
    }

    /// Shows the pages that the player turned to in the tree before this one, wherever the owner says
    /// nothing about it.
    fn keep_pages(&mut self, before: &UiTree) {
        let shown = before.parts().iter().filter_map(|tabs| match tabs.kind {
            Kind::Tabs { shown, .. } => Some(&before.parts()[tabs.children[shown]].id),
            _ => None,
        });
        for page in shown {
            let page = self.tree.find(page);
            let tabs = page.and_then(|page| self.tree.parts()[page].parent);
            if let (Some(page), Some(tabs)) = (page, tabs)
                && self
                    .model
                    .value(&self.tree.parts()[tabs].id, "shown")
                    .is_none()
            {
                self.show_page(page);
            }
        }
    }

    /// The tabs around the focus, or else the first ones that are seen.
    pub fn tabs(&self) -> Option<usize> {
        let parts = self.tree.parts();
        let is_tabs = |part: &usize| matches!(parts[*part].kind, Kind::Tabs { .. });
        let around = self
            .focus
            .into_iter()
            .flat_map(|part| self.tree.around(part));
        around
            .chain((0..parts.len()).filter(|&part| self.tree.is_shown(part)))
            .find(is_tabs)
    }

    /// Gives the focus to the first part of a page, or to its name when nothing in it can have it.
    pub fn enter(&mut self, page: usize) {
        self.focus = self.inside(page).first().copied().or(Some(page));
    }

    /// Shows this page of the tabs that it is in, when it is one.
    pub fn show_page(&mut self, page: usize) {
        let part = &self.tree.parts()[page];
        let (Kind::Page { .. }, Some(tabs)) = (&part.kind, part.parent) else {
            return;
        };
        let name = self.tree.parts()[page].id.as_str().to_owned();
        Arc::make_mut(&mut self.tree).set(&mut self.model, tabs, "shown", name.into());
    }
}
