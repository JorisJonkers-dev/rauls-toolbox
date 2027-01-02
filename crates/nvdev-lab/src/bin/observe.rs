// SPDX-License-Identifier: GPL-3.0-only

//! The `observe` program, the command line over [`nvdev_lab::observe`]:
//!
//! - `observe write <request id> --out <folder>` writes everything one request needs into
//!   folders, one per start of the game.
//! - `observe write all --out <folder>` writes all requests into one folder and says how many
//!   starts of the game they take.
//! - `observe read <request id> <file>…` reads the files the game printed, one per start of
//!   the request, and prints the recorded values and the verdict.
//!
//! Exit codes: 0 the run is as expected, 1 the hypothesis is refuted, 2 the run does not decide
//! the request, 3 a usage or an input/output error.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nvdev_lab::observe::{self, Verdict};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("observe: {message}\n");
            eprint!("{}", usage());
            ExitCode::from(3)
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    match args.first().map(String::as_str) {
        Some("write") => write(&args[1..]),
        Some("read") => read(&args[1..]),
        _ => Err("expected `write` or `read`".to_owned()),
    }
}

/// `observe write <request id | all> --out <folder>`.
fn write(args: &[String]) -> Result<ExitCode, String> {
    let (id, rest) = args
        .split_first()
        .ok_or_else(|| "`write` needs a request id or `all`".to_owned())?;
    let out = out_folder(rest)?;
    let requests = observe::all();
    let report = if id == "all" {
        observe::write_all(&requests, &out)
    } else {
        let Some(request) = requests.iter().find(|request| request.id == id) else {
            return Err(format!("no observation request named `{id}`"));
        };
        observe::write_one(request, &out)
    }
    .map_err(|error| format!("cannot write into {}: {error}", out.display()))?;
    for folder in &report.folders {
        println!("wrote {}", folder.display());
    }
    print!("{}", report.text);
    println!("{} start(s) of the game in total.", report.starts);
    Ok(ExitCode::SUCCESS)
}

/// The `--out <folder>` pair of a `write` command.
fn out_folder(args: &[String]) -> Result<PathBuf, String> {
    match args {
        [flag, folder] if flag == "--out" => Ok(PathBuf::from(folder)),
        _ => Err("`write` needs `--out <folder>`".to_owned()),
    }
}

/// `observe read <request id> <file>…`, one file per start of the request.
fn read(args: &[String]) -> Result<ExitCode, String> {
    let (id, rest) = args
        .split_first()
        .ok_or_else(|| "`read` needs a request id and at least one file".to_owned())?;
    if rest.is_empty() {
        return Err("`read` needs the files the game printed, one per start".to_owned());
    }
    let paths: Vec<&Path> = rest.iter().map(Path::new).collect();
    let output = observe::read_one(id, &paths).map_err(|error| format!("{id}: {error}"))?;
    print!("{output}");
    Ok(match output.verdict {
        Verdict::AsExpected => ExitCode::SUCCESS,
        Verdict::Refuted { .. } => ExitCode::from(1),
        Verdict::NotDecided { .. } => ExitCode::from(2),
    })
}

/// The usage text, with the request ids this build knows.
fn usage() -> String {
    let ids = observe::all()
        .iter()
        .map(|request| request.id)
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "usage:\n  observe write <request id> --out <folder>\n  observe write all --out <folder>\n  observe read <request id> <file>…\n\nrequest ids: {ids}\n\nexit codes: 0 as expected, 1 refuted, 2 not decided, 3 usage or input/output error\n"
    )
}
