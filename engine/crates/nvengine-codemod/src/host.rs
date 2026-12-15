// SPDX-License-Identifier: GPL-3.0-only

//! The host: it loads mods through a runtime and calls them inside policy and budget.

use std::collections::BTreeMap;
use std::fmt;

use crate::budget::{Budget, Usage};
use crate::manifest::{InterfaceVersion, Manifest, ManifestProblem, Permission, parse_manifest};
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
    /// The mod was built for an interface version this host cannot run.
    Interface {
        /// The version the mod was built for.
        wanted: InterfaceVersion,
        /// The version of this host.
        host: InterfaceVersion,
    },
    /// The mod asks for a permission the policy does not grant.
    NotGranted(Permission),
    /// A mod with this id is already loaded.
    AlreadyLoaded(String),
    /// The runtime could not load the program.
    Runtime(Trap),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest(problems) => {
                let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
                f.write_str(&lines.join("; "))
            }
            Self::Interface { wanted, host } => write!(
                f,
                "the mod was built for interface {wanted}; this engine has {host}"
            ),
            Self::NotGranted(permission) => {
                write!(f, "the mod asks for {permission:?}, which is not granted")
            }
            Self::AlreadyLoaded(id) => write!(f, "a mod `{id}` is already loaded"),
            Self::Runtime(trap) => trap.fmt(f),
        }
    }
}

impl std::error::Error for LoadError {}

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
    permissions: &'a [Permission],
    log: &'a mut Vec<String>,
}

impl HostCalls for Gate<'_> {
    fn log(&mut self, message: &str) -> Result<(), Trap> {
        if !self.permissions.contains(&Permission::Log) {
            return Err(Trap::Denied("log"));
        }
        self.log.push(format!("[{}] {message}", self.id));
        Ok(())
    }
}

/// Loads code mods through a runtime and calls them.
pub struct CodeModHost<R> {
    runtime: R,
    policy: Policy,
    mods: BTreeMap<String, LoadedMod>,
    log: Vec<String>,
}

impl<R: ModRuntime> CodeModHost<R> {
    /// A host with no mod loaded.
    pub fn new(runtime: R, policy: Policy) -> Self {
        Self {
            runtime,
            policy,
            mods: BTreeMap::new(),
            log: Vec::new(),
        }
    }

    /// Loads a mod from the text of its manifest and the bytes of its program.
    ///
    /// The checks run in this order, and the runtime sees the program only when all pass:
    /// manifest rules, interface version, permissions against the policy, id not yet loaded.
    ///
    /// # Errors
    ///
    /// Returns the [`LoadError`] of the first check that fails.
    pub fn load(&mut self, manifest: &str, program: &[u8]) -> Result<&LoadedMod, LoadError> {
        let manifest = parse_manifest(manifest).map_err(LoadError::Manifest)?;
        if !InterfaceVersion::HOST.runs(manifest.interface) {
            return Err(LoadError::Interface {
                wanted: manifest.interface,
                host: InterfaceVersion::HOST,
            });
        }
        if let Some(permission) = manifest
            .permissions
            .iter()
            .find(|permission| !self.policy.grant.contains(permission))
        {
            return Err(LoadError::NotGranted(*permission));
        }
        if self.mods.contains_key(&manifest.id) {
            return Err(LoadError::AlreadyLoaded(manifest.id));
        }
        let instance = self
            .runtime
            .load(&manifest, program)
            .map_err(LoadError::Runtime)?;
        let budget = manifest
            .budget
            .map_or(self.policy.budget, |asked| asked.min(self.policy.budget));
        let id = manifest.id.clone();
        Ok(self.mods.entry(id).or_insert(LoadedMod {
            manifest,
            budget,
            instance,
            disabled: None,
        }))
    }

    /// The loaded mod with this id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&LoadedMod> {
        self.mods.get(id)
    }

    /// The ids of the loaded mods, sorted.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.mods.keys().map(String::as_str)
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
    pub fn call(&mut self, id: &str, export: &str) -> Result<Usage, Trap> {
        let Some(loaded) = self.mods.get_mut(id) else {
            return Err(Trap::NoSuchExport(format!("{id}:{export}")));
        };
        if let Some(trap) = &loaded.disabled {
            return Err(trap.clone());
        }
        let mut gate = Gate {
            id: &loaded.manifest.id,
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
