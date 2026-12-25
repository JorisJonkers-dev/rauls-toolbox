// SPDX-License-Identifier: GPL-3.0-only

//! The host: it loads mods through a runtime and calls them inside its grants and its budget.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use nvsim_core::{CommandSource, Grants, ModId, Permission};

use crate::budget::{Budget, Usage};
use crate::grant::{GrantSet, Standing};
use crate::manifest::{Manifest, ManifestProblem, parse_manifest};
use crate::offer::{Misfit, Offer};
use crate::order::{OrderProblem, order};
use crate::permission::LOG;
use crate::runtime::{HostCalls, ModInstance, ModRuntime, Trap};
use crate::text::list;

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

/// What the host starts from.
pub struct Setup<'a> {
    /// What the engine offers to mods.
    pub offer: Offer,
    /// What the player granted before, by mod.
    pub granted: &'a BTreeMap<ModId, GrantSet>,
    /// The most that one call into a mod may cost.
    pub budget: Budget,
    /// The mods in the order of the Profile.
    pub profile: &'a [ModFiles<'a>],
}

/// What a start of the host gave.
pub struct Started {
    /// The host with the mods that were loaded.
    pub host: CodeModHost,
    /// The mods that were not, in the order of the Profile.
    pub not_loaded: Vec<NotLoaded>,
    /// The loaded mods whose program is another one than the granted one and asks for nothing new.
    /// These grants take the place of the ones before.
    pub renewed: Vec<(ModId, GrantSet)>,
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

    /// The budget of one call: what the mod asked for, and never more than the host gives.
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
    /// Loads the mods of a Profile. The host has them in the [`order`] in which they run. A mod that
    /// is not loaded stops no other one, except those that need it.
    ///
    /// The checks on a mod run in this order, and the runtime sees its program only when all pass:
    /// the rules of the manifest, its place in the order, what the engine offers, what the player
    /// granted, and that every mod it needs was loaded.
    pub fn start(runtime: &mut dyn ModRuntime, setup: &Setup<'_>) -> Started {
        let profile = setup.profile;
        let (mut not_loaded, mut renewed) = (Vec::new(), Vec::new());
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
            match host.load(runtime, setup, manifest, profile[*place].program) {
                Ok((loaded, renewal)) => {
                    renewed.extend(renewal.map(|grant| (manifest.id.clone(), grant)));
                    host.mods.push(loaded);
                }
                Err(why) => refuse(at, why),
            }
        }
        not_loaded.sort_by_key(|not_loaded| not_loaded.place);
        Started {
            host,
            not_loaded,
            renewed,
        }
    }

    /// Loads a mod whose manifest is right and has its place in the order. Its grant comes along
    /// when it is a new one.
    fn load(
        &self,
        runtime: &mut dyn ModRuntime,
        setup: &Setup<'_>,
        manifest: &Manifest,
        program: &[u8],
    ) -> Result<(LoadedMod, Option<GrantSet>), LoadError> {
        let misfits = setup.offer.misfits(manifest);
        if !misfits.is_empty() {
            return Err(LoadError::Misfit(misfits));
        }
        let granted = setup.granted.get(&manifest.id);
        let renewal = match Standing::of(manifest, program, granted) {
            Standing::Asks(new) => return Err(LoadError::NotGranted(new)),
            Standing::Renewed(grant) => Some(grant),
            Standing::Granted => None,
        };
        if let Some(needs) = manifest.depends.keys().find(|id| self.place(id).is_none()) {
            let needs = needs.clone();
            return Err(LoadError::Order(vec![OrderProblem::NotLoaded { needs }]));
        }
        let instance = runtime
            .load(manifest, program)
            .map_err(LoadError::Runtime)?;
        let loaded = LoadedMod {
            budget: manifest.budget.within(setup.budget),
            manifest: manifest.clone(),
            instance,
            disabled: None,
        };
        Ok((loaded, renewal))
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

    /// `others` with what the loaded mods may do. This is the gate of the simulation, which asks it
    /// for every command.
    #[must_use]
    pub fn grants(&self, others: Grants) -> Grants {
        self.mods.iter().fold(others, |grants, loaded| {
            let source = CommandSource::CodeMod(loaded.manifest.id.clone());
            let permissions = loaded.manifest.permissions.iter();
            permissions.fold(grants, |grants, permission| {
                grants.with(source.clone(), *permission)
            })
        })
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
