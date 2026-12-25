// SPDX-License-Identifier: GPL-3.0-only
//! Sort the files of a load order and print the result as JSON, for the comparison with libloot
//! (`scripts/loot/oracle/`, docs/components/loot/ORACLE.md). A player sorts with `raul sort`.
//!
//! `cargo run --release -p loot-api --features serde --example sort_json -- --masterlist <file> --plugins <file>
//! --data <folder> [--userlist <file>] [--game-dir <folder>] [--extra-data <folder>]... [--language <code>]...
//! [--mode minimal]`
//!
//! Exit code 0: no rule is broken. 1: one is. 2: it could not be sorted.

use std::path::PathBuf;
use std::process::ExitCode;

use loot_api::api::{SortMode, SortOptions, SortOutput, sort_with};
use loot_api::on_files::{FilePaths, read};

fn sorted() -> Result<SortOutput, String> {
    let (mut masterlist, mut plugins, mut data, mut userlist) = (None, None, None, None);
    let mut options = SortOptions::default();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        let path = Some(PathBuf::from(&value));
        match flag.as_str() {
            "--masterlist" => masterlist = path,
            "--plugins" => plugins = path,
            "--data" => data = path,
            "--userlist" => userlist = path,
            "--game-dir" => options.game_dir = path,
            "--extra-data" => options = options.with_additional_data_dir(value),
            "--language" => options.languages.push(value),
            "--mode" if value == "minimal" => options = options.with_mode(SortMode::MinimalChange),
            _ => return Err(format!("unknown option {flag} {value}")),
        }
    }
    let files = read(&FilePaths {
        masterlist: &masterlist.ok_or("--masterlist is missing")?,
        prelude: None,
        userlist: userlist.as_deref(),
        plugins: &plugins.ok_or("--plugins is missing")?,
    })
    .map_err(|error| error.to_string())?;
    sort_with(
        &files.load_order,
        &files.masterlist,
        files.userlist.as_ref(),
        &data.ok_or("--data is missing")?,
        &options,
    )
    .map_err(|error| format!("cannot sort: {error}"))
}

fn main() -> ExitCode {
    let result = sorted().and_then(|output| {
        let json = serde_json::to_string(&output).map_err(|error| error.to_string())?;
        Ok((json, output.hard_violations()))
    });
    match result {
        Ok((json, broken)) => {
            println!("{json}");
            ExitCode::from(u8::from(broken > 0))
        }
        Err(why) => {
            eprintln!("{why}");
            ExitCode::from(2)
        }
    }
}
