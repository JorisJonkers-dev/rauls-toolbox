// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! What has to hold before a setup begins, goes on or is removed, and the removal itself. Every command that sets up an
//! Instance asks here, and each says the reason in its own way. Nothing here prints, and nothing is written but by
//! [`remove`].

use std::fs;
use std::io;
use std::path::Path;

use nvmod_instance::{INSTANCE_FILE, NvmodInstance};

use super::{CancelToken, Request, Step, made};
use crate::journal::{FOLDER, Journal};

/// How many parts of an Instance a refusal names.
const NAMED: usize = 8;

/// Whether the folder at `instance` is an Instance by now. It is one before its first step has ended.
#[must_use]
pub fn is_made(instance: &Path) -> bool {
    NvmodInstance::is_instance(instance)
}

/// The size of the file at `path`, `None` when it is no file.
#[must_use]
pub fn size(path: &Path) -> Option<u64> {
    let about = fs::metadata(path).ok()?;
    about.is_file().then_some(about.len())
}

/// Whether a new setup of `request` can begin: the Instance does not exist, the base copy verifies, everything the
/// steps read is there, and the journal can tell the steps apart.
///
/// # Errors
/// The first reason why not, for a person.
pub fn fresh(request: &Request) -> Result<(), String> {
    let instance = &request.instance;
    if instance.exists()
        && (!instance.is_dir() || fs::read_dir(instance).is_ok_and(|mut d| d.next().is_some()))
    {
        let hint = if Journal::file(instance).is_file() {
            "; it holds an unfinished setup: continue it with --resume or remove it with --restart --yes"
        } else {
            ""
        };
        return Err(format!(
            "{} already exists and is not an empty folder; setup only starts from a path that holds nothing{hint}",
            instance.display()
        ));
    }
    check_base(&request.base)?;
    inputs(request, &[])
}

/// Whether everything is there that the steps of `request` read, without the steps in `done`, whose inputs are not
/// needed again. A request without a masterlist (an empty path) is one that gets it later.
///
/// # Errors
/// The first thing that is missing, for a person.
pub fn inputs(request: &Request, done: &[String]) -> Result<(), String> {
    let need = |path: &Path, what: &str, dir: bool| {
        if (dir && path.is_dir()) || (!dir && path.is_file()) {
            Ok(())
        } else {
            Err(format!("{what} {} does not exist", path.display()))
        }
    };
    let finished = |name: &str| done.iter().any(|d| d == name);
    if !request.masterlist.as_os_str().is_empty() {
        need(&request.masterlist, "the masterlist", false)?;
    }
    for archive in &request.mods {
        if !finished(&Step::Mod(archive.clone()).id()) && !archive.exists() {
            return Err(format!("the archive {} does not exist", archive.display()));
        }
    }
    if let Some(ttw) = &request.ttw
        && !finished("ttw")
    {
        need(&ttw.fallout3, "the Fallout 3 folder", true)?;
    }
    if let Some(mo2) = &request.import_mo2
        && !finished("import-mo2")
    {
        need(mo2, "the MO2 instance folder", true)?;
    }
    Ok(())
}

/// The Doctor's check of the base copy: a base copy that is not supported, or does not verify, is refused before
/// anything is planned or written.
fn check_base(base: &Path) -> Result<(), String> {
    use nvmod_api::doctor::{CheckRequest, Severity, Target, check};
    let request = CheckRequest {
        target: Target::Base {
            folder: base.to_owned(),
        },
        fail_on: Severity::Error,
    };
    match check(
        &request,
        &mut |_: &nvmod_api::Event| {},
        &CancelToken::new(),
    ) {
        Ok(nvmod_api::Outcome::Done(out)) if out.found => Err(format!(
            "the base copy does not verify:\n{}",
            out.report.to_text().trim_end()
        )),
        Ok(_) => Ok(()),
        Err(e) => Err(e.summary),
    }
}

/// The journal of the setup in `instance`, finished or not. Nothing is written, also not by a journal of an older form.
///
/// # Errors
/// There is no setup in the folder, or its journal cannot be read.
pub fn journal(instance: &Path) -> Result<Journal, String> {
    Journal::look(instance)
        .map_err(|e| e.summary)?
        .ok_or_else(|| {
            format!(
                "{} holds no unfinished setup (there is no setup journal)",
                instance.display()
            )
        })
}

/// The request that the setup in `instance` goes on with, from its `journal`. An install of Tale of Two Wastelands that
/// was stopped goes on where it was.
///
/// # Errors
/// The journal holds no request that can go on in this folder. [`inputs`] is not asked.
pub fn resumable(instance: &Path, journal: &Journal) -> Result<Request, String> {
    let Some(mut request) = journal.request().map_err(|e| e.summary)? else {
        return Err(
            "the journal holds no setup request to continue from; start again with --restart --yes"
                .to_owned(),
        );
    };
    if !same_path(&request.instance, instance) {
        return Err(format!(
            "the setup was started for {}, not {}",
            request.instance.display(),
            instance.display()
        ));
    }
    if let Some(ttw) = &mut request.ttw {
        ttw.resume = instance.join(raul_drivers::ttw::WORK_DIR).is_dir();
    }
    Ok(request)
}

fn same_path(a: &Path, b: &Path) -> bool {
    let canon = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_owned());
    a == b || canon(a) == canon(b)
}

/// The journal of the setup in `instance` that did not end, which is what a restart may remove.
///
/// # Errors
/// As [`journal`], and when every step has ended: a finished Instance is not removed.
pub fn unfinished(instance: &Path) -> Result<Journal, String> {
    let journal = journal(instance)?;
    if journal.doc().complete {
        return Err(format!(
            "{} is a finished Instance, not a partial one; setup will not remove it",
            instance.display()
        ));
    }
    Ok(journal)
}

/// [`unfinished`], and nothing in the Instance is of somebody else: whatever was put in or changed since the setup
/// stopped would go with it.
///
/// # Errors
/// As [`unfinished`]; and the parts that are not as the setup left them, by name, or that nobody can say.
pub fn removable(instance: &Path) -> Result<Journal, String> {
    let journal = unfinished(instance)?;
    if fs::symlink_metadata(instance).is_ok_and(|about| about.file_type().is_symlink()) {
        return Err(format!(
            "{} is a link to another folder, which no setup made; remove it by hand",
            instance.display()
        ));
    }
    let others = made::since(instance)
        .map_err(|e| {
            format!(
                "{} cannot be read whole, so it is not known what is in it: {e}",
                instance.display()
            )
        })?
        .ok_or_else(|| {
            format!(
                "{} has no record of what its setup made, as an older Raul kept none, so it is not known whether \
                 something of yours is in it. Go on with --resume, or delete the folder yourself",
                instance.display()
            )
        })?;
    if others.is_empty() {
        return Ok(journal);
    }
    let mut named = others.iter().take(NAMED).cloned().collect::<Vec<_>>();
    if others.len() > NAMED {
        named.push(format!("{} more", others.len() - NAMED));
    }
    Err(format!(
        "{} is not as its setup left it, and --restart would remove this too: {}. You changed it since, or a crash cut \
         off the step that made it. Move away what you want to keep and delete the rest of it, or go on with --resume",
        instance.display(),
        named.join(", ")
    ))
}

/// Removes the Instance at `instance` and everything in it. The caller holds its lock: the lock and what makes the
/// folder an Instance go last, so no other program takes it in between. A removal that stops halfway can be asked for
/// again, and no setup goes on in what is left of it.
///
/// # Errors
/// What could not be removed. What is left still has its journal.
pub fn remove(instance: &Path) -> Result<(), String> {
    let mut journal = unfinished(instance)?;
    let others = made::since(instance).ok().flatten();
    journal.restart().map_err(|e| e.summary)?;
    let failed = |path: &Path, e: &io::Error| {
        // What is left is of the one it was of before, for the next try.
        if let Some(others) = &others {
            made::note(instance, &others.iter().cloned().collect());
        }
        format!("cannot remove {}: {e}", path.display())
    };
    let last = [INSTANCE_FILE, ".nvmod", FOLDER];
    let entries: Vec<_> = fs::read_dir(instance)
        .and_then(Iterator::collect)
        .map_err(|e| failed(instance, &e))?;
    let first = entries
        .iter()
        .map(fs::DirEntry::path)
        .filter(|path| !last.iter().any(|name| path.ends_with(name)));
    for path in first.chain(last.iter().map(|name| instance.join(name))) {
        remove_entry(&path).map_err(|e| failed(&path, &e))?;
    }
    fs::remove_dir(instance).map_err(|e| failed(instance, &e))
}

/// Removes the file, the link or the folder at `path`. A link is removed itself; what it points to stays.
fn remove_entry(path: &Path) -> io::Result<()> {
    let removed = match fs::symlink_metadata(path) {
        Ok(about) if about.is_dir() => fs::remove_dir_all(path),
        // On Windows a link to a folder is removed as a folder.
        Ok(about) if about.file_type().is_symlink() => {
            fs::remove_file(path).or_else(|_| fs::remove_dir(path))
        }
        Ok(_) => fs::remove_file(path),
        Err(e) => Err(e),
    };
    match removed {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

#[cfg(test)]
mod tests;
