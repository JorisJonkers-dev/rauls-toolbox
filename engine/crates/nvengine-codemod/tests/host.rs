// SPDX-License-Identifier: GPL-3.0-only

//! The host's promises, shown with a made-up runtime. A real runtime must keep every one of them.

#[path = "host/calls.rs"]
mod calls;
#[path = "host/data.rs"]
mod data;
#[path = "host/failing.rs"]
mod failing;
#[path = "host/limits.rs"]
mod limits;
#[path = "host/loading.rs"]
mod loading;
#[path = "host/made_up.rs"]
mod made_up;
#[path = "host/migrating.rs"]
mod migrating;
#[path = "host/nested.rs"]
mod nested;
#[path = "host/simulation.rs"]
mod simulation;
