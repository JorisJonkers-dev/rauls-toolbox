// SPDX-License-Identifier: GPL-3.0-only

//! Runs code mods that are WebAssembly components, with Wasmtime.
//!
//! It is one implementation of [`ModRuntime`](nvengine_codemod::ModRuntime), and the rules for mods
//! are all in `nvengine-codemod`. This crate adds what only the one who runs a program can do:
//!
//! - a program reaches the interface of `mod.wit` and nothing else;
//! - it is stopped when it takes too many steps or holds too much memory;
//! - the same call gives the same result and the same cost on every machine;
//! - it forgets everything when the host says so.
//!
//! The README says how each of them is kept, and where the limits of that are.

#![forbid(unsafe_code)]

mod instance;
mod program;
mod runtime;
mod state;
mod values;

pub use runtime::{NoRuntime, WasmRuntime};
