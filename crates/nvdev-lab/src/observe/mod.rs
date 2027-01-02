// SPDX-License-Identifier: GPL-3.0-only

//! The observation runs of the original game, ready to start.
//!
//! Five observation requests ([`requests`]) wait for a run of the original game: how wide an int
//! variable of a script is, what the equal operator compares for two references, and what the game
//! does with form ids whose top byte no master explains. None of them needs a capture plugin: the
//! script extender writes numbers to a file by itself, so what this module writes is a set of small
//! plugins made by code, the script sources as text files the extender compiles at run time, one
//! load order per start, and a reader that turns the printed lines into the table of each request.
//!
//! How the scripts run, and why they are text files and not compiled bytes in the plugins, is
//! written down in [`requests`]: `nvdata-script-compile` compiles the plain language only, no crate
//! encodes a program back to compiled bytes, and the opcodes of the extender's functions are not
//! known (the observation `xnvse-function-opcodes` is still open), so the scripts are files that
//! xNVSE itself compiles at run time (`CompileScript`, specs/script/xnvse-scripts-and-variables.md
//! C20 to C23). The plugins hold only data, built from the record layouts this repository
//! documents.
//!
//! [`write`] writes everything one start needs into a folder; [`read`] reads the console output
//! files of a run, one per start, and gives the table of recorded values and the verdict. The
//! binary `observe` (`src/bin/observe.rs`) is the command line over the two.

#![allow(clippy::module_name_repetitions)]

mod plugin;
mod printout;
mod read;
mod request;
mod requests;
mod write;

pub use printout::{Check, KeyType, Line, Value, Verdict};
pub use read::ReadOutput;
pub use request::{CheckKind, Request, RowSpec, Start};
pub use requests::all;
pub use write::{WriteReport, write_all, write_one};

use std::path::Path;

/// Reads the console output files of a run for one request, one file per start, and gives the
/// table and the verdict.
///
/// # Errors
///
/// [`std::io::Error`] when a file cannot be read, or when the request id is unknown.
pub fn read_one(request_id: &str, files: &[&Path]) -> Result<ReadOutput, std::io::Error> {
    let request = all()
        .into_iter()
        .find(|request| request.id == request_id)
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("no observation request named `{request_id}`"),
            )
        })?;
    let mut texts: Vec<(String, String)> = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(file)?;
        texts.push((file.display().to_string(), text));
    }
    Ok(read::read(&request, &texts))
}

#[cfg(test)]
mod tests;
