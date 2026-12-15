// SPDX-License-Identifier: GPL-3.0-only

//! The `raul` program. All behaviour lives in the library crates.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(raul_cli::run(std::env::args_os()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn help_exits_cleanly() {
        assert_eq!(raul_cli::run(["raul", "--help"]), 0);
    }
}
