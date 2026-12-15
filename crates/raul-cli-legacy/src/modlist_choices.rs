// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist choices`: the FOMOD choices of a list's Mods for one Profile (ADR-0034), the backend of the
//! "Installer choices" view.
//!
//! - With no `--mod`: each Mod whose installer asks, with its state: `baked` (the list's choices), `custom` (the
//!   person's own: saved for the Profile, or installed with other answers) or `asks` (no choices, and the archive in the
//!   downloads folder is a FOMOD). `--check` adds what is wrong with each Mod's choices against its archive.
//! - `--mod <id>`: the installer's steps, groups and options on the path the choices take ([`fomod::explore`]).
//! - `--mod <id> --set <answers.json>`: saves the person's answers as the Profile's choices for the Mod
//!   ([`overrides`]); `--clear` drops them; `--reinstall` installs the Mod again from its archive with its choices.
//!
//! The JSON document is the command's contract with the window.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use nvmod_api::downloads::downloads_dir;
use nvmod_api::install::{InstallOutput, InstallRequest, LimitOverrides, OnConflict, Placement};
use nvmod_api::{CancelToken, NoProgress, Outcome};
use nvmod_install::{Limits, Session};
use nvmod_instance::{NvmodInstance, find_ci};
use raul_core::context::Context;
use raul_modlist::fomod::{self, Answers, Choices, Mismatch, Walk};
use raul_modlist::install::plan_install;
use raul_modlist::overrides::{self, Overrides};
use raul_modlist::{ModEntry, ModList};
use serde_json::{Value, json};

use crate::modlist_fomod::{AnswersFile, SessionInstaller, saved_answers};

/// Why a command that needs an Instance has none.
pub(crate) const NO_INSTANCE: &str =
    "no Instance: pass --instance <dir> or run `raul config set storage.root <dir>`";

const USAGE_LINE: &str = "usage: raul modlist choices <list> [--instance <dir>] [--profile <name>] [--downloads <dir>] [--check] \
     [--mod <id> [--set <answers.json> | --clear | --reinstall]] [--json]";

#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // one per switch of the command line
struct Flags {
    list: Option<String>,
    instance: Option<PathBuf>,
    profile: Option<String>,
    downloads: Option<PathBuf>,
    id: Option<String>,
    check: bool,
    set: Option<PathBuf>,
    clear: bool,
    reinstall: bool,
    json: bool,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "--instance" => f.instance = Some(PathBuf::from(value()?)),
            "--profile" => f.profile = Some(value()?),
            "--downloads" => f.downloads = Some(PathBuf::from(value()?)),
            "--mod" => f.id = Some(value()?),
            "--set" => f.set = Some(PathBuf::from(value()?)),
            "--check" => f.check = true,
            "--clear" => f.clear = true,
            "--reinstall" => f.reinstall = true,
            "--json" => f.json = true,
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other if f.list.is_none() => f.list = Some(other.to_owned()),
            other => return Err(format!("one list only, not also `{other}`")),
        }
    }
    let acts = usize::from(f.set.is_some()) + usize::from(f.clear) + usize::from(f.reinstall);
    if acts > 1 {
        return Err("give one of --set, --clear and --reinstall".to_owned());
    }
    if acts == 1 && f.id.is_none() {
        return Err("--set, --clear and --reinstall need --mod <id>".to_owned());
    }
    Ok(f)
}

/// Where a Mod's choices stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Baked,
    Custom,
    Asks,
}

impl State {
    fn word(self) -> &'static str {
        match self {
            State::Baked => "baked",
            State::Custom => "custom",
            State::Asks => "asks",
        }
    }
}

/// What the command works on: the list with the Profile's choices applied, and where things are.
struct Scope {
    root: PathBuf,
    profile: String,
    downloads: PathBuf,
    /// The list as the collection has it.
    list: ModList,
    /// The Profile's own choices.
    overrides: Overrides,
    overrides_path: PathBuf,
}

impl Scope {
    fn open(ctx: &Context, flags: &Flags, name: &str) -> Result<Scope, String> {
        let list = crate::modlist::load(name)?;
        let root = flags
            .instance
            .clone()
            .or_else(|| crate::lod::configured_instance(ctx))
            .ok_or(
                "no Instance: pass --instance <dir> or run `raul config set storage.root <dir>`",
            )?;
        let instance =
            NvmodInstance::open_read_only(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        let profile = instance
            .resolve_profile(flags.profile.as_deref())
            .map_err(|e| e.to_string())?;
        let (downloads, _) = downloads_dir(&root, flags.downloads.as_deref());
        let overrides_path = overrides::path(&root, &profile, &list.id);
        let overrides = match std::fs::read_to_string(&overrides_path) {
            Ok(text) => {
                Overrides::parse(&text).map_err(|e| format!("{}: {e}", overrides_path.display()))?
            }
            Err(_) => Overrides::default(),
        };
        Ok(Scope {
            root,
            profile,
            downloads,
            list,
            overrides,
            overrides_path,
        })
    }

    /// The choices Mod `m` installs with: the Profile's, else the list's.
    fn choices(&self, m: &ModEntry) -> Option<Choices> {
        self.overrides
            .mods
            .get(&m.id)
            .cloned()
            .or_else(|| m.fomod.clone())
    }

    /// The archive of each Mod found in the downloads folder, by Mod id.
    fn archives(&self) -> std::collections::BTreeMap<String, PathBuf> {
        let names = crate::modlist_install::archives_in(&self.downloads);
        plan_install(&self.list, &[], &names)
            .steps
            .into_iter()
            .map(|s| (s.id, self.downloads.join(s.archive)))
            .collect()
    }

    fn session(&self, archive: &Path) -> Result<Session, String> {
        let instance = NvmodInstance::open_read_only(&self.root).map_err(|e| e.to_string())?;
        Session::open(
            &instance,
            &self.profile,
            archive,
            Limits::with_overrides(&LimitOverrides::default()),
        )
    }

    fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.overrides_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = self.overrides_path.with_extension("toml.tmp");
        std::fs::write(&tmp, self.overrides.to_toml()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.overrides_path).map_err(|e| e.to_string())
    }
}

/// One problem `--check` finds.
fn problem(kind: &str, group: Option<&str>, detail: &str) -> Value {
    json!({ "kind": kind, "group": group, "detail": detail })
}

/// What is wrong with `choices` against the installer of `archive`.
fn check_choices(scope: &Scope, archive: &Path, choices: &Choices) -> Vec<Value> {
    let session = match scope.session(archive) {
        Ok(s) => s,
        Err(why) => return vec![problem("unreadable", None, &why)],
    };
    match fomod::walk(choices, &mut SessionInstaller(&session)) {
        Ok(Walk::Answers(_)) => Vec::new(),
        Ok(Walk::Ask(mismatches)) => mismatches
            .iter()
            .map(|m| match m {
                Mismatch::Stale { group, .. } => {
                    problem("missing-option", Some(group), &m.to_string())
                }
                Mismatch::New { group } => problem("uncovered-step", Some(group), &m.to_string()),
                Mismatch::Refused(_) => problem("refused", None, &m.to_string()),
            })
            .collect(),
        Err(why) => vec![problem("unreadable", None, &why)],
    }
}

/// The plugin file names the Profile can load: those in its Mod folders and in the game's `Data`.
fn loadable_plugins(root: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut add = |dir: &Path, depth: u8| {
        let mut found = Vec::new();
        crate::modlist::plugin_files(dir, depth, &mut found);
        for p in found {
            if let Some(n) = p.file_name() {
                names.insert(n.to_string_lossy().to_lowercase());
            }
        }
    };
    for e in std::fs::read_dir(root.join("mods"))
        .into_iter()
        .flatten()
        .flatten()
    {
        add(&e.path(), 3);
    }
    if let Ok(instance) = NvmodInstance::open_read_only(root)
        && let Some(data) = find_ci(&instance.config.base, "Data")
    {
        add(&data, 0);
    }
    names
}

/// The masters the installed plugins of Mod `name` need and the Profile cannot load.
fn missing_masters(root: &Path, name: &str, loadable: &BTreeSet<String>) -> Vec<Value> {
    let Some(dir) = find_ci(&root.join("mods"), name).filter(|p| p.is_dir()) else {
        return Vec::new();
    };
    let mut plugins = Vec::new();
    crate::modlist::plugin_files(&dir, 3, &mut plugins);
    let mut out = Vec::new();
    for p in plugins {
        let file = p
            .file_name()
            .map_or_else(String::new, |f| f.to_string_lossy().into_owned());
        for master in nvmod_sort::masters_of(&p).unwrap_or_default() {
            if !loadable.contains(&master.to_lowercase()) {
                out.push(problem(
                    "missing-master",
                    None,
                    &format!("{file} needs {master}, which the Profile does not have"),
                ));
            }
        }
    }
    out
}

/// The rows of the view: each Mod whose installer asks.
fn rows(scope: &Scope, check: bool) -> Vec<Value> {
    let archives = scope.archives();
    let loadable = check.then(|| loadable_plugins(&scope.root));
    let mut rows = Vec::new();
    for m in &scope.list.mods {
        let archive = archives.get(&m.id);
        let installed = saved_answers(&scope.root, &m.name);
        let (state, source) = if scope.overrides.mods.contains_key(&m.id) {
            (State::Custom, "profile")
        } else if let Some(c) = &m.fomod {
            match &installed {
                Some(a) if c.is_custom(a) => (State::Custom, "installed"),
                _ => (State::Baked, "collection"),
            }
        } else if installed.as_ref().is_some_and(|a| !a.is_empty()) {
            (State::Custom, "installed")
        } else if archive
            .and_then(|a| scope.session(a).ok())
            .is_some_and(|s| s.is_fomod())
        {
            (State::Asks, "none")
        } else {
            continue;
        };
        let choices = scope.choices(m);
        let mut problems = Vec::new();
        if check {
            match (&choices, archive) {
                (Some(c), Some(a)) => problems.extend(check_choices(scope, a, c)),
                (None, Some(_)) => {
                    problems.push(problem("uncovered-step", None, &fomod_no_choices()));
                }
                (_, None) => {}
            }
            if let Some(loadable) = &loadable {
                problems.extend(missing_masters(&scope.root, &m.name, loadable));
            }
        }
        rows.push(json!({
            "id": m.id,
            "name": m.name,
            "state": state.word(),
            "source": source,
            "message": choices.as_ref().and_then(|c| c.message.clone()),
            "archive": archive.and_then(|a| a.file_name()).map(|f| f.to_string_lossy().into_owned()),
            "installed": installed.is_some(),
            "problems": problems,
        }));
    }
    rows
}

fn fomod_no_choices() -> String {
    crate::modlist_fomod::NO_CHOICES.to_owned()
}

/// The installer of Mod `m` on the path its choices take.
fn steps_of(scope: &Scope, m: &ModEntry) -> Result<Value, String> {
    let archive = scope
        .archives()
        .remove(&m.id)
        .ok_or_else(|| format!("the archive of {} is not in the downloads folder", m.name))?;
    let session = scope.session(&archive)?;
    if !session.is_fomod() {
        return Err(format!("{} has no installer to choose in", m.name));
    }
    let choices = scope.choices(m).unwrap_or_default();
    let steps = fomod::explore(&choices, &mut SessionInstaller(&session))?;
    Ok(json!({
        "id": m.id,
        "name": m.name,
        "module": session.module_name(),
        "archive": archive.file_name().map(|f| f.to_string_lossy().into_owned()),
        "custom": scope.overrides.mods.contains_key(&m.id),
        "message": choices.message,
        "steps": steps,
    }))
}

/// Installs Mod `m` again from its archive with its choices, in place (same folder, place and state).
fn reinstall(scope: &Scope, m: &ModEntry) -> Result<Value, String> {
    let archive = scope
        .archives()
        .remove(&m.id)
        .ok_or_else(|| format!("the archive of {} is not in the downloads folder", m.name))?;
    let answers: Option<Answers> = match scope.choices(m) {
        Some(c) => {
            let session = scope.session(&archive)?;
            match fomod::walk(&c, &mut SessionInstaller(&session))? {
                Walk::Answers(a) => Some(a),
                Walk::Ask(why) => {
                    return Err(format!(
                        "its choices do not answer its installer: {}",
                        why.iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join("; ")
                    ));
                }
            }
        }
        None => None,
    };
    let file = answers.as_ref().map(AnswersFile::write).transpose()?;
    let request = InstallRequest {
        instance: scope.root.clone(),
        profile: Some(scope.profile.clone()),
        archive: archive.clone(),
        name: Some(m.name.clone()),
        dry_run: false,
        answers: file.as_ref().map(|f| f.0.clone()),
        fomod_answers: None,
        on_conflict: OnConflict::Replace,
        placement: Placement::Top,
        max_extract_bytes: None,
        extract_limits: LimitOverrides::default(),
    };
    match nvmod_api::install::install(&request, &mut NoProgress, &CancelToken::new()) {
        Ok(Outcome::Done(InstallOutput::Installed(r))) => {
            Ok(json!({ "id": m.id, "name": r.r#mod, "files": r.files.len(), "reinstalled": true }))
        }
        Ok(Outcome::Done(InstallOutput::Questions(_))) => {
            Err("its installer asks questions its choices do not answer".to_owned())
        }
        Ok(Outcome::Cancelled) => Err("cancelled".to_owned()),
        Err(e) => Err(e.summary),
    }
}

/// `raul modlist choices ...`; `args` are the words after `choices`.
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let Some(name) = flags.list.clone() else {
        return crate::usage(err, &format!("modlist choices needs a list\n{USAGE_LINE}"));
    };
    let refuse = |err: &mut dyn Write, why: String| {
        let _ = writeln!(err, "raul modlist choices: refused: {why}");
        crate::REFUSED
    };
    let mut scope = match Scope::open(ctx, &flags, &name) {
        Ok(s) => s,
        Err(why) => return refuse(err, why),
    };
    let doc = match flags.id.clone() {
        None => Ok(
            json!({ "list": scope.list.id, "profile": scope.profile, "checked": flags.check,
            "mods": rows(&scope, flags.check) }),
        ),
        Some(id) => {
            let Some(m) = scope.list.mods.iter().find(|m| m.id == id).cloned() else {
                return refuse(err, format!("`{id}` is not a Mod of the list"));
            };
            if let Some(file) = &flags.set {
                nvmod_install::read_answers(file).and_then(|answers| {
                    scope.overrides.set(&m.id, &answers, m.fomod.as_ref());
                    scope.save()?;
                    steps_of(&scope, &m).or_else(|_| Ok(json!({ "id": m.id, "custom": true })))
                })
            } else if flags.clear {
                let had = scope.overrides.clear(&m.id);
                scope
                    .save()
                    .map(|()| json!({ "id": m.id, "custom": false, "cleared": had }))
            } else if flags.reinstall {
                reinstall(&scope, &m)
            } else {
                steps_of(&scope, &m)
            }
        }
    };
    match doc {
        Ok(doc) => {
            let text = if flags.json {
                format!(
                    "{}\n",
                    serde_json::to_string_pretty(&doc).unwrap_or_default()
                )
            } else {
                text_of(&doc)
            };
            crate::write_or_fail(out, err, &text)
        }
        Err(why) => refuse(err, why),
    }
}

/// The document in lines, for a terminal.
fn text_of(doc: &Value) -> String {
    use std::fmt::Write as _;
    let mut s = String::new();
    if let Some(mods) = doc["mods"].as_array() {
        for m in mods {
            let _ = writeln!(
                s,
                "{}: {} ({})",
                m["name"].as_str().unwrap_or_default(),
                m["state"].as_str().unwrap_or_default(),
                m["source"].as_str().unwrap_or_default()
            );
            for p in m["problems"].as_array().into_iter().flatten() {
                let _ = writeln!(s, "  {}", p["detail"].as_str().unwrap_or_default());
            }
        }
    } else if let Some(steps) = doc["steps"].as_array() {
        for step in steps {
            let _ = writeln!(s, "{}", step["step"].as_str().unwrap_or_default());
            for g in step["groups"].as_array().into_iter().flatten() {
                let chosen: Vec<&str> = g["options"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|o| o["chosen"].as_bool() == Some(true))
                    .filter_map(|o| o["name"].as_str())
                    .collect();
                let _ = writeln!(
                    s,
                    "  {}: {} ({})",
                    g["name"].as_str().unwrap_or_default(),
                    chosen.join(", "),
                    g["source"].as_str().unwrap_or_default()
                );
            }
        }
    } else {
        let _ = writeln!(s, "{doc}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn one_action_at_a_time_and_each_names_its_mod() {
        assert!(parse(&words(&["l", "--set", "a.json"])).is_err());
        assert!(parse(&words(&["l", "--mod", "x", "--clear", "--reinstall"])).is_err());
        let f = parse(&words(&["l", "--mod", "x", "--set", "a.json", "--json"])).unwrap();
        assert_eq!(f.id.as_deref(), Some("x"));
        assert!(f.json && f.set.is_some());
        assert!(parse(&words(&["l", "--check"])).unwrap().check);
    }
}
