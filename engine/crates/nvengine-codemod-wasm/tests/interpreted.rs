// SPDX-License-Identifier: GPL-3.0-only

//! The promises of `nvengine-codemod`, with mods that are only text beside a made-up interpreter.
//!
//! These are the tests of that crate. Only `runtime` is another one.

#[path = "../../nvengine-codemod/tests/host/calls.rs"]
mod calls;
#[path = "../../nvengine-codemod/tests/host/data.rs"]
mod data;
#[path = "interpreted/engine.rs"]
mod engine;
#[path = "../../nvengine-codemod/tests/host/failing.rs"]
mod failing;
#[path = "../../nvengine-codemod/tests/host/forms.rs"]
mod forms;
#[path = "host/frame.rs"]
mod frame;
#[path = "interpreted/frame.rs"]
mod interpreter;
#[path = "../../nvengine-modsdk/examples/lamps.rs"]
mod lamps;
#[path = "host/layout.rs"]
mod layout;
#[path = "../../nvengine-codemod/tests/host/limits.rs"]
mod limits;
#[path = "../../nvengine-codemod/tests/host/loading.rs"]
mod loading;
#[path = "../../nvengine-codemod/tests/host/made_up.rs"]
mod made_up;
#[path = "../../nvengine-codemod/tests/host/migrating.rs"]
mod migrating;
#[path = "../../nvengine-codemod/tests/host/native.rs"]
mod native;
#[path = "../../nvengine-codemod/tests/host/nested.rs"]
mod nested;
#[path = "../../nvengine-codemod/tests/host/older.rs"]
mod older;
#[path = "interpreted/lines.rs"]
mod runtime;
#[path = "../../nvengine-codemod/tests/host/sample.rs"]
mod sample;
#[path = "../../nvengine-codemod/tests/host/simulation.rs"]
mod simulation;
#[path = "../../nvengine-modsdk/examples/visits.rs"]
mod visits;
#[path = "../../nvengine-codemod/tests/host/watched.rs"]
mod watched;
#[path = "../../nvengine-codemod/tests/host/widening.rs"]
mod widening;
