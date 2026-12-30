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
    /// The part that got the focus without the player, when the menu opened.
    pub began: Option<NodeId>,
    /// Whether the player has gone to a page or to its name since then.
    pub turned: bool,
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
            began: None,
            turned: false,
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

    /// The first part in this one with which something happens now, or else the first one that can have the focus. When that one is
    /// on a page, both are on that page, so nobody begins with a button beside it.
    fn first_in(&self, outer: usize) -> Option<usize> {
        let is_page = |part: &usize| matches!(self.tree.parts()[*part].kind, Kind::Page { .. });
        let mut inside = self.inside(outer);
        let page = self.tree.around(*inside.first()?).find(is_page);
        if let Some(page) = page {
            inside = self.inside(page);
        }
        let mut open = inside
            .iter()
            .filter(|&&part| !self.tree.parts()[part].locked);
        open.next().or(inside.first()).copied()
    }

    /// Where somebody begins on a page that only has something to read: at its name, or at that of the first page in it. The first
    /// button beside the page would lead away from it.
    fn to_read(&self) -> Option<usize> {
        let tabs = &self.tree.parts()[self.tabs()?];
        let Kind::Tabs { shown, .. } = tabs.kind else {
            return None;
        };
        let page = *tabs.children.get(shown)?;
        let is_page = |part: &usize| matches!(self.tree.parts()[*part].kind, Kind::Page { .. });
        let inside = self.inside(page);
        let first = inside.first().copied().unwrap_or(page);
        inside.iter().all(is_page).then_some(first)
    }

    /// Gives the focus to the part that says so, or else to the first one with which something happens.
    fn settle(&mut self) {
        // Until now it was a number in the tree before this one.
        self.focus = None;
        let starts = Some(&Value::Bool(true));
        let mut nodes = self.model.nodes.iter();
        let starts = nodes.find(|node| node.kind.values.get(STARTS) == starts);
        let starts = starts.and_then(|node| self.tree.find(&node.id));
        let starts = starts.filter(|starts| usable(&self.tree).any(|part| part == *starts));
        let first = usable(&self.tree).next().filter(|&part| part == 0);
        self.focus = starts
            .or(first)
            .or_else(|| self.to_read())
            .or_else(|| self.first_in(0));
        self.began = self.focused().cloned();
    }

    /// Remembers that the player went to the name of a page.
    pub fn sees_the_names(&mut self) {
        let kind = self.focus.map(|part| &self.tree.parts()[part].kind);
        self.turned |= matches!(kind, Some(Kind::Page { .. }));
    }

    /// The name of the page on which the focus is, when a step back leads there first. Whoever is still on the page with which the
    /// menu opened gets out at once.
    pub fn page_before(&self) -> Option<usize> {
        if !self.turned {
            return None;
        }
        let parts = self.tree.parts();
        let is_page = |part: &usize| matches!(parts[*part].kind, Kind::Page { .. });
        let focus = self.focus.filter(|part| !is_page(part))?;
        self.tree.around(focus).find(|&part| {
            let tabs = parts[part].parent.map(|tabs| &parts[tabs].kind);
            matches!(tabs, Some(Kind::Tabs { steps: true, .. })) && parts[part].is_used()
        })
    }

    /// Takes another tree. The part with the focus keeps it when it is still there, and otherwise the
    /// one that stands in its place gets it. As long as the player did not move it, it goes to a part that was locked when the
    /// menu opened and is not any more: the saved games are known a moment after the first screen is there.
    pub fn becomes(&mut self, model: UiModel, tree: Arc<UiTree>) {
        let is_as_it_began = self.focused() == self.began.as_ref();
        let parts = self.tree.parts().iter();
        let locked: Vec<_> = parts.filter(|part| part.locked).collect();
        let locked: Vec<_> = locked.into_iter().map(|part| part.id.clone()).collect();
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
        let first = self.first_in(0).filter(|_| is_as_it_began);
        let first = first.map(|part| (part, self.tree.parts()[part].id.clone()));
        if let Some((part, id)) = first.filter(|(_, id)| locked.contains(id)) {
            self.focus = Some(part);
            self.began = Some(id);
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

    /// The pages that the keys for the page before and the next one turn: those around the focus, or else the first ones that are
    /// seen. Of pages that lie in a page they are the outer ones, and the directions lead along the names of the inner ones.
    pub fn tabs(&self) -> Option<usize> {
        let parts = self.tree.parts();
        let is_tabs = |part: &usize| matches!(parts[*part].kind, Kind::Tabs { .. });
        let around = self
            .focus
            .into_iter()
            .flat_map(|part| self.tree.around(part));
        let shown = || (0..parts.len()).filter(|&part| self.tree.is_shown(part));
        around
            .filter(is_tabs)
            .last()
            .or_else(|| shown().find(is_tabs))
    }

    /// Gives the focus to the first part of a page with which something happens, or to its name when nothing in it can have it.
    pub fn enter(&mut self, page: usize) {
        self.focus = self.first_in(page).or(Some(page));
        self.turned = true;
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
