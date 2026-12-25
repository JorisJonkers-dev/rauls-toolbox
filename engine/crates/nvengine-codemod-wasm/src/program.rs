// SPDX-License-Identifier: GPL-3.0-only

//! What is looked at before a program is compiled: whether it runs code before anybody calls it, and
//! whether it can be made ready in a reasonable time.

use wasmparser::{
    BinaryReaderError, ComponentInstance, ElementItems, FunctionBody, Instance, Operator, Parser,
    Payload,
};

/// The most bytes of a program, with what it carries for a debugger.
const MOST_BYTES: usize = 32 * 1024 * 1024;

/// The most functions in one program. Each takes a tenth of a millisecond to compile.
const MOST_FUNCTIONS: usize = 20_000;

/// The most bytes of code.
const MOST_CODE_BYTES: usize = 4 * 1024 * 1024;

/// The most work for the compiler, in one function and in all of them. It grows with the instructions
/// of a function times its branches, and a bad one of 130 KB took 18 seconds. A program of 3 MB with
/// large libraries has 16 million in one function and 165 million in all.
const MOST_WORK_AT_ONCE: usize = 50_000_000;
const MOST_WORK: usize = 500_000_000;

/// The most pieces of data for memories and tables. The time to compile them grows with their square.
const MOST_DATA: usize = 4_000;

/// How deep components stand inside the outermost one, and how often a program makes an instance of a
/// module or of a component. A few lines with components inside each other can ask for millions.
const MOST_NESTING: usize = 1;
const MOST_INSTANCES: usize = 16;

/// What stands in a program.
#[derive(Debug, Default)]
struct Found {
    functions: usize,
    code: usize,
    work: usize,
    most_work: usize,
    data: usize,
    instances: usize,
    /// Everything that has a place in an instance: functions, globals, entries of tables and more.
    parts: usize,
}

/// Looks through a program, and gives how many parts Wasmtime has to put into place for each new
/// instance. It says nothing about a component that is damaged, because Wasmtime does.
///
/// # Errors
///
/// Returns why the program is not compiled.
pub fn look_through(program: &[u8]) -> Result<u64, String> {
    if Parser::is_core_wasm(program) {
        return Err("it is a WebAssembly module, and a mod is a WebAssembly component".to_owned());
    }
    if !Parser::is_component(program) {
        return Err("it is no WebAssembly component".to_owned());
    }
    if program.len() > MOST_BYTES {
        return Err(format!("it has more than {MOST_BYTES} bytes"));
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
            (found.functions, MOST_FUNCTIONS, "functions"),
            (found.code, MOST_CODE_BYTES, "bytes of code"),
            (found.data, MOST_DATA, "pieces of data"),
            (found.instances, MOST_INSTANCES, "instances of its parts"),
        ] {
            if found > most {
                return Err(format!("it has more than {most} {words}"));
            }
        }
        if found.work > MOST_WORK || found.most_work > MOST_WORK_AT_ONCE {
            return Err("it has functions with too many branches to compile".to_owned());
        }
        if inside.iter().filter(|component| **component).count() > MOST_NESTING {
            return Err("its components stand too deep inside each other".to_owned());
        }
    }
    let placed = found.parts.saturating_mul(found.instances);
    Ok(placed.try_into().unwrap_or(u64::MAX))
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
fn work(body: &FunctionBody<'_>) -> Result<usize, BinaryReaderError> {
    let (mut instructions, mut branches) = (0_usize, 1_usize);
    for operator in body.get_operators_reader()? {
        instructions += 1;
        branches += match operator? {
            Operator::BrTable { targets } => targets.len() as usize,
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
