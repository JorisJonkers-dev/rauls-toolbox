// SPDX-License-Identifier: GPL-3.0-only

//! What the host starts from, and why a mod is not among those that it loads.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use nvdata_resolve::LoadOrder;
use nvsim_core::{ModId, Permission};

use crate::budget::Limits;
use crate::grant::GrantSet;
use crate::host::CodeModHost;
use crate::manifest::ManifestProblem;
use crate::offer::{Misfit, Offer};
use crate::order::OrderProblem;
use crate::runtime::Trap;
use crate::text::list;

/// What the host starts from.
pub struct Setup<'a> {
    /// What the engine offers to mods.
    pub offer: Offer,
    /// The plugins, in which a mod can name a form.
    pub plugins: &'a LoadOrder,
    /// What the player granted before, by mod.
    pub granted: &'a BTreeMap<ModId, GrantSet>,
    /// What a mod may cost.
    pub limits: Limits,
    /// The mods in the order of the Profile.
    pub profile: &'a [ModFiles<'a>],
}

/// A mod as the Profile has it.
#[derive(Debug, Clone, Copy)]
pub struct ModFiles<'a> {
    /// The text of its manifest.
    pub manifest: &'a str,
    /// The bytes of its program.
    pub program: &'a [u8],
}

/// What a start of the host gave.
pub struct Started<C> {
    /// The host with the mods that were loaded.
    pub host: CodeModHost<C>,
    /// The mods that were not, in the order of the Profile.
    pub not_loaded: Vec<NotLoaded>,
    /// The loaded mods whose program is another one than the granted one and asks for nothing new.
    /// These grants take the place of the ones before.
    pub renewed: Vec<(ModId, GrantSet)>,
}

/// Why a mod was not loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// The manifest breaks a rule.
    Manifest(Vec<ManifestProblem>),
    /// The manifest asks for what this engine does not have.
    Misfit(Vec<Misfit>),
    /// The mod asks for more than the player granted. These are new.
    NotGranted(BTreeSet<Permission>),
    /// The mod has no place in the order.
    Order(Vec<OrderProblem>),
    /// The runtime could not load the program.
    Runtime(Trap),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest(problems) => f.write_str(&each(problems)),
            Self::Misfit(misfits) => f.write_str(&each(misfits)),
            Self::NotGranted(new) => {
                let new = new.iter().map(|permission| format!("`{permission}`"));
                write!(f, "it asks for {}, which nobody granted yet", list(new))
            }
            Self::Order(problems) => f.write_str(&each(problems)),
            Self::Runtime(trap) => trap.fmt(f),
        }
    }
}

impl std::error::Error for LoadError {}

/// Every problem in one line.
fn each(problems: &[impl fmt::Display]) -> String {
    let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
    lines.join("; ")
}

/// A mod that was not loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotLoaded {
    /// Its place in the Profile, counted from 0.
    pub place: usize,
    /// Its id, when its manifest could be read.
    pub id: Option<ModId>,
    /// Why.
    pub why: LoadError,
}

impl fmt::Display for NotLoaded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.id {
            Some(id) => write!(f, "the mod `{id}` was not loaded: {}", self.why),
            None => write!(f, "mod {} was not loaded: {}", self.place + 1, self.why),
        }
    }
}
