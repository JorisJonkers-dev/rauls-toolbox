// SPDX-License-Identifier: GPL-3.0-only

//! A made-up runtime.
//!
//! A program of it is text. A line in brackets starts the part for one entry point, and every other
//! line is one step of work:
//!
//! | Line | Does |
//! | --- | --- |
//! | `work <n>`, `hold <n>` | Uses n more steps; holds n bytes |
//! | `fail <words>` | Traps |
//! | `call <row> <values>` | Calls a row by its name, or `#` and its number, and keeps its value as `last` |
//! | `log <words>` | Logs a line |
//! | `named <name>` | Looks for the form with this name, or with the text in `last`, and keeps it as `last` |
//! | `name <form>` | Keeps the name of this form as `last` |
//! | `remember` | Adds one to a number in the memory of the mod |
//! | `give <value>` | Returns this value |
//! | `take <old> <new>` | In `[migrate]`: gives everything that was kept under one name under another |
//! | `add <number> <name> <value>` | In `[migrate]`: gives this value, for the game with the number `game` |
//!
//! A runtime that is `lax` counts, and never stops a mod itself.
//!
//! A value is a number, `nan`, `long` for a text that is too long, `nothing`, `input` for the value
//! that came in, `last`, `@` with a number for the form that has it, or a word.

use std::collections::BTreeMap;

use nvengine_codemod::{
    BadValue, Budget, Cost, Delivery, FunctionId, HookId, HostCalls, Interface, KeptValue,
    MOST_TEXT_BYTES, Manifest, ModInstance, ModRuntime, Names, Ran, Refused, Reply, Trap, form,
};
use nvsim_script::Value;

use crate::made_up::Units;
use crate::watched::REMEMBERS;

/// The numbers of the tests are those of this runtime.
pub const UNITS: Units = Units {
    step: 1,
    spare_steps: 0,
    byte: 1,
    spare_bytes: 0,
};

/// The tests run with a runtime that stops a mod, and with one that only counts.
pub const LAX: &[bool] = &[false, true];

/// What `[load]` does, and why the mod is not loaded then.
pub const LOAD_FAULTS: [(&str, &str); 3] = [
    ("fail no\u{7} luck", "the mod failed: no\u{FFFD} luck"),
    (
        "work 10",
        "the mod went over its budget: it did more than 10 steps of work",
    ),
    (
        "hold 101",
        "the mod went over its budget: it held more than 100 bytes of memory",
    ),
];

/// What the runtime says about a program that it cannot read.
pub const UNREADABLE: &str = "the program is not text";

/// What the runtime says when a program fails with these words.
pub fn failed(words: &str) -> String {
    words.to_owned()
}

pub fn runtime(lax: bool) -> Box<dyn ModRuntime> {
    Box::new(MadeUpRuntime { lax })
}

struct MadeUpRuntime {
    lax: bool,
}

struct MadeUpMod {
    parts: BTreeMap<String, Vec<String>>,
    functions: BTreeMap<String, FunctionId>,
    /// The memory of the mod.
    remembers: u64,
    /// What it kept, and what it makes of that, while it migrates.
    old: Vec<KeptValue>,
    new: Vec<KeptValue>,
    lax: bool,
    /// Whether it was made for the interface 0.4.
    before_forms: bool,
}

impl ModRuntime for MadeUpRuntime {
    fn load(
        &mut self,
        manifest: &Manifest,
        program: &[u8],
        names: &Names<'_>,
        budget: Budget,
    ) -> Ran<Box<dyn ModInstance>> {
        let Ok(text) = std::str::from_utf8(program) else {
            let trap = Trap::Failed(UNREADABLE.to_owned());
            return Ran {
                cost: Cost::default(),
                result: Err(trap),
            };
        };
        let mut parts: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut part = "events".to_owned();
        for line in text.lines() {
            match line
                .strip_prefix('[')
                .and_then(|line| line.strip_suffix(']'))
            {
                Some(name) => name.clone_into(&mut part),
                None => parts.entry(part.clone()).or_default().push(line.to_owned()),
            }
        }
        let functions = names.functions.iter();
        let mut loaded = MadeUpMod {
            parts,
            functions: functions
                .map(|(name, id)| ((*name).to_owned(), *id))
                .collect(),
            remembers: 0,
            old: Vec::new(),
            new: Vec::new(),
            lax: self.lax,
            before_forms: Interface::of(manifest) == Some(Interface::V0_4),
        };
        let ran = loaded.run("load", &Value::Nothing, None, budget);
        Ran {
            cost: ran.cost,
            result: ran.result.map(|_| Box::new(loaded) as Box<dyn ModInstance>),
        }
    }
}

impl MadeUpMod {
    /// The number behind a name, or one that no row has.
    fn function(&self, name: &str) -> FunctionId {
        let number = name.strip_prefix('#');
        let number = number.map(|number| FunctionId(number.parse().unwrap()));
        let known = || self.functions.get(name).copied();
        number.or_else(known).unwrap_or(FunctionId(u32::MAX))
    }

    /// A value as the mod gets it. One for the interface 0.4 gets nothing in the place of a form.
    fn sees(&self, value: Value) -> Value {
        match value {
            Value::Form(_) if self.before_forms => Value::Nothing,
            value => value,
        }
    }

    fn run(
        &mut self,
        part: &str,
        input: &Value,
        mut host: Option<&mut dyn HostCalls>,
        budget: Budget,
    ) -> Ran<Value> {
        let input = &self.sees(input.clone());
        let mut cost = Cost::default();
        let mut last = Value::Nothing;
        let mut given = Value::Nothing;
        let value = |word: &str, last: &Value| value(word, input, last);
        let steps = self.parts.get(part).cloned().unwrap_or_default();
        for step in steps {
            cost.steps += 1;
            let (verb, rest) = step.split_once(' ').unwrap_or((&step, ""));
            match (verb, &mut host) {
                ("work", _) => cost.steps += rest.parse::<u64>().unwrap(),
                ("hold", _) => cost.memory_bytes += rest.parse::<u64>().unwrap(),
                ("fail", _) => {
                    let result = Err(Trap::Failed(rest.to_owned()));
                    return Ran { cost, result };
                }
                ("give", _) => match value(rest, &last) {
                    Ok(value) => given = value,
                    Err(bad) => {
                        let result = Err(Trap::BadValue(bad));
                        return Ran { cost, result };
                    }
                },
                ("take", _) => {
                    let (from, to) = rest.split_once(' ').unwrap();
                    let taken = self.old.iter().filter(|kept| kept.name == from);
                    let taken = taken.map(|kept| KeptValue {
                        name: to.to_owned(),
                        ..kept.clone()
                    });
                    self.new.extend(taken);
                }
                ("add", _) => {
                    let mut words = rest.split(' ');
                    let mut word = || words.next().unwrap();
                    self.new.push(KeptValue {
                        about: word().parse().ok(),
                        name: word().to_owned(),
                        value: value(word(), &last).unwrap(),
                    });
                }
                ("remember", Some(host)) => {
                    self.remembers += 1;
                    let line = format!("{REMEMBERS}{}", self.remembers);
                    host.log(cost.steps, &line).unwrap();
                }
                // The program goes on, whatever became of the line. When it was one too many, the
                // whole call has failed.
                ("log", Some(host)) => drop(host.log(cost.steps, rest)),
                ("named", Some(host)) => {
                    let name = match (rest, &last) {
                        ("last", Value::Text(name)) => name.clone(),
                        (name, _) => name.to_owned(),
                    };
                    if let Ok(form) = host.form_named(cost.steps, &name) {
                        last = Value::Form(Some(form));
                    }
                }
                ("name", Some(host)) => {
                    let form = value(rest, &last).map(|value| match value {
                        Value::Form(Some(form)) => form,
                        other => panic!("{other:?} is no form"),
                    });
                    if let Ok(name) = host.form_name(cost.steps, form) {
                        last = Value::Text(name);
                    }
                }
                ("call", Some(host)) => {
                    let mut words = rest.split(' ');
                    let name = words.next().unwrap();
                    let args = words.map(|word| value(word, &last)).collect();
                    match host.call(cost.steps, self.function(name), args) {
                        Ok(Reply::Value(value)) => last = self.sees(value),
                        Err(Refused::Stopped(over)) if !self.lax => {
                            let result = Err(Trap::OverBudget(over));
                            return Ran { cost, result };
                        }
                        // The program does not look at a ticket, or at why it was refused.
                        Ok(Reply::Ticket(_)) | Err(_) => {}
                    }
                }
                (verb, _) => panic!("there is no step `{verb}` here"),
            }
            if let Some(over) = cost.over(budget).filter(|_| !self.lax) {
                let result = Err(Trap::OverBudget(over));
                return Ran { cost, result };
            }
        }
        let result = Ok(given);
        Ran { cost, result }
    }
}

/// The value that a word of a program stands for.
fn value(word: &str, input: &Value, last: &Value) -> Result<Value, BadValue> {
    Ok(match word {
        "input" => input.clone(),
        "last" => last.clone(),
        "nothing" => Value::Nothing,
        "nan" => Value::Float(f64::NAN),
        "long" => Value::Text("x".repeat(MOST_TEXT_BYTES + 1)),
        word if word.starts_with('@') => Value::Form(Some(form(word[1..].parse().unwrap())?)),
        word => match (word.parse(), word.parse()) {
            (Ok(int), _) => Value::Int(int),
            (_, Ok(float)) => Value::Float(float),
            _ => Value::Text(word.to_owned()),
        },
    })
}

impl ModInstance for MadeUpMod {
    fn clear(&mut self) {
        self.remembers = 0;
    }

    fn on_events(&mut self, _: &Delivery, host: &mut dyn HostCalls, budget: Budget) -> Ran<()> {
        let ran = self.run("events", &Value::Nothing, Some(host), budget);
        Ran {
            cost: ran.cost,
            result: ran.result.map(|_| ()),
        }
    }

    fn on_hook(
        &mut self,
        _: HookId,
        input: &Value,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value> {
        self.run("hook", input, Some(host), budget)
    }

    fn call_function(
        &mut self,
        function: FunctionId,
        args: &[Value],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value> {
        let own = self.functions.iter().find(|(_, id)| **id == function);
        let (_, name) = own.unwrap().0.split_once(':').unwrap();
        let name = name.to_owned();
        self.run(
            &name,
            args.first().unwrap_or(&Value::Nothing),
            Some(host),
            budget,
        )
    }

    fn migrate(
        &mut self,
        _: u32,
        old: &[KeptValue],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Vec<KeptValue>> {
        self.old = old.to_vec();
        self.new.clear();
        let ran = self.run("migrate", &Value::Nothing, Some(host), budget);
        let new = std::mem::take(&mut self.new);
        Ran {
            cost: ran.cost,
            result: ran.result.map(|_| new),
        }
    }
}
