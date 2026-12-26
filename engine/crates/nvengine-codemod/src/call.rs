// SPDX-License-Identifier: GPL-3.0-only

//! One call into a mod, and what the mod may call while it runs.

use nvdata_resolve::{Error, FormId, FormKey, LoadOrder};
use nvdata_script::{Capability, Effect, Function};
use nvsim_core::{ModId, Permission};
use nvsim_moddata::Schema;
use nvsim_script::{CallError, Value};

use crate::border::{BadValue, check_args, cross_all, cross_as};
use crate::budget::{Budget, Cost, Over, Usage};
use crate::data::NO_DATA;
use crate::loaded::LoadedMod;
use crate::news::Ticket;
use crate::note::{Notes, What};
use crate::permission::{LOG, TEST, needed};
use crate::runtime::{FunctionId, HostCalls, Ran, Refused, Reply, Trap};
use crate::text::shown;

/// What stands behind the rows of the engine when a mod calls one.
///
/// It exists so that the host knows neither the state of the game nor its commands. `C` is the
/// command of the game. The host has checked the arguments and the permissions of the row before,
/// and `caller` is the mod whose program calls. What a mod sees of its own data depends on that and
/// never on an argument: ask [`read_data`](crate::read_data) and
/// [`change_data`](crate::change_data) first.
pub trait EngineRows<C> {
    /// The value of a row that reads, as the game is now.
    ///
    /// # Errors
    ///
    /// Returns what the mod gets to know when there is no value.
    fn read(
        &mut self,
        caller: Caller<'_>,
        row: &Function,
        args: &[Value],
    ) -> Result<Value, CallError>;

    /// The command for a row that writes. Nothing is changed yet: the simulation applies it at the
    /// start of the next tick, behind its gate. The command is lost when the call of the mod fails
    /// later.
    ///
    /// # Errors
    ///
    /// Returns what the mod gets to know when the arguments make no command.
    fn command(
        &mut self,
        caller: Caller<'_>,
        row: &Function,
        args: &[Value],
    ) -> Result<C, CallError>;

    /// Does one of the [`Offer::tests`](crate::Offer::tests) for a program that tests a mod, at once.
    ///
    /// # Errors
    ///
    /// Returns what the program gets to know when it does not go. That is always so where no tests run.
    fn test(
        &mut self,
        caller: Caller<'_>,
        row: &Function,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let _ = (caller, args);
        Err(CallError::NoBody(row.name.clone()))
    }

    /// Whether this form is there now: one of a plugin, or one that was made in play and is not gone
    /// again. The host asks before a mod can name it to a row. Every machine has to give the same
    /// answer, so it comes from the state of the simulation (`Forms::record_kind` of `nvsim-core`).
    fn has_form(&mut self, form: FormId) -> bool;
}

/// The mod whose program calls a row of the engine. The host says it, and the mod has no part in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caller<'a> {
    /// Its id.
    pub id: &'a ModId,
    /// What it declares to keep.
    pub data: Option<&'a Schema>,
}

/// Whose body a row of the function table has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    /// The engine. The permissions are those that a mod needs for it.
    Engine(Vec<Permission>),
    /// The command that runs tests.
    Tests,
    /// The loaded mod at this place in the order.
    Mod(usize),
    /// A mod that was not loaded. Scripts still find the row.
    Absent(ModId),
}

/// A row of the function table as mods and scripts see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub function: Function,
    pub owner: Owner,
}

impl Row {
    /// A row of the engine.
    pub fn of_engine(function: Function) -> Self {
        let owner = Owner::Engine(needed(&function));
        Self { function, owner }
    }
}

/// A mod that runs, and the steps that its program took so far.
pub struct Frame {
    pub at: usize,
    pub steps: u64,
}

/// How far one call of the host into a mod goes, whatever the permissions of the mod are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum May {
    /// It may call every row.
    Write,
    /// It may call the rows that read.
    Read,
    /// It may call the rows of the engine that read. Functions of other mods cannot run now.
    ReadAlone,
}

/// One call into a mod while it runs, with the calls from there into other mods.
pub struct Call<'a, C> {
    pub mods: &'a mut [LoadedMod],
    pub rows: &'a [Row],
    pub plugins: &'a LoadOrder,
    pub engine: &'a mut dyn EngineRows<C>,
    pub notes: &'a mut Notes,
    /// How many functions of mods can stand inside each other.
    pub nesting: usize,
    /// What the whole call may cost.
    pub budget: Budget,
    /// Which rows the mod may call.
    pub may: May,
    /// The mod that was called, then the ones whose functions run inside each other.
    pub frames: Vec<Frame>,
    /// The steps of the functions of other mods that are done.
    pub done: u64,
    pub calls: u32,
    /// What the mod sent so far, each with its number.
    pub commands: Vec<(u64, C)>,
    /// The limit that the call went over. It has failed then.
    pub stopped: Option<Over>,
}

impl<C> Call<'_, C> {
    /// The mod whose program runs now.
    pub fn running(&self) -> usize {
        self.frames.last().map_or(0, |frame| frame.at)
    }

    /// The steps of the whole call so far.
    fn steps(&self) -> u64 {
        let open = self.frames.iter().map(|frame| frame.steps);
        open.fold(self.done, u64::saturating_add)
    }

    /// Goes on when the call is inside its budget. The memory is not known before the end.
    fn check(&mut self) -> Result<(), Refused> {
        let usage = Usage {
            cost: Cost {
                steps: self.steps(),
                memory_bytes: 0,
            },
            commands: u32::try_from(self.commands.len()).unwrap_or(u32::MAX),
            calls: self.calls,
        };
        self.stopped = self.stopped.or_else(|| usage.over(self.budget));
        self.stopped
            .map_or(Ok(()), |over| Err(Refused::Stopped(over)))
    }

    /// Counts a call of the host.
    fn count(&mut self, steps: u64) -> Result<(), Refused> {
        if let Some(frame) = self.frames.last_mut() {
            frame.steps = steps;
        }
        self.calls = self.calls.saturating_add(1);
        self.check()
    }

    /// Whether the mod that runs has these permissions.
    fn needs<'p>(
        &self,
        permissions: impl IntoIterator<Item = &'p Permission>,
    ) -> Result<(), Refused> {
        let has = &self.mods[self.running()].manifest().permissions;
        let mut needs = permissions.into_iter();
        let missing = needs.find(|permission| !has.contains(permission));
        missing.map_or(Ok(()), |missing| Err(Refused::NotAllowed(*missing)))
    }

    /// Calls a row of the engine.
    fn call_engine(
        &mut self,
        row: &Function,
        permissions: &[Permission],
        args: Vec<Value>,
    ) -> Result<Reply, Refused> {
        let writes = match row.effect {
            Effect::Reads => false,
            // A row that changes something without naming what it needs is one that nobody checked.
            Effect::Writes if !permissions.is_empty() => true,
            Effect::Writes | Effect::Both | Effect::Unsorted => return Err(Refused::NotForMods),
        };
        if writes && self.may != May::Write {
            return Err(Refused::OnlyReads);
        }
        self.needs(permissions)?;
        let args = &self.taken(row, args)?;
        check_args(row, args).map_err(Refused::Call)?;
        let at = self.running();
        let loaded = &self.mods[at];
        if row.needs.contains(&Capability::ModData) && !loaded.has_data() {
            return Err(Refused::Call(CallError::Failed(NO_DATA.to_owned())));
        }
        let caller = loaded.caller();
        if writes {
            let command = self.engine.command(caller, row, args);
            let command = command.map_err(Refused::Call)?;
            let seq = self.mods[at].next_seq();
            self.commands.push((seq, command));
            self.check()?;
            return Ok(Reply::Ticket(Ticket(seq)));
        }
        let value = self.engine.read(caller, row, args);
        let value = value.map_err(Refused::Call)?;
        let value = cross_as(row.returns, value).map_err(Refused::BadValue)?;
        Ok(Reply::Value(value))
    }

    /// Calls a function for a test. It is about the world of the test and never about the game that this
    /// host stands in, so [`May`] says nothing about it and nothing waits for the next tick.
    fn call_test(&mut self, row: &Function, args: Vec<Value>) -> Result<Reply, Refused> {
        self.needs(&[TEST])?;
        let args = &self.taken(row, args)?;
        check_args(row, args).map_err(Refused::Call)?;
        let caller = self.mods[self.running()].caller();
        let value = self.engine.test(caller, row, args);
        let value = value.map_err(Refused::Call)?;
        let value = cross_as(row.returns, value).map_err(Refused::BadValue)?;
        Ok(Reply::Value(value))
    }

    /// Calls a function of the mod at this place. It only reads, whatever it does otherwise. The
    /// steps count for the mod that was called first; the memory is that of each mod itself.
    ///
    /// The value can hold anything that the other mod read or was told in this tick. So the caller
    /// needs the permission for all of that, and no mod borrows the rights of another.
    fn call_mod(
        &mut self,
        id: FunctionId,
        row: &Function,
        at: usize,
        args: Vec<Value>,
    ) -> Result<Reply, Refused> {
        if self.frames.iter().any(|frame| frame.at == at) {
            return Err(Refused::RunsAlready);
        }
        let caller = self.mods[self.running()].manifest();
        if !caller.depends.contains_key(&self.mods[at].manifest().id) {
            return Err(Refused::NotForMods);
        }
        if self.may == May::ReadAlone {
            return Err(Refused::Alone);
        }
        self.needs(&self.mods[at].knows)?;
        if self.frames.len() > self.nesting {
            return Err(Refused::TooDeep);
        }
        let args = &self.taken(row, args)?;
        check_args(row, args).map_err(Refused::Call)?;
        let Some(mut instance) = self.mods[at].instance.take() else {
            return Err(Refused::NotRunning);
        };
        let budget = Budget {
            steps: self.budget.steps.saturating_sub(self.steps()),
            memory_bytes: self.mods[at].budget().memory_bytes,
            commands: 0,
            calls: self.budget.calls.saturating_sub(self.calls),
        };
        let may = std::mem::replace(&mut self.may, May::Read);
        self.frames.push(Frame { at, steps: 0 });
        let ran = instance.call_function(id, args, self, budget);
        self.frames.pop();
        self.may = may;
        self.done = self.done.saturating_add(ran.cost.steps);
        let loaded = &mut self.mods[at];
        loaded.instance = Some(instance);
        loaded.dirty = true;
        let value = checked(ran, budget).and_then(|value| {
            let value = self.given_back(at, row.returns, value, args);
            value.map_err(Trap::BadValue)
        });
        if let Err(trap) = &value {
            let loaded = &mut self.mods[at];
            loaded.forget();
            let (call, trap) = (row.name.clone(), trap.clone());
            let id = &loaded.manifest().id;
            self.notes.push_some(id, || What::Failed { call, trap });
        }
        self.check()?;
        value.map(Reply::Value).map_err(|_| Refused::Failed)
    }
}

impl<C> HostCalls for Call<'_, C> {
    fn call(
        &mut self,
        steps: u64,
        function: FunctionId,
        args: Result<Vec<Value>, BadValue>,
    ) -> Result<Reply, Refused> {
        self.count(steps)?;
        let args = args.and_then(cross_all).map_err(Refused::BadValue)?;
        let rows = self.rows;
        let place = usize::try_from(function.0).ok();
        let Some(row) = place.and_then(|place| rows.get(place)) else {
            let number = format!("number {}", function.0);
            return Err(Refused::Call(CallError::UnknownFunction(number)));
        };
        match &row.owner {
            Owner::Engine(permissions) => self.call_engine(&row.function, permissions, args),
            Owner::Tests => self.call_test(&row.function, args),
            Owner::Mod(at) => self.call_mod(function, &row.function, *at, args),
            Owner::Absent(_) => Err(Refused::NotRunning),
        }
    }

    fn log(&mut self, steps: u64, line: &str) -> Result<(), Refused> {
        self.count(steps)?;
        self.needs(&[LOG])?;
        let id = &self.mods[self.running()].manifest().id;
        self.notes.push_some(id, || What::Said(shown(line)));
        Ok(())
    }

    fn form_named(&mut self, steps: u64, name: &str) -> Result<FormId, Refused> {
        self.count(steps)?;
        let none = |why: String| Refused::NoName(why);
        let key: FormKey = name.parse().map_err(|_| {
            let name = shown(name);
            none(format!(
                "`{name}` is no name of a form like `Plugin.esp:000801`"
            ))
        })?;
        let plugin = shown(key.plugin.as_str());
        let form = self.plugins.from_key(&key);
        let form = form.map_err(|_| none(format!("the plugin `{plugin}` is not loaded")))?;
        if !self.engine.has_form(form) {
            return Err(none(format!("`{plugin}` has no form {}", key.local)));
        }
        Ok(form)
    }

    fn form_name(&mut self, steps: u64, form: Result<FormId, BadValue>) -> Result<String, Refused> {
        self.count(steps)?;
        let form = form.and_then(|form| self.there(form));
        let form = form.map_err(Refused::BadValue)?;
        match self.plugins.to_key(form) {
            Ok(key) => Ok(key.to_string()),
            Err(Error::RunTimeForm { .. }) => Err(Refused::NoName(format!(
                "the form {form} was made in play, so it has no name"
            ))),
            Err(_) => Err(Refused::BadValue(BadValue::NoForm(form.as_u64()))),
        }
    }
}

/// What a program gave, when the cost that the runtime reports is inside the budget. A runtime that
/// did not stop the mod in time is caught here.
pub fn checked<T>(ran: Ran<T>, budget: Budget) -> Result<T, Trap> {
    if let Some(over) = ran.cost.over(budget) {
        return Err(Trap::OverBudget(over));
    }
    ran.result.map_err(|trap| match trap {
        Trap::Failed(reason) => Trap::Failed(shown(&reason)),
        trap => trap,
    })
}
