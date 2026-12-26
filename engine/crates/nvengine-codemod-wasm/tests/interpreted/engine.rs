// SPDX-License-Identifier: GPL-3.0-only

//! An engine that knows the made-up interpreters of a test.

use std::sync::Arc;

use nvbase_digest::Sha256;
use nvengine_codemod::RuntimeKind;
use nvengine_codemod_wasm::{Interpreter, InterpreterLimits, WasmRuntime};

/// The entry for an interpreter in the list of an engine.
pub fn known(program: &[u8], limits: InterpreterLimits) -> Interpreter {
    Interpreter {
        runtime: RuntimeKind::Luau,
        digest: Sha256::of(program),
        limits,
    }
}

/// A runtime that knows these interpreters and has them.
pub fn with(interpreters: &[(Arc<[u8]>, InterpreterLimits)]) -> WasmRuntime {
    let entries = interpreters.iter();
    let entries = entries.map(|(program, limits)| known(program, *limits));
    let mut runtime = WasmRuntime::knowing(entries.collect()).unwrap();
    for (program, _) in interpreters {
        runtime.bring(program).unwrap();
    }
    runtime
}
