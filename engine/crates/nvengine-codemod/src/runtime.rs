// SPDX-License-Identifier: GPL-3.0-only

//! The seam between the host and a sandbox technology.

use std::collections::BTreeMap;
use std::fmt;

use nvdata_resolve::FormId;
use nvsim_core::Permission;
use nvsim_script::{CallError, Value};

use crate::border::BadValue;
use crate::budget::{Budget, Cost, Over};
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
    OverBudget(Over),
    /// The mod gave a value that cannot cross the border.
    BadValue(BadValue),
    /// The mod's program failed. The words are its own.
    Failed(String),
}

impl fmt::Display for Trap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverBudget(over) => write!(f, "the mod went over its budget: {over}"),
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
    /// No form has this name, or the form has none. This is why.
    NoName(String),
    /// The row does not take the call.
    Call(CallError),
    /// The function belongs to a mod that is running already: this one, or one that called it.
    RunsAlready,
    /// The function belongs to a mod that does not run.
    NotRunning,
    /// Too many functions of mods stand inside each other.
    TooDeep,
    /// The function belongs to another mod, and none of them can run here: they may not have their
    /// data yet.
    Alone,
    /// The function of the other mod failed.
    Failed,
    /// The mod went over its budget with this. The whole call has failed, whatever it still does,
    /// and the runtime stops the program here.
    Stopped(Over),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAllowed(permission) => write!(f, "the permission `{permission}` is missing"),
            Self::OnlyReads => f.write_str("a function that changes something cannot run here"),
            Self::NotForMods => f.write_str("no code mod can call this function"),
            Self::BadValue(bad) => bad.fmt(f),
            Self::NoName(why) => f.write_str(why),
            Self::Call(error) => error.fmt(f),
            Self::RunsAlready => f.write_str("the mod of this function is running already"),
            Self::NotRunning => f.write_str("the mod of this function does not run"),
            Self::Alone => f.write_str("a function of another mod cannot run here"),
            Self::TooDeep => f.write_str("too many functions of mods call each other"),
            Self::Failed => f.write_str("the function of the other mod failed"),
            Self::Stopped(over) => over.fmt(f),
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
///
/// `steps` is what the program did cost so far in this call. With it a function of another mod gets
/// no more than what is left. The host adds what such a function cost, so the runtime reports only
/// the cost of its own program.
pub trait HostCalls {
    /// `host.call` of the interface: calls a row of the function table. `args` is what the program
    /// handed in, or why that is no value: the call counts, and is refused, in the same way.
    ///
    /// # Errors
    ///
    /// Returns what the mod gets to know when the call is [`Refused`]. After [`Refused::Stopped`]
    /// the runtime stops the program.
    fn call(
        &mut self,
        steps: u64,
        function: FunctionId,
        args: Result<Vec<Value>, BadValue>,
    ) -> Result<Reply, Refused>;

    /// `host.log` of the interface: writes a line for the author of the mod into the run log. A
    /// line that does not fit there any more is counted, and that is no failure.
    ///
    /// # Errors
    ///
    /// The same as for [`HostCalls::call`].
    fn log(&mut self, steps: u64, line: &str) -> Result<(), Refused>;

    /// `host.form-named` of the interface: the form with a name like `Made Up.esp:000801`.
    ///
    /// # Errors
    ///
    /// Returns [`Refused::NoName`] when there is none, and the same as [`HostCalls::call`] for a call
    /// that is one too many.
    fn form_named(&mut self, steps: u64, name: &str) -> Result<FormId, Refused>;

    /// `host.form-name` of the interface: the name of a form. `form` is what the program handed in, or
    /// why that is none ([`form`](crate::form)).
    ///
    /// # Errors
    ///
    /// Returns [`Refused::NoName`] when it was made in play, and the same as [`HostCalls::call`] when
    /// it is not there.
    fn form_name(&mut self, steps: u64, form: Result<FormId, BadValue>) -> Result<String, Refused>;
}

/// What a call into a program gave, and what it cost. The cost counts for a call that failed too.
#[derive(Debug, Clone, PartialEq)]
pub struct Ran<T> {
    /// What this program did cost, without the functions of other mods that it called.
    pub cost: Cost,
    /// What the call gave, or why it stopped.
    pub result: Result<T, Trap>,
}

impl<T> Ran<T> {
    /// The same with another value, which can still be refused.
    pub(crate) fn and_then<U>(self, next: impl FnOnce(T) -> Result<U, Trap>) -> Ran<U> {
        Ran {
            cost: self.cost,
            result: self.result.and_then(next),
        }
    }
}

/// A value that a mod keeps, as `migrate` gets and gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptValue {
    /// The name under which it is kept.
    pub name: String,
    /// What it is about: nothing for the game, or a form. The number counts for one call, and the
    /// same one stands for the same form.
    pub about: Option<u32>,
    /// The value.
    pub value: Value,
}

/// One loaded mod.
///
/// The runtime stops a call that goes over the budget and gives [`Trap::OverBudget`]. The host
/// checks the reported cost again.
pub trait ModInstance {
    /// Puts the memory of the mod back to how it was right after loading. The host does it before
    /// every tick in which the mod is called and after a call that failed, so that the mod
    /// remembers the same on every machine. No code of the mod runs for it, and it cannot fail.
    fn clear(&mut self);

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

    /// Lets the mod make its data for the schema of its manifest from what it kept under the older
    /// schema `from`.
    fn migrate(
        &mut self,
        from: u32,
        old: &[KeptValue],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Vec<KeptValue>>;
}

/// A sandbox technology: it turns a mod's program into an instance.
///
/// This trait is the whole seam. The host never names a technology. `nvengine-codemod-wasm` is the
/// one for WebAssembly components, and one for Luau is planned. The tests of this crate use a fake.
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
