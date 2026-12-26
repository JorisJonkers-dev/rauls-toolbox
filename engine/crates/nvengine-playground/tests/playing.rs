// SPDX-License-Identifier: GPL-3.0-only

//! Mods that are played as their authors would do it. It needs the host, the sandbox and the readers of the game at once,
//! so no smaller test can show it.

#[path = "../../nvengine-codemod-wasm/tests/host/frame.rs"]
#[expect(dead_code, reason = "no program here is one of the version before")]
mod frame;
#[path = "playing/limits.rs"]
mod limits;
#[path = "playing/program.rs"]
mod program;
