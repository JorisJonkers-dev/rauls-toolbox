// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul display show|set`: a Profile's game display settings (the window size, the window mode, V-sync and the frame
//! rate cap), through `raul_core::display`, the code the GUI's Game settings card runs. `--json` prints one
//! `raul-display` document.
//!
//! The settings are in the Profile's run folder, in the two files the game reads (`Fallout.ini` and
//! `FalloutPrefs.ini`); `set` changes only the settings it is given and keeps every other line.

use std::io::Write;
use std::path::PathBuf;

use nvmod_instance::NvmodInstance;
use raul_core::display::{self, DisplaySettings, Refusal};
use serde_json::{Value, json};

const USAGE_LINE: &str = "display takes `show` or `set [--resolution <width>x<height>] [--window fullscreen|windowed] \
     [--vsync on|off] [--frame-rate <number>|unlimited]`, each with [--instance <dir>] [--profile <name>] [--json]";

#[derive(Default)]
struct Flags {
    instance: Option<PathBuf>,
    profile: Option<String>,
    json: bool,
    change: DisplaySettings,
}

fn on_off(text: &str) -> Result<bool, String> {
    match text {
        "on" | "1" | "true" => Ok(true),
        "off" | "0" | "false" => Ok(false),
        other => Err(format!("`{other}` is not on or off")),
    }
}

fn resolution(text: &str) -> Result<(u32, u32), String> {
    let bad = || format!("`{text}` is not a size like 1920x1080");
    let (w, h) = text.split_once(['x', 'X']).ok_or_else(bad)?;
    Ok((
        w.trim().parse().map_err(|_| bad())?,
        h.trim().parse().map_err(|_| bad())?,
    ))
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
            "--resolution" if set => {
                let (w, h) = resolution(&value()?)?;
                f.change.width = Some(w);
                f.change.height = Some(h);
            }
            "--window" if set => {
                f.change.fullscreen = Some(match value()?.as_str() {
                    "fullscreen" => true,
                    "windowed" => false,
                    other => return Err(format!("`{other}` is not fullscreen or windowed")),
                });
            }
            "--vsync" if set => f.change.vsync = Some(on_off(&value()?)?),
            "--frame-rate" if set => {
                let v = value()?;
                f.change.frame_rate_cap = Some(if v == "unlimited" {
                    0
                } else {
                    v.parse()
                        .map_err(|_| format!("`{v}` is not a number or unlimited"))?
                });
            }
            other => return Err(format!("unexpected argument {other}")),
        }
    }
    if set && f.change == DisplaySettings::default() {
        return Err("set needs at least one setting to change".to_owned());
    }
    Ok(f)
}

fn settings_json(s: &DisplaySettings) -> Value {
    json!({
        "width": s.width,
        "height": s.height,
        "fullscreen": s.fullscreen,
        "vsync": s.vsync,
        "frame_rate_cap": s.frame_rate_cap,
    })
}

fn refused(
    code: &str,
    message: &str,
    instance: &std::path::Path,
    profile: Option<&str>,
) -> (Value, u8) {
    (
        json!({
            "contract": "raul-display",
            "version": 1,
            "instance": instance,
            "profile": profile,
            "settings": Value::Null,
            "changed": false,
            "error": { "code": code, "message": message },
        }),
        crate::REFUSED,
    )
}

/// Runs `verb` (`show` or `set`) on the Profile: the document and the exit code.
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
    let profile = match instance.resolve_profile(flags.profile.as_deref()) {
        Ok(p) => p,
        Err(e) => return refused("profile-missing", &e.to_string(), &root, None),
    };
    let run = nvmod_plan::run_dir(&instance, &profile);
    let mut changed = false;
    if verb == "set" {
        match display::write_run(&run, &flags.change) {
            Ok(c) => changed = c,
            Err(r) => {
                let code = match &r {
                    Refusal::Invalid(_) => "invalid-value",
                    Refusal::NoFile(_) => "no-file",
                    Refusal::Io(_) => "write-failed",
                };
                let (doc, exit) = refused(code, &r.to_string(), &root, Some(&profile));
                let exit = if matches!(r, Refusal::Io(_)) {
                    crate::FAILED
                } else {
                    exit
                };
                return (doc, exit);
            }
        }
    }
    match display::read_run(&run) {
        Ok(s) => (
            json!({
                "contract": "raul-display",
                "version": 1,
                "instance": root,
                "profile": profile,
                "settings": settings_json(&s),
                "changed": changed,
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
            "raul display {verb}: refused: {}",
            e["message"].as_str().unwrap_or_default()
        );
        return code;
    }
    crate::write_or_fail(out, err, &text(verb, &doc))
}

fn text(verb: &str, doc: &Value) -> String {
    let s = &doc["settings"];
    let word = |v: &Value, on: &str, off: &str| match v.as_bool() {
        Some(true) => on.to_owned(),
        Some(false) => off.to_owned(),
        None => "not set".to_owned(),
    };
    let size = match (s["width"].as_u64(), s["height"].as_u64()) {
        (Some(w), Some(h)) => format!("{w}x{h}"),
        _ => "not set".to_owned(),
    };
    let cap = match s["frame_rate_cap"].as_u64() {
        Some(0) => "unlimited".to_owned(),
        Some(n) => n.to_string(),
        None => "not set".to_owned(),
    };
    let head = if verb == "set" {
        if doc["changed"].as_bool() == Some(true) {
            "Display settings saved"
        } else {
            "Display settings already as asked"
        }
    } else {
        "Display settings"
    };
    format!(
        "{head} for {}\n  resolution: {size}\n  window: {}\n  v-sync: {}\n  frame rate: {cap}\n",
        doc["profile"].as_str().unwrap_or_default(),
        word(&s["fullscreen"], "fullscreen", "windowed"),
        word(&s["vsync"], "on", "off"),
    )
}

/// The document `raul display <verb> --json` prints and the exit code it ends with, for the window's direct job; `rest`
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
