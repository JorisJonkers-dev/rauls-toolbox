// SPDX-License-Identifier: GPL-3.0-only
//! `cargo run --release -p nvdev-systest --example bench -- [--quick] [--mods N] [--files N] [--paths N]
//! [--iterations N]`: what `cargo xtask bench` runs. It times the conflict view (`nvmod conflicts`) and the staging
//! plan (`nvmod stage`) on a large synthetic mod set, and prints one line per case with the median in milliseconds.
//! The numbers are for comparing two runs on one machine; nothing here tunes anything.

mod world;

use std::time::Instant;

use nvdata_testkit::TempDir;
use nvmod_testkit::BaseBuilder;
use world::Shape;

fn nvmod(args: &[&str]) -> u8 {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = nvmod_cli::run(&args, &mut out, &mut err);
    if code != nvmod_cli::OK {
        eprintln!(
            "nvmod {args:?} exited {code}: {}",
            String::from_utf8_lossy(&err)
        );
    }
    code
}

fn median(mut runs: Vec<f64>) -> f64 {
    runs.sort_by(f64::total_cmp);
    runs[runs.len() / 2]
}

fn time(iterations: usize, mut work: impl FnMut() -> u8) -> Result<f64, String> {
    let mut runs = Vec::new();
    for _ in 0..iterations {
        let start = Instant::now();
        let code = work();
        runs.push(start.elapsed().as_secs_f64() * 1000.0);
        if code != nvmod_cli::OK {
            return Err(format!("the command exited {code}"));
        }
    }
    Ok(median(runs))
}

fn number(args: &[String], name: &str) -> Option<usize> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let base = if args.iter().any(|a| a == "--quick") {
        Shape::QUICK
    } else {
        Shape::FULL
    };
    let shape = Shape {
        mods: number(&args, "--mods").unwrap_or(base.mods),
        files_per_mod: number(&args, "--files").unwrap_or(base.files_per_mod),
        paths: number(&args, "--paths").unwrap_or(base.paths),
    };
    let iterations = number(&args, "--iterations").unwrap_or(3).max(1);
    let work = TempDir::new("bench-world");
    let game = work.path().join("base");
    BaseBuilder::steam().write(&game);
    let root = work.path().join("fnv");
    let (game_arg, root_arg) = (
        game.to_string_lossy().into_owned(),
        root.to_string_lossy().into_owned(),
    );
    if nvmod(&["init", "--base", &game_arg, "--instance", &root_arg]) != nvmod_cli::OK {
        return std::process::ExitCode::FAILURE;
    }
    world::write(&root, shape);
    println!(
        "bench: {} mods, {} files each, {} paths, {iterations} run(s)",
        shape.mods, shape.files_per_mod, shape.paths
    );
    let cases: [(&str, Vec<&str>); 2] = [
        (
            "conflicts",
            vec!["conflicts", "--json", "--instance", &root_arg],
        ),
        ("stage", vec!["stage", "--full", "--instance", &root_arg]),
    ];
    for (name, command) in cases {
        match time(iterations, || nvmod(&command)) {
            Ok(ms) => println!("{name}: {ms:.1} ms"),
            Err(why) => {
                eprintln!("bench {name}: {why}");
                return std::process::ExitCode::FAILURE;
            }
        }
    }
    std::process::ExitCode::SUCCESS
}
