// SPDX-License-Identifier: GPL-3.0-only

//! The host: it loads mods through a runtime and calls them inside their grants and their budget.

use std::collections::BTreeMap;

use nvdata_resolve::LoadOrder;
use nvdata_script::Function;
use nvsim_core::{Answer, CommandEnvelope, CommandSource, Grants, ModId, Tick};
use nvsim_script::{CallError, Value};

use crate::border::{check_args, cross, cross_all, empty};
use crate::budget::{Budget, Cost, Limits, Usage};
use crate::call::{Call, EngineRows, Frame, May, Owner, Row, checked};
use crate::loaded::{Disabled, LoadedMod};
use crate::news::{News, Ticket};
use crate::note::{Note, Notes, What};
use crate::open::DataState;
use crate::runtime::{FunctionId, HookId, ModInstance, Ran, Trap};

/// What a hook made of a value.
#[derive(Debug, Clone, PartialEq)]
pub struct HookResult {
    /// The value to go on with. Without a mod that changed it, it is the input.
    pub value: Value,
    /// The mods that failed at it. The value went past them unchanged, as past one that was not
    /// called because it used up what it has for the tick.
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
/// [`CodeModHost::deliver`] after it. A mod that keeps data gets it with
/// [`CodeModHost::open_data`] before the first tick.
pub struct CodeModHost<C> {
    /// In the order in which they run.
    pub(crate) mods: Vec<LoadedMod>,
    /// The rows of the engine, then the functions of the mods.
    pub(crate) rows: Vec<Row>,
    /// The plugins of the game, for the names of its forms.
    pub(crate) plugins: LoadOrder,
    pub(crate) limits: Limits,
    /// The tick that is made, or that was made last.
    pub(crate) now: Tick,
    pub(crate) outbox: Vec<CommandEnvelope<C>>,
    pub(crate) notes: Notes,
}

impl<C> CodeModHost<C> {
    /// Every row of the function table: those of the engine, then those of the mods, also of mods
    /// that do not run. Scripts call a function of a mod by the number that stands here.
    pub fn functions(&self) -> impl Iterator<Item = (FunctionId, &Function)> {
        let numbers = (0..).map(FunctionId);
        numbers.zip(self.rows.iter().map(|row| &row.function))
    }

    /// The place of a mod in the order.
    pub(crate) fn place(&self, id: &ModId) -> Option<usize> {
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
        self.notes.begin(tick);
        self.outbox.clear();
        let highest: BTreeMap<_, _> = highest.into_iter().collect();
        for loaded in &mut self.mods {
            let highest = highest.get(&loaded.source()).copied();
            loaded.start_again(highest.unwrap_or(0));
        }
    }

    /// The tick that is made, or that was made last.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        self.now
    }

    /// Starts a tick. Everything until the next one counts for it. Every mod has its limits again,
    /// and remembers nothing of the tick before.
    pub fn begin(&mut self, tick: Tick) {
        self.now = tick;
        self.notes.begin(tick);
        for at in 0..self.mods.len() {
            if self.mods[at].waits_for_data() {
                let why = match self.mods[at].data {
                    DataState::Asks => {
                        "it is of another mod with this id, and nobody agreed that this one gets it"
                    }
                    _ => "nobody opened it before the first tick",
                };
                self.disable(at, Disabled::Data(why.to_owned()));
            }
            self.mods[at].begin(tick, &self.limits);
        }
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
            let Some(name) = self.mods[at].hooks.get(&hook) else {
                continue;
            };
            let call = format!("the hook `{name}`");
            let Some(budget) = self.ready(at) else {
                continue;
            };
            let ty = value.ty();
            let changed = self.enter(engine, at, May::Read, &call, budget, |instance, host| {
                let ran = instance.on_hook(hook, &value, host, budget);
                let given = std::slice::from_ref(&value);
                let mut changed = |value| host.given_back(at, ty, value, given);
                ran.and_then(|value| changed(value).map_err(Trap::BadValue))
            });
            match changed {
                Some(changed) => value = changed,
                None => failed.push(self.mods[at].manifest.id.clone()),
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
            Owner::Engine(_) | Owner::Tests => return Err(unknown()),
            Owner::Absent(id) => {
                let what = || What::NotRunning(name.clone());
                self.notes.push_some(&id, what);
                return Ok(empty(ty));
            }
            Owner::Mod(at) => at,
        };
        let Some(budget) = self.ready(at) else {
            let id = &self.mods[at].manifest.id;
            self.notes.push_some(id, || What::NotRunning(name.clone()));
            return Ok(empty(ty));
        };
        let value = self.enter(engine, at, May::Write, name, budget, |instance, host| {
            let ran = instance.call_function(function, &args, host, budget);
            let mut gave = |value| host.given_back(at, ty, value, &args);
            ran.and_then(|value| gave(value).map_err(Trap::BadValue))
        });
        Ok(value.unwrap_or_else(|| empty(ty)))
    }

    /// Tells every mod what it wants to know about the tick, in the order of the mods, and gives
    /// back what they want.
    ///
    /// A mod for which there is nothing is not called.
    pub fn deliver(&mut self, engine: &mut dyn EngineRows<C>, news: &News<'_>) -> Turn<C> {
        let most = self.limits.delivery;
        for at in 0..self.mods.len() {
            let opening = self.mods[at].data;
            self.data_opened(at, news.answers);
            let loaded = &mut self.mods[at];
            if loaded.instance.is_none() {
                continue;
            }
            loaded.mail.put(&loaded.source(), news, most);
            if let DataState::Sent(seq) = opening {
                loaded.mail.forget_answer(Ticket(seq));
            }
            if !loaded.mail.has_some() {
                continue;
            }
            // What a mod that rests is not told now waits for the next tick.
            let Some(budget) = self.ready(at) else {
                continue;
            };
            let Some(delivery) = self.mods[at].mail.take(self.now, most) else {
                continue;
            };
            let call = "the events";
            self.enter(engine, at, May::Write, call, budget, |instance, host| {
                instance.on_events(&delivery, host, budget)
            });
        }
        Turn {
            commands: std::mem::take(&mut self.outbox),
            notes: self.notes.take(),
        }
    }

    /// The budget for a call into this mod. `None` when the mod does not run, or has too little left
    /// for this tick; a note says the second once.
    fn ready(&mut self, at: usize) -> Option<Budget> {
        let loaded = &mut self.mods[at];
        let ready = loaded.ready(&self.limits);
        let runs = loaded.instance.is_some();
        if !ready && runs && !std::mem::replace(&mut loaded.rests, true) {
            self.notes.push(&loaded.manifest.id, What::Rests);
        }
        ready.then_some(loaded.budget)
    }

    /// Runs one call into a mod with this budget. What it sent goes into the outbox, and a call that
    /// failed gives `None`.
    pub(crate) fn enter<T>(
        &mut self,
        engine: &mut dyn EngineRows<C>,
        at: usize,
        may: May,
        call: &str,
        budget: Budget,
        run: impl FnOnce(&mut dyn ModInstance, &mut Call<'_, C>) -> Ran<T>,
    ) -> Option<T> {
        let mut instance = self.mods[at].instance.take()?;
        let mut running = Call {
            mods: &mut self.mods,
            rows: &self.rows,
            plugins: &self.plugins,
            engine,
            notes: &mut self.notes,
            nesting: self.limits.nesting,
            budget,
            may,
            frames: vec![Frame { at, steps: 0 }],
            done: 0,
            calls: 0,
            commands: Vec::new(),
            stopped: None,
        };
        let ran = run(instance.as_mut(), &mut running);
        let Call {
            done,
            calls,
            commands,
            stopped,
            ..
        } = running;
        let usage = Usage {
            cost: Cost {
                steps: ran.cost.steps.saturating_add(done),
                memory_bytes: ran.cost.memory_bytes,
            },
            commands: u32::try_from(commands.len()).unwrap_or(u32::MAX),
            calls,
        };
        let loaded = &mut self.mods[at];
        loaded.instance = Some(instance);
        loaded.dirty = true;
        let sent = loaded.spent.commands;
        loaded.spent = loaded.spent.and(usage);
        // Once the call went over a limit it has failed, whatever the program made of that.
        let result = match stopped.or_else(|| usage.over(budget)) {
            Some(over) => Err(Trap::OverBudget(over)),
            None => checked(ran, budget),
        };
        match result {
            Ok(value) => {
                self.send(at, sent, commands);
                Some(value)
            }
            Err(trap) => {
                self.fail(at, call, trap);
                None
            }
        }
    }

    /// Puts the commands of a mod that sent so many before in this tick into the outbox. Those over
    /// the limit of the tick are dropped, and the mod gets that as the answer.
    fn send(&mut self, at: usize, sent: u32, commands: Vec<(u64, C)>) {
        let loaded = &mut self.mods[at];
        let left = self.limits.tick.commands.saturating_sub(sent);
        let left = usize::try_from(left).unwrap_or(usize::MAX);
        for (nth, (seq, command)) in commands.into_iter().enumerate() {
            if nth < left {
                self.outbox.push(CommandEnvelope {
                    source: loaded.source(),
                    seq,
                    tick: self.now.next(),
                    command,
                });
            } else {
                loaded.mail.answer(Ticket(seq), Answer::Dropped);
            }
        }
    }

    /// A call into this mod failed. When that was once too often, the mod is disabled, and so are
    /// those that need it.
    fn fail(&mut self, at: usize, call: &str, trap: Trap) {
        let id = &self.mods[at].manifest.id;
        let (call, last) = (call.to_owned(), trap.clone());
        self.notes.push(id, What::Failed { call, trap });
        if self.mods[at].fail(self.now, last.clone(), &self.limits) {
            self.disable(at, Disabled::Failures(last));
        }
    }

    /// Disables a mod, and those that need it.
    pub(crate) fn disable(&mut self, at: usize, why: Disabled) {
        let mut disabled = Vec::new();
        let mut next = Some((at, why));
        while let Some((at, why)) = next {
            let loaded = &mut self.mods[at];
            disabled.push(loaded.manifest.id.clone());
            self.notes
                .push(&loaded.manifest.id, What::Disabled(why.clone()));
            loaded.disable(why);
            // A mod stands after everything that it needs, so one way through the order finds all.
            next = (at + 1..self.mods.len()).find_map(|at| {
                let loaded = &self.mods[at];
                loaded.instance.as_ref()?;
                let mut needs = loaded.manifest.depends.keys();
                let needs = needs.find(|needs| disabled.contains(needs))?;
                Some((at, Disabled::Needs(needs.clone())))
            });
        }
    }
}
