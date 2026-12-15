// SPDX-License-Identifier: GPL-3.0-only

//! The `lab` binary.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use clap::Parser;
use nvdev_lab::Lab;
use nvdev_lab_cli::{Cli, config, run};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = config(&cli, |key| std::env::var_os(key))
        .and_then(|config| Ok(Lab::open(config)?))
        .and_then(|lab| run(&cli, &lab));
    match result {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("lab: {error}");
            ExitCode::FAILURE
        }
    }
}
