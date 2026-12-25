// SPDX-License-Identifier: GPL-3.0-only

//! The runtime: how Wasmtime is set up, what a program can call, and how one is loaded.

use std::fmt;

use nvengine_codemod::{
    Budget, Cost, FunctionId, HostCalls, Manifest, ModInstance, ModRuntime, Names, Ran, Refused,
    Reply, RuntimeKind, Trap,
};
use nvengine_modsdk::{INTERFACE_VERSION, PACKAGE};
use nvsim_script::Value;
use wasmtime::component::{Component, Linker, LinkerInstance};
use wasmtime::{Config, Engine, Result, StoreContextMut};

use crate::instance::{Compiled, Exports, Program};
use crate::program::look_through;
use crate::state::{Numbers, State, Stop, charge, price, steps};
use crate::values::{WitReply, WitValue, size};

scoped_tls_hkt::scoped_thread_local! {
    /// What the program that runs now on this thread can call. When one mod calls another, the inner
    /// one has its own for that time.
    pub static mut HOST: for<'a> &'a mut (dyn HostCalls + 'a)
}

/// The most of the stack of the thread that one program takes, in bytes. Four mods can stand inside
/// each other, and all of them have to fit into the megabyte of the main thread on Windows.
const STACK_BYTES: usize = 128 * 1024;

/// The steps for a call of the engine, next to those for the values that cross.
const CALL_STEPS: u64 = 64;

/// This computer cannot run WebAssembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoRuntime(String);

impl fmt::Display for NoRuntime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "WebAssembly cannot run on this computer: {}", self.0)
    }
}

impl std::error::Error for NoRuntime {}

/// Runs code mods that are WebAssembly components.
pub struct WasmRuntime {
    engine: Engine,
    linker: Linker<State>,
}

impl WasmRuntime {
    /// A runtime. One is enough for all mods.
    ///
    /// # Errors
    ///
    /// Returns [`NoRuntime`] when Wasmtime does not support the processor.
    pub fn new() -> std::result::Result<Self, NoRuntime> {
        let made = Engine::new(&config()).and_then(|engine| {
            let linker = interface(&engine)?;
            Ok(Self { engine, linker })
        });
        made.map_err(|error| NoRuntime(format!("{error:#}")))
    }
}

/// How Wasmtime is set up. What a program needs for nothing here is off, and so is everything whose
/// result can differ between two machines.
fn config() -> Config {
    let mut config = Config::new();
    config
        // Steps are counted by the instructions of the program, and never by time.
        .consume_fuel(true)
        .cranelift_nan_canonicalization(true)
        // With it, making an instance would cost another number of steps on Linux than elsewhere.
        .memory_init_cow(false)
        .max_wasm_stack(STACK_BYTES)
        .wasm_relaxed_simd(false)
        .wasm_simd(false)
        .wasm_memory64(false)
        .wasm_multi_memory(false)
        .wasm_tail_call(false)
        .concurrency_support(false)
        // Nobody reads where in the machine code a program stopped.
        .wasm_backtrace_max_frames(None)
        .generate_address_map(false);
    config
}

/// The full name of a part of the interface.
fn part(name: &str) -> String {
    let (major, minor, patch) = INTERFACE_VERSION;
    format!("{PACKAGE}/{name}@{major}.{minor}.{patch}")
}

/// Everything that a program can call: the interface `host` of `mod.wit`, and nothing else.
fn interface(engine: &Engine) -> Result<Linker<State>> {
    let mut linker = Linker::new(engine);
    linker.instance(&part("types"))?;
    let mut host = linker.instance(&part("host"))?;
    host.func_wrap("call", call)?;
    host.func_wrap("log", log)?;
    look_up(&mut host, "function-number", |numbers| &numbers.functions)?;
    look_up(&mut host, "event-number", |numbers| &numbers.events)?;
    look_up(&mut host, "row-number", |numbers| &numbers.rows)?;
    look_up(&mut host, "hook-number", |numbers| &numbers.hooks)?;
    Ok(linker)
}

type Store<'a> = StoreContextMut<'a, State>;

/// What a function of the interface gives: a value, or the reason why there is none.
type Answered<T> = Result<(std::result::Result<T, String>,)>;

fn call(mut store: Store<'_>, (function, args): (u32, Vec<WitValue>)) -> Answered<WitReply> {
    charge(&mut store, CALL_STEPS + price(size(&args)))?;
    let steps = steps(&store)?;
    let args = args.into_iter().map(Value::from).collect();
    let reply = HOST.with(|host| host.call(steps, FunctionId(function), args));
    let reply = match reply {
        Ok(Reply::Ticket(ticket)) => Ok(WitReply::Ticket(ticket.0)),
        Ok(Reply::Value(value)) => {
            let value = WitValue::from(value);
            charge(&mut store, price(value.size()))?;
            Ok(WitReply::Value(value))
        }
        Err(refused) => Err(reason(refused)?),
    };
    Ok((reply,))
}

fn log(mut store: Store<'_>, (line,): (String,)) -> Answered<()> {
    charge(&mut store, CALL_STEPS + price(line.len() as u64))?;
    let steps = steps(&store)?;
    let logged = HOST.with(|host| host.log(steps, &line));
    Ok((match logged {
        Ok(()) => Ok(()),
        Err(refused) => Err(reason(refused)?),
    },))
}

/// One of the functions that give the number behind a name.
fn look_up(
    host: &mut LinkerInstance<'_, State>,
    function: &str,
    names: fn(&Numbers) -> &std::collections::BTreeMap<String, u32>,
) -> Result<()> {
    host.func_wrap(function, move |mut store: Store<'_>, (name,): (String,)| {
        charge(&mut store, CALL_STEPS + price(name.len() as u64))?;
        Ok((names(&store.data().numbers).get(&name).copied(),))
    })
}

/// Why a call was refused, for the program. When the mod went over its budget with the call, the
/// program stops instead.
fn reason(refused: Refused) -> Result<String> {
    match refused {
        Refused::Stopped(over) => Err(Stop(Trap::OverBudget(over)).into()),
        refused => Ok(refused.to_string()),
    }
}

impl ModRuntime for WasmRuntime {
    fn load(
        &mut self,
        manifest: &Manifest,
        program: &[u8],
        names: &Names<'_>,
        budget: Budget,
    ) -> Ran<Box<dyn ModInstance>> {
        let prepared = match manifest.runtime {
            RuntimeKind::Component => self.prepare(program),
            RuntimeKind::Luau => Err("nothing here runs `luau` yet".to_owned()),
        };
        match prepared {
            Ok(compiled) => {
                let ran = Program::new(compiled, names.into(), budget);
                let result = ran.result.map(|program| Box::new(program) as _);
                Ran {
                    cost: ran.cost,
                    result,
                }
            }
            Err(why) => Ran {
                cost: Cost::default(),
                result: Err(Trap::Failed(why)),
            },
        }
    }
}

impl WasmRuntime {
    /// Compiles a program, and checks that it wants and has what `mod.wit` says.
    fn prepare(&self, program: &[u8]) -> std::result::Result<Compiled, String> {
        let parts = look_through(program)?;
        let component = Component::from_binary(&self.engine, program)
            .map_err(|error| format!("it is damaged, or needs what no mod gets here: {error:#}"))?;
        let given = [part("types"), part("host")];
        let wants = component.component_type();
        let wants = wants.imports(&self.engine).map(|(name, _)| name);
        let other: Vec<_> = wants
            .filter(|name| !given.iter().any(|given| given == name))
            .map(|name| format!("`{name}`"))
            .collect();
        if !other.is_empty() {
            let [_, host] = &given;
            return Err(format!(
                "it wants {}, and a mod gets nothing but `{host}`",
                other.join(", ")
            ));
        }
        let guest = part("guest");
        let within = component.get_export_index(None, &guest);
        let within = within.ok_or_else(|| format!("it has no `{guest}`, so it is no mod"))?;
        let place = |name: &str| {
            let place = component.get_export_index(Some(&within), name);
            place.ok_or_else(|| format!("it has no function `{name}` in `{guest}`"))
        };
        let exports = Exports {
            on_events: place("on-events")?,
            on_hook: place("on-hook")?,
            call_function: place("call-function")?,
            migrate: place("migrate")?,
        };
        let prepared = self.linker.instantiate_pre(&component);
        let prepared = prepared.map_err(|error| {
            format!("it was built for another interface than `{PACKAGE}`: {error:#}")
        })?;
        Ok(Compiled {
            prepared,
            exports,
            parts,
        })
    }
}
