// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul stable record|show|revert`: the last stable point of a profile, the position in the change journal the
//! setup was at when a stability test passed, and the way back to it. `revert` undoes every change after that
//! point, newest first, with the journal's own undo.

use std::io::Write;
use std::path::PathBuf;

use raul_core::stable_point::{self, Refusal};
use serde_json::{Value, json};

const USAGE_LINE: &str = "stable takes `record`, `show` or `revert`, each with [--instance <dir>] [--profile <name>] [--json]";

struct Flags {
    instance: Option<PathBuf>,
    profile: Option<String>,
    json: bool,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags {
        instance: None,
        profile: None,
        json: false,
    };
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--json" => f.json = true,
            "--instance" | "--profile" => {
                let v = rest.next().ok_or_else(|| format!("{a} needs a value"))?;
                if a == "--instance" {
                    f.instance = Some(PathBuf::from(v));
                } else {
                    f.profile = Some(v.clone());
                }
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(f)
}

pub(crate) fn run(
    ctx: &raul_core::context::Context,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let Some(verb @ ("record" | "show" | "revert")) = args.first().map(String::as_str) else {
        return crate::usage(err, USAGE_LINE);
    };
    let flags = match parse(&args[1..]) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let (doc, code) = evaluate(ctx, verb, &flags);
    if flags.json {
        let text = serde_json::to_string(&doc).unwrap_or_default();
        let wrote = crate::write_or_fail(out, err, &format!("{text}\n"));
        return if wrote == crate::OK { code } else { wrote };
    }
    if code == crate::OK {
        let said = doc["summary"].as_str().unwrap_or_default();
        crate::write_or_fail(out, err, &format!("{said}\n"))
    } else {
        let _ = writeln!(err, "raul: {}", doc["summary"].as_str().unwrap_or_default());
        code
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn failed(summary: &str, code: &str, exit: u8) -> (Value, u8) {
    (json!({"ok": false, "code": code, "summary": summary}), exit)
}

fn refused(r: &Refusal) -> (Value, u8) {
    let exit = if r.code == "failed" {
        crate::FAILED
    } else {
        crate::REFUSED
    };
    failed(&r.summary, r.code, exit)
}

/// The document `raul stable <verb> --json` prints and the exit code, for the window's direct job.
#[must_use]
pub fn answer(
    ctx: &raul_core::context::Context,
    verb: &str,
    rest: &[String],
) -> Option<(Value, u8)> {
    let flags = parse(rest).ok()?;
    matches!(verb, "record" | "show" | "revert").then(|| evaluate(ctx, verb, &flags))
}

fn evaluate(ctx: &raul_core::context::Context, verb: &str, flags: &Flags) -> (Value, u8) {
    let Some(root) = flags
        .instance
        .clone()
        .or_else(|| crate::lod::configured_instance(ctx))
    else {
        return failed(
            "No Instance: pass --instance <dir> or set storage.root with raul config",
            "no_instance",
            crate::REFUSED,
        );
    };
    let profile = match stable_point::resolve_profile(&root, flags.profile.as_deref()) {
        Ok(p) => p,
        Err(r) => return failed(&r.summary, r.code, crate::REFUSED),
    };
    match verb {
        "record" => match stable_point::record(&root, &profile, now_secs()) {
            Ok(p) => (
                json!({"ok": true, "profile": profile, "journal": p.journal, "at_secs": p.at_secs,
                    "summary": format!("Profile {profile} is recorded as stable.")}),
                crate::OK,
            ),
            Err(r) => refused(&r),
        },
        "show" => match stable_point::get(&root, &profile) {
            Ok(Some(p)) => match stable_point::plan(&root, &profile) {
                Ok(later) => (
                    json!({"ok": true, "profile": profile, "journal": p.journal, "at_secs": p.at_secs,
                        "would_undo": later.len(),
                        "summary": format!("Profile {profile} has a stable point; going back undoes {} change(s).", later.len())}),
                    crate::OK,
                ),
                Err(r) => refused(&r),
            },
            Ok(None) => refused(&Refusal {
                code: "no_stable_point",
                summary: format!("Profile {profile} has no stable point yet."),
            }),
            Err(r) => refused(&r),
        },
        _ => match stable_point::revert(&root, &profile) {
            Ok(done) => {
                let n = done.undone.len();
                let summary = if n == 0 {
                    format!("Profile {profile} is already at its last stable setup.")
                } else {
                    format!(
                        "Profile {profile} is back at its last stable setup ({n} change(s) undone)."
                    )
                };
                (
                    json!({"ok": true, "profile": profile, "undone": done.undone, "summary": summary}),
                    crate::OK,
                )
            }
            Err(r) => refused(&r),
        },
    }
}
