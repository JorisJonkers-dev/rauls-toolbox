// SPDX-License-Identifier: GPL-3.0-only

//! A runtime for a sample mod as it is, without WebAssembly: the mod is compiled into the test.

use std::collections::BTreeMap;
use std::marker::PhantomData;

use nvdata_resolve::FormId;
use nvengine_codemod::{
    BadValue, Budget, Cost, Delivery, FunctionId, HookId, HostCalls, KeptValue, Manifest,
    ModInstance, ModRuntime, Names, Over, Ran, Refused, Reply, Trap, form,
};
use nvengine_modsdk::guest::{self, Engine, Mod, News};
use nvsim_core::Answer;
use nvsim_script::Value;

/// Runs this mod, whatever the program of its files is.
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
        let functions = names.functions.iter();
        let functions = functions.map(|(name, id)| ((*name).to_owned(), id.0));
        let events = names.events.iter();
        let events = events.map(|(name, kind)| ((*name).to_owned(), kind.0));
        ran(Ok(Box::new(NativeMod::<M> {
            numbers: Numbers {
                functions: functions.collect(),
                events: events.collect(),
            },
            code: PhantomData,
        })))
    }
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
    over: Option<Over>,
}

impl Host<'_> {
    fn why(&mut self, refused: &Refused) -> String {
        if let Refused::Stopped(over) = refused {
            self.over = Some(*over);
        }
        refused.to_string()
    }
}

fn to_guest(value: Value) -> guest::Value {
    match value {
        Value::Form(None) | Value::Nothing => guest::Value::Nothing,
        Value::Form(Some(form)) => guest::Value::Form(to_guest_form(form)),
        Value::Int(int) => guest::Value::Int(int),
        Value::Float(float) => guest::Value::Float(float),
        Value::Text(text) => guest::Value::Text(text),
    }
}

fn to_guest_form(form: FormId) -> guest::FormId {
    guest::FormId(form.as_u64())
}

fn to_host(value: guest::Value) -> Result<Value, BadValue> {
    Ok(match value {
        guest::Value::Nothing => Value::Nothing,
        guest::Value::Int(int) => Value::Int(int),
        guest::Value::Float(float) => Value::Float(float),
        guest::Value::Text(text) => Value::Text(text),
        guest::Value::Form(guest::FormId(number)) => Value::Form(Some(form(number)?)),
    })
}

impl Engine for Host<'_> {
    fn call(&mut self, row: u32, args: &[guest::Value]) -> Result<guest::Reply, String> {
        let args = args.iter().cloned().map(to_host).collect();
        match self.calls.call(0, FunctionId(row), args) {
            Ok(Reply::Value(value)) => Ok(guest::Reply::Value(to_guest(value))),
            Ok(Reply::Ticket(ticket)) => Ok(guest::Reply::Ticket(guest::Ticket(ticket.0))),
            Err(refused) => Err(self.why(&refused)),
        }
    }

    fn log(&mut self, line: &str) -> Result<(), String> {
        let logged = self.calls.log(0, line);
        logged.map_err(|refused| self.why(&refused))
    }

    fn function_number(&mut self, name: &str) -> Option<u32> {
        self.numbers.functions.get(name).copied()
    }

    fn form_named(&mut self, name: &str) -> Result<guest::FormId, String> {
        let form = self.calls.form_named(0, name).map(to_guest_form);
        form.map_err(|refused| self.why(&refused))
    }

    fn form_name(&mut self, guest::FormId(number): guest::FormId) -> Result<String, String> {
        let name = self.calls.form_name(0, form(number));
        name.map_err(|refused| self.why(&refused))
    }

    fn event_number(&mut self, name: &str) -> Option<u32> {
        self.numbers.events.get(name).copied()
    }

    // No sample asks for these.

    fn row_number(&mut self, _: &str) -> Option<u32> {
        None
    }

    fn hook_number(&mut self, _: &str) -> Option<u32> {
        None
    }
}

impl<M> NativeMod<M> {
    fn enter<T>(&self, host: &mut dyn HostCalls, run: impl FnOnce(&mut Host<'_>) -> T) -> Ran<T> {
        let mut host = Host {
            calls: host,
            numbers: &self.numbers,
            over: None,
        };
        let value = run(&mut host);
        ran(host
            .over
            .map_or(Ok(value), |over| Err(Trap::OverBudget(over))))
    }
}

impl<M> NativeMod<M> {
    /// The same for a call that gives a value.
    fn value(
        &self,
        host: &mut dyn HostCalls,
        run: impl FnOnce(&mut Host<'_>) -> guest::Value,
    ) -> Ran<Value> {
        let Ran { cost, result } = self.enter(host, run);
        let value = |value| to_host(value).map_err(Trap::BadValue);
        Ran {
            cost,
            result: result.and_then(value),
        }
    }
}

impl<M: Mod> ModInstance for NativeMod<M> {
    fn clear(&mut self) {}

    fn on_events(&mut self, news: &Delivery, host: &mut dyn HostCalls, _: Budget) -> Ran<()> {
        let answers = news.answers.iter().map(|(ticket, answer)| {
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
        let events = news.events.iter().map(|record| guest::Event {
            kind: record.event.kind.0,
            tick: record.tick.0,
            about: record.event.about.map(to_guest_form),
            values: record.event.values.iter().cloned().map(to_guest).collect(),
        });
        // No sample has a projection.
        let news = News {
            tick: news.tick.0,
            answers: answers.collect(),
            events: events.collect(),
            missing: news.missing,
            more: news.more,
            ..News::default()
        };
        self.enter(host, |host| M::on_events(host, news))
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

    /// The first version of a sample has nothing to migrate from.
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
