// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist export --instance <dir> [--profile <name>] [--id <slug>] [--name <text>] [--target vanilla|ttw] -o <file>`
//! (ADR-0023): write a Profile as a Mod list. The Instance is only read; with no `-o` the list goes to standard output.
//! Each Mod installed from a FOMOD carries the choices it was installed with (ADR-0034); `--notes <list>` keeps the
//! message, the `why`s and the locks of the collection the Profile was installed from.

use std::io::Write;
use std::path::PathBuf;

use raul_core::context::Context;
use raul_modlist::{ExportOptions, Target, export_modlist};

struct Flags {
    instance: Option<PathBuf>,
    output: Option<PathBuf>,
    options: ExportOptions,
    /// `--json`: with `-o`, the answer is one JSON line that names the file it wrote.
    json: bool,
    /// `--notes <list>`: the collection whose FOMOD notes the export keeps.
    notes: Option<String>,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags {
        instance: None,
        output: None,
        options: ExportOptions::default(),
        json: false,
        notes: None,
    };
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "--instance" => f.instance = Some(PathBuf::from(value()?)),
            "--profile" => f.options.profile = Some(value()?),
            "--id" => f.options.id = Some(value()?),
            "--name" => f.options.name = Some(value()?),
            "-o" | "--output" => f.output = Some(PathBuf::from(value()?)),
            "--notes" => f.notes = Some(value()?),
            // The job layer passes --json to every command of its kind; the export has no JSON document of its own.
            "--json" => f.json = true,
            "--target" => {
                f.options.target = match value()?.as_str() {
                    "vanilla" => Target::Vanilla,
                    "ttw" => Target::Ttw,
                    other => return Err(format!("--target is vanilla or ttw, not {other}")),
                };
            }
            other => return Err(format!("unexpected argument {other}")),
        }
    }
    Ok(f)
}

/// `raul modlist export ...`; `args` are what follows `export`.
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("modlist export: {why}")),
    };
    let refuse = |err: &mut dyn Write, why: String| {
        let _ = writeln!(err, "raul modlist export: refused: {why}");
        crate::REFUSED
    };
    let Some(root) = flags
        .instance
        .clone()
        .or_else(|| crate::lod::configured_instance(ctx))
    else {
        return refuse(
            err,
            "no Instance: pass --instance <dir> or run `raul config set storage.root <dir>`".into(),
        );
    };
    let notes = match flags.notes.as_deref().map(crate::modlist::load).transpose() {
        Ok(n) => n,
        Err(why) => return refuse(err, why),
    };
    let text = match export_modlist(&root, &flags.options)
        .map_err(|e| e.to_string())
        .and_then(|mut l| {
            crate::modlist_fomod::add_choices(&mut l, &root, notes.as_ref());
            l.to_toml()
        }) {
        Ok(t) => t,
        Err(why) => return refuse(err, why),
    };
    match &flags.output {
        Some(path) => match std::fs::write(path, &text) {
            Ok(()) if flags.json => {
                let doc = serde_json::json!({ "written": path.display().to_string() });
                crate::write_or_fail(out, err, &format!("{doc}\n"))
            }
            Ok(()) => {
                let _ = writeln!(out, "wrote {}", path.display());
                0
            }
            Err(e) => refuse(err, format!("could not write {}: {e}", path.display())),
        },
        None => crate::write_or_fail(out, err, &text),
    }
}
