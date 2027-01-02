// SPDX-License-Identifier: GPL-3.0-only

//! `raul mods conflicts`: the files that more than one Mod has, and with `--archives` those in the archives too.

use std::sync::Arc;

use raul_job::{Job, JobSpec, SpecError};

use super::PAGE;
use super::requests::{ConflictsFound, ConflictsRequest};
use crate::env::Env;
use crate::instance::{clean, json, reading};

fn found(request: &ConflictsRequest, output: nvmod_api::conflicts::ReportOutput) -> ConflictsFound {
    let mut report = output.report;
    if let (Some(only), Some(archives)) = (&request.only, &mut report.archives) {
        // The rest of the report is about that Mod alone already.
        archives
            .archives
            .retain(|archive| archive.provider == *only);
        archives.conflicts.retain(|contested| {
            contested.winner.name == *only || contested.losers.iter().any(|l| l.name == *only)
        });
    }
    let mut lines = Vec::new();
    for found in &report.mods {
        if found.wins + found.losses > 0 {
            lines.push(format!(
                "{}: {}, wins {}, loses {}",
                found.name,
                crate::instance::plural(found.files, "file"),
                found.wins,
                found.losses
            ));
        }
    }
    for contested in &report.conflicts {
        let losers: Vec<&str> = contested.losers.iter().map(|l| l.name.as_str()).collect();
        lines.push(format!(
            "  {}: {} over {}",
            contested.path,
            contested.winner.name,
            losers.join(", ")
        ));
    }
    if let Some(archives) = &report.archives {
        let of = request
            .only
            .as_ref()
            .map_or_else(String::new, |name| format!(" of the mod `{name}`"));
        let (a, c) = (archives.archives.len(), archives.conflicts.len());
        lines.push(format!(
            "{}{of} {} loaded, and {} in {} {} from more than one source ({})",
            crate::instance::plural(a, "archive"),
            if a == 1 { "is" } else { "are" },
            crate::instance::plural(c, "file"),
            if a == 1 { "it" } else { "them" },
            if c == 1 { "comes" } else { "come" },
            archives.basis
        ));
        for archive in &archives.archives {
            lines.push(match &archive.error {
                Some(why) => format!(
                    "  {} of {}: its files are not in this list: {why}",
                    archive.name, archive.provider
                ),
                None => format!(
                    "  {} of {}: {}, loaded by {}",
                    archive.name,
                    archive.provider,
                    crate::instance::plural(archive.files, "file"),
                    archive.loaded_by
                ),
            });
        }
        for contested in &archives.conflicts {
            let losers: Vec<String> = contested
                .losers
                .iter()
                .map(|loser| source(&loser.name, loser.archive.as_deref()))
                .collect();
            let how = if contested.wins_by_override_file() {
                " wins through its .override file"
            } else {
                ""
            };
            lines.push(format!(
                "  {}: {}{how} over {}",
                contested.path,
                source(&contested.winner.name, contested.winner.archive.as_deref()),
                losers.join(", ")
            ));
        }
        lines.extend(archives.unread_override_files());
        if !archives.conflicts.is_empty() && archives.invalidate_older_files != Some(true) {
            lines.push(
                "the INI files of the Profile do not turn on bInvalidateOlderFiles, so a loose file may lose to an \
                 archive; `raul profile set archive-invalidation on` turns it on at each start of the game"
                    .to_owned(),
            );
        }
        lines.extend(archives.advice.map(str::to_owned));
    }
    let left_out = report.excluded.iter().map(|left| left.reason.clone());
    ConflictsFound {
        profile: report.profile.clone(),
        only: request.only.clone(),
        contested: report.conflicts.len() as u64,
        notes: report.problems.iter().cloned().chain(left_out).collect(),
        report: json(&report),
        lines,
    }
}

/// A source of a file: the Mod, and the archive when the file is in one.
fn source(name: &str, archive: Option<&str>) -> String {
    match archive {
        Some(archive) => format!("{name} ({archive})"),
        None => format!("{name} (loose)"),
    }
}

fn text(found: &ConflictsFound) -> String {
    let scope = found.only.as_ref().map_or_else(
        || format!("of the Profile `{}`", found.profile),
        |name| format!("of the mod `{name}` in the Profile `{}`", found.profile),
    );
    let mut lines = vec![if found.contested == 0 {
        format!("no loose file {scope} comes from more than one source")
    } else {
        format!(
            "{} {scope} {} from more than one source; the first one named wins",
            crate::instance::plural(found.contested, "loose file"),
            if found.contested == 1 {
                "comes"
            } else {
                "come"
            }
        )
    }];
    lines.extend(found.notes.iter().map(|note| format!("note: {note}")));
    lines.extend(found.lines.iter().cloned());
    lines.join("\n")
}

const HELP: &str = "Shows every file that more than one enabled mod of a Profile has, or a mod and the game, and whose \
copy the game will see: the one of the mod with the highest priority. Each mod is listed with how many files it wins and \
loses. --only shows what involves one mod. --archives adds the archives that the game loads, and the files in them that \
another source has too. It reads only; change the outcome with `raul mods reorder` or `raul mods hide`.";

/// `mods conflicts`.
pub(super) fn job(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ConflictsRequest, ConflictsFound>(
        &["mods", "conflicts"],
        "Show the files that more than one mod has, and which mod wins.",
        HELP,
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &ConflictsRequest, progress, cancel| {
            let report = nvmod_api::conflicts::ReportRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                mod_name: request.only.clone(),
                archives: request.archives,
            };
            nvmod_api::conflicts::report(&report, progress, cancel)
        },
        found,
        text,
        clean,
    ))
}
