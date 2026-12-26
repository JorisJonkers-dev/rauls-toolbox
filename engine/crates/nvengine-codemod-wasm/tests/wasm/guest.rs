// SPDX-License-Identifier: GPL-3.0-only

//! Programs that are called without the host of `nvengine-codemod` around them.

use nvdata_resolve::FormId;
use nvengine_codemod::{
    BadValue, Budget, FunctionId, HookId, HostCalls, Interface, Limits, Manifest, ModInstance,
    ModRuntime, Names, Ran, Refused, Reply, Trap, parse_manifest,
};
use nvengine_codemod_wasm::WasmRuntime;
use nvsim_script::Value;

use crate::frame::{parse, text};

pub const BUDGET: Budget = Limits::DEFAULT.call;

/// Where the engine puts what it hands over, behind what the programs here use themselves.
pub const HEAP: u32 = 8 * 1024;

/// The manifest of a mod that was built for this version of the interface.
pub fn manifest(interface: Interface) -> Manifest {
    let interface = interface.version();
    let text = format!(
        "schema_version = 2\nid = \"made-up\"\nname = \"Made-up mod\"\nversion = \"1.0.0\"\n\
         license = \"GPL-3.0-only\"\nruntime = \"component\"\nprogram = \"made_up.wasm\"\n\
         requires = {{ \"nvengine:code-mod\" = \"{}.{}\" }}\n",
        interface.major, interface.minor
    );
    parse_manifest(&text).unwrap()
}

/// A component whose module has this body and starts with so many pages of memory.
pub fn component(pages: u32, heap: u32, body: &str) -> Vec<u8> {
    parse(&text(pages, heap, body))
}

/// A component whose hook does this. It gets the value as `$case`, `$payload` and `$bytes`, and
/// gives the place of the new one. `more` stands next to it.
pub fn hook(does: &str, more: &str) -> Vec<u8> {
    component(1, HEAP, &body(does, more))
}

/// The module of that component.
pub fn body(does: &str, more: &str) -> String {
    format!(
        r#"{more}
(func $on-hook (export "on-hook")
  (param $hook i32) (param $case i32) (param $payload i64) (param $bytes i32) (result i32)
  {does})
(func (export "on-events") (param i64 i32 i32 i32 i32 i32 i32 i32 i32))
(func (export "call-function") (param i32 i32 i32) (result i32) (i32.const 512))
(func (export "migrate") (param i32 i32 i32) (result i32) unreachable)"#
    )
}

/// Code that gives this expression, a number with 64 bits, as an `int`.
pub fn int(expression: &str) -> String {
    format!(
        "(i32.store8 (i32.const 0) (i32.const 1)) (i64.store (i32.const 8) {expression}) \
         (i32.const 0)"
    )
}

pub type Loaded = Box<dyn ModInstance>;

pub fn load(program: &[u8], budget: Budget) -> Ran<Loaded> {
    load_for(Interface::V0_5, program, budget)
}

/// The same with a manifest that names this version of the interface.
pub fn load_for(interface: Interface, program: &[u8], budget: Budget) -> Ran<Loaded> {
    let mut runtime = WasmRuntime::new().unwrap();
    runtime.load(&manifest(interface), program, &Names::default(), budget)
}

/// A program that has to load.
pub fn loaded(program: &[u8]) -> Loaded {
    load(program, BUDGET).result.unwrap()
}

/// An engine whose every row is this function.
pub struct Row<F>(pub F);

impl<F: FnMut(FunctionId, Vec<Value>) -> Value> HostCalls for Row<F> {
    fn call(
        &mut self,
        _: u64,
        row: FunctionId,
        args: Result<Vec<Value>, BadValue>,
    ) -> Result<Reply, Refused> {
        let args = args.map_err(Refused::BadValue)?;
        Ok(Reply::Value((self.0)(row, args)))
    }

    fn log(&mut self, _: u64, _: &str) -> Result<(), Refused> {
        Ok(())
    }

    fn form_named(&mut self, _: u64, name: &str) -> Result<FormId, Refused> {
        Err(Refused::NoName(name.to_owned()))
    }

    fn form_name(&mut self, _: u64, form: Result<FormId, BadValue>) -> Result<String, Refused> {
        form.map(|form| form.to_string()).map_err(Refused::BadValue)
    }
}

/// Calls the hook of a program, for an engine whose rows give back what they get.
pub fn call(program: &mut Loaded, input: &Value) -> Ran<Value> {
    let mut echo = Row(|_, args: Vec<Value>| args.into_iter().next().unwrap_or(Value::Nothing));
    program.on_hook(HookId(0), input, &mut echo, BUDGET)
}

/// Why the hook of a program fails.
pub fn trap(does: &str, more: &str) -> Trap {
    let ran = call(&mut loaded(&hook(does, more)), &Value::Nothing);
    ran.result.unwrap_err()
}
