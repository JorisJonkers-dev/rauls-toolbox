// SPDX-License-Identifier: GPL-3.0-only

//! The promises of `nvengine-codemod`, with programs that are real components.
//!
//! These are the tests of that crate. Only `runtime` is another one.

#[path = "../../nvengine-codemod/tests/host/calls.rs"]
mod calls;
#[path = "../../nvengine-codemod/tests/host/data.rs"]
mod data;
#[path = "../../nvengine-codemod/tests/host/failing.rs"]
mod failing;
#[path = "host/frame.rs"]
mod frame;
#[path = "../../nvengine-codemod/tests/host/limits.rs"]
mod limits;
#[path = "../../nvengine-codemod/tests/host/loading.rs"]
mod loading;
#[path = "../../nvengine-codemod/tests/host/made_up.rs"]
mod made_up;
#[path = "../../nvengine-codemod/tests/host/migrating.rs"]
mod migrating;
#[path = "../../nvengine-codemod/tests/host/nested.rs"]
mod nested;
#[path = "host/compiled.rs"]
mod runtime;
#[path = "../../nvengine-codemod/tests/host/simulation.rs"]
mod simulation;
#[path = "../../nvengine-codemod/tests/host/watched.rs"]
mod watched;
