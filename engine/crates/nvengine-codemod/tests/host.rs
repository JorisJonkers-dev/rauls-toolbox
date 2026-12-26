// SPDX-License-Identifier: GPL-3.0-only

//! The host's promises, shown with a made-up runtime.
//!
//! A real runtime keeps every one of them too: the tests of `nvengine-codemod-wasm` are these files
//! with another module `runtime`.

#[path = "host/calls.rs"]
mod calls;
#[path = "host/data.rs"]
mod data;
#[path = "host/failing.rs"]
mod failing;
#[path = "host/forms.rs"]
mod forms;
#[path = "../../nvengine-modsdk/examples/lamps.rs"]
mod lamps;
#[path = "host/limits.rs"]
mod limits;
#[path = "host/loading.rs"]
mod loading;
#[path = "host/made_up.rs"]
mod made_up;
#[path = "host/migrating.rs"]
mod migrating;
#[path = "host/native.rs"]
mod native;
#[path = "host/nested.rs"]
mod nested;
#[path = "host/older.rs"]
mod older;
#[path = "host/interpreter.rs"]
mod runtime;
#[path = "host/sample.rs"]
mod sample;
#[path = "host/simulation.rs"]
mod simulation;
#[path = "host/testing.rs"]
mod testing;
#[path = "../../nvengine-modsdk/examples/visits.rs"]
mod visits;
#[path = "host/watched.rs"]
mod watched;
#[path = "host/widening.rs"]
mod widening;
