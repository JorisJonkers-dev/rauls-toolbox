// SPDX-License-Identifier: GPL-3.0-only

//! Mods that are played as their authors would do it. It needs the host, the sandbox and the readers of the game at once,
//! so no smaller test can show it.

#[path = "playing/compared.rs"]
mod compared;
#[path = "playing/fails.rs"]
mod fails;
#[path = "../../nvengine-codemod-wasm/tests/host/frame.rs"]
#[expect(dead_code, reason = "no program here is one of the version before")]
mod frame;
#[path = "playing/lamp.rs"]
mod lamp;
#[path = "playing/limits.rs"]
mod limits;
#[path = "playing/page.rs"]
mod page;
#[path = "playing/program.rs"]
mod program;
#[path = "playing/tested.rs"]
mod tested;
#[path = "playing/world.rs"]
mod world;
