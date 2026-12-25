// SPDX-License-Identifier: GPL-3.0-only

//! The host: it loads mods through a runtime and calls them inside policy and budget.

use std::collections::BTreeSet;
use std::fmt;

use nvsim_core::{ModId, Permission};

use crate::budget::{Budget, Usage};
use crate::manifest::{Manifest, ManifestProblem, parse_manifest};
use crate::offer::{Misfit, Offer};
use crate::order::{OrderProblem, order};
use crate::permission::LOG;
use crate::runtime::{HostCalls, ModInstance, ModRuntime, Trap};

/// What the player allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    /// The permissions a mod may be given. A mod that asks for another one is not loaded.
    pub grant: Vec<Permission>,
    /// The most any mod may use in one call.
    pub budget: Budget,
}

impl Default for Policy {
    /// Nothing is granted, and the default budget applies.
    fn default() -> Self {
        Self {
            grant: Vec::new(),
            budget: Budget::DEFAULT,
        }
    }
}

/// Why a mod was not loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// The manifest breaks a rule.
    Manifest(Vec<ManifestProblem>),
    /// The manifest asks for what this engine does not have.
    Misfit(Vec<Misfit>),
    /// The mod asks for a permission the policy does not grant.
    NotGranted(Permission),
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
            Self::NotGranted(permission) => {
                write!(f, "the mod asks for `{permission}`, which is not granted")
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

/// A mod as the Profile has it.
#[derive(Debug, Clone, Copy)]
pub struct ModFiles<'a> {
    /// The text of its manifest.
    pub manifest: &'a str,
    /// The bytes of its program.
    pub program: &'a [u8],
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

/// A mod the host holds.
pub struct LoadedMod {
    manifest: Manifest,
    budget: Budget,
    instance: Box<dyn ModInstance>,
    /// Set when a call went over budget or failed. A disabled mod is not called again.
    disabled: Option<Trap>,
}

impl LoadedMod {
    /// The mod's manifest.
    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// The budget of one call: what the mod asked for, capped by the policy.
    #[must_use]
    pub fn budget(&self) -> Budget {
        self.budget
    }

    /// Why the mod is disabled, if it is.
    #[must_use]
    pub fn disabled(&self) -> Option<&Trap> {
        self.disabled.as_ref()
    }
}

/// The host functions as one mod may use them: every call checks the mod's permissions.
struct Gate<'a> {
    id: &'a str,
    permissions: &'a BTreeSet<Permission>,
    log: &'a mut Vec<String>,
}

impl HostCalls for Gate<'_> {
    fn log(&mut self, message: &str) -> Result<(), Trap> {
        if !self.permissions.contains(&LOG) {
            return Err(Trap::Denied("log"));
        }
        self.log.push(format!("[{}] {message}", self.id));
        Ok(())
    }
}

/// Loads code mods through a runtime and calls them.
pub struct CodeModHost {
    /// In the order in which they run.
    mods: Vec<LoadedMod>,
    log: Vec<String>,
}

impl CodeModHost {
    /// Loads the mods of a Profile. `profile` holds them in the order of the Profile; the host has
    /// them in the [`order`] in which they run. A mod that is not loaded stops no other one, except
    /// those that need it.
    ///
    /// The checks on a mod run in this order, and the runtime sees its program only when all pass:
    /// the rules of the manifest, its place in the order, what the engine offers, the permissions
    /// against the policy, and that every mod it needs was loaded.
    pub fn start(
        runtime: &mut dyn ModRuntime,
        offer: &Offer,
        policy: &Policy,
        profile: &[ModFiles<'_>],
    ) -> (Self, Vec<NotLoaded>) {
        let mut not_loaded = Vec::new();
        let mut read = Vec::new();
        for (place, files) in profile.iter().enumerate() {
            match parse_manifest(files.manifest) {
                Ok(manifest) => read.push((place, manifest)),
                Err(problems) => not_loaded.push(NotLoaded {
                    place,
                    id: None,
                    why: LoadError::Manifest(problems),
                }),
            }
        }
        let found = order(read.iter().map(|(_, manifest)| manifest));
        let mut refuse = |at: usize, why| {
            let (place, manifest) = &read[at];
            let (place, id) = (*place, Some(manifest.id.clone()));
            not_loaded.push(NotLoaded { place, id, why });
        };
        for (at, problems) in found.refused {
            refuse(at, LoadError::Order(problems));
        }
        let mut host = Self {
            mods: Vec::new(),
            log: Vec::new(),
        };
        for at in found.mods {
            let (place, manifest) = &read[at];
            match host.load(runtime, offer, policy, manifest, profile[*place].program) {
                Ok(loaded) => host.mods.push(loaded),
                Err(why) => refuse(at, why),
            }
        }
        not_loaded.sort_by_key(|mod_| mod_.place);
        (host, not_loaded)
    }

    /// Loads a mod whose manifest is right and has its place in the order.
    fn load(
        &self,
        runtime: &mut dyn ModRuntime,
        offer: &Offer,
        policy: &Policy,
        manifest: &Manifest,
        program: &[u8],
    ) -> Result<LoadedMod, LoadError> {
        let misfits = offer.misfits(manifest);
        if !misfits.is_empty() {
            return Err(LoadError::Misfit(misfits));
        }
        let mut asked = manifest.permissions.iter();
        if let Some(permission) = asked.find(|permission| !policy.grant.contains(permission)) {
            return Err(LoadError::NotGranted(*permission));
        }
        if let Some(needs) = manifest.depends.keys().find(|id| self.place(id).is_none()) {
            let needs = needs.clone();
            return Err(LoadError::Order(vec![OrderProblem::NotLoaded { needs }]));
        }
        let instance = runtime
            .load(manifest, program)
            .map_err(LoadError::Runtime)?;
        Ok(LoadedMod {
            budget: manifest.budget.within(policy.budget),
            manifest: manifest.clone(),
            instance,
            disabled: None,
        })
    }

    /// The place of a mod in the order.
    fn place(&self, id: &ModId) -> Option<usize> {
        self.mods
            .iter()
            .position(|loaded| loaded.manifest.id == *id)
    }

    /// The loaded mod with this id.
    #[must_use]
    pub fn get(&self, id: &ModId) -> Option<&LoadedMod> {
        self.place(id).map(|place| &self.mods[place])
    }

    /// The loaded mods in the order in which they run. The simulation applies their commands in the
    /// same one.
    pub fn ids(&self) -> impl Iterator<Item = &ModId> {
        self.mods.iter().map(|loaded| &loaded.manifest.id)
    }

    /// The lines mods logged so far, each with the mod's id in front.
    #[must_use]
    pub fn log(&self) -> &[String] {
        &self.log
    }

    /// Calls an exported function of one mod, inside its budget.
    ///
    /// A mod whose call traps is disabled: later calls return the same trap without running
    /// the mod. The usage a runtime reports is checked again here, so a runtime that fails to
    /// stop a mod is still caught.
    ///
    /// # Errors
    ///
    /// Returns the [`Trap`] that stopped the call, or [`Trap::NoSuchExport`] with the id when
    /// no such mod is loaded.
    pub fn call(&mut self, id: &ModId, export: &str) -> Result<Usage, Trap> {
        let Some(place) = self.place(id) else {
            return Err(Trap::NoSuchExport(format!("{id}:{export}")));
        };
        let loaded = &mut self.mods[place];
        if let Some(trap) = &loaded.disabled {
            return Err(trap.clone());
        }
        let mut gate = Gate {
            id: loaded.manifest.id.as_str(),
            permissions: &loaded.manifest.permissions,
            log: &mut self.log,
        };
        let result = loaded
            .instance
            .call(export, &mut gate, loaded.budget)
            .and_then(|usage| {
                if usage.within(loaded.budget) {
                    Ok(usage)
                } else {
                    Err(Trap::OverBudget(usage))
                }
            });
        if let Err(trap) = &result
            && !matches!(trap, Trap::NoSuchExport(_))
        {
            loaded.disabled = Some(trap.clone());
        }
        result
    }
}
