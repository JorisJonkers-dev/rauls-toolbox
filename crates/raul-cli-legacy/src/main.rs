// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! Entry point of the CLI-only `raul` (ADR-0004): arguments in, `raul_cli_legacy::run` does the work.

#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;

use std::process::ExitCode;

fn main() -> ExitCode {
    // Started by a window, this program ends when the window does, even when the window was killed (#989).
    raul_runner::exit_with_owner();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The play mode is the full raul's (ADR-0016); this build has no engine.
    if args.first().is_some_and(|a| a == "--play-mode") {
        eprintln!("raul: this build does not include the game; use the full raul");
        return ExitCode::from(2);
    }
    // A parent that already read the Nexus key hands it over on standard input, so this process never opens the keyring.
    let args = match raul_cli_legacy::take_key_handoff(&args, &mut std::io::stdin().lock()) {
        Ok(args) => args,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(2);
        }
    };
    if let Some(code) = raul_cli_legacy::settle_update_at_start(&args, &mut std::io::stderr()) {
        return ExitCode::from(code);
    }
    ExitCode::from(raul_cli_legacy::run(
        &args,
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    ))
}
