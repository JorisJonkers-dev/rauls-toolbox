// SPDX-License-Identifier: GPL-3.0-only
//! `cargo run --release -p nvdev-systest --example bench -- [--quick] [--mods N] [--files N] [--paths N]
//! [--iterations N] [--case NAME]`: what `cargo xtask bench` runs. It times the conflict view and the staging plan on a
//! large synthetic mod set, and prints one line per case with the median in milliseconds and the peak memory of the
//! program (on Linux, where it can be read).
//!
//! `conflicts` and `stage` are the whole commands `nvmod conflicts` and `nvmod stage` on mods on the disk.
//! `conflicts-in-memory` and `tree-in-memory` are the work alone, on lists of files that are already read, so they can be
//! run with many more files. A program keeps some of the memory it gave back, so compare the memory of two runs of one
//! `--case`. The numbers are for comparing two runs on one machine; nothing here tunes anything.

mod world;

use std::time::Instant;

use nvdata_testkit::TempDir;
use nvmod_conflicts::{Kind, Layer, analyze, tree_of};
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

/// The median time of `work`, which is given what `prepare` made before the clock starts.
fn time<T>(iterations: usize, prepare: impl Fn() -> T, work: impl Fn(T) -> bool) -> Option<f64> {
    let mut runs = Vec::new();
    for _ in 0..iterations {
        let input = prepare();
        let start = Instant::now();
        let good = work(input);
        runs.push(start.elapsed().as_secs_f64() * 1000.0);
        if !good {
            return None;
        }
    }
    Some(median(runs))
}

/// Forgets the peak of the memory so far. Only Linux can.
fn forget_peak() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

/// The most memory the program held since [`forget_peak`], in MiB.
fn peak_mib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let peak = status.lines().find_map(|l| l.strip_prefix("VmHWM:"))?;
    let kib: u64 = peak.trim().trim_end_matches("kB").trim().parse().ok()?;
    Some(kib / 1024)
}

/// Runs one case and prints its line. False when it failed.
fn report<T>(
    name: &str,
    iterations: usize,
    prepare: impl Fn() -> T,
    work: impl Fn(T) -> bool,
) -> bool {
    forget_peak();
    let Some(ms) = time(iterations, prepare, work) else {
        eprintln!("bench {name}: it failed");
        return false;
    };
    match peak_mib() {
        Some(peak) => println!("{name}: {ms:.1} ms, peak memory {peak} MiB"),
        None => println!("{name}: {ms:.1} ms"),
    }
    true
}

fn number(args: &[String], name: &str) -> Option<usize> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
}

/// The mods of the world as the lists of files that reading their folders gives, the highest priority first.
fn layers(shape: Shape) -> Vec<Layer> {
    (0..shape.mods)
        .rev()
        .map(|m| Layer {
            name: format!("Mod{m}"),
            kind: Kind::Mod,
            files: world::paths_of_mod(shape, m),
        })
        .collect()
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
    println!(
        "bench: {} mods, {} files each, {} paths, {iterations} run(s)",
        shape.mods, shape.files_per_mod, shape.paths
    );
    let only = args.iter().position(|a| a == "--case");
    let only = only.and_then(|i| args.get(i + 1)).map(String::as_str);
    let wanted: Vec<&str> = CASES
        .into_iter()
        .filter(|case| only.is_none_or(|only| only == *case))
        .collect();
    if wanted.is_empty() {
        eprintln!("bench: the cases are {}", CASES.join(", "));
        return std::process::ExitCode::FAILURE;
    }
    if run(&wanted, shape, iterations) {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

/// The cases, those in memory first: they must not count what the commands leave behind.
const CASES: [&str; 4] = [
    "conflicts-in-memory",
    "tree-in-memory",
    "conflicts",
    "stage",
];

fn run(wanted: &[&str], shape: Shape, iterations: usize) -> bool {
    let work = TempDir::new("bench-world");
    let root = work.path().join("fnv");
    let root_arg = root.to_string_lossy().into_owned();
    if wanted.iter().any(|case| !case.ends_with("-in-memory")) {
        let game = work.path().join("base");
        BaseBuilder::steam().write(&game);
        let game_arg = game.to_string_lossy().into_owned();
        if nvmod(&["init", "--base", &game_arg, "--instance", &root_arg]) != nvmod_cli::OK {
            return false;
        }
        world::write(&root, shape);
    }
    let layers = || layers(shape);
    let command = |args: &[&str]| nvmod(args) == nvmod_cli::OK;
    wanted.iter().all(|&case| match case {
        "conflicts-in-memory" => report(case, iterations, layers, |layers| {
            !analyze("bench", layers).mods.is_empty()
        }),
        "tree-in-memory" => report(case, iterations, layers, |layers| {
            !tree_of("bench", layers).entries.is_empty()
        }),
        "conflicts" => report(
            case,
            iterations,
            || (),
            |()| command(&["conflicts", "--json", "--instance", &root_arg]),
        ),
        _ => report(
            case,
            iterations,
            || (),
            |()| command(&["stage", "--full", "--instance", &root_arg]),
        ),
    })
}
