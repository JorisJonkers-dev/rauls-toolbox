// SPDX-License-Identifier: GPL-3.0-only

//! What belongs to one instance of a program: its limits, what it holds and the names that it can
//! look up. And why a program stopped.

use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU64;
use std::sync::Arc;

use nvengine_codemod::{Budget, Limit, Names, Over, Trap};
use wasmtime::{ResourceLimiter, Result, StoreContextMut, Trap as WasmTrap};

/// What an element of a table takes, in bytes.
const TABLE_ELEMENT_BYTES: usize = 8;

/// The most instances of modules in one program, and the most memories and tables. A component has
/// three or four of each.
const MOST_PARTS: usize = 64;

/// So many bytes that the engine copies for a program cost it one step.
pub const BYTES_PER_STEP: u64 = 8;

/// The steps for a call from one side to the other, next to those for the values that cross.
pub const CALL_STEPS: u64 = 64;

/// What Wasmtime says when a program hands over more than it may. It has no type for that error, so a
/// test looks at these words again with every new version.
const TOO_MUCH_CROSSED: &str = "fuel allocated for hostcalls has been exhausted";

/// The numbers behind the names, as the program looks them up.
#[derive(Debug, Default)]
pub struct Numbers {
    pub functions: BTreeMap<String, u32>,
    pub events: BTreeMap<String, u32>,
    pub rows: BTreeMap<String, u32>,
    pub hooks: BTreeMap<String, u32>,
}

impl From<&Names<'_>> for Numbers {
    fn from(names: &Names<'_>) -> Self {
        fn all<T: Copy>(
            names: &BTreeMap<&str, T>,
            number: impl Fn(T) -> u32,
        ) -> BTreeMap<String, u32> {
            let names = names.iter();
            names
                .map(|(name, id)| ((*name).to_owned(), number(*id)))
                .collect()
        }
        Self {
            functions: all(&names.functions, |id| id.0),
            events: all(&names.events, |kind| kind.0),
            rows: all(&names.rows, |kind| kind.0),
            hooks: all(&names.hooks, |hook| hook.0),
        }
    }
}

/// What the engine keeps for one instance of a program.
#[derive(Debug)]
pub struct State {
    /// What the program can look up. Nothing while an interpreter only reads a mod: there is no game
    /// then.
    pub numbers: Option<Arc<Numbers>>,
    /// What the call that runs now may cost.
    pub budget: Budget,
    /// The instructions that count as one step of the budget: one, or as many as an interpreter
    /// has in its [`InterpreterLimits`](crate::InterpreterLimits).
    pub instructions: NonZeroU64,
    pub held: Held,
}

impl State {
    /// The instructions for all steps of the budget.
    pub const fn all_instructions(&self) -> u64 {
        self.budget.steps.saturating_mul(self.instructions.get())
    }
}

/// The memory of a program: that of its memories and tables together. It never gets less, because a
/// program cannot give back what it has.
#[derive(Debug, Default)]
pub struct Held {
    /// The most that the mod may hold.
    pub most: u64,
    /// What its interpreter takes for itself, on top of that.
    pub free: u64,
    pub bytes: u64,
}

impl Held {
    /// The bytes that the mod answers for.
    pub const fn of_the_mod(&self) -> u64 {
        self.bytes.saturating_sub(self.free)
    }

    /// Lets a memory or a table grow. Over the limit the program is stopped, and is not told that it
    /// cannot have more: it would only fail in a way of its own.
    fn grow(&mut self, more: usize, maximum: Option<usize>, desired: usize) -> Result<bool> {
        if maximum.is_some_and(|maximum| desired > maximum) {
            return Ok(false);
        }
        let more = u64::try_from(more).unwrap_or(u64::MAX);
        let bytes = self.bytes.saturating_add(more);
        if bytes > self.most.saturating_add(self.free) {
            return Err(over(Limit::Memory, self.most));
        }
        self.bytes = bytes;
        Ok(true)
    }
}

impl ResourceLimiter for Held {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> Result<bool> {
        self.grow(desired.saturating_sub(current), maximum, desired)
    }

    fn table_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> Result<bool> {
        let more = desired.saturating_sub(current);
        self.grow(more.saturating_mul(TABLE_ELEMENT_BYTES), maximum, desired)
    }

    // The computer has no more memory. A program that was told would go on in another way than on
    // the other machines.
    fn memory_grow_failed(&mut self, error: wasmtime::Error) -> Result<()> {
        Err(error)
    }

    fn table_grow_failed(&mut self, error: wasmtime::Error) -> Result<()> {
        Err(error)
    }

    fn instances(&self) -> usize {
        MOST_PARTS
    }

    fn tables(&self) -> usize {
        MOST_PARTS
    }

    fn memories(&self) -> usize {
        MOST_PARTS
    }
}

/// The error that stops a program, with the reason that the host gets.
#[derive(Debug)]
pub struct Stop(pub Trap);

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for Stop {}

/// The program went over a limit.
pub fn over(limit: Limit, most: u64) -> wasmtime::Error {
    Stop(Trap::OverBudget(Over { limit, most })).into()
}

/// The steps that the program took so far in this call.
pub fn steps(store: &StoreContextMut<'_, State>) -> Result<u64> {
    let state = store.data();
    let instructions = state.all_instructions().saturating_sub(store.get_fuel()?);
    Ok(instructions.div_ceil(state.instructions.get()))
}

/// What the engine charges for bytes that it copies.
pub const fn price(bytes: u64) -> u64 {
    bytes / BYTES_PER_STEP
}

/// Takes steps for work that the engine does for the program. When fewer are left, the program stops.
pub fn charge(store: &mut StoreContextMut<'_, State>, steps: u64) -> Result<()> {
    let left = store.get_fuel()?.checked_sub(steps);
    store.set_fuel(left.unwrap_or(0))?;
    left.map_or_else(|| Err(WasmTrap::OutOfFuel.into()), |_| Ok(()))
}

/// Takes the steps for a call of the engine with so many bytes. An interpreter that only reads a mod
/// can make none.
pub fn enter(store: &mut StoreContextMut<'_, State>, bytes: u64) -> Result<()> {
    if store.data().numbers.is_none() {
        let words = "it calls the engine while it is read, and there is no game then";
        return Err(Stop(Trap::Failed(words.to_owned())).into());
    }
    charge(store, CALL_STEPS + price(bytes))
}

/// Why the program stopped, in words that its author can use.
pub fn why(error: &wasmtime::Error, budget: Budget) -> Trap {
    if let Some(Stop(trap)) = error.downcast_ref() {
        return trap.clone();
    }
    let most = |limit, most| Trap::OverBudget(Over { limit, most });
    let failed = |words: &str| Trap::Failed(words.to_owned());
    match error.downcast_ref() {
        Some(WasmTrap::OutOfFuel) => most(Limit::Steps, budget.steps),
        // What an interpreter throws has a memory of its own, which could not grow further.
        Some(WasmTrap::AllocationTooLarge) => most(Limit::Memory, budget.memory_bytes),
        Some(WasmTrap::StackOverflow) => failed("its functions call each other too deep"),
        Some(WasmTrap::UnreachableCodeReached) => {
            failed("the program gave up, as it does after a panic (`unreachable`)")
        }
        Some(trap) => failed(trap.to_string().trim_start_matches("wasm trap: ")),
        None => {
            let words = error.root_cause().to_string();
            if words.contains(TOO_MUCH_CROSSED) {
                return most(Limit::Memory, budget.memory_bytes);
            }
            Trap::Failed(words)
        }
    }
}
