// SPDX-License-Identifier: GPL-3.0-only

//! Mods as packages: install, downloads, undo, trash, Overwrite and sweep. Its commands are in the groups of the mods and
//! of the Instance.
//!
//! Each job is a job of `nvmod-api` with the name of an Instance in the place of its folder; the rules are there.

use nvmod_api::downloads::Action;
use raul_job::SpecError;

use crate::env::Env;
use crate::family::Family;
use crate::instance::plural;

mod downloads;
pub(crate) mod install;
mod overwrite;
mod requests;
mod terminal;
#[cfg(test)]
mod tests;
mod undo;

pub(crate) use install::some_of;
pub(crate) use requests::answers;

pub(crate) use undo::{undo_lines, when};

const PAGE: &str = "mod-install";
const DOWNLOADS: &str = "downloads";
const OVERWRITE: &str = "overwrite-folder";
const UNDO: &str = "undo-and-trash";

/// A number of bytes for a person, in the largest unit of which there is at least one: `1.5 GiB`.
pub(crate) fn size(bytes: u64) -> String {
    let units = [("GiB", 1 << 30), ("MiB", 1 << 20), ("KiB", 1 << 10)];
    for (name, unit) in units {
        if bytes >= unit {
            // The rest is below one unit, so ten times it fits.
            return format!("{}.{} {name}", bytes / unit, bytes % unit * 10 / unit);
        }
    }
    plural(bytes, "byte")
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(
            &["mods", "downloads"],
            "List, install and tidy the archives in the downloads folder.",
        )
        .group(
            &["mods", "overwrite"],
            "Decide about the files that programs wrote and no mod owns.",
        )
        .job(install::install(env)?)
        .job(install::reinstall(env)?)
        .job(install::reconfigure(env)?)
        .job(install::questions(env)?)
        .job(downloads::list(env)?)
        .job(downloads::show(env)?)
        .job(downloads::install(env)?)
        .job(downloads::change(env, Action::Hide)?)
        .job(downloads::change(env, Action::Unhide)?)
        .job(downloads::change(env, Action::Forget)?)
        .job(overwrite::list(env)?)
        .job(overwrite::create_mod(env)?)
        .job(overwrite::move_to(env)?)
        .job(overwrite::delete(env)?)
        .job(overwrite::sync(env)?)
        .job(overwrite::sweep(env)?)
        .job(undo::undo(env)?)
        .job(undo::trash(env)?)
        .job(undo::clean_trash(env)?)
        .job(undo::empty(env)?))
}
