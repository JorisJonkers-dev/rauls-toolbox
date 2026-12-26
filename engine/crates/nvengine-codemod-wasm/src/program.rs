// SPDX-License-Identifier: GPL-3.0-only

//! What is looked at before a program is compiled: whether it runs code before anybody calls it, and
//! whether it can be made ready in a reasonable time.

use wasmparser::{
    BinaryReaderError, ComponentInstance, DataKind, ElementItems, FunctionBody, Instance, Operator,
    Parser, Payload,
};

/// The most of a program that is compiled, by what takes the compiler long. A program of a mod has
/// [`CompileLimits::MOD`], and each interpreter that the engine brings has numbers of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompileLimits {
    /// The most bytes, with what the program carries for a debugger.
    pub bytes: usize,
    /// The most functions. Each takes a tenth of a millisecond to compile.
    pub functions: usize,
    /// The most bytes of code.
    pub code_bytes: usize,
    /// The most work in one function: its instructions times its branches. A bad one of 130 KB took 18
    /// seconds.
    pub work_at_once: u64,
    /// The most work in all functions together.
    pub work: u64,
    /// The most pieces of data for memories and tables. The time to compile them grows with their
    /// square.
    pub data: usize,
    /// How often the program can make an instance of a module or of a component. A few lines with
    /// components inside each other can ask for millions.
    pub instances: usize,
}

impl CompileLimits {
    /// What a program of a mod can have. A program of 3 MB with large libraries has 16 million of work
    /// in one function and 165 million in all.
    pub const MOD: Self = Self {
        bytes: 32 * 1024 * 1024,
        functions: 20_000,
        code_bytes: 4 * 1024 * 1024,
        work_at_once: 50_000_000,
        work: 500_000_000,
        data: 4_000,
        instances: 16,
    };
}

/// How deep components stand inside the outermost one.
const MOST_NESTING: usize = 1;

/// What Wasmtime puts into place for each new instance of a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    /// Functions, globals, entries of tables and more, once for each instance that the program makes.
    pub parts: u64,
    /// The bytes of its data.
    pub data: u64,
}

/// What stands in a program.
#[derive(Debug, Default)]
struct Found {
    functions: usize,
    code: usize,
    work: u64,
    most_work: u64,
    data: usize,
    data_bytes: u64,
    instances: usize,
    /// Everything that has a place in an instance: functions, globals, entries of tables and more.
    parts: usize,
}

/// Looks through a program, and gives what Wasmtime has to put into place for each new instance. It
/// says nothing about a component that is damaged, because Wasmtime does.
///
/// # Errors
///
/// Returns why the program is not compiled.
pub fn look_through(program: &[u8], most: &CompileLimits) -> Result<Placed, String> {
    if Parser::is_core_wasm(program) {
        return Err("it is a WebAssembly module, and a mod is a WebAssembly component".to_owned());
    }
    if !Parser::is_component(program) {
        return Err("it is no WebAssembly component".to_owned());
    }
    if program.len() > most.bytes {
        return Err(format!("it has more than {} bytes", most.bytes));
    }
    let mut found = Found::default();
    // What stands inside each other now: a component is `true`, a module is `false`.
    let mut inside = Vec::new();
    for payload in Parser::new(0).parse_all(program) {
        let Ok(payload) = payload else { break };
        match &payload {
            Payload::StartSection { .. } | Payload::ComponentStartSection { .. } => {
                return Err(
                    "it has code that runs when it is loaded, and a mod only runs when \
                            the engine calls it"
                        .to_owned(),
                );
            }
            // Wasmtime copies a text from one component to another without a step for it. So all that
            // a program lifts and lowers has to be in the outermost component. The tools put
            // another one inside of it only for the names of types.
            Payload::ComponentCanonicalSection { .. } if inside.contains(&true) => {
                return Err(
                    "it is made of several components with code, and a mod is one".to_owned(),
                );
            }
            Payload::ModuleSection { .. } => inside.push(false),
            Payload::ComponentSection { .. } => inside.push(true),
            Payload::End(_) => {
                inside.pop();
            }
            _ => {}
        }
        // What cannot be read counts as nothing: Wasmtime refuses it.
        let _ = found.add(&payload);
        for (found, most, words) in [
            (found.functions, most.functions, "functions"),
            (found.code, most.code_bytes, "bytes of code"),
            (found.data, most.data, "pieces of data"),
            (found.instances, most.instances, "instances of its parts"),
        ] {
            if found > most {
                return Err(format!("it has more than {most} {words}"));
            }
        }
        if found.work > most.work || found.most_work > most.work_at_once {
            return Err("it has functions with too many branches to compile".to_owned());
        }
        if inside.iter().filter(|component| **component).count() > MOST_NESTING {
            return Err("its components stand too deep inside each other".to_owned());
        }
    }
    let parts = found.parts.saturating_mul(found.instances);
    Ok(Placed {
        parts: parts.try_into().unwrap_or(u64::MAX),
        data: found.data_bytes,
    })
}

impl Found {
    fn add(&mut self, payload: &Payload<'_>) -> Result<(), BinaryReaderError> {
        let parts = match payload {
            Payload::CodeSectionEntry(body) => {
                self.functions += 1;
                self.code += body.range().len();
                let work = work(body)?;
                self.work = self.work.saturating_add(work);
                self.most_work = self.most_work.max(work);
                1
            }
            Payload::InstanceSection(made) => {
                for made in made.clone() {
                    let new = matches!(made?, Instance::Instantiate { .. });
                    self.instances += usize::from(new);
                }
                made.count()
            }
            Payload::ComponentInstanceSection(made) => {
                for made in made.clone() {
                    let new = matches!(made?, ComponentInstance::Instantiate { .. });
                    self.instances += usize::from(new);
                }
                made.count()
            }
            Payload::DataSection(data) => {
                self.data += data.count() as usize;
                for piece in data.clone() {
                    let piece = piece?;
                    if matches!(piece.kind, DataKind::Active { .. }) {
                        self.data_bytes += piece.data.len() as u64;
                    }
                }
                data.count()
            }
            Payload::ElementSection(elements) => {
                self.data += elements.count() as usize;
                let mut entries = 0_u32;
                for element in elements.clone() {
                    entries = entries.saturating_add(match element?.items {
                        ElementItems::Functions(functions) => functions.count(),
                        ElementItems::Expressions(_, values) => values.count(),
                    });
                }
                entries
            }
            Payload::ImportSection(imports) => imports.count(),
            Payload::GlobalSection(globals) => globals.count(),
            Payload::ExportSection(exports) => exports.count(),
            Payload::ComponentAliasSection(aliases) => aliases.count(),
            Payload::ComponentCanonicalSection(functions) => functions.count(),
            _ => 0,
        };
        self.parts = self.parts.saturating_add(parts as usize);
        Ok(())
    }
}

/// What a function costs the compiler: its instructions times its branches.
fn work(body: &FunctionBody<'_>) -> Result<u64, BinaryReaderError> {
    let (mut instructions, mut branches) = (0_u64, 1_u64);
    for operator in body.get_operators_reader()? {
        instructions += 1;
        branches += match operator? {
            Operator::BrTable { targets } => targets.len().into(),
            Operator::Block { .. }
            | Operator::Loop { .. }
            | Operator::If { .. }
            | Operator::Else
            | Operator::Br { .. }
            | Operator::BrIf { .. } => 1,
            _ => 0,
        };
    }
    Ok(instructions.saturating_mul(branches))
}
