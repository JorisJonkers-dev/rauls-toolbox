// SPDX-License-Identifier: GPL-3.0-only

//! One call into a mod, and what the mod may call while it runs.

use nvdata_script::{Effect, Function};
use nvsim_core::{ModId, Permission, Tick};
use nvsim_script::{CallError, Value};

use crate::border::{check_args, cross_all, cross_as};
use crate::note::{Note, What};
use crate::permission::{LOG, needed};
use crate::runtime::{FunctionId, HostCalls, Refused, Reply};
use crate::text::shown;

use crate::host::LoadedMod;
use crate::news::Ticket;

/// What stands behind the rows of the engine when a mod calls one.
///
/// It exists so that the host knows neither the state of the game nor its commands. `C` is the
/// command of the game. The host has checked the arguments and the permissions of the row before.
pub trait EngineRows<C> {
    /// The value of a row that reads, as the game is now.
    ///
    /// # Errors
    ///
    /// Returns what the mod gets to know when there is no value.
    fn read(&mut self, row: &Function, args: &[Value]) -> Result<Value, CallError>;

    /// The command for a row that writes. Nothing is changed yet: the simulation applies it at the
    /// start of the next tick, behind its gate.
    ///
    /// # Errors
    ///
    /// Returns what the mod gets to know when the arguments make no command.
    fn command(&mut self, row: &Function, args: &[Value]) -> Result<C, CallError>;
}

/// Whose body a row of the function table has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    /// The engine. The permissions are those that a mod needs for it.
    Engine(Vec<Permission>),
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

/// One call into a mod while it runs.
pub struct Call<'a, C> {
    pub mods: &'a mut [LoadedMod],
    pub rows: &'a [Row],
    pub engine: &'a mut dyn EngineRows<C>,
    pub notes: &'a mut Vec<Note>,
    pub now: Tick,
    /// The mod that runs.
    pub at: usize,
    /// Whether it may call a row that writes.
    pub may_write: bool,
    /// What it sent so far, each with its number.
    pub commands: Vec<(u64, C)>,
}

impl<C> Call<'_, C> {
    fn needs(&self, permissions: &[Permission]) -> Result<(), Refused> {
        let has = &self.mods[self.at].manifest().permissions;
        let missing = permissions
            .iter()
            .find(|permission| !has.contains(permission));
        missing.map_or(Ok(()), |missing| Err(Refused::NotAllowed(*missing)))
    }

    /// Calls a row of the engine.
    fn call_engine(
        &mut self,
        row: &Function,
        permissions: &[Permission],
        args: &[Value],
    ) -> Result<Reply, Refused> {
        let writes = match row.effect {
            Effect::Reads => false,
            // A row that changes something without naming what it needs is one that nobody checked.
            Effect::Writes if !permissions.is_empty() => true,
            Effect::Writes | Effect::Both | Effect::Unsorted => return Err(Refused::NotForMods),
        };
        if writes && !self.may_write {
            return Err(Refused::OnlyReads);
        }
        self.needs(permissions)?;
        check_args(row, args).map_err(Refused::Call)?;
        if writes {
            let command = self.engine.command(row, args).map_err(Refused::Call)?;
            let seq = self.mods[self.at].next_seq();
            self.commands.push((seq, command));
            return Ok(Reply::Ticket(Ticket(seq)));
        }
        let value = self.engine.read(row, args).map_err(Refused::Call)?;
        let value = cross_as(row.returns, value).map_err(Refused::BadValue)?;
        Ok(Reply::Value(value))
    }
}

impl<C> HostCalls for Call<'_, C> {
    fn call(&mut self, function: FunctionId, args: Vec<Value>) -> Result<Reply, Refused> {
        let args = cross_all(args).map_err(Refused::BadValue)?;
        let rows = self.rows;
        let place = usize::try_from(function.0).ok();
        let Some(Row { function, owner }) = place.and_then(|place| rows.get(place)) else {
            let number = format!("number {}", function.0);
            return Err(Refused::Call(CallError::UnknownFunction(number)));
        };
        match owner {
            Owner::Engine(permissions) => self.call_engine(function, permissions, &args),
            // Mods do not call each other yet.
            Owner::Mod(_) | Owner::Absent(_) => Err(Refused::NotForMods),
        }
    }

    fn log(&mut self, line: &str) -> Result<(), Refused> {
        self.needs(&[LOG])?;
        self.notes.push(Note {
            tick: self.now,
            id: self.mods[self.at].manifest().id.clone(),
            what: What::Said(shown(line)),
        });
        Ok(())
    }
}
