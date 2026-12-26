// SPDX-License-Identifier: GPL-3.0-only

//! The runtime: how Wasmtime is set up, what a program can call, and how one is loaded.

use std::fmt;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvengine_codemod::{
    Budget, Cost, FunctionId, HostCalls, Interface, Manifest, ModInstance, ModRuntime, Names, Ran,
    Refused, Reply, RuntimeKind, Trap, form,
};
use nvengine_modsdk::PACKAGE;
use wasmtime::component::{Component, ComponentExportIndex, Linker, LinkerInstance};
use wasmtime::{Collector, Config, Engine, Result, StoreContextMut};

use crate::instance::{Compiled, Exports, Program, Source};
use crate::interpreter::{
    Brought, INTERPRETERS, Interpreter, MadePicture, NotBrought, PICTURE, PictureExports,
    SourceFile,
};
use crate::picture::{Picture, made_by};
use crate::program::{CompileLimits, Placed, look_through};
use crate::state::{Numbers, State, Stop, charge, enter, price, steps};
use crate::values::{Crosses, OldValue, WitReply, WitValue, size};

scoped_tls_hkt::scoped_thread_local! {
    /// What the program that runs now on this thread can call. When one mod calls another, the inner
    /// one has its own for that time.
    pub static mut HOST: for<'a> &'a mut (dyn HostCalls + 'a)
}

/// The most of the stack of the thread that one program takes, in bytes. Four mods can stand inside
/// each other, and all of them have to fit into the megabyte of the main thread on Windows.
const STACK_BYTES: usize = 128 * 1024;

/// This computer cannot run WebAssembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoRuntime(String);

impl fmt::Display for NoRuntime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "WebAssembly cannot run on this computer: {}", self.0)
    }
}

impl std::error::Error for NoRuntime {}

/// Runs code mods that are WebAssembly components, and those that are text in a language whose
/// interpreter the engine brings.
pub struct WasmRuntime {
    sandbox: Sandbox,
    /// The interpreters that the engine knows.
    known: Vec<Interpreter>,
    /// Those of them that are here.
    brought: Vec<Arc<Brought>>,
}

/// Wasmtime for one kind of program, with everything that such a program can call.
struct Sandbox {
    engine: Engine,
    linker: Linker<State>,
}

impl Sandbox {
    fn new(config: &Config) -> std::result::Result<Self, NoRuntime> {
        let made = Engine::new(config).and_then(|engine| {
            let linker = interface(&engine)?;
            Ok(Self { engine, linker })
        });
        made.map_err(|error| NoRuntime(format!("{error:#}")))
    }
}

impl WasmRuntime {
    /// A runtime. One is enough for all mods.
    ///
    /// # Errors
    ///
    /// Returns [`NoRuntime`] when Wasmtime does not support the processor.
    pub fn new() -> std::result::Result<Self, NoRuntime> {
        Self::knowing(INTERPRETERS.to_vec())
    }

    /// A runtime with another list of interpreters than that of the engine. It is for tests, and for
    /// trying an interpreter before the engine has it.
    ///
    /// # Errors
    ///
    /// The same as for [`WasmRuntime::new`].
    pub fn knowing(known: Vec<Interpreter>) -> std::result::Result<Self, NoRuntime> {
        Ok(Self {
            sandbox: Sandbox::new(&config())?,
            known,
            brought: Vec::new(),
        })
    }

    /// Takes the program of an interpreter, and compiles it once for all mods of its language. That
    /// takes seconds. Nothing happens when it is here already.
    ///
    /// # Errors
    ///
    /// Returns [`NotBrought`] when the engine does not know this program, or it does not fit.
    pub fn bring(&mut self, program: &[u8]) -> std::result::Result<(), NotBrought> {
        let digest = Sha256::of(program);
        if self.interpreter(digest).is_some() {
            return Ok(());
        }
        let known = self.known.iter().find(|known| known.digest == digest);
        let known = known
            .ok_or_else(|| NotBrought(format!("the engine knows none with the digest {digest}")))?;
        let sandbox = Sandbox::new(&config_of_interpreters());
        let sandbox = sandbox.map_err(|error| NotBrought(error.to_string()))?;
        let brought = sandbox
            .interpreter(known.clone(), program)
            .map_err(NotBrought)?;
        self.brought.push(Arc::new(brought));
        Ok(())
    }

    /// Lets the interpreter of a mod read its files, of which the first is the program, and gives the
    /// picture. The runtime loads that in the place of a program. It is made again when the
    /// mod or the interpreter is another one. `memory_bytes` is what the mod may hold in a call.
    ///
    /// # Errors
    ///
    /// Returns why the mod cannot be read. The words are for its author.
    pub fn picture(
        &self,
        manifest: &Manifest,
        files: &[SourceFile<'_>],
        memory_bytes: u64,
    ) -> std::result::Result<MadePicture, Trap> {
        let interface = Interface::of(manifest);
        let brought = self.brought.iter().find(|brought| {
            brought.known.runtime == manifest.runtime && Some(brought.interface) == interface
        });
        let brought = brought.ok_or_else(|| {
            let words = "there is no interpreter for its language and its version of";
            Trap::Failed(format!("{words} `{PACKAGE}` here"))
        })?;
        let (picture, reading, ready) = brought.picture(files, memory_bytes)?;
        let bytes = picture.to_bytes();
        let most = brought.known.limits.picture_bytes;
        // The same words as for one that is loaded.
        Picture::open(&bytes, most).map_err(Trap::Failed)?;
        Ok(MadePicture {
            bytes,
            read_steps: reading,
            ready_steps: ready,
        })
    }

    fn interpreter(&self, digest: Sha256) -> Option<&Arc<Brought>> {
        let mut brought = self.brought.iter();
        brought.find(|brought| brought.known.digest == digest)
    }
}

/// How Wasmtime is set up for the program of a mod. What a program needs for nothing here is off, and
/// so is everything whose result can differ between two machines.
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

/// The same for an interpreter that the engine brings, with two differences.
fn config_of_interpreters() -> Config {
    let mut config = config();
    config
        // The interpreters of Luau and Ruby raise the errors of a mod with them. What they throw
        // stays until the instance is gone, which is after the tick, and counts as its memory.
        .gc_support(true)
        .wasm_exceptions(true)
        .collector(Collector::Null)
        // Where the system can, an instance shares the data of the interpreter until it writes to it.
        // The steps for the data are counted from the program, so they are the same without it.
        .memory_init_cow(true);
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
    enter(&mut store, size(&args))?;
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
    enter(&mut store, line.len() as u64)?;
    let steps = steps(&store)?;
    let logged = HOST.with(|host| host.log(steps, &line));
    Ok((match logged {
        Ok(()) => Ok(()),
        Err(refused) => Err(reason(refused)?),
    },))
}

fn form_named(mut store: Store<'_>, (name,): (String,)) -> Answered<u64> {
    enter(&mut store, name.len() as u64)?;
    let steps = steps(&store)?;
    let form = HOST.with(|host| host.form_named(steps, &name));
    Ok((match form {
        Ok(form) => Ok(form.as_u64()),
        Err(refused) => Err(reason(refused)?),
    },))
}

fn form_name(mut store: Store<'_>, (number,): (u64,)) -> Answered<String> {
    enter(&mut store, 0)?;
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
        enter(&mut store, name.len() as u64)?;
        let numbers = store.data().numbers.as_deref();
        Ok((numbers.and_then(|numbers| names(numbers).get(&name).copied()),))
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
        let interface = Interface::of(manifest)
            .ok_or_else(|| format!("its manifest names no `{PACKAGE}` that runs here"));
        let source = interface.and_then(|interface| {
            let source = match manifest.runtime {
                RuntimeKind::Component => {
                    let most = &CompileLimits::MOD;
                    let (component, placed) = self.sandbox.compile(program, most)?;
                    Source::Program(self.sandbox.prepare(interface, &component, placed)?)
                }
                language @ RuntimeKind::Luau => self.beside(language, interface, program)?,
            };
            Ok((interface, source))
        });
        match source {
            Ok((Interface::V0_4, source)) => start::<OldValue>(source, names, budget),
            Ok((Interface::V0_5, source)) => start::<WitValue>(source, names, budget),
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

/// Makes a program ready that was built for the version with this value.
fn start<V: Crosses>(
    source: Source,
    names: &Names<'_>,
    budget: Budget,
) -> Ran<Box<dyn ModInstance>> {
    let ran = Program::<V>::new(source, names.into(), budget);
    let result = ran.result.map(|program| Box::new(program) as _);
    Ran {
        cost: ran.cost,
        result,
    }
}

impl WasmRuntime {
    /// The interpreter for a picture, and the picture, when both are for this mod.
    fn beside(
        &self,
        language: RuntimeKind,
        interface: Interface,
        picture: &[u8],
    ) -> std::result::Result<Source, String> {
        let digest = made_by(picture)?;
        let brought = self.interpreter(digest);
        let brought = brought.filter(|brought| brought.known.runtime == language);
        let brought = brought.ok_or_else(|| {
            "its picture is of an interpreter that is not here. Make it again from the text of the mod"
                .to_owned()
        })?;
        if brought.interface != interface {
            return Err(other_version(brought.interface, interface));
        }
        let picture = Picture::open(picture, brought.known.limits.picture_bytes)?;
        Ok(Source::Picture(Arc::clone(brought), picture))
    }
}

/// The program was built for another version than the manifest of the mod says.
fn other_version(built: Interface, says: Interface) -> String {
    format!(
        "it was built for version {} of `{PACKAGE}`, and its manifest says {}",
        built.version(),
        says.version()
    )
}

impl Sandbox {
    /// Compiles a program inside these limits.
    fn compile(
        &self,
        program: &[u8],
        most: &CompileLimits,
    ) -> std::result::Result<(Component, Placed), String> {
        let placed = look_through(program, most)?;
        let component = Component::from_binary(&self.engine, program)
            .map_err(|error| format!("it is damaged, or needs what no mod gets here: {error:#}"))?;
        Ok((component, placed))
    }

    /// Compiles an interpreter. It is a mod for the engine, and has the functions for pictures too.
    fn interpreter(
        &self,
        known: Interpreter,
        program: &[u8],
    ) -> std::result::Result<Brought, String> {
        let (component, placed) = self.compile(program, &known.limits.compile)?;
        // It says itself for which version it was built, by what it has.
        let mut newest_first = Interface::ALL.into_iter().rev();
        let interface = newest_first.find(|interface| {
            let guest = part(*interface, "guest");
            component.get_export_index(None, &guest).is_some()
        });
        let interface = interface.ok_or_else(|| format!("it has no `{PACKAGE}/guest`"))?;
        let compiled = self.prepare(interface, &component, placed)?;
        let place = functions(&component, PICTURE)?;
        let exports = PictureExports {
            read: place("read")?,
            take: place("take")?,
            place: place("place")?,
            lay: place("lay")?,
        };
        let brought = Brought {
            known,
            interface,
            compiled,
            exports,
        };
        brought.check().map_err(|trap| match trap {
            Trap::Failed(why) => why,
            trap => trap.to_string(),
        })?;
        Ok(brought)
    }

    /// Checks that a program wants and has what this version of `mod.wit` says.
    fn prepare(
        &self,
        interface: Interface,
        component: &Component,
        placed: Placed,
    ) -> std::result::Result<Compiled, String> {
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
                return Err(other_version(built, interface));
            }
            return Err(format!(
                "it wants {}, and a mod gets nothing but `{host}`",
                other.join(", ")
            ));
        }
        let guest = part("guest");
        let place = functions(component, &guest);
        let place = place.map_err(|why| format!("{why}, so it is no mod"))?;
        let exports = Exports {
            on_events: place("on-events")?,
            on_hook: place("on-hook")?,
            call_function: place("call-function")?,
            migrate: place("migrate")?,
        };
        let prepared = self.linker.instantiate_pre(component);
        let prepared = prepared.map_err(|error| {
            format!("it was built for another interface than `{PACKAGE}`: {error:#}")
        })?;
        Ok(Compiled {
            prepared,
            exports,
            placed,
        })
    }
}

/// The places of the functions of an interface that a program has.
fn functions<'a>(
    component: &'a Component,
    interface: &'a str,
) -> std::result::Result<
    impl Fn(&str) -> std::result::Result<ComponentExportIndex, String> + 'a,
    String,
> {
    let within = component.get_export_index(None, interface);
    let within = within.ok_or_else(|| format!("it has no `{interface}`"))?;
    Ok(move |name: &str| {
        let place = component.get_export_index(Some(&within), name);
        place.ok_or_else(|| format!("it has no function `{name}` in `{interface}`"))
    })
}

#[cfg(test)]
mod tests;
