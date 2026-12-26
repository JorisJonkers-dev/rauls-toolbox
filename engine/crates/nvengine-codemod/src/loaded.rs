// SPDX-License-Identifier: GPL-3.0-only

//! One mod that was loaded, and how it fares.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

use nvsim_core::{CommandSource, ModId, Permission, Tick};

use crate::budget::{Budget, Limits, Usage};
use crate::call::Caller;
use crate::interface::Interface;
use crate::manifest::Manifest;
use crate::news::Mailbox;
use crate::open::DataState;
use crate::runtime::{HookId, ModInstance, Trap};

/// How a mod fares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModStatus {
    /// It runs.
    Running,
    /// It runs, and failed a short time ago.
    Failed {
        /// How often.
        count: usize,
        /// Why the last time.
        last: Trap,
    },
    /// It is not called any more in this session.
    Disabled(Disabled),
}

/// Why a mod is disabled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Disabled {
    /// It failed too often within a short time. This is the last time.
    Failures(Trap),
    /// It needs a mod that is disabled.
    Needs(ModId),
    /// It cannot have the data that it declares, for this reason. What is kept in the game stays as
    /// it is.
    Data(String),
}

impl fmt::Display for Disabled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failures(last) => write!(f, "it failed too often, the last time because {last}"),
            Self::Needs(needs) => write!(f, "it needs `{needs}`, which is disabled"),
            Self::Data(why) => write!(f, "it cannot use its data: {why}"),
        }
    }
}

/// Where a mod stands with its data before anybody opened it.
fn data_at_first(manifest: &Manifest) -> DataState {
    match manifest.data {
        Some(_) => DataState::Waits,
        None => DataState::None,
    }
}

/// A mod the host holds.
pub struct LoadedMod {
    pub(crate) manifest: Manifest,
    /// Where the mod came from.
    pub(crate) came_from: String,
    /// Whether it has a value for a form. A mod for version 0.4 of the interface has none.
    pub(crate) has_forms: bool,
    /// What one call may cost.
    pub(crate) budget: Budget,
    /// `None` while it runs, and when it is disabled.
    pub(crate) instance: Option<Box<dyn ModInstance>>,
    pub(crate) mail: Mailbox,
    /// The permissions behind everything that its memory can hold.
    pub(crate) knows: BTreeSet<Permission>,
    /// The hooks that it answers, with their names.
    pub(crate) hooks: BTreeMap<HookId, String>,
    /// The number of the last command it sent.
    pub(crate) seq: u64,
    /// Whether it has its data.
    pub(crate) data: DataState,
    /// What it did cost in this tick.
    pub(crate) spent: Usage,
    /// Whether its memory can hold something of this tick.
    pub(crate) dirty: bool,
    /// Whether it was noted that too little is left for it in this tick.
    pub(crate) rests: bool,
    /// The ticks of the last failures, the oldest first.
    failures: VecDeque<Tick>,
    /// The last failure.
    last: Option<Trap>,
    disabled: Option<Disabled>,
}

impl LoadedMod {
    pub(crate) fn new(
        (manifest, came_from): (Manifest, String),
        budget: Budget,
        instance: Box<dyn ModInstance>,
        knows: BTreeSet<Permission>,
        mail: Mailbox,
        hooks: BTreeMap<HookId, String>,
    ) -> Self {
        let data = data_at_first(&manifest);
        let has_forms = Interface::of(&manifest).is_some_and(Interface::has_forms);
        Self {
            manifest,
            has_forms,
            came_from,
            budget,
            instance: Some(instance),
            knows,
            mail,
            hooks,
            seq: 0,
            data,
            spent: Usage::default(),
            dirty: false,
            rests: false,
            failures: VecDeque::new(),
            last: None,
            disabled: None,
        }
    }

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

    /// What the mod did cost in this tick. Calls that other mods made into it count for those.
    #[must_use]
    pub fn spent(&self) -> Usage {
        self.spent
    }

    /// How the mod fares.
    #[must_use]
    pub fn status(&self) -> ModStatus {
        match (&self.disabled, &self.last) {
            (Some(disabled), _) => ModStatus::Disabled(disabled.clone()),
            (None, Some(last)) if !self.failures.is_empty() => ModStatus::Failed {
                count: self.failures.len(),
                last: last.clone(),
            },
            _ => ModStatus::Running,
        }
    }

    /// As whom the mod sends its commands.
    #[must_use]
    pub fn source(&self) -> CommandSource {
        CommandSource::CodeMod(self.manifest.id.clone())
    }

    /// The mod as the rows of the engine see it.
    pub(crate) const fn caller(&self) -> Caller<'_> {
        Caller {
            id: &self.manifest.id,
            data: self.manifest.data.as_ref(),
        }
    }

    /// The number for a new command. No number is used twice, also when its command is lost.
    pub(crate) fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    /// Starts a tick: the mod has its budget again and remembers nothing (P1).
    pub(crate) fn begin(&mut self, tick: Tick, limits: &Limits) {
        self.spent = Usage::default();
        self.rests = false;
        self.clear();
        self.forget_failures(tick, limits);
    }

    /// Clears the memory of the mod.
    fn clear(&mut self) {
        if std::mem::take(&mut self.dirty)
            && let Some(instance) = &mut self.instance
        {
            instance.clear();
        }
    }

    /// A call failed: the mod loses its memory, and hears that it missed something.
    pub(crate) fn forget(&mut self) {
        self.clear();
        self.mail.miss();
    }

    /// Goes on from a save, in which `seq` is the number of its last command. What it knows and what
    /// waited for it belong to another game.
    pub(crate) fn start_again(&mut self, seq: u64) {
        self.seq = seq;
        self.spent = Usage::default();
        self.rests = false;
        self.clear();
        self.mail.start_again();
        // Their ticks are of the other game too.
        self.failures.clear();
        self.data = data_at_first(&self.manifest);
    }

    /// Whether the mod runs and somebody has to open its data before it is called.
    pub(crate) fn waits_for_data(&self) -> bool {
        self.instance.is_some() && matches!(self.data, DataState::Waits | DataState::Asks)
    }

    /// Whether the mod runs with the data in the game, or will once it is opened.
    pub(crate) fn uses_data(&self) -> bool {
        self.instance.is_some() && !matches!(self.data, DataState::None | DataState::Asks)
    }

    /// Whether the mod can use its data now.
    pub(crate) fn has_data(&self) -> bool {
        matches!(self.data, DataState::Sent(_) | DataState::Open)
    }

    /// Whether the mod runs, and has enough left in this tick for one more call.
    pub(crate) fn ready(&self, limits: &Limits) -> bool {
        let steps = self.spent.cost.steps.saturating_add(self.budget.steps);
        let calls = self.spent.calls.saturating_add(self.budget.calls);
        self.instance.is_some() && steps <= limits.tick.steps && calls <= limits.tick.calls
    }

    /// The mod failed. Says whether that was once too often.
    pub(crate) fn fail(&mut self, tick: Tick, trap: Trap, limits: &Limits) -> bool {
        self.forget();
        self.failures.push_back(tick);
        self.last = Some(trap);
        self.forget_failures(tick, limits);
        self.failures.len() >= limits.failures
    }

    fn forget_failures(&mut self, now: Tick, limits: &Limits) {
        let old = |tick: &Tick| tick.0.saturating_add(limits.failures_within) <= now.0;
        while self.failures.front().is_some_and(old) {
            self.failures.pop_front();
        }
    }

    /// The mod does not run any more. Its program and what waited for it are gone.
    pub(crate) fn disable(&mut self, why: Disabled) {
        self.instance = None;
        self.mail = Mailbox::default();
        self.disabled = Some(why);
    }
}
