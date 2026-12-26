// SPDX-License-Identifier: GPL-3.0-only

//! The interpreters that the engine brings for mods that are only text: which ones, inside which
//! limits, and how one reads a mod and gets its picture back.

use std::fmt;
use std::num::NonZeroU64;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvengine_codemod::{Budget, Interface, RuntimeKind, Trap};
use wasmtime::component::{ComponentExportIndex, Instance, TypedFunc};
use wasmtime::{AsContextMut, Result, Store};

use crate::instance::{Compiled, function, ready_steps};
use crate::picture::{PAGE, Picture};
use crate::program::CompileLimits;
use crate::state::{Held, State, Stop, charge, price, why};

/// The interface that `wit/interpreter.wit` gives an interpreter next to that of a mod.
pub const PICTURE: &str = "nvengine:interpreter/picture@0.1.0";

/// An interpreter that the engine brings for a language. A program is taken as one only when its
/// digest is that of one of these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interpreter {
    /// What it runs.
    pub runtime: RuntimeKind,
    /// The digest of its program.
    pub digest: Sha256,
    /// What it may take.
    pub limits: InterpreterLimits,
}

/// The interpreters of this engine. There is none yet, so no mod in a text language runs.
pub(crate) const INTERPRETERS: &[Interpreter] = &[];

/// What an interpreter may take.
///
/// These limits are its own because it is no stranger: it is one file that the engine knows. What
/// its mods may do stays what the host of the mods says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterpreterLimits {
    /// The most that is compiled.
    pub compile: CompileLimits,
    /// The memory that the interpreter takes for itself. Only what a mod holds on top of it counts
    /// for the mod.
    pub memory_bytes: u64,
    /// The most bytes of the picture of a mod.
    pub picture_bytes: usize,
    /// The most steps for a new instance with its picture. No mod is charged for them.
    pub ready_steps: u64,
    /// The most steps for reading a mod, which is done once for each version of it.
    pub read_steps: u64,
    /// The instructions that count as one step of a mod, because an interpreter needs many for
    /// what a compiled program does with one.
    pub instructions_per_step: NonZeroU64,
}

impl InterpreterLimits {
    /// The most that any of the languages needed that were tried: Luau, Python by `CPython` and by
    /// `RustPython`, and Ruby by mruby and by `CRuby`. An interpreter gets the numbers that it needs
    /// itself, and these are the largest ones that make sense.
    pub const LARGEST: Self = Self {
        compile: CompileLimits {
            bytes: 32 * 1024 * 1024,
            functions: 25_000,
            code_bytes: 16 * 1024 * 1024,
            work_at_once: 2_100_000_000,
            work: 7_500_000_000,
            data: 15_000,
            instances: 40,
        },
        memory_bytes: 32 * 1024 * 1024,
        picture_bytes: 8 * 1024 * 1024,
        ready_steps: 3_000_000,
        read_steps: 2_000_000_000,
        instructions_per_step: NonZeroU64::new(221).unwrap(),
    };
}

/// The engine does not take a program as an interpreter. The words say why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotBrought(pub(crate) String);

impl fmt::Display for NotBrought {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the interpreter was not taken: {}", self.0)
    }
}

impl std::error::Error for NotBrought {}

/// One file of a mod in a text language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceFile<'a> {
    /// Its path inside the mod, with `/` between the parts.
    pub name: &'a str,
    /// What is in it.
    pub bytes: &'a [u8],
}

/// The picture of a mod, made from its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadePicture {
    /// The picture, as the runtime loads it in the place of a program.
    pub bytes: Vec<u8>,
    /// The steps that reading the files took.
    pub read_steps: u64,
    /// The steps for a new instance with this picture. The engine makes one in every tick in which
    /// the mod is called.
    pub ready_steps: u64,
}

/// The places of the functions that only an interpreter has.
pub struct PictureExports {
    pub read: ComponentExportIndex,
    pub take: ComponentExportIndex,
    pub place: ComponentExportIndex,
    pub lay: ComponentExportIndex,
}

/// The function that reads the files of a mod: their paths and what is in them.
type Read = TypedFunc<(Vec<(String, Vec<u8>)>,), (std::result::Result<(), String>,)>;

/// An interpreter that was compiled. There is one for all mods of its language.
pub struct Brought {
    pub known: Interpreter,
    /// The interface that it speaks to the engine, which is that of a mod.
    pub interface: Interface,
    pub compiled: Compiled,
    pub exports: PictureExports,
}

/// An interpreter with nothing in its memory yet.
struct Empty {
    store: Store<State>,
    instance: Instance,
}

impl Brought {
    /// A new instance that knows no game. The mod in it may hold so much memory.
    fn empty(&self, memory_bytes: u64) -> Result<Empty> {
        let limits = &self.known.limits;
        let budget = Budget {
            steps: limits.read_steps,
            memory_bytes,
            commands: 0,
            calls: 0,
        };
        let state = State {
            numbers: None,
            budget,
            instructions: NonZeroU64::MIN,
            held: Held {
                most: memory_bytes,
                free: limits.memory_bytes,
                bytes: 0,
            },
        };
        let (store, instance) = self.compiled.instantiate(state)?;
        Ok(Empty { store, instance })
    }

    /// Looks whether the functions have the types of the interface.
    ///
    /// # Errors
    ///
    /// Returns why not, or why no instance can be made.
    pub fn check(&self) -> std::result::Result<(), Trap> {
        let mut empty = self.empty(0).map_err(|error| why(&error, NO_BUDGET))?;
        let typed = empty.read(&self.exports).map(drop);
        let typed = typed.and_then(|()| empty.take(&self.exports).map(drop));
        let laid = typed.and_then(|()| Lays::of(self, &empty.instance, &mut empty.store).map(drop));
        laid.map_err(|error| why(&error, NO_BUDGET))
    }

    /// Lets the interpreter read a mod that may hold so much memory, and gives the picture of it. With it
    /// come the steps for reading the mod and those for a new instance with the picture.
    ///
    /// # Errors
    ///
    /// Returns why the mod cannot be read, or has no picture inside the limits.
    pub fn picture(
        &self,
        files: &[SourceFile<'_>],
        memory_bytes: u64,
    ) -> std::result::Result<(Picture, u64, u64), Trap> {
        let budget = Budget {
            steps: self.known.limits.read_steps,
            memory_bytes,
            ..NO_BUDGET
        };
        let made = self.read(files, memory_bytes);
        made.map_err(|error| why(&error, budget))
    }

    fn read(&self, files: &[SourceFile<'_>], memory_bytes: u64) -> Result<(Picture, u64, u64)> {
        let mut empty = self.empty(memory_bytes)?;
        let before = empty.memory(&self.exports)?;
        let mut empty = self.empty(memory_bytes)?;
        let limits = &self.known.limits;
        let bytes = files.iter().map(|file| file.name.len() + file.bytes.len());
        let bytes: usize = bytes.sum();
        let files = files.iter();
        let files = files.map(|file| (file.name.to_owned(), file.bytes.to_vec()));
        let files: Vec<_> = files.collect();
        empty.store.set_fuel(limits.read_steps)?;
        charge(&mut empty.store.as_context_mut(), price(bytes as u64))?;
        let read = empty.read(&self.exports)?;
        let (read,) = read.call(&mut empty.store, (files,))?;
        read.map_err(|words| failed(format!("it cannot be read: {words}")))?;
        let steps = limits.read_steps - empty.store.get_fuel()?;
        let after = empty.memory(&self.exports)?;
        let picture = Picture::between(self.known.digest, &before, &after);

        // What it was given back has to be what it had, or a mod would start as another one.
        let mut again = self.empty(memory_bytes)?;
        let ready = self.lay(&picture, &again.instance, &mut again.store)?;
        if again.memory(&self.exports)? != after {
            let words = "its interpreter does not come back from a picture as it was";
            return Err(failed(words.to_owned()));
        }
        Ok((picture, steps, ready))
    }

    /// Lays a picture into a new instance, and gives the steps that the instance has cost with it.
    ///
    /// # Errors
    ///
    /// Returns why the picture does not fit.
    pub fn lay(
        &self,
        picture: &Picture,
        instance: &Instance,
        store: &mut Store<State>,
    ) -> Result<u64> {
        let most = self.known.limits.ready_steps;
        let too_many = || {
            let words = "a new instance of it would take more than";
            failed(format!(
                "{words} {most} steps, because its picture is large"
            ))
        };
        // Wasmtime does not copy the data of an interpreter on every system, so the bytes are those
        // that its program has.
        let placed = &self.compiled.placed;
        let before = ready_steps(placed.data, placed.parts, 0).saturating_add(picture.price());
        let left = most.checked_sub(before).ok_or_else(too_many)?;
        store.set_fuel(left)?;
        let lays = Lays::of(self, instance, store)?;
        let mut pieces = picture.pieces.iter();
        let laid = pieces.try_for_each(|(at, piece)| {
            lays.place.call(&mut *store, (picture.pages, *at))?;
            lays.lay.call(&mut *store, (Arc::clone(piece),))
        });
        if laid.is_err() && store.get_fuel()? == 0 {
            return Err(too_many());
        }
        laid?;
        let taken = left - store.get_fuel()?;
        let steps = ready_steps(placed.data, placed.parts, store.data().held.bytes)
            .saturating_add(picture.price())
            .saturating_add(taken);
        if steps > most {
            return Err(too_many());
        }
        Ok(steps)
    }
}

/// The functions that take a picture.
struct Lays {
    place: TypedFunc<(u32, u32), ()>,
    lay: TypedFunc<(Arc<[u8]>,), ()>,
}

impl Lays {
    fn of(brought: &Brought, instance: &Instance, store: &mut Store<State>) -> Result<Self> {
        let PictureExports { place, lay, .. } = &brought.exports;
        Ok(Self {
            place: function(instance, store, (PICTURE, "place"), place)?,
            lay: function(instance, store, (PICTURE, "lay"), lay)?,
        })
    }
}

impl Empty {
    fn read(&mut self, exports: &PictureExports) -> Result<Read> {
        function(
            &self.instance,
            &mut self.store,
            (PICTURE, "read"),
            &exports.read,
        )
    }

    fn take(&mut self, exports: &PictureExports) -> Result<TypedFunc<(), (Vec<u8>,)>> {
        function(
            &self.instance,
            &mut self.store,
            (PICTURE, "take"),
            &exports.take,
        )
    }

    /// All of the memory.
    fn memory(&mut self, exports: &PictureExports) -> Result<Vec<u8>> {
        let State { budget, held, .. } = self.store.data();
        let (steps, most) = (budget.steps, held.most.saturating_add(held.free));
        self.store.set_fuel(steps)?;
        // The list is the whole memory, and that is at most what the program may hold.
        self.store
            .set_hostcall_fuel(usize::try_from(most).unwrap_or(usize::MAX));
        let take = self.take(exports)?;
        let (memory,) = take.call(&mut self.store, ())?;
        if !memory.len().is_multiple_of(PAGE) {
            return Err(failed(
                "its interpreter does not give its whole memory".to_owned(),
            ));
        }
        Ok(memory)
    }
}

const NO_BUDGET: Budget = Budget {
    steps: 0,
    memory_bytes: 0,
    commands: 0,
    calls: 0,
};

fn failed(words: String) -> wasmtime::Error {
    Stop(Trap::Failed(words)).into()
}
