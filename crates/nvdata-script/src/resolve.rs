// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! Which script a form runs, and that script's variables, across a load order.
//!
//! A variable of another script in the bytes (`ref.var`) is an entry of the reference list and a variable index of
//! that other script. The script is the quest's script, the script of a placed reference's base form, or the form's
//! own. Plugins can override the target script, so the answer depends on who looks: [`Viewer::Plugin`] sees one plugin,
//! its masters and nothing loaded later (what the source was compiled against); [`Viewer::LoadOrder`] sees the winners
//! (what runs).
//!
//! The index is generic over the type of a form id, `I`: a caller reads the forms it cares about from records (the
//! reader in `nvdata-esm` gives their ids as the file stores them), resolves the ids through a master map, and adds
//! them. This module reads no record and names no id type.

use std::collections::HashMap;
use std::hash::Hash;

use crate::unit::VarDecl;

/// The deepest chain of actor templates followed. A cycle of templates ends here instead of looping.
pub const MAX_TEMPLATE_DEPTH: usize = 16;

/// Who looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Viewer {
    /// The plugin at this place of the load order, and its masters.
    Plugin(usize),
    /// The whole load order: the last definition wins.
    LoadOrder,
}

/// One definition of a form: the plugin it is in, its record type, and the fields that decide which script it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormDef<I> {
    /// The place of the plugin in the load order.
    pub plugin: usize,
    /// The record type.
    pub sig: [u8; 4],
    /// The record's own script.
    pub script: Option<I>,
    /// The base form of a placed reference.
    pub base: Option<I>,
    /// The template of an actor.
    pub template: Option<I>,
    /// Whether the actor takes its template's script.
    pub template_script: bool,
}

impl<I> FormDef<I> {
    /// The same definition with another id type.
    pub fn map<J>(self, mut to: impl FnMut(I) -> Option<J>) -> FormDef<J> {
        FormDef {
            plugin: self.plugin,
            sig: self.sig,
            script: self.script.and_then(&mut to),
            base: self.base.and_then(&mut to),
            template: self.template.and_then(&mut to),
            template_script: self.template_script,
        }
    }

    fn is_actor(&self) -> bool {
        matches!(&self.sig, b"NPC_" | b"CREA")
    }
}

/// The scripts and forms of a load order, as far as a caller added them.
#[derive(Debug, Clone)]
pub struct ScriptIndex<I> {
    /// Per plugin, the places of its masters, sorted.
    masters: Vec<Vec<usize>>,
    defs: HashMap<I, Vec<FormDef<I>>>,
    /// A script's id to the places and variables of its definitions, in load order.
    scripts: HashMap<I, Vec<(usize, Vec<VarDecl>)>>,
}

impl<I: Copy + Eq + Hash> ScriptIndex<I> {
    /// An index over plugins whose masters are given by their places: `masters[i]` lists the places of the masters of
    /// plugin `i`. A place past the list is a plugin that no one sees.
    #[must_use]
    pub fn new(masters: Vec<Vec<usize>>) -> Self {
        let masters = masters
            .into_iter()
            .map(|mut list| {
                list.sort_unstable();
                list.dedup();
                list
            })
            .collect();
        Self {
            masters,
            defs: HashMap::new(),
            scripts: HashMap::new(),
        }
    }

    /// Adds a definition of a form. Add the definitions of one form in load order.
    pub fn add_def(&mut self, form: I, def: FormDef<I>) {
        self.defs.entry(form).or_default().push(def);
    }

    /// Adds the variables of a script as one plugin defines them. Add the definitions of one script in load order.
    pub fn add_script(&mut self, script: I, plugin: usize, variables: Vec<VarDecl>) {
        self.scripts
            .entry(script)
            .or_default()
            .push((plugin, variables));
    }

    fn sees(&self, viewer: Viewer, plugin: usize) -> bool {
        match viewer {
            Viewer::LoadOrder => true,
            Viewer::Plugin(i) => {
                i == plugin
                    || self
                        .masters
                        .get(i)
                        .is_some_and(|masters| masters.binary_search(&plugin).is_ok())
            }
        }
    }

    fn def(&self, form: I, viewer: Viewer) -> Option<&FormDef<I>> {
        self.defs
            .get(&form)?
            .iter()
            .rev()
            .find(|def| self.sees(viewer, def.plugin))
    }

    fn actor_script(&self, base: I, viewer: Viewer) -> Option<I> {
        let mut id = base;
        for _ in 0..MAX_TEMPLATE_DEPTH {
            let def = self.def(id, viewer)?;
            if !def.is_actor() {
                return self.def(base, viewer)?.script;
            }
            match def.template.filter(|_| def.template_script) {
                Some(template) if self.def(template, viewer).is_some_and(FormDef::is_actor) => {
                    id = template;
                }
                _ => return def.script,
            }
        }
        self.def(base, viewer)?.script
    }

    /// The script `form` runs: its own, or its base form's, following the template of an actor that takes its
    /// template's script.
    #[must_use]
    pub fn script_of(&self, form: I, viewer: Viewer) -> Option<I> {
        let def = self.def(form, viewer)?;
        if def.is_actor() {
            return self.actor_script(form, viewer);
        }
        def.script.or_else(|| {
            let base = def.base?;
            let base_def = self.def(base, viewer)?;
            if base_def.is_actor() {
                self.actor_script(base, viewer)
            } else {
                base_def.script
            }
        })
    }

    /// The variables of a script as `viewer` sees it.
    #[must_use]
    pub fn variables(&self, script: I, viewer: Viewer) -> Option<&[VarDecl]> {
        self.scripts
            .get(&script)?
            .iter()
            .rev()
            .find(|(plugin, _)| self.sees(viewer, *plugin))
            .map(|(_, variables)| variables.as_slice())
    }

    /// Variable `index` of the script attached to `form`.
    #[must_use]
    pub fn remote_var(&self, form: I, index: u32, viewer: Viewer) -> Option<&VarDecl> {
        let script = self.script_of(form, viewer)?;
        self.variables(script, viewer)?
            .iter()
            .find(|var| var.index == index)
    }
}

#[cfg(test)]
mod tests;
