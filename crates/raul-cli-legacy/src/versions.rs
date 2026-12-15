// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul versions list|save|update|discard|revert|delete`: the saved versions of a profile (ADR-0025). A version is
//! made only by `save` or `update`; a change alone makes none. `list` says which version the profile is on, whether it
//! has changed since, and what each version's snapshot takes on disk; `discard` and `revert` put a version's files
//! back (the state before is snapshotted first); `delete` removes a version the profile is not on.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;

use nvmod_instance::NvmodInstance;
use raul_core::instance_lock::InstanceGuard;
use raul_core::versions::{self, Refusal};
use serde_json::{Value, json};

const USAGE_LINE: &str = "versions takes `list`, `save <name>`, `update [--replace-stable]`, `discard [--dry-run]`, \
     `revert <version> [--dry-run]` or `delete <version>`, each with [--instance <dir>] [--profile <name>] [--json]";

struct Flags {
    instance: Option<PathBuf>,
    profile: Option<String>,
    json: bool,
    dry_run: bool,
    replace_stable: bool,
    /// The words that are not options: a name or a version.
    words: Vec<String>,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags {
        instance: None,
        profile: None,
        json: false,
        dry_run: false,
        replace_stable: false,
        words: Vec::new(),
    };
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--json" => f.json = true,
            "--dry-run" => f.dry_run = true,
            "--replace-stable" => f.replace_stable = true,
            "--instance" | "--profile" => {
                let v = rest.next().ok_or_else(|| format!("{a} needs a value"))?;
                if a == "--instance" {
                    f.instance = Some(PathBuf::from(v));
                } else {
                    f.profile = Some(v.clone());
                }
            }
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            word => f.words.push(word.to_owned()),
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
    let Some(verb @ ("list" | "save" | "update" | "discard" | "revert" | "delete")) =
        args.first().map(String::as_str)
    else {
        return crate::usage(err, USAGE_LINE);
    };
    let flags = match parse(&args[1..]) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let wanted_words = usize::from(matches!(verb, "save" | "revert" | "delete"));
    if flags.words.len() != wanted_words {
        return crate::usage(
            err,
            &format!("`versions {verb}` takes {wanted_words} name(s)\n{USAGE_LINE}"),
        );
    }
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

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0))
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

fn version_json(v: &versions::Version) -> Value {
    json!({"id": v.id, "name": v.name, "saved_at": v.saved_at, "signature": v.signature})
}

/// The document `raul versions <verb> --json` prints and the exit code, for the window's direct job.
#[must_use]
pub fn answer(
    ctx: &raul_core::context::Context,
    verb: &str,
    rest: &[String],
) -> Option<(Value, u8)> {
    let flags = parse(rest).ok()?;
    matches!(
        verb,
        "list" | "save" | "update" | "discard" | "revert" | "delete"
    )
    .then(|| evaluate(ctx, verb, &flags))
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
    let writes = verb != "list" && !flags.dry_run;
    let opened = if writes {
        NvmodInstance::open(&root)
    } else {
        NvmodInstance::open_read_only(&root)
    };
    let instance = match opened {
        Ok(i) => i,
        Err(e) => {
            return failed(
                &format!("{}: {e}", root.display()),
                "no_instance",
                crate::REFUSED,
            );
        }
    };
    let profile = match instance.resolve_profile(flags.profile.as_deref()) {
        Ok(p) => p,
        Err(e) => return failed(&e.to_string(), "no_profile", crate::REFUSED),
    };
    let _guard = if writes {
        match InstanceGuard::acquire(&root, &format!("versions {verb}")) {
            Ok(g) => Some(g),
            Err(e) => return failed(&e.to_string(), "in_use", crate::REFUSED),
        }
    } else {
        None
    };
    let now = now_secs();
    let word = flags.words.first().map_or("", String::as_str);
    match verb {
        "list" => list(&instance, &profile),
        "delete" => match versions::delete(&instance, &profile, word) {
            Ok(v) => (
                json!({"ok": true, "profile": profile, "version": version_json(&v),
                    "summary": format!("Deleted version \"{}\" of profile {profile}.", v.name)}),
                crate::OK,
            ),
            Err(r) => refused(&r),
        },
        "save" => match versions::save(&instance, &profile, word, now) {
            Ok(v) => (
                json!({"ok": true, "profile": profile, "version": version_json(&v),
                    "summary": format!("Saved version \"{}\" of profile {profile}.", v.name)}),
                crate::OK,
            ),
            Err(r) => refused(&r),
        },
        "update" => {
            // The command line keeps no record of which setups passed a test, so only `--replace-stable` matters to
            // callers that do (the window asks first and passes the signatures it knows).
            match versions::update(
                &instance,
                &profile,
                now,
                &BTreeSet::new(),
                flags.replace_stable,
            ) {
                Ok(v) => (
                    json!({"ok": true, "profile": profile, "version": version_json(&v),
                        "summary": format!("Updated version \"{}\" of profile {profile}.", v.name)}),
                    crate::OK,
                ),
                Err(r) => refused(&r),
            }
        }
        _ => back(&instance, &profile, verb, word, flags.dry_run, now),
    }
}

fn list(instance: &NvmodInstance, profile: &str) -> (Value, u8) {
    match versions::status(instance, profile) {
        Ok(s) => {
            let summary = match (&s.current, s.changed) {
                (Some(v), Some(true)) => format!(
                    "Profile {profile} is on \"{}\", with changes since.",
                    v.name
                ),
                (Some(v), _) => format!("Profile {profile} is on \"{}\".", v.name),
                (None, _) => format!(
                    "Profile {profile} has {} saved version(s) and is on none.",
                    s.versions.len()
                ),
            };
            (
                json!({"ok": true, "profile": profile,
                    "current": s.current.as_ref().map(version_json),
                    "changed": s.changed,
                    "differences": s.differences,
                    "versions": s.versions.iter().map(|v| version_listed(instance, profile, &s, v)).collect::<Vec<_>>(),
                    "live": contents_json(&versions::contents_of(&instance.profile_dir(profile))),
                    "current_contents": s.current.as_ref().map(|v| contents_json(&snapshot_contents(instance, profile, v))),
                    "summary": summary}),
                crate::OK,
            )
        }
        Err(r) => refused(&r),
    }
}

/// A version as `list` prints it: its id, name, date, size, what its files hold and whether it is the stable one.
fn version_listed(
    instance: &NvmodInstance,
    profile: &str,
    status: &versions::Status,
    v: &versions::Version,
) -> Value {
    let mut doc = version_json(v);
    doc["bytes"] = json!(versions::snapshot_bytes(instance, profile, &v.snapshot));
    let held = snapshot_contents(instance, profile, v);
    doc["mods"] = json!(held.mods.len());
    doc["enabled"] = json!(held.enabled_mods());
    doc["plugins"] = json!(held.active_plugins());
    doc["tale"] = json!(held.tale);
    // The stable point says whether the setup in force passed a test: only the current version can be known stable.
    let stable =
        status.current.as_ref().is_some_and(|c| c.id == v.id) && stable_now(instance, profile);
    doc["stable"] = json!(stable);
    doc
}

/// Whether the setup in force passed a stability test and has not changed since.
fn stable_now(instance: &NvmodInstance, profile: &str) -> bool {
    raul_core::stable_point::get(&instance.root, profile)
        .ok()
        .flatten()
        .is_some_and(|point| {
            point.journal == raul_core::stable_point::current_position(&instance.root)
        })
}

/// The contents of a version's snapshot, read from its folder.
fn snapshot_contents(
    instance: &NvmodInstance,
    profile: &str,
    v: &versions::Version,
) -> versions::Contents {
    versions::contents_of(
        &instance
            .root
            .join(".nvmod/backups")
            .join(profile)
            .join(&v.snapshot),
    )
}

/// The contents as the page reads them: mods with their state, groups, membership, plugins and Tale of Two Wastelands.
fn contents_json(c: &versions::Contents) -> Value {
    json!({
        "mods": c.mods.iter().map(|(name, on)| json!({"name": name, "enabled": on})).collect::<Vec<_>>(),
        "groups": c.groups.iter().map(|(id, name)| json!({"id": id, "name": name})).collect::<Vec<_>>(),
        "membership": c.membership,
        "plugins": c.plugins,
        "tale": c.tale,
    })
}

fn back(
    instance: &NvmodInstance,
    profile: &str,
    verb: &str,
    wanted: &str,
    dry_run: bool,
    now: i64,
) -> (Value, u8) {
    let target = if verb == "discard" {
        match versions::load(&instance.root, profile) {
            Ok(store) => match store.current {
                Some(id) => id,
                None => {
                    return refused(&Refusal {
                        code: "no_version",
                        summary: "The profile is not on a saved version, so there is nothing to go back to.".into(),
                    });
                }
            },
            Err(r) => return refused(&r),
        }
    } else {
        wanted.to_owned()
    };
    let done = if dry_run {
        versions::plan(instance, profile, &target)
    } else {
        versions::revert(instance, profile, &target, now)
    };
    match done {
        Ok(plan) => {
            let name = &plan.version.name;
            let mut summary = match (dry_run, plan.drops_changes) {
                (true, true) => format!("Going back to \"{name}\" would drop the changes since."),
                (true, false) => {
                    format!("Going back to \"{name}\" would change nothing but the version.")
                }
                (false, _) => format!("Profile {profile} is back at \"{name}\"."),
            };
            if !plan.missing_mods.is_empty() {
                let _ = write!(
                    summary,
                    " {} mod(s) of this version are no longer installed: {}.",
                    plan.missing_mods.len(),
                    plan.missing_mods.join(", ")
                );
            }
            (
                json!({"ok": true, "profile": profile, "dry_run": dry_run,
                    "version": version_json(&plan.version),
                    "missing_mods": plan.missing_mods, "drops_changes": plan.drops_changes,
                    "summary": summary}),
                crate::OK,
            )
        }
        Err(r) => refused(&r),
    }
}
