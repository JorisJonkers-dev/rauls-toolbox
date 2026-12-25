// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul game show|set`: the Game settings page's options, read from and written to the files the game reads in a
//! Profile's run folder, through `raul_core::game_settings`. `show` reads one Profile; `set --values <json>` writes
//! the options it is given into the Profile, or into every Profile with `--all-profiles`. `--json` prints one
//! `raul-game` document.

use std::io::Write;
use std::path::{Path, PathBuf};

use nvmod_instance::NvmodInstance;
use raul_core::display::Refusal;
use raul_core::game_settings::{self, Values};
use serde_json::{Value, json};

const USAGE_LINE: &str = "game takes `show` or `set --values <json> [--all-profiles]`, each with [--instance <dir>] \
     [--profile <name>] [--json]";

#[derive(Default)]
struct Flags {
    instance: Option<PathBuf>,
    profile: Option<String>,
    json: bool,
    all_profiles: bool,
    /// The options `--values` names, as the JSON object it was given.
    values: Option<Value>,
}

fn parse(args: &[String], set: bool) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "--json" => f.json = true,
            "--instance" => f.instance = Some(PathBuf::from(value()?)),
            "--profile" => f.profile = Some(value()?),
            "--all-profiles" if set => f.all_profiles = true,
            "--values" if set => {
                let text = value()?;
                let named: Value = serde_json::from_str(&text)
                    .map_err(|e| format!("--values is not the game settings: {e}"))?;
                Values::default()
                    .with_named(&named)
                    .map_err(|e| format!("--values is not the game settings: {e}"))?;
                f.values = Some(named);
            }
            other => return Err(format!("unexpected argument {other}")),
        }
    }
    if set && f.values.is_none() {
        return Err("set needs --values <json>".to_owned());
    }
    if f.all_profiles && f.profile.is_some() {
        return Err("--all-profiles and --profile cannot be used together".to_owned());
    }
    Ok(f)
}

fn values_json(v: &Values) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}

fn refused(code: &str, message: &str, instance: &Path, profile: Option<&str>) -> (Value, u8) {
    (
        json!({
            "contract": "raul-game",
            "version": 1,
            "instance": instance,
            "profile": profile,
            "settings": Value::Null,
            "changed": false,
            "profiles": Value::Null,
            "error": { "code": code, "message": message },
        }),
        crate::REFUSED,
    )
}

fn refusal_code(r: &Refusal) -> &'static str {
    match r {
        Refusal::Invalid(_) => "invalid-value",
        Refusal::NoFile(_) => "no-file",
        Refusal::Io(_) => "write-failed",
    }
}

/// Runs `verb` (`show` or `set`): the document and the exit code.
fn evaluate(ctx: &raul_core::context::Context, verb: &str, flags: &Flags) -> (Value, u8) {
    let Some(root) = flags
        .instance
        .clone()
        .or_else(|| crate::lod::configured_instance(ctx))
    else {
        return refused(
            "instance-invalid",
            "no Instance: pass --instance <dir> or set storage.root with raul config",
            &PathBuf::new(),
            None,
        );
    };
    let instance = match NvmodInstance::open_read_only(&root) {
        Ok(i) => i,
        Err(e) => {
            return refused(
                "instance-invalid",
                &format!("{}: {e}", root.display()),
                &root,
                None,
            );
        }
    };
    if verb == "set" && flags.all_profiles {
        return set_all(
            &instance,
            &root,
            flags.values.as_ref().unwrap_or(&json!({})),
        );
    }
    let profile = match instance.resolve_profile(flags.profile.as_deref()) {
        Ok(p) => p,
        Err(e) => return refused("profile-missing", &e.to_string(), &root, None),
    };
    let run = nvmod_plan::run_dir(&instance, &profile);
    let mut changed = false;
    if verb == "set" {
        let named = flags.values.clone().unwrap_or_else(|| json!({}));
        match write_named(&run, &named) {
            Ok(c) => changed = c,
            Err(r) => {
                let code = refusal_code(&r);
                let exit = if matches!(r, Refusal::Io(_)) {
                    crate::FAILED
                } else {
                    crate::REFUSED
                };
                let (doc, _) = refused(code, &r.to_string(), &root, Some(&profile));
                return (doc, exit);
            }
        }
    }
    match game_settings::read_run(&run) {
        Ok(v) => (
            json!({
                "contract": "raul-game",
                "version": 1,
                "instance": root,
                "profile": profile,
                "settings": values_json(&v),
                "changed": changed,
                "profiles": Value::Null,
                "error": Value::Null,
            }),
            crate::OK,
        ),
        Err(r) => {
            let (doc, _) = refused("read-failed", &r.to_string(), &root, Some(&profile));
            (doc, crate::FAILED)
        }
    }
}

/// Writes the options `named` over the ones the files of `run` hold; an option not named keeps its value.
fn write_named(run: &Path, named: &Value) -> Result<bool, Refusal> {
    let merged = game_settings::read_run(run)?
        .with_named(named)
        .map_err(Refusal::Invalid)?;
    game_settings::write_run(run, &merged)
}

/// Writes the options `named` into every Profile of the Instance, each over its own current options. A Profile whose
/// files are not there yet (the game has not started from it) is reported and left alone; the document is an error
/// only when a write failed.
fn set_all(instance: &NvmodInstance, root: &Path, named: &Value) -> (Value, u8) {
    let mut rows = Vec::new();
    let mut failed = false;
    let mut any_changed = false;
    let profiles = match instance.profile_names() {
        Ok(profiles) => profiles,
        Err(e) => return refused("profiles-unreadable", &e.to_string(), root, None),
    };
    for profile in profiles {
        let run = nvmod_plan::run_dir(instance, &profile);
        let (changed, error) = match write_named(&run, named) {
            Ok(c) => (c, Value::Null),
            Err(r @ Refusal::NoFile(_)) => (
                false,
                json!({ "code": refusal_code(&r), "message": r.to_string() }),
            ),
            Err(r) => {
                failed = true;
                (
                    false,
                    json!({ "code": refusal_code(&r), "message": r.to_string() }),
                )
            }
        };
        any_changed |= changed;
        rows.push(json!({ "profile": profile, "changed": changed, "error": error }));
    }
    let exit = if failed { crate::FAILED } else { crate::OK };
    (
        json!({
            "contract": "raul-game",
            "version": 1,
            "instance": root,
            "profile": Value::Null,
            "settings": named,
            "changed": any_changed,
            "profiles": rows,
            "error": Value::Null,
        }),
        exit,
    )
}

pub(crate) fn run(
    ctx: &raul_core::context::Context,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let Some(verb @ ("show" | "set")) = args.first().map(String::as_str) else {
        return crate::usage(err, USAGE_LINE);
    };
    let flags = match parse(&args[1..], verb == "set") {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let (doc, code) = evaluate(ctx, verb, &flags);
    if flags.json {
        let text = format!(
            "{}\n",
            serde_json::to_string_pretty(&doc).unwrap_or_default()
        );
        let written = crate::write_or_fail(out, err, &text);
        return if written == crate::OK { code } else { written };
    }
    if let Some(e) = doc.get("error").filter(|e| !e.is_null()) {
        let _ = writeln!(
            err,
            "raul game {verb}: refused: {}",
            e["message"].as_str().unwrap_or_default()
        );
        return code;
    }
    crate::write_or_fail(out, err, &text(verb, &doc))
}

fn text(verb: &str, doc: &Value) -> String {
    let head = match (verb, doc["changed"].as_bool()) {
        ("set", Some(true)) => "Game settings saved",
        ("set", _) => "Game settings already as asked",
        _ => "Game settings",
    };
    let who = doc["profile"]
        .as_str()
        .map_or_else(String::new, |p| format!(" for {p}"));
    let s = &doc["settings"];
    format!(
        "{head}{who}\n  resolution: {}x{}\n  frame rate cap: {}\n  v-sync: {}\n",
        s["width"], s["height"], s["frame_cap"], s["vsync"],
    )
}

/// The document `raul game <verb> --json` prints and the exit code it ends with, for the window's direct job; `rest`
/// is what follows the verb. `None` is a usage error.
#[must_use]
pub fn answer(
    ctx: &raul_core::context::Context,
    verb: &str,
    rest: &[String],
) -> Option<(Value, u8)> {
    if !matches!(verb, "show" | "set") {
        return None;
    }
    let flags = parse(rest, verb == "set").ok()?;
    Some(evaluate(ctx, verb, &flags))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;

    #[test]
    fn options_for_all_profiles_are_refused_when_the_profiles_cannot_be_read() {
        let (base, dir) = (TempDir::new("game-base"), TempDir::new("game"));
        nvmod_testkit::BaseBuilder::steam().write(base.path());
        let instance = NvmodInstance::create(&dir.path().join("i"), base.path()).unwrap();
        let profiles = instance.root.join("profiles");
        std::fs::remove_dir_all(&profiles).unwrap();
        std::fs::write(&profiles, "in the way").unwrap();
        let (doc, code) = set_all(&instance, &instance.root, &json!({}));
        assert_eq!(code, crate::REFUSED);
        assert_eq!(doc["error"]["code"], "profiles-unreadable");
    }
}
