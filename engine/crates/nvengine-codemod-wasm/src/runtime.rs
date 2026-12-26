// SPDX-License-Identifier: GPL-3.0-only

//! The runtime: how Wasmtime is set up, what a program can call, and how one is loaded.

use std::fmt;

use nvengine_codemod::{
    Budget, Cost, FunctionId, HostCalls, Interface, Manifest, ModInstance, ModRuntime, Names, Ran,
    Refused, Reply, RuntimeKind, Trap, form,
};
use nvengine_modsdk::PACKAGE;
use wasmtime::component::{Component, Linker, LinkerInstance};
use wasmtime::{Config, Engine, Result, StoreContextMut};

use crate::instance::{Compiled, Exports, Program};
use crate::program::look_through;
use crate::state::{Numbers, State, Stop, charge, price, steps};
use crate::values::{Crosses, OldValue, WitReply, WitValue, size};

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
        .wasm_exceptions(false)
        // Without it no program gets references that a collector looks after.
        .gc_support(false)
        .concurrency_support(false)
        // Nobody reads where in the machine code a program stopped.
        .wasm_backtrace_max_frames(None)
        .generate_address_map(false);
    config
}

/// The full name of a part of a version of the interface.
fn part(interface: Interface, name: &str) -> String {
    format!("{PACKAGE}/{name}@{}", interface.version())
}

/// Everything that a program can call: the interface `host` of `mod.wit`, and nothing else. It is here
/// in every version whose mods still run.
fn interface(engine: &Engine) -> Result<Linker<State>> {
    let mut linker = Linker::new(engine);
    offer::<OldValue>(&mut linker)?;
    offer::<WitValue>(&mut linker)?;
    Ok(linker)
}

/// Adds the version that has this value.
fn offer<V: Crosses>(linker: &mut Linker<State>) -> Result<()> {
    linker.instance(&part(V::INTERFACE, "types"))?;
    let mut host = linker.instance(&part(V::INTERFACE, "host"))?;
    host.func_wrap("call", call::<V>)?;
    host.func_wrap("log", log)?;
    look_up(&mut host, "function-number", |numbers| &numbers.functions)?;
    look_up(&mut host, "event-number", |numbers| &numbers.events)?;
    look_up(&mut host, "row-number", |numbers| &numbers.rows)?;
    look_up(&mut host, "hook-number", |numbers| &numbers.hooks)?;
    if V::INTERFACE.has_forms() {
        host.func_wrap("form-named", form_named)?;
        host.func_wrap("form-name", form_name)?;
    }
    Ok(())
}

type Store<'a> = StoreContextMut<'a, State>;

/// What a function of the interface gives: a value, or the reason why there is none.
type Answered<T> = Result<(std::result::Result<T, String>,)>;

fn call<V: Crosses>(
    mut store: Store<'_>,
    (function, args): (u32, Vec<V>),
) -> Answered<WitReply<V>> {
    charge(&mut store, CALL_STEPS + price(size(&args)))?;
    let steps = steps(&store)?;
    let args = args.into_iter().map(V::into_host).collect();
    let reply = HOST.with(|host| host.call(steps, FunctionId(function), args));
    let reply = match reply {
        Ok(Reply::Ticket(ticket)) => Ok(WitReply::Ticket(ticket.0)),
        Ok(Reply::Value(value)) => {
            let value = V::from_host(value);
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

fn form_named(mut store: Store<'_>, (name,): (String,)) -> Answered<u64> {
    charge(&mut store, CALL_STEPS + price(name.len() as u64))?;
    let steps = steps(&store)?;
    let form = HOST.with(|host| host.form_named(steps, &name));
    Ok((match form {
        Ok(form) => Ok(form.as_u64()),
        Err(refused) => Err(reason(refused)?),
    },))
}

fn form_name(mut store: Store<'_>, (number,): (u64,)) -> Answered<String> {
    charge(&mut store, CALL_STEPS)?;
    let steps = steps(&store)?;
    let name = HOST.with(|host| host.form_name(steps, form(number)));
    Ok((match name {
        Ok(name) => {
            charge(&mut store, price(name.len() as u64))?;
            Ok(name)
        }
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
        let fits = match manifest.runtime {
            RuntimeKind::Component => Interface::of(manifest)
                .ok_or_else(|| format!("its manifest names no `{PACKAGE}` that runs here")),
            RuntimeKind::Luau => Err("nothing here runs `luau` yet".to_owned()),
        };
        match fits {
            Ok(Interface::V0_4) => self.start::<OldValue>(program, names, budget),
            Ok(Interface::V0_5) => self.start::<WitValue>(program, names, budget),
            Err(why) => not_loaded(why),
        }
    }
}

/// A program that was never made ready costs nothing.
fn not_loaded(why: String) -> Ran<Box<dyn ModInstance>> {
    Ran {
        cost: Cost::default(),
        result: Err(Trap::Failed(why)),
    }
}

impl WasmRuntime {
    /// Compiles a program that was built for the version with this value, and makes it ready.
    fn start<V: Crosses>(
        &self,
        program: &[u8],
        names: &Names<'_>,
        budget: Budget,
    ) -> Ran<Box<dyn ModInstance>> {
        let compiled = match self.prepare(V::INTERFACE, program) {
            Ok(compiled) => compiled,
            Err(why) => return not_loaded(why),
        };
        let ran = Program::<V>::new(compiled, names.into(), budget);
        let result = ran.result.map(|program| Box::new(program) as _);
        Ran {
            cost: ran.cost,
            result,
        }
    }

    /// Compiles a program, and checks that it wants and has what this version of `mod.wit` says.
    fn prepare(
        &self,
        interface: Interface,
        program: &[u8],
    ) -> std::result::Result<Compiled, String> {
        let parts = look_through(program)?;
        let component = Component::from_binary(&self.engine, program)
            .map_err(|error| format!("it is damaged, or needs what no mod gets here: {error:#}"))?;
        let part = |name| part(interface, name);
        let given = [part("types"), part("host")];
        let wants = component.component_type();
        let wants = wants.imports(&self.engine).map(|(name, _)| name);
        let other: Vec<_> = wants
            .filter(|name| !given.iter().any(|given| given == name))
            .map(|name| format!("`{name}`"))
            .collect();
        if !other.is_empty() {
            let [_, host] = &given;
            let mut versions = Interface::ALL.into_iter();
            let built =
                versions.find(|built| other.contains(&format!("`{}`", self::part(*built, "host"))));
            if let Some(built) = built {
                return Err(format!(
                    "it was built for version {} of `{PACKAGE}`, and its manifest says {}",
                    built.version(),
                    interface.version()
                ));
            }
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
