// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-cli
//! `nvmod install <archive> --instance <dir> ...` and `nvmod rollback --instance <dir>`.

use crate::fomod_prompt::Answers;
use crate::{FOUND, OK, REFUSED, USAGE, args::Args};
use nvmod_api::fomod::NextRequest;
use nvmod_api::install::{
    InstallOutput, InstallRequest, LimitOverrides, OnConflict, Question, ReinstallRequest, Report,
    RollbackRequest,
};
use nvmod_api::{CancelToken, NoProgress, Outcome};
use nvmod_instance::{InstanceError, NvmodInstance};
use std::io::Write;
use std::path::{Path, PathBuf};

const INSTALL_USAGE: &str = "usage: nvmod install <archive> --instance <dir> [--profile <name>] [--name <mod name>] [--dry-run] [--answers <file>] [--interactive] [--on-conflict replace|merge|rename] [--after <mod> | --position <n>] [--max-extract-bytes <n>] [--max-extract-entries <n>] [--max-extract-entry-bytes <n>] [--max-extract-ratio <n>] [--max-extract-depth <n>] [--max-extract-operations <n>] [--max-extract-seconds <n>] [--json]";
const REINSTALL_USAGE: &str = "usage: nvmod mods reinstall|reconfigure <mod> --instance <dir> [--profile <name>] [--archive <file>] [--answers <file>] [--interactive] [--dry-run] [--max-extract-bytes <n>] [--max-extract-entries <n>] [--max-extract-entry-bytes <n>] [--max-extract-ratio <n>] [--max-extract-depth <n>] [--max-extract-operations <n>] [--max-extract-seconds <n>] [--json]  (--answers and --interactive: reconfigure only)";
const ROLLBACK_USAGE: &str = "usage: nvmod rollback --instance <dir> [--json]";

fn open(args: &Args, name: &str, err: &mut dyn Write) -> Result<NvmodInstance, u8> {
    let root = Path::new(args.option("instance").unwrap_or_default());
    // Rollback must not migrate: it may be undoing a migration.
    let opened = if name == "rollback" {
        NvmodInstance::open_read_only(root)
    } else {
        NvmodInstance::open(root)
    };
    opened.map_err(|e| {
        let _ = writeln!(
            err,
            "nvmod {name}: refused: {}",
            describe_open_error(root, &e)
        );
        REFUSED
    })
}

/// Why an Instance did not open, in words: a newer schema says so, anything else says the folder is not an Instance.
pub(crate) fn describe_open_error(root: &Path, e: &InstanceError) -> String {
    match e {
        InstanceError::Refused(why) => why.clone(),
        _ => format!("{} is not an nvmod Instance ({e})", root.display()),
    }
}

fn print_json(out: &mut dyn Write, value: &impl serde::Serialize) {
    let _ = writeln!(
        out,
        "{}",
        serde_json::to_string_pretty(value).unwrap_or_default()
    );
}

fn print_report(out: &mut dyn Write, report: &Report, json: bool) {
    if json {
        print_json(out, report);
        return;
    }
    let verb = if report.dry_run {
        "would install"
    } else {
        "installed"
    };
    let _ = writeln!(
        out,
        "nvmod install: {verb} `{}` into profile `{}` ({} files)",
        report.r#mod,
        report.profile,
        report.files.len()
    );
    if report.dry_run {
        for f in &report.files {
            let _ = writeln!(out, "  + {f}");
        }
    }
    if let Some(conflict) = report.conflict {
        let _ = writeln!(out, "  a Mod of that name existed: {conflict}");
    }
    for p in &report.plugins {
        let _ = writeln!(out, "  activates plugin {p}");
    }
    for i in &report.inferred {
        let _ = writeln!(
            out,
            "  chose {} for {} ({})",
            i.selected.join(", "),
            i.id,
            i.reason
        );
    }
}

fn print_questions(out: &mut dyn Write, questions: &[Question], json: bool) {
    if json {
        print_json(
            out,
            &serde_json::json!({ "status": "questions", "questions": questions }),
        );
        return;
    }
    let _ = writeln!(
        out,
        "nvmod install: the FOMOD needs answers (nothing was changed); give them with --answers <file>:"
    );
    for q in questions {
        let _ = writeln!(
            out,
            "  {} ({}, choose {} to {})",
            q.id,
            q.kind.as_str(),
            q.min,
            q.max
        );
        for o in &q.options {
            let _ = writeln!(out, "    - {}: {}", o.name, o.description);
        }
    }
}

/// The extraction limits given on the command line; the name of the flag whose value is not a number on error.
pub(crate) fn extract_limits(args: &Args) -> Result<LimitOverrides, &'static str> {
    fn number<T: std::str::FromStr>(
        args: &Args,
        flag: &'static str,
    ) -> Result<Option<T>, &'static str> {
        args.option(flag)
            .map(|text| text.parse().map_err(|_| flag))
            .transpose()
    }
    Ok(LimitOverrides {
        max_bytes: number(args, "max-extract-bytes")?,
        max_entries: number(args, "max-extract-entries")?,
        max_entry_bytes: number(args, "max-extract-entry-bytes")?,
        max_ratio: number(args, "max-extract-ratio")?,
        max_path_depth: number(args, "max-extract-depth")?,
        max_operations: number(args, "max-extract-operations")?,
        max_seconds: number(args, "max-extract-seconds")?,
    })
}

/// The placement the flags ask for; `None` (after a message on `err`) when they are wrong.
fn placement_of(args: &Args, err: &mut dyn Write) -> Option<nvmod_api::install::Placement> {
    use nvmod_api::install::Placement;
    match (args.option("after"), args.option("position")) {
        (None, None) => Some(Placement::Top),
        (Some(name), None) => Some(Placement::After(name.to_owned())),
        (None, Some(n)) => {
            let parsed = n.parse().ok().map(Placement::Position);
            if parsed.is_none() {
                let _ = writeln!(err, "nvmod install: --position wants a number");
            }
            parsed
        }
        (Some(_), Some(_)) => {
            let _ = writeln!(
                err,
                "nvmod install: --after and --position are alternatives"
            );
            None
        }
    }
}

/// The `--on-conflict` choice; `None` (after a message on `err`) when it is not a word.
fn on_conflict_of(args: &Args, err: &mut dyn Write) -> Option<OnConflict> {
    match args.option("on-conflict").map(OnConflict::parse) {
        None => Some(OnConflict::Refuse),
        Some(None) => {
            let _ = writeln!(
                err,
                "nvmod install: --on-conflict wants replace, merge or rename"
            );
            None
        }
        Some(c) => c,
    }
}

pub(crate) fn run_install(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let parsed = Args::parse(
        args,
        &["dry-run", "json", "interactive"],
        &[
            "instance",
            "profile",
            "name",
            "answers",
            "on-conflict",
            "after",
            "position",
            "max-extract-bytes",
            "max-extract-entries",
            "max-extract-entry-bytes",
            "max-extract-ratio",
            "max-extract-depth",
            "max-extract-operations",
            "max-extract-seconds",
        ],
    );
    let args = match parsed {
        Ok(a) if a.positional.len() == 1 && a.option("instance").is_some() => a,
        Ok(_) => {
            let _ = writeln!(err, "{INSTALL_USAGE}");
            return USAGE;
        }
        Err(why) => {
            let _ = writeln!(err, "nvmod install: {why}");
            return USAGE;
        }
    };
    let limits = match extract_limits(&args) {
        Ok(limits) => limits,
        Err(flag) => {
            let _ = writeln!(err, "nvmod install: --{flag} wants a number");
            return USAGE;
        }
    };
    let Some(on_conflict) = on_conflict_of(&args, err) else {
        return USAGE;
    };
    let Some(placement) = placement_of(&args, err) else {
        return USAGE;
    };
    if args.flag("interactive") && args.option("answers").is_some() {
        let _ = writeln!(
            err,
            "nvmod install: --interactive and --answers are alternatives"
        );
        return USAGE;
    }
    let fomod_answers = if args.flag("interactive") {
        let ask = NextRequest {
            instance: PathBuf::from(args.option("instance").unwrap_or_default()),
            profile: args.option("profile").map(str::to_owned),
            archive: Some(PathBuf::from(&args.positional[0])),
            answers: Answers::new(),
            previous: Answers::new(),
            every_choice: false,
            reconfigure: None,
            max_extract_bytes: None,
            extract_limits: limits,
        };
        match crate::fomod_prompt::ask(&ask, &mut std::io::stdin().lock(), out) {
            Ok(answers) => Some(answers),
            Err(why) => {
                let _ = writeln!(err, "nvmod install: refused: {why}");
                return REFUSED;
            }
        }
    } else {
        None
    };
    let request = InstallRequest {
        instance: PathBuf::from(args.option("instance").unwrap_or_default()),
        profile: args.option("profile").map(str::to_owned),
        archive: PathBuf::from(&args.positional[0]),
        name: args.option("name").map(str::to_owned),
        dry_run: args.flag("dry-run"),
        answers: args.option("answers").map(PathBuf::from),
        fomod_answers,
        on_conflict,
        placement,
        max_extract_bytes: None,
        extract_limits: limits,
    };
    match nvmod_api::install::install(&request, &mut NoProgress, &crate::process_token()) {
        Ok(Outcome::Done(InstallOutput::Installed(report))) => {
            print_report(out, &report, args.flag("json"));
            OK
        }
        Ok(Outcome::Done(InstallOutput::Questions(questions))) => {
            print_questions(out, &questions, args.flag("json"));
            FOUND
        }
        Ok(Outcome::Cancelled) => REFUSED,
        Err(e) => crate::job_failure("install", &e, err),
    }
}

/// `nvmod mods reinstall|reconfigure <mod> --instance <dir> ...`: `args` starts with the verb.
// One flat command, as `run_install` is.
#[allow(clippy::too_many_lines)]
pub(crate) fn run_reinstall(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let reconfigure = args.first().map(String::as_str) == Some("reconfigure");
    let verb = if reconfigure {
        "reconfigure"
    } else {
        "reinstall"
    };
    let parsed = Args::parse(
        args,
        &["dry-run", "json", "interactive"],
        &[
            "instance",
            "profile",
            "archive",
            "answers",
            "max-extract-bytes",
            "max-extract-entries",
            "max-extract-entry-bytes",
            "max-extract-ratio",
            "max-extract-depth",
            "max-extract-operations",
            "max-extract-seconds",
        ],
    );
    let args = match parsed {
        Ok(a)
            if a.positional.len() == 2
                && a.option("instance").is_some()
                && (reconfigure || (a.option("answers").is_none() && !a.flag("interactive")))
                && !(a.flag("interactive") && a.option("answers").is_some()) =>
        {
            a
        }
        Ok(_) => {
            let _ = writeln!(err, "{REINSTALL_USAGE}");
            return USAGE;
        }
        Err(why) => {
            let _ = writeln!(err, "nvmod mods {verb}: {why}");
            return USAGE;
        }
    };
    let limits = match extract_limits(&args) {
        Ok(limits) => limits,
        Err(flag) => {
            let _ = writeln!(err, "nvmod mods {verb}: --{flag} wants a number");
            return USAGE;
        }
    };
    let answers = match args
        .option("answers")
        .map(|p| nvmod_install::read_answers(Path::new(p)))
    {
        None => None,
        Some(Ok(a)) => Some(a),
        Some(Err(why)) => {
            let _ = writeln!(err, "nvmod mods {verb}: refused: {why}");
            return REFUSED;
        }
    };
    let answers = if args.flag("interactive") {
        let ask = NextRequest {
            instance: PathBuf::from(args.option("instance").unwrap_or_default()),
            profile: args.option("profile").map(str::to_owned),
            archive: args.option("archive").map(PathBuf::from),
            answers: Answers::new(),
            previous: Answers::new(),
            every_choice: false,
            reconfigure: Some(args.positional[1].clone()),
            max_extract_bytes: None,
            extract_limits: limits,
        };
        match crate::fomod_prompt::ask(&ask, &mut std::io::stdin().lock(), out) {
            Ok(answers) => Some(answers),
            Err(why) => {
                let _ = writeln!(err, "nvmod mods {verb}: refused: {why}");
                return REFUSED;
            }
        }
    } else {
        answers
    };
    let request = ReinstallRequest {
        instance: PathBuf::from(args.option("instance").unwrap_or_default()),
        profile: args.option("profile").map(str::to_owned),
        r#mod: args.positional[1].clone(),
        archive: args.option("archive").map(PathBuf::from),
        answers,
        dry_run: args.flag("dry-run"),
        max_extract_bytes: None,
        extract_limits: limits,
    };
    let job = if reconfigure {
        nvmod_api::install::reconfigure
    } else {
        nvmod_api::install::reinstall
    };
    match job(&request, &mut NoProgress, &CancelToken::new()) {
        Ok(Outcome::Done(InstallOutput::Installed(report))) => {
            print_report(out, &report, args.flag("json"));
            OK
        }
        Ok(Outcome::Done(InstallOutput::Questions(questions))) => {
            print_questions(out, &questions, args.flag("json"));
            FOUND
        }
        Ok(Outcome::Cancelled) => REFUSED,
        Err(e) => crate::job_failure(verb, &e, err),
    }
}

/// The line `nvmod rollback` prints: one true sentence for each kind of journal entry it undoes.
fn rollback_message(report: &nvmod_api::install::RollbackReport) -> String {
    let profile = &report.profile;
    match report.kind.as_str() {
        "migrate" => {
            "nvmod rollback: restored the Instance file as it was before its schema migration"
                .to_owned()
        }
        "mods" => format!("nvmod rollback: undid the Mods change of profile `{profile}`"),
        "lifecycle" => format!("nvmod rollback: undid the Mod change of profile `{profile}`"),
        "sort" => format!("nvmod rollback: undid the Load order sort of profile `{profile}`"),
        "plugins" => format!("nvmod rollback: undid the plugins change of profile `{profile}`"),
        "profile" => format!("nvmod rollback: undid the Profile change of `{profile}`"),
        "install" => format!(
            "nvmod rollback: removed `{}` and restored profile `{profile}`",
            report.r#mod
        ),
        _ => format!("nvmod rollback: undid the change of profile `{profile}`"),
    }
}

/// The lines that name what a rollback did not remove, at most ten files.
fn kept_lines(kept: &[String]) -> Vec<String> {
    const SHOWN: usize = 10;
    if kept.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        "kept in the trash of the Instance, because it was added or changed since:".to_owned(),
    ];
    lines.extend(kept.iter().take(SHOWN).map(|path| format!("  {path}")));
    if kept.len() > SHOWN {
        lines.push(format!("  and {} more", kept.len() - SHOWN));
    }
    lines
}

pub(crate) fn run_rollback(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let args = match Args::parse(args, &["json"], &["instance"]) {
        Ok(a) if a.positional.is_empty() && a.option("instance").is_some() => a,
        Ok(_) => {
            let _ = writeln!(err, "{ROLLBACK_USAGE}");
            return USAGE;
        }
        Err(why) => {
            let _ = writeln!(err, "nvmod rollback: {why}");
            return USAGE;
        }
    };
    let instance = match open(&args, "rollback", err) {
        Ok(i) => i,
        Err(code) => return code,
    };
    let request = RollbackRequest {
        instance: instance.root.clone(),
    };
    match nvmod_api::install::rollback(&request, &mut NoProgress, &crate::process_token()) {
        Ok(Outcome::Done(report)) => {
            if args.flag("json") {
                print_json(out, &report);
            } else {
                let _ = writeln!(out, "{}", rollback_message(&report));
                for line in kept_lines(&report.kept) {
                    let _ = writeln!(out, "{line}");
                }
            }
            OK
        }
        Ok(Outcome::Cancelled) => REFUSED,
        Err(e) => crate::job_failure("rollback", &e, err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_api::install::RollbackReport;

    fn report(kind: &str, name: &str) -> RollbackReport {
        RollbackReport {
            journal: "j".to_owned(),
            kind: kind.to_owned(),
            r#mod: name.to_owned(),
            profile: "Default".to_owned(),
            kept: Vec::new(),
        }
    }

    #[test]
    fn what_a_rollback_kept_is_named_up_to_ten_files() {
        assert_eq!(kept_lines(&[]), Vec::<String>::new());
        let files: Vec<String> = (0..12).map(|n| format!("undone/{n}.txt")).collect();
        let lines = kept_lines(&files[..10]);
        assert_eq!((lines.len(), lines[10].as_str()), (11, "  undone/9.txt"));
        let lines = kept_lines(&files);
        assert_eq!((lines.len(), lines[11].as_str()), (12, "  and 2 more"));
    }

    #[test]
    fn only_an_install_names_a_removed_mod() {
        assert_eq!(
            rollback_message(&report("install", "Road Pack")),
            "nvmod rollback: removed `Road Pack` and restored profile `Default`"
        );
    }

    #[test]
    fn no_other_kind_says_a_mod_was_removed_and_none_prints_an_empty_name() {
        for kind in [
            "mods",
            "lifecycle",
            "sort",
            "plugins",
            "profile",
            "migrate",
            "other",
        ] {
            let line = rollback_message(&report(kind, ""));
            assert!(!line.contains("removed"), "{kind}: {line}");
            assert!(!line.contains("``"), "{kind}: {line}");
        }
    }

    #[test]
    fn a_plugins_change_and_a_profile_change_each_get_their_own_sentence() {
        assert_eq!(
            rollback_message(&report("plugins", "")),
            "nvmod rollback: undid the plugins change of profile `Default`"
        );
        assert_eq!(
            rollback_message(&report("profile", "")),
            "nvmod rollback: undid the Profile change of `Default`"
        );
    }
}
