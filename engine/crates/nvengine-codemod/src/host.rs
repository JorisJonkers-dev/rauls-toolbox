// SPDX-License-Identifier: GPL-3.0-only

//! The host: it loads mods through a runtime and calls them inside their grants and their budget.

use std::collections::BTreeMap;

use nvdata_script::Function;
use nvsim_core::{CommandEnvelope, CommandSource, Grants, ModId, Tick};
use nvsim_script::{CallError, Value};

use crate::border::{check_args, cross, cross_all, cross_as, empty};
use crate::budget::{Budget, Limits};
use crate::call::{Call, EngineRows, Owner, Row};
use crate::grant::{GrantSet, Standing};
use crate::load::{LoadError, NotLoaded, Setup, Started};
use crate::manifest::{Manifest, parse_manifest};
use crate::news::{EventKind, Mailbox, News, RowKind};
use crate::note::{Note, What};
use crate::offer::Offered;
use crate::order::{OrderProblem, order};
use crate::runtime::{FunctionId, HookId, HostCalls, ModInstance, ModRuntime, Names, Ran, Trap};

/// A mod the host holds.
pub struct LoadedMod {
    manifest: Manifest,
    budget: Budget,
    /// `None` while it runs.
    instance: Option<Box<dyn ModInstance>>,
    /// Set when a call went over budget or failed. A disabled mod is not called again.
    disabled: Option<Trap>,
    mail: Mailbox,
    /// The hooks that it answers.
    hooks: Vec<HookId>,
    /// The number of the last command it sent.
    seq: u64,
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

    /// As whom the mod sends its commands.
    #[must_use]
    pub fn source(&self) -> CommandSource {
        CommandSource::CodeMod(self.manifest.id.clone())
    }

    /// The number for a new command. No number is used twice, also when its command is lost.
    pub(crate) fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }
}

/// What a hook made of a value.
#[derive(Debug, Clone, PartialEq)]
pub struct HookResult {
    /// The value to go on with. Without a mod that changed it, it is the input.
    pub value: Value,
    /// The mods that failed at it. The value went past them unchanged.
    pub failed: Vec<ModId>,
}

/// What the mods want after a tick.
#[derive(Debug, PartialEq, Eq)]
pub struct Turn<C> {
    /// The commands of all mods since the last turn, for the next tick. The simulation lets them
    /// through its gate like those of anybody else.
    pub commands: Vec<CommandEnvelope<C>>,
    /// What there is to say about the mods since the last turn.
    pub notes: Vec<Note>,
}

/// Loads code mods through a runtime and calls them.
///
/// Around a tick it is used like this: [`CodeModHost::begin`] before the simulation makes the tick,
/// [`CodeModHost::run_hook`] and [`CodeModHost::call_function`] while it does, and
/// [`CodeModHost::deliver`] after it.
pub struct CodeModHost<C> {
    /// In the order in which they run.
    mods: Vec<LoadedMod>,
    /// The rows of the engine, then the functions of the mods.
    rows: Vec<Row>,
    limits: Limits,
    /// The tick that is made, or that was made last.
    now: Tick,
    outbox: Vec<CommandEnvelope<C>>,
    notes: Vec<Note>,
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
        let mut host = Self {
            mods: Vec::new(),
            rows: setup
                .offer
                .rows
                .iter()
                .cloned()
                .map(Row::of_engine)
                .collect(),
            limits: setup.limits,
            now: Tick(0),
            outbox: Vec::new(),
            notes: Vec::new(),
        };
        let found = order(read.iter().map(|(_, manifest)| manifest));
        let refused = found.refused.into_iter();
        let mut refused: Vec<_> = refused
            .map(|(at, problems)| (at, LoadError::Order(problems)))
            .collect();
        for at in found.mods {
            let (place, manifest) = &read[at];
            match host.load(runtime, setup, manifest, profile[*place].program) {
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
        program: &[u8],
    ) -> Result<Option<GrantSet>, LoadError> {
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
        let budget = manifest.budget.within(self.limits.call);
        let ran = runtime.load(manifest, program, &names, budget);
        let hooks = names.hooks.into_values().collect();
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
        self.mods.push(LoadedMod {
            manifest: manifest.clone(),
            budget,
            instance: Some(instance),
            disabled: None,
            mail,
            hooks,
            seq: 0,
        });
        let at = self.mods.len() - 1;
        for scope in unmet {
            self.note(at, What::NoPlugin(scope));
        }
        Ok(renewal)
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

    /// Every row of the function table: those of the engine, then those of the mods, also of mods
    /// that do not run. Scripts call a function of a mod by the number that stands here.
    pub fn functions(&self) -> impl Iterator<Item = (FunctionId, &Function)> {
        let numbers = (0..).map(FunctionId);
        numbers.zip(self.rows.iter().map(|row| &row.function))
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
            let permissions = loaded.manifest.permissions.iter();
            permissions.fold(grants, |grants, permission| {
                grants.with(loaded.source(), *permission)
            })
        })
    }

    /// Goes on from a save. `highest` is the number of the last command that the simulation took
    /// from each source, as its inbox gives it. What waited for the mods belongs to another game and
    /// is dropped.
    pub fn go_on_from<'a>(
        &mut self,
        tick: Tick,
        highest: impl IntoIterator<Item = (&'a CommandSource, u64)>,
    ) {
        self.now = tick;
        self.outbox.clear();
        let highest: BTreeMap<_, _> = highest.into_iter().collect();
        for loaded in &mut self.mods {
            loaded.seq = highest.get(&loaded.source()).copied().unwrap_or(0);
            loaded.mail.start_again();
        }
    }

    /// The tick that is made, or that was made last.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        self.now
    }

    /// Starts a tick. Everything until the next one counts for it.
    pub fn begin(&mut self, tick: Tick) {
        self.now = tick;
    }

    /// Lets every mod that answers this hook change a value, one after the other in their order.
    ///
    /// A mod can only read here. One that fails, or gives a value of another type, is passed over.
    pub fn run_hook(
        &mut self,
        engine: &mut dyn EngineRows<C>,
        hook: HookId,
        input: Value,
    ) -> HookResult {
        let mut failed = Vec::new();
        // The rule goes on with its own value when that cannot be shown to a mod.
        let Ok(mut value) = cross(input.clone()) else {
            return HookResult {
                value: input,
                failed,
            };
        };
        for at in 0..self.mods.len() {
            let loaded = &self.mods[at];
            if loaded.disabled.is_some() || !loaded.hooks.contains(&hook) {
                continue;
            }
            let ty = value.ty();
            let changed = self.enter(engine, at, false, "a hook", |instance, host, budget| {
                let ran = instance.on_hook(hook, &value, host, budget);
                ran.and_then(|value| cross_as(ty, value).map_err(Trap::BadValue))
            });
            match changed {
                Ok(changed) => value = changed,
                Err(_) => failed.push(self.mods[at].manifest.id.clone()),
            }
        }
        HookResult { value, failed }
    }

    /// Calls a function of a mod for a script. What the function changes becomes commands of that
    /// mod for the next tick, with the permissions of the mod.
    ///
    /// A function whose mod does not run, or fails, gives the empty value of its type. The script
    /// goes on, and a note says so.
    ///
    /// # Errors
    ///
    /// Returns a [`CallError`] when there is no such function of a mod, or the arguments do not fit
    /// its row.
    pub fn call_function(
        &mut self,
        engine: &mut dyn EngineRows<C>,
        function: FunctionId,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let unknown = || CallError::UnknownFunction(format!("number {}", function.0));
        let place = usize::try_from(function.0).map_err(|_| unknown())?;
        let row = self.rows.get(place).cloned().ok_or_else(unknown)?;
        check_args(&row.function, args)?;
        let args = cross_all(args.iter().cloned())
            .map_err(|bad| CallError::Failed(format!("`{}`: {bad}", row.function.name)))?;
        let (name, ty) = (&row.function.name, row.function.returns);
        let at = match row.owner {
            Owner::Engine(_) => return Err(unknown()),
            Owner::Absent(id) => {
                self.notes.push(Note {
                    tick: self.now,
                    id,
                    what: What::NotRunning(name.clone()),
                });
                return Ok(empty(ty));
            }
            Owner::Mod(at) => at,
        };
        if self.mods[at].disabled.is_some() {
            self.note(at, What::NotRunning(name.clone()));
            return Ok(empty(ty));
        }
        let value = self.enter(engine, at, true, name, |instance, host, budget| {
            let ran = instance.call_function(function, &args, host, budget);
            ran.and_then(|value| cross_as(ty, value).map_err(Trap::BadValue))
        });
        Ok(value.unwrap_or_else(|_| empty(ty)))
    }

    /// Tells every mod what it wants to know about the tick, in the order of the mods, and gives
    /// back what they want.
    ///
    /// A mod for which there is nothing is not called.
    pub fn deliver(&mut self, engine: &mut dyn EngineRows<C>, news: &News<'_>) -> Turn<C> {
        let most = self.limits.delivery;
        for at in 0..self.mods.len() {
            let loaded = &mut self.mods[at];
            if loaded.disabled.is_some() {
                continue;
            }
            loaded.mail.put(&loaded.source(), news, most);
            let Some(delivery) = loaded.mail.take(self.now, most) else {
                continue;
            };
            // Why it failed is in the notes, and nobody waits for a value.
            let _ = self.enter(engine, at, true, "the events", |instance, host, budget| {
                instance.on_events(&delivery, host, budget)
            });
        }
        Turn {
            commands: std::mem::take(&mut self.outbox),
            notes: std::mem::take(&mut self.notes),
        }
    }

    /// Runs one call into a mod. What it sent goes into the outbox when it did not fail.
    fn enter<T>(
        &mut self,
        engine: &mut dyn EngineRows<C>,
        at: usize,
        may_write: bool,
        call: &str,
        run: impl FnOnce(&mut dyn ModInstance, &mut dyn HostCalls, Budget) -> Ran<T>,
    ) -> Result<T, Trap> {
        let budget = self.mods[at].budget;
        let Some(mut instance) = self.mods[at].instance.take() else {
            return Err(Trap::Failed("the mod is running already".to_owned()));
        };
        let mut running = Call {
            mods: &mut self.mods,
            rows: &self.rows,
            engine,
            notes: &mut self.notes,
            now: self.now,
            at,
            may_write,
            commands: Vec::new(),
        };
        let ran = run(instance.as_mut(), &mut running, budget);
        let commands = running.commands;
        self.mods[at].instance = Some(instance);
        let result = checked(ran, budget);
        match &result {
            Ok(_) => {
                let source = self.mods[at].source();
                let tick = self.now.next();
                self.outbox
                    .extend(commands.into_iter().map(|(seq, command)| CommandEnvelope {
                        source: source.clone(),
                        seq,
                        tick,
                        command,
                    }));
            }
            Err(trap) => {
                self.mods[at].disabled = Some(trap.clone());
                let (call, trap) = (call.to_owned(), trap.clone());
                self.note(at, What::Failed { call, trap });
            }
        }
        result
    }

    fn note(&mut self, at: usize, what: What) {
        self.notes.push(Note {
            tick: self.now,
            id: self.mods[at].manifest.id.clone(),
            what,
        });
    }
}

/// What a call gave, when the cost that the runtime reports is inside the budget. A runtime that
/// did not stop the mod in time is caught here.
fn checked<T>(ran: Ran<T>, budget: Budget) -> Result<T, Trap> {
    if ran.usage.within(budget) {
        ran.result
    } else {
        Err(Trap::OverBudget(ran.usage))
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
