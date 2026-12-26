// SPDX-License-Identifier: GPL-3.0-only

//! What only the runtime itself can promise: that it is the interface of `mod.wit`, that a program
//! cannot get around its limits, and that it runs the same everywhere.

#[path = "interpreted/engine.rs"]
mod engine;
#[path = "host/frame.rs"]
mod frame;
#[path = "wasm/guest.rs"]
mod guest;
#[path = "wasm/interface.rs"]
mod interface;
#[path = "interpreted/frame.rs"]
mod interpreter;
#[path = "wasm/interpreters.rs"]
mod interpreters;
#[path = "wasm/limits.rs"]
mod limits;
#[path = "wasm/loading.rs"]
mod loading;
#[path = "wasm/pictures.rs"]
mod pictures;
#[path = "wasm/same.rs"]
mod same;
