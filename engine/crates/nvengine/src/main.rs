// SPDX-License-Identifier: GPL-3.0-only

//! The engine program.
//!
//! A launcher drives it with the verbs of `nvplay-contract`. It does not start the game yet.

#![forbid(unsafe_code)]

mod verbs;

use std::io::{stderr, stdout};

use nvengine_app::run_log;
use nvplay_contract::invoke::Invocation;
use nvplay_contract::protocol::ExitCode;

fn main() -> std::process::ExitCode {
    // The plugin wiring is linked so that the program and its wiring cannot drift apart.
    let _ = nvengine_app::EnginePlugins;
    let invocation = Invocation::parse(std::env::args_os().skip(1));
    let log = run_log::start(invocation.as_ref().ok());
    // Nobody locks standard error for longer than a line: the log writes there from every thread.
    let code = verbs::run(invocation, &mut stdout().lock(), &mut stderr());
    // Nobody reads the answer any more when it cannot be written.
    let code = code.unwrap_or(ExitCode::Failed).code();
    log.finish(code);
    code.into()
}
