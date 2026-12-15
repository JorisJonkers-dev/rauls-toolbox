// SPDX-License-Identifier: GPL-3.0-only
//! `cargo run -p nvdev-synth --example synth -- <preset> <seed> <out>`: what `cargo xtask synth` runs after it has
//! checked the output folder. Prints the counts, one line each.

use std::path::Path;
use std::process::ExitCode;

use nvdev_synth::preset::{Preset, materialise};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, seed, out] = args.as_slice() else {
        eprintln!("usage: synth <preset> <seed> <out>");
        return ExitCode::from(2);
    };
    let Some(preset) = Preset::parse(name) else {
        eprintln!("unknown preset `{name}`");
        return ExitCode::from(2);
    };
    let Ok(seed) = seed.parse::<u64>() else {
        eprintln!("the seed is a number");
        return ExitCode::from(2);
    };
    match materialise(preset, seed, Path::new(out)) {
        Ok(summary) => {
            println!("preset {} seed {seed} written to {out}", preset.name());
            for line in summary.lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("synth: {error}");
            ExitCode::FAILURE
        }
    }
}
