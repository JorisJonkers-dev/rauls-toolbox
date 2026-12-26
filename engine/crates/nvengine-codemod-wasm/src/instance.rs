// SPDX-License-Identifier: GPL-3.0-only

//! One loaded program, and the calls into it.

use std::num::NonZeroU64;
use std::sync::Arc;

use nvengine_codemod::{
    BadValue, Budget, Cost, Delivery, FunctionId, HookId, HostCalls, KeptValue, Limit, ModInstance,
    Ran, Trap,
};
use nvengine_modsdk::PACKAGE;
use nvsim_script::Value;
use wasmtime::component::{
    ComponentExportIndex, ComponentNamedList, Instance, InstancePre, Lift, Lower, TypedFunc,
};
use wasmtime::{AsContextMut, Result, Store};

use crate::interpreter::Brought;
use crate::picture::Picture;
use crate::program::Placed;
use crate::runtime::HOST;
use crate::state::{Held, Numbers, State, Stop, charge, over, price, steps, why};
use crate::values::{Crosses, WitDelivery, WitKept, across, size};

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
    /// What Wasmtime has to put into place for an instance.
    pub placed: Placed,
}

impl Compiled {
    /// A new instance, in a store of its own that has given it steps without end.
    pub fn instantiate(&self, state: State) -> Result<(Store<State>, Instance)> {
        let mut store = Store::new(self.prepared.engine(), state);
        store.limiter(|state| &mut state.held);
        store.set_fuel(u64::MAX)?;
        let instance = self.prepared.instantiate(&mut store)?;
        Ok((store, instance))
    }
}

/// The steps for a new instance, by the bytes that are copied for it, the parts that are put into place
/// and the bytes of its memory.
pub fn ready_steps(copied: u64, parts: u64, memory: u64) -> u64 {
    READY_STEPS
        .saturating_add(price(copied) + memory / EMPTY_BYTES_PER_STEP)
        .saturating_add(parts)
}

/// Where the code of a mod is.
pub enum Source {
    /// The mod is a program of its own.
    Program(Compiled),
    /// The mod is only text, and its interpreter has read it.
    Picture(Arc<Brought>, Picture),
}

impl Source {
    fn compiled(&self) -> &Compiled {
        match self {
            Self::Program(compiled) => compiled,
            Self::Picture(brought, _) => &brought.compiled,
        }
    }
}

/// A program and its instance.
///
/// The instance is made new for every tick, and that is how a mod forgets: nothing is left of the
/// old one. No code of the mod runs for it, because a program with such code was refused.
///
/// `V` is what a value is in the version of the interface that the program was built for.
pub struct Program<V> {
    source: Source,
    numbers: Arc<Numbers>,
    instance: Option<Ready<V>>,
}

/// The function that brings what a mod kept to a new schema.
type Migrate<V> = TypedFunc<(u32, Vec<WitKept<V>>), (Vec<WitKept<V>>,)>;

/// An instance that can be called.
struct Ready<V> {
    store: Store<State>,
    /// What making it cost, until a call has paid for it. For an interpreter with a picture it is
    /// nothing: that work is not the one of the mod, and it has a limit of its own.
    unpaid: u64,
    on_events: TypedFunc<(WitDelivery<V>,), ()>,
    on_hook: TypedFunc<(u32, V), (V,)>,
    call_function: TypedFunc<(u32, Vec<V>), (V,)>,
    migrate: Migrate<V>,
}

impl<V: Crosses> Ready<V> {
    fn new(program: &Program<V>, budget: Budget) -> Result<Self> {
        // What an interpreter has for itself, and how many of its instructions are a step.
        let (free, instructions) = match &program.source {
            Source::Program(_) => (0, NonZeroU64::MIN),
            Source::Picture(brought, _) => {
                let limits = &brought.known.limits;
                (limits.memory_bytes, limits.instructions_per_step)
            }
        };
        let state = State {
            numbers: Some(Arc::clone(&program.numbers)),
            budget,
            instructions,
            held: Held {
                most: budget.memory_bytes,
                free,
                bytes: 0,
            },
        };
        let compiled = program.source.compiled();
        let (mut store, instance) = compiled.instantiate(state)?;
        let unpaid = match &program.source {
            // The data of the program was copied into its memory, which Wasmtime counts by the byte.
            Source::Program(Compiled { placed, .. }) => {
                let copied = u64::MAX - store.get_fuel()?;
                ready_steps(copied, placed.parts, store.data().held.bytes)
            }
            Source::Picture(brought, picture) => {
                brought.lay(picture, &instance, &mut store)?;
                0
            }
        };
        let Exports {
            on_events,
            on_hook,
            call_function,
            migrate,
        } = &compiled.exports;
        Ok(Self {
            unpaid,
            on_events: function(&instance, &mut store, (PACKAGE, "on-events"), on_events)?,
            on_hook: function(&instance, &mut store, (PACKAGE, "on-hook"), on_hook)?,
            call_function: function(
                &instance,
                &mut store,
                (PACKAGE, "call-function"),
                call_function,
            )?,
            migrate: function(&instance, &mut store, (PACKAGE, "migrate"), migrate)?,
            store,
        })
    }

    /// Takes the steps for what crosses the border.
    fn pay_for(&mut self, bytes: u64) -> Result<()> {
        charge(&mut self.store.as_context_mut(), price(bytes))
    }
}

/// A function of the program, when it has the type that this package gives it.
pub fn function<P, R>(
    instance: &Instance,
    store: &mut Store<State>,
    (package, name): (&str, &str),
    at: &ComponentExportIndex,
) -> Result<TypedFunc<P, R>>
where
    P: ComponentNamedList + Lower + 'static,
    R: ComponentNamedList + Lift + 'static,
{
    let function = instance.get_typed_func(store, at);
    function.map_err(|error| {
        let words = format!("its function `{name}` is not that of `{package}`: {error:#}");
        Stop(Trap::Failed(words)).into()
    })
}

/// What a program gave back. A value that is none stops it.
fn given<T>(value: std::result::Result<T, BadValue>) -> Result<T> {
    value.map_err(|bad| Stop(Trap::BadValue(bad)).into())
}

impl<V: Crosses> Program<V> {
    /// Makes the program ready for the first time, which shows whether it can be.
    pub fn new(source: Source, numbers: Numbers, budget: Budget) -> Ran<Self> {
        let mut program = Self {
            source,
            numbers: Arc::new(numbers),
            instance: None,
        };
        let mut cost = Cost::default();
        let result = Ready::new(&program, budget).and_then(|ready| {
            cost = Cost {
                steps: ready.unpaid,
                memory_bytes: ready.store.data().held.of_the_mod(),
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
        run: impl FnOnce(&mut Ready<V>) -> Result<T>,
    ) -> Ran<T> {
        let ready = match self.instance.take() {
            Some(ready) => Ok(ready),
            None => Ready::new(self, budget),
        };
        let mut cost = Cost::default();
        let result = ready.and_then(|mut ready| {
            // What a program hands over in one go is at most what it may hold itself.
            let crosses = usize::try_from(budget.memory_bytes).unwrap_or(usize::MAX);
            ready.store.set_hostcall_fuel(crosses);
            let state = ready.store.data_mut();
            state.budget = budget;
            state.held.most = budget.memory_bytes;
            let instructions = state.all_instructions();
            ready.store.set_fuel(instructions)?;
            let unpaid = std::mem::take(&mut ready.unpaid);
            let paid = charge(&mut ready.store.as_context_mut(), unpaid);
            let result = paid.and_then(|()| HOST.set(host, || run(&mut ready)));
            cost = Cost {
                steps: steps(&ready.store.as_context_mut())?,
                memory_bytes: ready.store.data().held.of_the_mod(),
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

impl<V: Crosses> ModInstance for Program<V> {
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
            let news = WitDelivery::<V>::from(delivery);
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
            let input = V::from_host(input.clone());
            ready.pay_for(input.size())?;
            let (value,) = ready.on_hook.call(&mut ready.store, (hook, input))?;
            ready.pay_for(value.size())?;
            given(value.into_host())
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
            let args = across::<V>(args);
            ready.pay_for(size(&args))?;
            let (value,) = ready
                .call_function
                .call(&mut ready.store, (function, args))?;
            ready.pay_for(value.size())?;
            given(value.into_host())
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
            let old: Vec<_> = old.iter().map(WitKept::<V>::from).collect();
            ready.pay_for(old.iter().map(WitKept::<V>::size).sum())?;
            let (new,) = ready.migrate.call(&mut ready.store, (from, old))?;
            ready.pay_for(new.iter().map(WitKept::<V>::size).sum())?;
            let new = new.into_iter().map(KeptValue::try_from);
            given(new.collect())
        })
    }
}
