// SPDX-License-Identifier: GPL-3.0-only

//! The sample mods as real programs. The repository has no compiler for WebAssembly, so somebody has to
//! build them first. The README of `nvengine-modsdk` says how.

use nvengine_codemod_wasm::WasmRuntime;
use wit_component::ComponentEncoder;

use crate::sample::play;
use crate::watched::Watched;
use crate::widening;

/// The component of the module that this variable names.
fn component(variable: &str) -> Vec<u8> {
    let module = std::fs::read(std::env::var(variable).unwrap()).unwrap();
    let encoder = ComponentEncoder::default().module(&module).unwrap();
    encoder.validate(true).encode().unwrap()
}

fn runtime() -> Watched {
    Watched::around(Box::new(WasmRuntime::new().unwrap()))
}

#[test]
#[ignore = "VISITS_WASM has to name the sample mod, built for wasm32-unknown-unknown"]
fn the_sample_mod_does_the_same_as_a_component() {
    play(runtime, &component("VISITS_WASM"));
}

#[test]
#[ignore = "LAMPS_WASM has to name the lamp mod, built for wasm32-unknown-unknown"]
fn the_lamp_mod_gives_the_same_state_as_a_component() {
    let program = component("LAMPS_WASM");
    let after = widening::play(runtime(), &program, &widening::USES);
    assert_eq!(after, widening::here());
}
