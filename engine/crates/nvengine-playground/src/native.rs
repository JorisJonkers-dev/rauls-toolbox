// SPDX-License-Identifier: GPL-3.0-only

//! Runs a mod as it was compiled into its test. So a test needs no other compiler, and a debugger stops in the mod.
//!
//! The host checks every call as it does for a program in the sandbox. Two things are different, because only the sandbox
//! can do them: no step is counted, and nothing keeps the mod from a clock or a file. A mod that goes over its other limits
//! is stopped at its next call to the engine, and one that never calls it again is not stopped at all.

use std::any::Any;
use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use nvengine_codemod::{
    Budget, Cost, Delivery, FunctionId, HookId, HostCalls, KeptValue, Manifest, ModInstance,
    ModRuntime, Names, Over, Ran, Refused, Reply, Trap, form,
};
use nvengine_modsdk::guest::{self, Engine, Mod, News};
use nvsim_core::Answer;
use nvsim_script::Value;

use crate::values::{to_guest, to_guest_form, to_host};

/// The runtime for the mod `M`, whatever the program of its files is.
pub struct Native<M>(PhantomData<M>);

impl<M> Default for Native<M> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<M: Mod + 'static> ModRuntime for Native<M> {
    fn load(
        &mut self,
        _: &Manifest,
        _: &[u8],
        names: &Names<'_>,
        _: Budget,
    ) -> Ran<Box<dyn ModInstance>> {
        let numbers = Numbers {
            functions: numbers(&names.functions, |id| id.0),
            events: numbers(&names.events, |kind| kind.0),
        };
        let code = PhantomData::<M>;
        ran(Ok(Box::new(NativeMod { numbers, code })))
    }
}

fn numbers<T: Copy>(names: &BTreeMap<&str, T>, number: fn(T) -> u32) -> BTreeMap<String, u32> {
    let names = names.iter();
    names
        .map(|(name, id)| ((*name).to_owned(), number(*id)))
        .collect()
}

/// No step is counted here.
fn ran<T>(result: Result<T, Trap>) -> Ran<T> {
    let cost = Cost::default();
    Ran { cost, result }
}

/// What a mod can look up.
struct Numbers {
    functions: BTreeMap<String, u32>,
    events: BTreeMap<String, u32>,
}

struct NativeMod<M> {
    numbers: Numbers,
    code: PhantomData<M>,
}

struct Host<'a> {
    calls: &'a mut dyn HostCalls,
    numbers: &'a Numbers,
}

/// What ends a mod that went over a limit, in the place where the sandbox would stop it.
struct Stopped(Over);

/// Why the engine refused, for the mod. One that was stopped does not get back to its next line.
fn why(refused: &Refused) -> String {
    if let Refused::Stopped(over) = refused {
        resume_unwind(Box::new(Stopped(*over)));
    }
    refused.to_string()
}

impl Engine for Host<'_> {
    fn call(&mut self, row: u32, args: &[guest::Value]) -> Result<guest::Reply, String> {
        let args = args.iter().cloned().map(to_host).collect();
        match self.calls.call(0, FunctionId(row), args) {
            Ok(Reply::Value(value)) => Ok(guest::Reply::Value(to_guest(value))),
            Ok(Reply::Ticket(ticket)) => Ok(guest::Reply::Ticket(guest::Ticket(ticket.0))),
            Err(refused) => Err(why(&refused)),
        }
    }

    fn log(&mut self, line: &str) -> Result<(), String> {
        self.calls.log(0, line).map_err(|refused| why(&refused))
    }

    fn function_number(&mut self, name: &str) -> Option<u32> {
        self.numbers.functions.get(name).copied()
    }

    fn event_number(&mut self, name: &str) -> Option<u32> {
        self.numbers.events.get(name).copied()
    }

    // The playground offers neither, and refuses a manifest that names one.

    fn row_number(&mut self, _: &str) -> Option<u32> {
        None
    }

    fn hook_number(&mut self, _: &str) -> Option<u32> {
        None
    }

    fn form_named(&mut self, name: &str) -> Result<guest::FormId, String> {
        let form = self.calls.form_named(0, name).map(to_guest_form);
        form.map_err(|refused| why(&refused))
    }

    fn form_name(&mut self, guest::FormId(number): guest::FormId) -> Result<String, String> {
        let name = self.calls.form_name(0, form(number));
        name.map_err(|refused| why(&refused))
    }
}

/// What a panic says, as far as it says anything.
fn said(panic: &(dyn Any + Send)) -> String {
    let text = panic.downcast_ref::<&str>().map(|text| (*text).to_owned());
    let text = text.or_else(|| panic.downcast_ref::<String>().cloned());
    let text = text.unwrap_or_else(|| "it does not say why".to_owned());
    format!("it panicked: {text}")
}

impl<M> NativeMod<M> {
    fn enter<T>(&self, calls: &mut dyn HostCalls, run: impl FnOnce(&mut Host<'_>) -> T) -> Ran<T> {
        let numbers = &self.numbers;
        let mut host = Host { calls, numbers };
        // A mod that failed keeps nothing: what it sent is dropped, and it has no memory of its own.
        let value = catch_unwind(AssertUnwindSafe(|| run(&mut host)));
        ran(
            value.map_err(|panic| match panic.downcast_ref::<Stopped>() {
                Some(Stopped(over)) => Trap::OverBudget(*over),
                None => Trap::Failed(said(&*panic)),
            }),
        )
    }

    /// The same for a call that gives a value.
    fn value(
        &self,
        calls: &mut dyn HostCalls,
        run: impl FnOnce(&mut Host<'_>) -> guest::Value,
    ) -> Ran<Value> {
        let Ran { cost, result } = self.enter(calls, run);
        let result = result.and_then(|value| to_host(value).map_err(Trap::BadValue));
        Ran { cost, result }
    }
}

/// What a tick brought, in the words of the SDK.
fn news(delivery: &Delivery) -> News {
    let answers = delivery.answers.iter().map(|(ticket, answer)| {
        let answer = match answer {
            Answer::Applied { tick, created } => guest::Answer::Applied {
                tick: tick.0,
                created: created.map(to_guest_form),
            },
            Answer::Refused(why) => guest::Answer::Refused(why.to_string()),
            Answer::Dropped => guest::Answer::Dropped,
        };
        (guest::Ticket(ticket.0), answer)
    });
    let events = delivery.events.iter().map(|record| guest::Event {
        kind: record.event.kind.0,
        tick: record.tick.0,
        about: record.event.about.map(to_guest_form),
        values: record.event.values.iter().cloned().map(to_guest).collect(),
    });
    News {
        tick: delivery.tick.0,
        answers: answers.collect(),
        events: events.collect(),
        missing: delivery.missing,
        more: delivery.more,
        ..News::default()
    }
}

impl<M: Mod> ModInstance for NativeMod<M> {
    /// The memory of a mod in Rust that nobody runs in the sandbox are its statics, which stay. The two runs of
    /// [`compare`](crate::compare) show a mod that counts on them.
    fn clear(&mut self) {}

    fn on_events(&mut self, delivery: &Delivery, host: &mut dyn HostCalls, _: Budget) -> Ran<()> {
        self.enter(host, |host| M::on_events(host, news(delivery)))
    }

    fn on_hook(
        &mut self,
        hook: HookId,
        input: &Value,
        host: &mut dyn HostCalls,
        _: Budget,
    ) -> Ran<Value> {
        let input = to_guest(input.clone());
        self.value(host, |host| M::on_hook(host, hook.0, input))
    }

    fn call_function(
        &mut self,
        function: FunctionId,
        args: &[Value],
        host: &mut dyn HostCalls,
        _: Budget,
    ) -> Ran<Value> {
        let args = args.iter().cloned().map(to_guest).collect();
        self.value(host, |host| M::call_function(host, function.0, args))
    }

    /// A playground starts without data, so there is nothing to migrate.
    fn migrate(
        &mut self,
        _: u32,
        _: &[KeptValue],
        _: &mut dyn HostCalls,
        _: Budget,
    ) -> Ran<Vec<KeptValue>> {
        ran(Err(Trap::Failed("there is no older version".to_owned())))
    }
}
