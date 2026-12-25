// SPDX-License-Identifier: GPL-3.0-only

//! One loaded program, and the calls into it.

use std::sync::Arc;

use nvengine_codemod::{
    Budget, Cost, Delivery, FunctionId, HookId, HostCalls, KeptValue, Limit, ModInstance, Ran, Trap,
};
use nvengine_modsdk::PACKAGE;
use nvsim_script::Value;
use wasmtime::component::{
    ComponentExportIndex, ComponentNamedList, Instance, InstancePre, Lift, Lower, TypedFunc,
};
use wasmtime::{AsContextMut, Result, Store};

use crate::runtime::HOST;
use crate::state::{Held, Numbers, State, Stop, charge, over, price, why};
use crate::values::{WitDelivery, WitKept, WitValue, across, size};

/// The steps for making a program ready, next to those for its data, its memory and its parts: about
/// ten microseconds.
const READY_STEPS: u64 = 10_000;

/// So many bytes of memory cost one step when a program is made ready. They are empty, so that is
/// far less than for a copy.
const EMPTY_BYTES_PER_STEP: u64 = 256;

/// The places of the four functions that every mod has.
pub struct Exports {
    pub on_events: ComponentExportIndex,
    pub on_hook: ComponentExportIndex,
    pub call_function: ComponentExportIndex,
    pub migrate: ComponentExportIndex,
}

/// A program that was compiled.
pub struct Compiled {
    pub prepared: InstancePre<State>,
    pub exports: Exports,
    /// How much Wasmtime has to put into place for an instance.
    pub parts: u64,
}

/// A program and its instance.
///
/// The instance is made new for every tick, and that is how a mod forgets: nothing is left of the
/// old one. No code of the mod runs for it, because a program with such code was refused.
pub struct Program {
    compiled: Compiled,
    numbers: Arc<Numbers>,
    instance: Option<Ready>,
}

/// An instance that can be called.
struct Ready {
    store: Store<State>,
    /// What making it cost, until a call has paid for it.
    unpaid: u64,
    on_events: TypedFunc<(WitDelivery,), ()>,
    on_hook: TypedFunc<(u32, WitValue), (WitValue,)>,
    call_function: TypedFunc<(u32, Vec<WitValue>), (WitValue,)>,
    migrate: TypedFunc<(u32, Vec<WitKept>), (Vec<WitKept>,)>,
}

impl Ready {
    fn new(program: &Program, budget: Budget) -> Result<Self> {
        let held = Held {
            most: budget.memory_bytes,
            bytes: 0,
        };
        let numbers = Arc::clone(&program.numbers);
        let state = State {
            numbers,
            budget,
            held,
        };
        let Compiled {
            prepared,
            exports,
            parts,
        } = &program.compiled;
        let mut store = Store::new(prepared.engine(), state);
        store.limiter(|state| &mut state.held);
        // The data of the program is copied into its memory, which Wasmtime counts by the byte.
        store.set_fuel(u64::MAX)?;
        let instance = prepared.instantiate(&mut store)?;
        let copied = u64::MAX - store.get_fuel()?;
        let empty = store.data().held.bytes / EMPTY_BYTES_PER_STEP;
        let unpaid = READY_STEPS
            .saturating_add(price(copied) + empty)
            .saturating_add(*parts);
        let Exports {
            on_events,
            on_hook,
            call_function,
            migrate,
        } = exports;
        Ok(Self {
            unpaid,
            on_events: function(&instance, &mut store, "on-events", on_events)?,
            on_hook: function(&instance, &mut store, "on-hook", on_hook)?,
            call_function: function(&instance, &mut store, "call-function", call_function)?,
            migrate: function(&instance, &mut store, "migrate", migrate)?,
            store,
        })
    }

    /// Takes the steps for what crosses the border.
    fn pay_for(&mut self, bytes: u64) -> Result<()> {
        charge(&mut self.store.as_context_mut(), price(bytes))
    }
}

/// A function of the program, when it has the type that `mod.wit` gives it.
fn function<P, R>(
    instance: &Instance,
    store: &mut Store<State>,
    name: &str,
    at: &ComponentExportIndex,
) -> Result<TypedFunc<P, R>>
where
    P: ComponentNamedList + Lower + 'static,
    R: ComponentNamedList + Lift + 'static,
{
    let function = instance.get_typed_func(store, at);
    function.map_err(|error| {
        let words = format!("its function `{name}` is not that of `{PACKAGE}`: {error:#}");
        Stop(Trap::Failed(words)).into()
    })
}

impl Program {
    /// Makes the program ready for the first time, which shows whether it can be.
    pub fn new(compiled: Compiled, numbers: Numbers, budget: Budget) -> Ran<Self> {
        let mut program = Self {
            compiled,
            numbers: Arc::new(numbers),
            instance: None,
        };
        let mut cost = Cost::default();
        let result = Ready::new(&program, budget).and_then(|ready| {
            cost = Cost {
                steps: ready.unpaid,
                memory_bytes: ready.store.data().held.bytes,
            };
            if cost.steps > budget.steps {
                return Err(over(Limit::Steps, budget.steps));
            }
            program.instance = Some(ready);
            Ok(())
        });
        let result = result.map(|()| program);
        Ran {
            cost,
            result: result.map_err(|error| why(&error, budget)),
        }
    }

    /// Runs one call into the program inside this budget.
    fn enter<T>(
        &mut self,
        host: &mut dyn HostCalls,
        budget: Budget,
        run: impl FnOnce(&mut Ready) -> Result<T>,
    ) -> Ran<T> {
        let ready = match self.instance.take() {
            Some(ready) => Ok(ready),
            None => Ready::new(self, budget),
        };
        let mut cost = Cost::default();
        let result = ready.and_then(|mut ready| {
            ready.store.set_fuel(budget.steps)?;
            // What a program hands over in one go is at most what it may hold itself.
            let crosses = usize::try_from(budget.memory_bytes).unwrap_or(usize::MAX);
            ready.store.set_hostcall_fuel(crosses);
            let state = ready.store.data_mut();
            state.budget = budget;
            state.held.most = budget.memory_bytes;
            let unpaid = std::mem::take(&mut ready.unpaid);
            let paid = charge(&mut ready.store.as_context_mut(), unpaid);
            let result = paid.and_then(|()| HOST.set(host, || run(&mut ready)));
            cost = Cost {
                steps: budget.steps - ready.store.get_fuel()?.min(budget.steps),
                memory_bytes: ready.store.data().held.bytes,
            };
            // Nothing can call a component again after it was stopped.
            if result.is_ok() {
                self.instance = Some(ready);
            }
            result
        });
        Ran {
            cost,
            result: result.map_err(|error| why(&error, budget)),
        }
    }
}

impl ModInstance for Program {
    fn clear(&mut self) {
        self.instance = None;
    }

    fn on_events(
        &mut self,
        delivery: &Delivery,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<()> {
        self.enter(host, budget, |ready| {
            let news = WitDelivery::from(delivery);
            ready.pay_for(news.size())?;
            ready.on_events.call(&mut ready.store, (news,))
        })
    }

    fn on_hook(
        &mut self,
        HookId(hook): HookId,
        input: &Value,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value> {
        self.enter(host, budget, |ready| {
            let input = WitValue::from(input.clone());
            ready.pay_for(input.size())?;
            let (value,) = ready.on_hook.call(&mut ready.store, (hook, input))?;
            ready.pay_for(value.size())?;
            Ok(value.into())
        })
    }

    fn call_function(
        &mut self,
        FunctionId(function): FunctionId,
        args: &[Value],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value> {
        self.enter(host, budget, |ready| {
            let args = across(args);
            ready.pay_for(size(&args))?;
            let (value,) = ready
                .call_function
                .call(&mut ready.store, (function, args))?;
            ready.pay_for(value.size())?;
            Ok(value.into())
        })
    }

    fn migrate(
        &mut self,
        from: u32,
        old: &[KeptValue],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Vec<KeptValue>> {
        self.enter(host, budget, |ready| {
            let old: Vec<_> = old.iter().map(WitKept::from).collect();
            ready.pay_for(old.iter().map(WitKept::size).sum())?;
            let (new,) = ready.migrate.call(&mut ready.store, (from, old))?;
            ready.pay_for(new.iter().map(WitKept::size).sum())?;
            Ok(new.into_iter().map(KeptValue::from).collect())
        })
    }
}
