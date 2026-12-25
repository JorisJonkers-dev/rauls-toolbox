// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! Entry point of `raul-legacy`: arguments in, `raul_cli_legacy::run` does the work.

#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The play mode is for a build that links the engine; this one does not.
    if args.first().is_some_and(|a| a == "--play-mode") {
        eprintln!("raul-legacy: this build does not include the game");
        return ExitCode::from(raul_cli_legacy::REFUSED);
    }
    ExitCode::from(raul_cli_legacy::run(
        &args,
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    ))
}
