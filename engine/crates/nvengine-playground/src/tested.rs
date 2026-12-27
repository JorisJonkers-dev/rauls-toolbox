// SPDX-License-Identifier: GPL-3.0-only

//! Tests that are programs themselves, for every language that a mod can have.
//!
//! Such a program asks for the permission `test.run`, which no game gives. It runs like a mod, in the same sandbox and
//! with the same limits, and it plays another mod through the functions of `tested/rows.toml`.

use nvdata_resolve::FormId;
use nvdata_script::{Function, ValueType, parse_group};
use nvengine_codemod::{
    Caller, CodeModHost, EngineRows, GrantSet, Limits, MOST_TEXT_BYTES, ModFiles, ModRuntime, News,
    Offer, Setup, TEST, Usage, What, parse_manifest,
};
use nvengine_modsdk::guest;
use nvsim_core::Tick;
use nvsim_script::{CallError, Value};

use crate::Playground;
use crate::came::{Came, is_same};
use crate::values::{to_guest, to_host};

/// The most ticks of one test, so that one which asks for a billion ends too. It is some minutes of a game.
const MOST_TICKS: u64 = 20_000;

/// What became of one test of a program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tested {
    /// The name of the test: that of the function in the manifest.
    pub name: String,
    /// Why it failed. Nothing when it did not.
    pub failed: Option<String>,
    /// What the test itself wrote into the log.
    pub said: Vec<String>,
    /// What the test did cost, without the mod that it played. It has the limits of one call of a mod.
    pub cost: Usage,
}

/// Runs a program that tests a mod. Each `[[function]]` of its manifest is one test, takes nothing and gives nothing.
/// `world` makes a new world with the mod for each of them.
///
/// # Errors
///
/// Returns why the program was not loaded, or why there is no world.
pub fn run_tests(
    runtime: &mut dyn ModRuntime,
    manifest: &str,
    program: &[u8],
    world: impl Fn() -> Result<Playground, String>,
) -> Result<Vec<Tested>, String> {
    // The host says what is wrong with one that cannot be read.
    let read = parse_manifest(manifest).ok();
    if let Some(read) = &read {
        if !read.permissions.contains(&TEST) {
            return Err(format!(
                "a test asks for the permission `{TEST}` in its manifest"
            ));
        }
        if read.data.is_some() {
            return Err("a test keeps no data, so its manifest has no `[data]`".to_owned());
        }
    }
    let granted = read.map(|read| (read.id.clone(), GrantSet::of(&read, program)));
    let first = world()?;
    let setup = Setup {
        offer: Offer {
            tests: rows(),
            ..Offer::default()
        },
        plugins: first.plugins(),
        granted: &granted.into_iter().collect(),
        limits: Limits {
            // Every test fails for itself, and takes no other one along.
            failures: usize::MAX,
            ..Limits::DEFAULT
        },
        profile: &[ModFiles {
            manifest,
            program,
            came_from: "a test",
        }],
    };
    let started = CodeModHost::<Never>::start(runtime, &setup);
    if let Some(refused) = started.not_loaded.first() {
        return Err(refused.to_string());
    }
    let mut host = started.host;
    let tests = host.functions().filter(|(_, row)| row.name.contains(':'));
    let tests: Vec<_> = tests.map(|(id, row)| (id, row.clone())).collect();
    let mut ready = Some(first);
    let mut all = Vec::new();
    for ((id, row), tick) in tests.into_iter().zip(1..) {
        let name = row
            .name
            .split_once(':')
            .map_or(&*row.name, |(_, name)| name);
        if !row.params.is_empty() || row.returns != ValueType::Nothing {
            return Err(format!(
                "the test `{name}` has to take nothing and to give nothing"
            ));
        }
        let mut bench = Bench::new(match ready.take() {
            Some(ready) => ready,
            None => world()?,
        });
        host.begin(Tick(tick));
        let called = host.call_function(&mut bench, id, &[]);
        let notes = host.deliver(&mut bench, &News::default()).notes;
        let cost = host.ids().next().and_then(|id| host.get(id));
        let cost = cost.map_or_default(nvengine_codemod::LoadedMod::spent);
        let mut said = Vec::new();
        let mut stopped = called.err().map(|error| error.to_string());
        for note in notes {
            match note.what {
                What::Said(line) => said.push(line),
                what @ (What::NotLogged(_) | What::NoPlugin(_)) => said.push(what.to_string()),
                What::Failed { trap, .. } => stopped = Some(trap.to_string()),
                // Everything else means that the program did not run, and what did not run found nothing out.
                what => stopped = Some(what.to_string()),
            }
        }
        // A program that a refused call ends has said why before.
        let failed = bench.failed.take();
        let failed = failed.or_else(|| {
            let words = stopped?.replacen("the mod", "the test", 1);
            let steps = cost.cost.steps;
            Some(bench.fail(&format!("{words}\nit did {steps} steps of work")))
        });
        all.push(Tested {
            name: name.to_owned(),
            failed,
            said,
            cost,
        });
    }
    Ok(all)
}

/// The functions of a test.
fn rows() -> Vec<Function> {
    let group = parse_group("tests", include_str!("tested/rows.toml"));
    group.expect("the rows for tests").functions
}

/// There is no game around a test, so it can send nothing.
enum Never {}

/// What one test works on.
struct Bench {
    world: Playground,
    /// What came out last.
    last: Option<Came>,
    /// Where in its source the test is.
    at: Option<String>,
    failed: Option<String>,
}

impl EngineRows<Never> for Bench {
    fn read(&mut self, _: Caller<'_>, row: &Function, _: &[Value]) -> Result<Value, CallError> {
        Err(CallError::NoBody(row.name.clone()))
    }

    fn command(&mut self, _: Caller<'_>, row: &Function, _: &[Value]) -> Result<Never, CallError> {
        Err(CallError::NoBody(row.name.clone()))
    }

    fn test(&mut self, _: Caller<'_>, row: &Function, args: &[Value]) -> Result<Value, CallError> {
        if self.failed.is_some() {
            return Err(CallError::Failed("the test has failed already".to_owned()));
        }
        let args: Vec<_> = args.iter().cloned().map(to_guest).collect();
        self.does(&row.name, &args).map_err(|why| {
            let why = self.fail(&why);
            self.failed = Some(why.clone());
            CallError::Failed(why)
        })
    }

    fn has_form(&mut self, form: FormId) -> bool {
        self.world.has_form(form)
    }
}

impl Bench {
    const fn new(world: Playground) -> Self {
        Self {
            world,
            last: None,
            at: None,
            failed: None,
        }
    }

    /// The reason, behind the place in the source.
    fn fail(&self, why: &str) -> String {
        let at = self.at.as_ref();
        at.map_or_else(|| why.to_owned(), |at| format!("{at}\n{why}"))
    }

    /// The host has checked the arguments, but not those that can be everything.
    fn does(&mut self, name: &str, args: &[guest::Value]) -> Result<Value, String> {
        use guest::Value::{Float, Form, Int, Nothing, Text};
        let world = &mut self.world;
        let form = |form| Ok(to_host(Form(form)).unwrap_or(Value::Nothing));
        match (name, args) {
            ("TestPlace", [Text(what), with @ ..]) => {
                let with = with.chunks(2).map(|pair| match pair {
                    [Text(name), Float(number)] => Ok((name.as_str(), *number)),
                    #[expect(clippy::cast_precision_loss, reason = "the game keeps 32 bits")]
                    [Text(name), Int(number)] => Ok((name.as_str(), *number as f64)),
                    _ => Err("`place`: after the word come pairs of a name and a number"),
                });
                let with: Vec<_> = with.collect::<Result<_, _>>()?;
                let thing = world.try_place(what, &with);
                form(thing.map_err(|why| format!("`place`: {why}"))?)
            }
            ("TestForm", [Text(name)]) => {
                let found = world.try_form(name);
                form(found.map_err(|why| format!("`form`: {why}"))?)
            }
            ("TestPlayer", []) => form(world.player()),
            ("TestActivate", [Form(thing)]) => {
                let used = world.try_activate(*thing);
                used.map_err(|why| format!("`activate`: {why}"))?;
                Ok(Value::Nothing)
            }
            ("TestTick", times) => {
                let times = match times {
                    [Int(times)] => u64::try_from(*times)
                        .map_err(|_| format!("a test cannot make {times} ticks"))?,
                    _ => 1,
                };
                if world.now().saturating_add(times) > MOST_TICKS {
                    return Err(format!("a test can make {MOST_TICKS} ticks"));
                }
                (0..times).try_for_each(|_| world.try_tick())?;
                Ok(Value::Nothing)
            }
            ("TestCall", [Text(name), args @ ..]) => {
                let came = world.try_call(name, args)?;
                self.keep(came)
            }
            ("TestValue", [Text(name), about @ ..]) => {
                let about = match about {
                    [Form(about)] => Some(*about),
                    _ => None,
                };
                let came = world.try_value(name, about);
                self.keep(came.map_err(|why| format!("`value`: {why}"))?)
            }
            ("TestLog", []) => {
                let mut left = Some(MOST_TEXT_BYTES);
                let fits = |line: &&str| {
                    left = left.and_then(|left| left.checked_sub(line.len() + 1));
                    left.is_some()
                };
                let mut lines: Vec<_> = world.log().rev().take_while(fits).collect();
                lines.reverse();
                Ok(Value::Text(lines.join("\n")))
            }
            ("TestMessage", [Int(nth), value @ ..]) => {
                let place = |nth: &i64| usize::try_from(*nth).unwrap_or(usize::MAX);
                let Some(shown) = world.messages().get(place(nth)) else {
                    return Ok(Value::Nothing);
                };
                let value = match value {
                    [Int(which)] => shown.values.get(place(which)).cloned(),
                    _ => Some(Form(shown.message)),
                };
                to_host(value.unwrap_or(Nothing)).map_err(|error| error.to_string())
            }
            ("TestEquals", [came, expected]) => {
                // What came out last is what a test looks at, so the words can say what was asked.
                let last = self
                    .last
                    .as_ref()
                    .filter(|last| is_same(last.value(), came));
                let other = || self.world.came("the value".to_owned(), came.clone());
                let came = last.cloned().unwrap_or_else(other);
                came.is(expected)?;
                Ok(Value::Nothing)
            }
            ("TestFail", [Text(why)]) => {
                Err(format!("tick {}: {why}{}", world.now(), world.said()))
            }
            ("TestAt", [Text(place)]) => {
                self.at = Some(place.clone());
                Ok(Value::Nothing)
            }
            _ => Err(format!("`{name}` does not take this")),
        }
    }

    fn keep(&mut self, came: Came) -> Result<Value, String> {
        let value = to_host(came.value().clone());
        self.last = Some(came);
        value.map_err(|error| error.to_string())
    }
}
