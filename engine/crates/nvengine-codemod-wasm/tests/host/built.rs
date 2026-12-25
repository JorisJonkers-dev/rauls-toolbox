// SPDX-License-Identifier: GPL-3.0-only

//! The sample mod as a real program. The repository has no compiler for WebAssembly, so somebody has
//! to build it first. The README of `nvengine-modsdk` says how.

use nvengine_codemod_wasm::WasmRuntime;
use wit_component::ComponentEncoder;

use crate::sample::play;
use crate::watched::Watched;

#[test]
#[ignore = "VISITS_WASM has to name the sample mod, built for wasm32-unknown-unknown"]
fn the_sample_mod_does_the_same_as_a_component() {
    let module = std::fs::read(std::env::var("VISITS_WASM").unwrap()).unwrap();
    let encoder = ComponentEncoder::default().module(&module).unwrap();
    let program = encoder.validate(true).encode().unwrap();
    let runtime = || Watched::around(Box::new(WasmRuntime::new().unwrap()));
    play(runtime, &program);
}
