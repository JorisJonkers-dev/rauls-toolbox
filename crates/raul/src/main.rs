// SPDX-License-Identifier: GPL-3.0-only

//! The `raul` program. All behaviour lives in the library crates; this wires them: the run log, the signals that stop
//! a command, and what the jobs need of the machine.

#![forbid(unsafe_code)]

mod log;
mod seams;

use std::ffi::OsString;
use std::process::ExitCode;

/// Runs the command line `args` from its run log to its exit code.
fn run(args: &[OsString]) -> u8 {
    let env = seams::fill(raul_jobs::load_env());
    let Ok(registry) = raul_jobs::registry(&env) else {
        // `raul-cli` builds it again and says what is wrong.
        return raul_cli::run_with(args, &env);
    };
    let session = log::start(args, &registry, &env);
    // Ctrl-C, and SIGTERM and SIGHUP on Unix, ask the command to stop at its next safe point. Without the handler they
    // would end the program at once, which is what they do when it cannot be installed.
    if let Err(error) = ctrlc::set_handler(nvbase_jobs::cancel::request) {
        tracing::warn!("Ctrl-C ends the program without a safe point: {error}");
    }
    let code = raul_cli::run_with(args, &env);
    session.finish(code);
    code
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    ExitCode::from(run(&args))
}

#[cfg(test)]
mod tests {
    #[test]
    fn help_exits_cleanly() {
        assert_eq!(super::run(&["raul".into(), "--help".into()]), 0);
    }
}
