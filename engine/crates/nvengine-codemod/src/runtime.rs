// SPDX-License-Identifier: GPL-3.0-only

//! The seam between the host and a sandbox technology.

use std::collections::BTreeMap;
use std::fmt;

use nvsim_core::Permission;
use nvsim_script::{CallError, Value};

use crate::border::BadValue;
use crate::budget::{Budget, Usage};
use crate::manifest::Manifest;
use crate::news::{Delivery, EventKind, RowKind, Ticket};
use crate::text::shown;

/// A row of the function table: one of the engine, or a function of a mod. The number counts for
/// one session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FunctionId(pub u32);

/// A hook: its place among those that the [`Offer`](crate::Offer) lists. The number counts for one
/// session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HookId(pub u32);

/// The numbers behind the names, for one mod.
///
/// Names stand in a program and numbers cross the border, so an engine that offers more still runs
/// a program that was built before.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names<'a> {
    /// The rows of the engine, and the functions of the mod itself and of those it needs. Whether
    /// the mod may call one is decided at the call, with a reason.
    pub functions: BTreeMap<&'a str, FunctionId>,
    /// The kinds of events that the manifest names.
    pub events: BTreeMap<&'a str, EventKind>,
    /// The kinds of rows that the manifest names.
    pub rows: BTreeMap<&'a str, RowKind>,
    /// The hooks that the manifest names.
    pub hooks: BTreeMap<&'a str, HookId>,
}

/// Why a call into a mod stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trap {
    /// The mod used more than its budget. The call was stopped.
    OverBudget(Usage),
    /// The mod gave a value that cannot cross the border.
    BadValue(BadValue),
    /// The mod's program failed. The words are its own.
    Failed(String),
}

impl fmt::Display for Trap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverBudget(usage) => write!(
                f,
                "the mod went over its budget ({} steps, {} bytes)",
                usage.steps, usage.memory_bytes
            ),
            Self::BadValue(bad) => write!(f, "the mod gave a value that it cannot give: {bad}"),
            Self::Failed(reason) => write!(f, "the mod failed: {}", shown(reason)),
        }
    }
}

impl std::error::Error for Trap {}

/// Why the engine did not do what a mod called for. The mod gets it as the result of the call and
/// goes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// A permission is missing.
    NotAllowed(Permission),
    /// The row writes, and only reading is possible here.
    OnlyReads,
    /// The row both reads and writes, or nobody sorted it yet. No mod can call it.
    NotForMods,
    /// An argument cannot cross the border.
    BadValue(BadValue),
    /// The row does not take the call.
    Call(CallError),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAllowed(permission) => write!(f, "the permission `{permission}` is missing"),
            Self::OnlyReads => f.write_str("a function that changes something cannot run here"),
            Self::NotForMods => f.write_str("no code mod can call this function"),
            Self::BadValue(bad) => bad.fmt(f),
            Self::Call(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Refused {}

/// What a call of a row gave.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    /// The row reads, and this is its value.
    Value(Value),
    /// The row writes. What became of it comes with a later delivery, under this ticket. Until then
    /// the mod still sees how it was.
    Ticket(Ticket),
}

/// What a mod may call, as the runtime sees it. The host gives a runtime an implementation that
/// checks everything; the runtime only forwards calls.
pub trait HostCalls {
    /// `host.call` of the interface: calls a row of the function table.
    ///
    /// # Errors
    ///
    /// Returns what the mod gets to know when the call is [`Refused`].
    fn call(&mut self, function: FunctionId, args: Vec<Value>) -> Result<Reply, Refused>;

    /// `host.log` of the interface: writes a line for the author of the mod into the run log.
    ///
    /// # Errors
    ///
    /// Returns [`Refused::NotAllowed`] when the mod lacks the permission.
    fn log(&mut self, line: &str) -> Result<(), Refused>;
}

/// What a call into a program gave, and what it cost. The cost counts for a call that failed too.
#[derive(Debug, Clone, PartialEq)]
pub struct Ran<T> {
    /// What the call did cost.
    pub usage: Usage,
    /// What the call gave, or why it stopped.
    pub result: Result<T, Trap>,
}

impl<T> Ran<T> {
    /// The same with another value, which can still be refused.
    pub(crate) fn and_then<U>(self, next: impl FnOnce(T) -> Result<U, Trap>) -> Ran<U> {
        Ran {
            usage: self.usage,
            result: self.result.and_then(next),
        }
    }
}

/// One loaded mod.
///
/// The runtime stops a call that goes over the budget and gives [`Trap::OverBudget`]. The host
/// checks the reported cost again.
pub trait ModInstance {
    /// Tells the mod what happened. It may call every row that it has the permission for.
    fn on_events(
        &mut self,
        delivery: &Delivery,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<()>;

    /// Lets the mod change a value inside a rule of the game. The value has to keep its type.
    fn on_hook(
        &mut self,
        hook: HookId,
        input: &Value,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value>;

    /// Calls a function that the manifest of the mod names. The arguments fit its row.
    fn call_function(
        &mut self,
        function: FunctionId,
        args: &[Value],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value>;
}

/// A sandbox technology: it turns a mod's program into an instance.
///
/// This trait is the whole seam. The host never names a technology. One implementation is
/// planned for WebAssembly components and one for Luau; neither is in the repository yet, and
/// the tests use a fake.
pub trait ModRuntime {
    /// Loads a program. Loading may run code of the program, so it has a budget like any call.
    fn load(
        &mut self,
        manifest: &Manifest,
        program: &[u8],
        names: &Names<'_>,
        budget: Budget,
    ) -> Ran<Box<dyn ModInstance>>;
}
