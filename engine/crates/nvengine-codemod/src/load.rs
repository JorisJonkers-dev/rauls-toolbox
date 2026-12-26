// SPDX-License-Identifier: GPL-3.0-only

//! What the host starts from, and why a mod is not among those that it loads.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use nvdata_resolve::LoadOrder;
use nvsim_core::{ModId, Permission, Tick};

use crate::budget::Limits;
use crate::call::{Owner, Row, checked};
use crate::grant::{GrantSet, Standing};
use crate::host::CodeModHost;
use crate::loaded::LoadedMod;
use crate::manifest::{Manifest, ManifestProblem, parse_manifest};
use crate::news::{EventKind, Mailbox, RowKind};
use crate::note::{Notes, What};
use crate::offer::{Misfit, Offer, Offered};
use crate::order::{OrderProblem, order};
use crate::permission::TEST;
use crate::runtime::{FunctionId, HookId, ModRuntime, Names, Trap};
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
    /// Where the mod came from, such as a page of a site. The data that it keeps in a game is for a
    /// mod with its id from there.
    pub came_from: &'a str,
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

impl<C> CodeModHost<C> {
    /// Loads the mods of a Profile. The host has them in the [`order`] in which they run. A mod that
    /// is not loaded stops no other one, except those that need it.
    ///
    /// The checks on a mod run in this order, and the runtime sees its program only when all pass:
    /// the rules of the manifest, its place in the order, what the engine offers, what the player
    /// granted, and that every mod it needs was loaded.
    pub fn start(runtime: &mut dyn ModRuntime, setup: &Setup<'_>) -> Started<C> {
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
        let rows = setup.offer.rows.iter().cloned().map(Row::of_engine);
        let tests = setup.offer.tests.iter().cloned().map(|function| Row {
            function,
            owner: Owner::Tests,
        });
        let mut host = Self {
            mods: Vec::new(),
            rows: rows.chain(tests).collect(),
            plugins: setup.plugins.clone(),
            limits: setup.limits,
            now: Tick(0),
            outbox: Vec::new(),
            notes: Notes::new(setup.limits.lines),
        };
        let found = order(read.iter().map(|(_, manifest)| manifest));
        let refused = found.refused.into_iter();
        let mut refused: Vec<_> = refused
            .map(|(at, problems)| (at, LoadError::Order(problems)))
            .collect();
        for at in found.mods {
            let (place, manifest) = &read[at];
            match host.load(runtime, setup, manifest, profile[*place]) {
                Ok(None) => {}
                Ok(Some(renewal)) => renewed.push((manifest.id.clone(), renewal)),
                Err(why) => refused.push((at, why)),
            }
        }
        for (at, why) in refused {
            let (place, manifest) = &read[at];
            let (place, id) = (*place, manifest.id.clone());
            // Scripts that call its functions still find them.
            host.add_rows(manifest, &Owner::Absent(id.clone()));
            let id = Some(id);
            not_loaded.push(NotLoaded { place, id, why });
        }
        not_loaded.sort_by_key(|not_loaded| not_loaded.place);
        Started {
            host,
            not_loaded,
            renewed,
        }
    }

    /// Loads a mod whose manifest is right and has its place in the order. Gives its grant when that
    /// is a new one.
    fn load(
        &mut self,
        runtime: &mut dyn ModRuntime,
        setup: &Setup<'_>,
        manifest: &Manifest,
        files: ModFiles<'_>,
    ) -> Result<Option<GrantSet>, LoadError> {
        let program = files.program;
        let offer = &setup.offer;
        let misfits = offer.misfits(manifest);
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

        let rows_before = self.rows.len();
        self.add_rows(manifest, &Owner::Mod(self.mods.len()));
        let hooks = numbers(&offer.hooks, manifest.hooks.iter());
        let hooks: BTreeMap<_, _> = hooks.map(|(name, place)| (name, HookId(place))).collect();
        let events = numbers(
            &offer.events,
            manifest.subscriptions.iter().map(|wish| &wish.kind),
        );
        let rows = numbers(
            &offer.projections,
            manifest.projections.iter().map(|wish| &wish.kind),
        );
        let names = Names {
            functions: self.functions_for(manifest),
            events: events
                .map(|(name, place)| (name, EventKind(place)))
                .collect(),
            rows: rows.map(|(name, place)| (name, RowKind(place))).collect(),
            hooks,
        };
        let Limits { call, tick, .. } = self.limits;
        let budget = manifest.budget.within(call.min(tick));
        let ran = runtime.load(manifest, program, &names, budget);
        let hooks = names.hooks.iter();
        let hooks = hooks.map(|(name, id)| (*id, (*name).to_owned())).collect();
        let instance = match checked(ran, budget) {
            Ok(instance) => instance,
            Err(trap) => {
                self.rows.truncate(rows_before);
                return Err(LoadError::Runtime(trap));
            }
        };

        let mut unmet = Vec::new();
        let mail = Mailbox::new(
            setup.plugins,
            (&offer.events, &manifest.subscriptions),
            (&offer.projections, &manifest.projections),
            &mut unmet,
        );
        for scope in unmet {
            let id = &manifest.id;
            self.notes.push_some(id, || What::NoPlugin(scope));
        }
        let loaded = LoadedMod::new(
            (manifest.clone(), files.came_from.to_owned()),
            budget,
            instance,
            self.knows(offer, manifest),
            mail,
            hooks,
        );
        self.mods.push(loaded);
        Ok(renewal)
    }

    /// The permissions behind everything that a mod gets to know, also from the functions that it can
    /// call of the mods that it needs.
    fn knows(&self, offer: &Offer, manifest: &Manifest) -> BTreeSet<Permission> {
        let mut knows = offer.behind(manifest);
        let needed = manifest.depends.keys().filter_map(|id| self.get(id));
        let told = needed.map(|other| &other.knows);
        for told in told.filter(|told| told.is_subset(&manifest.permissions)) {
            knows.extend(told);
        }
        knows
    }

    /// Adds the functions of a mod to the table. One whose name is taken is left out: it belongs to
    /// a second mod with the same id.
    fn add_rows(&mut self, manifest: &Manifest, owner: &Owner) {
        for function in &manifest.functions {
            if self
                .rows
                .iter()
                .all(|row| row.function.name != function.name)
            {
                let (function, owner) = (function.clone(), owner.clone());
                self.rows.push(Row { function, owner });
            }
        }
    }

    /// The names that a mod can call: the rows of the engine, its own functions and those of the
    /// mods that it needs.
    fn functions_for(&self, manifest: &Manifest) -> BTreeMap<&str, FunctionId> {
        let near = |row: &Row| match &row.owner {
            Owner::Engine(_) => true,
            Owner::Tests => manifest.permissions.contains(&TEST),
            Owner::Absent(_) => false,
            Owner::Mod(at) => self
                .mods
                .get(*at)
                .is_none_or(|other| manifest.depends.contains_key(&other.manifest.id)),
        };
        self.functions()
            .zip(&self.rows)
            .filter(|(_, row)| near(row))
            .map(|((id, function), _)| (function.name.as_str(), id))
            .collect()
    }
}

/// The places of these names among what the engine offers.
fn numbers<'a>(
    offered: &'a [Offered],
    names: impl Iterator<Item = &'a String>,
) -> impl Iterator<Item = (&'a str, u32)> {
    names.filter_map(|name| {
        let place = offered.iter().position(|offered| offered.name == name)?;
        Some((name.as_str(), u32::try_from(place).ok()?))
    })
}
