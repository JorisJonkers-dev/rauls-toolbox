// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist install <list>` (ADR-0023, #681): install the archives of a Mod list that are in the downloads folder
//! into a Profile, in list order, then sort the plugins with loot-rs as the list says. The steps are
//! `raul_modlist::install` (pure); this file reads the Instance, calls nvmod's own jobs in process (so no program is
//! started) and keeps `.raul/modlist-state.json`.
//!
//! It is safe to run again: a Mod the Profile already has is left alone. A Mod with no archive, a FOMOD that needs
//! answers (#682) and Mods built elsewhere are reported and do not stop the run.
//!
//! A Mod whose installer asks questions installs with the list's recommended choices (ADR-0034, `--fomod recommended`,
//! the default) when they still match its installer; otherwise, and for every such Mod with `--fomod ask`, it waits
//! (`needs-answers`, with why). `--only <id> --answers <file>` installs one Mod of the list with the person's own
//! answers, and says whether they are the recommended ones.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use nvbase_fetch_curl::CurlFetcher;
use nvmod_api::downloads::{InstallRequest, downloads_dir};
use nvmod_api::install::{InstallOutput, LimitOverrides, Placement};
use nvmod_api::loadorder::{SortMode, SortRequest};
use nvmod_api::mods::{AdoptRequest, Change, ChangeRequest};
use nvmod_api::{CancelToken, NoProgress, Outcome};
use nvmod_install::mods;
use nvmod_instance::{NvmodInstance, find_ci};
use raul_core::context::Context;
use raul_core::pinned::{MasterlistPin, masterlist};
use raul_modlist::install::{InstallPlan, Place, Step, plan_install};
use raul_modlist::{ModEntry, ModList, PluginOrder, Source};

use crate::modlist_fomod::{AnswersFile, Mode, NO_CHOICES, Prepared, prepare};
use crate::modlist_install_stream::{End, Stream};
use serde_json::{Value, json};

const USAGE_LINE: &str = "modlist install takes `<list> [--instance <dir>] [--profile <name>] [--downloads <dir>] \
     [--dry-run] [--no-sort] [--masterlist <file>] [--fomod recommended|ask] [--only <mod id> [--answers <file>]] [--json [--progress]]`";
const STATE_FILE: &str = ".raul/modlist-state.json";

#[allow(clippy::struct_excessive_bools)] // the command's switches, each one word on the command line
struct Flags {
    list: Option<String>,
    instance: Option<PathBuf>,
    profile: Option<String>,
    downloads: Option<PathBuf>,
    masterlist: Option<PathBuf>,
    /// Install only this Mod of the list (its id).
    only: Option<String>,
    dry_run: bool,
    no_sort: bool,
    json: bool,
    /// With `--json`: a line when each Mod begins and ends, before the document.
    progress: bool,
    fomod: Mode,
    answers: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags {
        list: None,
        instance: None,
        profile: None,
        downloads: None,
        masterlist: None,
        only: None,
        dry_run: false,
        no_sort: false,
        json: false,
        progress: false,
        fomod: Mode::default(),
        answers: None,
    };
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "--json" => f.json = true,
            "--progress" => f.progress = true,
            "--dry-run" => f.dry_run = true,
            "--no-sort" => f.no_sort = true,
            "--only" => f.only = Some(value()?),
            "--instance" => f.instance = Some(PathBuf::from(value()?)),
            "--profile" => f.profile = Some(value()?),
            "--downloads" => f.downloads = Some(PathBuf::from(value()?)),
            "--masterlist" => f.masterlist = Some(PathBuf::from(value()?)),
            "--fomod" => f.fomod = Mode::parse(&value()?)?,
            "--answers" => f.answers = Some(PathBuf::from(value()?)),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other if f.list.is_none() => f.list = Some(other.to_owned()),
            other => return Err(format!("unexpected argument {other}")),
        }
    }
    if f.answers.is_some() && f.only.is_none() {
        return Err("--answers needs --only <mod id>: the answers are one Mod's".to_owned());
    }
    Ok(f)
}

/// `list` with the Profile's own FOMOD choices (the "Installer choices" view), which win over the list's.
fn with_overrides(mut list: ModList, root: &Path, profile: &str) -> Result<ModList, String> {
    let saved = raul_modlist::overrides::path(root, profile, &list.id);
    if let Ok(text) = std::fs::read_to_string(&saved) {
        let o = raul_modlist::overrides::Overrides::parse(&text)
            .map_err(|why| format!("{}: {why}", saved.display()))?;
        o.apply(&mut list);
    }
    Ok(list)
}

/// What happened to one step.
#[derive(Debug)]
enum Result_ {
    Installed,
    Planned,
    /// It waits for the person's choices; why.
    NeedsAnswers(String),
    /// The run was asked to stop before this step began; nothing of it was written.
    Cancelled,
    Failed(String),
}

/// Makes SIGINT and SIGTERM a stop request instead of the end of the process, as `raul setup`, `raul ttw` and
/// `raul lod` do: the run stops at its next safe point (between two Mods, between two downloads) and says so. The
/// window's Cancel asks the same way without a signal ([`nvbase_jobs::cancel::request`], which the window clears after
/// each command), so every stop is read through [`nvbase_jobs::cancel::requested`]. A handler that is already there
/// (another command set it) asks the same thing, so a refused second one changes nothing.
pub(crate) fn listen_for_stop() {
    let _ = ctrlc::set_handler(nvbase_jobs::cancel::request);
}

/// How the plugin sort after the Mods ended.
#[derive(Debug, PartialEq, Eq)]
enum SortEnd {
    Sorted,
    /// A stop came while it ran: the order is as it was before the sort.
    Stopped,
    Failed(String),
}

/// What the run says about the sort, whether the sort failed, and whether the run counts as stopped. A stop that
/// came after the last Mod began (so no step reads as cancelled) still stops the run: `stop_now` is asked once more
/// here, and the sort does not start. A sort a stop ended is a stopped run too, never "sorted".
fn after_steps(
    installed: usize,
    steps_cancelled: bool,
    stop_now: bool,
    wants_sort: bool,
    sort: impl FnOnce() -> SortEnd,
) -> (Option<String>, bool, bool) {
    let mut cancelled = steps_cancelled || stop_now;
    if installed == 0 || !wants_sort {
        return (None, false, cancelled);
    }
    if cancelled {
        return (Some(NOT_SORTED_STOPPED.to_owned()), false, true);
    }
    match sort() {
        SortEnd::Sorted => (Some("sorted with loot-rs".to_owned()), false, false),
        SortEnd::Stopped => {
            cancelled = true;
            (Some(NOT_SORTED_STOPPED.to_owned()), false, cancelled)
        }
        SortEnd::Failed(why) => (
            Some(format!("the sort failed, the Mods stay installed: {why}")),
            true,
            false,
        ),
    }
}

/// The sort's line when the run was stopped before or during it.
const NOT_SORTED_STOPPED: &str =
    "not sorted: the run was stopped, the Mods installed so far stay installed";

/// Runs `install` for each of `steps` in order. When `stop` says so before a step, that step and the rest are not
/// started and are reported as cancelled; the steps already done stay done. A dry run has nothing to stop.
fn run_steps<'a>(
    steps: &'a [Step],
    dry_run: bool,
    stop: &dyn Fn() -> bool,
    mut install: impl FnMut(&Step) -> Result_,
) -> Vec<(&'a Step, Result_)> {
    let mut stopped = false;
    steps
        .iter()
        .map(|step| {
            stopped = stopped || (!dry_run && stop());
            let r = if dry_run {
                Result_::Planned
            } else if stopped {
                Result_::Cancelled
            } else {
                install(step)
            };
            (step, r)
        })
        .collect()
}

fn place_text(place: &Place) -> String {
    match place {
        Place::Top => "on top".to_owned(),
        Place::After(n) => format!("under {n}"),
    }
}

fn placement(place: &Place) -> Placement {
    match place {
        Place::Top => Placement::Top,
        Place::After(n) => Placement::After(n.clone()),
    }
}

/// `raul modlist install ...`; `args` are the words after `install`.
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let Some(name) = flags.list.as_deref() else {
        return crate::usage(err, &format!("modlist install needs a list\n{USAGE_LINE}"));
    };
    let refuse = |err: &mut dyn Write, why: String| {
        let _ = writeln!(err, "raul modlist install: refused: {why}");
        crate::REFUSED
    };
    let list = match crate::modlist::load(name) {
        Ok(l) => l,
        Err(why) => return refuse(err, why),
    };
    let Some(root) = flags
        .instance
        .clone()
        .or_else(|| crate::lod::configured_instance(ctx))
    else {
        return refuse(err, crate::modlist_choices::NO_INSTANCE.into());
    };
    let (profile, present) =
        match present_mods(&root, flags.profile.as_deref(), &list, flags.dry_run) {
            Ok(x) => x,
            Err(why) => return refuse(err, why),
        };
    let list = match with_overrides(list, &root, &profile) {
        Ok(l) => l,
        Err(why) => return refuse(err, why),
    };
    let (dir, _) = downloads_dir(&root, flags.downloads.as_deref());
    if let Some(only) = flags.only.as_deref()
        && !list.mods.iter().any(|m| m.id == only)
    {
        return refuse(err, format!("`{only}` is not a Mod of the list"));
    }
    let mut plan = plan_install(&list, &present, &archives_in(&dir));
    if let Some(only) = flags.only.as_deref() {
        plan.steps.retain(|s| s.id == only);
    }

    listen_for_stop();
    let how = How {
        downloads: &dir,
        given: flags.answers.as_deref(),
        mode: flags.fomod,
    };
    let live = flags.json && flags.progress && !flags.dry_run;
    let (results, choices) = {
        let mut stream = Stream::new(live.then_some(&mut *out), plan.steps.len());
        install_all(
            &list,
            &plan.steps,
            &root,
            &profile,
            &flags,
            &how,
            &mut stream,
        )
    };
    log_waiting(&results, err);
    let steps_cancelled = results.iter().any(|(_, r)| matches!(r, Result_::Cancelled));
    let installed = results
        .iter()
        .filter(|(_, r)| matches!(r, Result_::Installed))
        .count();
    let failed = results
        .iter()
        .filter(|(_, r)| matches!(r, Result_::Failed(_)))
        .count();
    let (sort_note, sort_failed, cancelled) = after_steps(
        installed,
        steps_cancelled,
        !flags.dry_run && nvbase_jobs::cancel::requested(),
        !flags.no_sort && list.plugins == PluginOrder::Loot,
        || sort_plugins(&root, &profile, flags.masterlist.as_deref()),
    );
    let group_note = (installed > 0 && !cancelled)
        .then(|| group_installed(&root, &profile, &list, &results, err))
        .flatten();
    if installed > 0
        && let Err(why) = write_state(&root, &list, &profile, &results, &choices)
    {
        let _ = writeln!(
            err,
            "raul modlist install: could not write {STATE_FILE}: {why}"
        );
    }
    let notes = (sort_note.as_deref(), group_note.as_deref());
    let text = report(&flags, &list, &plan, &profile, &results, notes, &choices);
    let code = crate::write_or_fail(out, err, &text);
    if code != crate::OK {
        code
    } else if failed > 0 || sort_failed || cancelled {
        crate::FAILED
    } else {
        crate::OK
    }
}

/// What the run prints: the `--json` document, or the text for people.
fn report(
    flags: &Flags,
    list: &ModList,
    plan: &InstallPlan,
    profile: &str,
    results: &[(&Step, Result_)],
    (sort, groups): (Option<&str>, Option<&str>),
    choices: &[Chosen],
) -> String {
    if flags.json {
        let doc = document(plan, profile, results, flags.dry_run, sort, groups, choices);
        format!(
            "{}\n",
            serde_json::to_string_pretty(&doc).unwrap_or_default()
        )
    } else {
        text_of(list, plan, results, flags.dry_run, (sort, groups))
    }
}

/// The refusal of a collection that needs Tale of Two Wastelands when the Instance does not have it.
const NEEDS_TTW: &str = "This collection requires Tale of Two Wastelands. Install TTW first.";

/// Whether the collection has a Mod that is built from the person's own files, which only Tale of Two Wastelands is.
fn needs_ttw(list: &ModList) -> bool {
    list.mods
        .iter()
        .any(|m| m.enabled && matches!(m.source, Source::Tool { .. }))
}

/// The Profile the collection goes onto, and whether it exists. A named Profile is used, and made when it is new.
/// Without a name, the Profile the Instance resolves is used; when the Instance has no Profile yet, a new one named
/// `new_name` is made. Several Profiles and none named is still a refusal. A dry run makes nothing.
fn target_profile(
    root: &Path,
    named: Option<&str>,
    new_name: &str,
    dry_run: bool,
) -> Result<(String, bool), String> {
    let instance =
        NvmodInstance::open_read_only(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let there = instance.profile_names().map_err(|e| e.to_string())?;
    match instance.resolve_profile(named) {
        Ok(profile) => return Ok((profile, true)),
        Err(why) if named.is_none() && !there.is_empty() => {
            return Err(why.to_string());
        }
        Err(_) => {}
    }
    let wanted = named.unwrap_or(new_name).to_owned();
    if !dry_run {
        NvmodInstance::open(root)
            .and_then(|writable| writable.create_profile(&wanted).map(|()| writable))
            .map_err(|e| format!("could not make the profile `{wanted}`: {e}"))?;
    }
    Ok((wanted, !dry_run))
}

/// Enables Tale of Two Wastelands in `profile` when the Instance has it but the profile does not list it.
fn enable_ttw(root: &Path, profile: &str) -> Result<(), String> {
    let instance =
        NvmodInstance::open_read_only(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let listed = mods::list(&instance, profile)
        .iter()
        .any(|row| row.kind == "mod" && row.name.eq_ignore_ascii_case(raul_drivers::ttw::MOD_NAME));
    if listed {
        return Ok(());
    }
    let request = AdoptRequest {
        instance: root.to_path_buf(),
        profile: Some(profile.to_owned()),
        name: raul_drivers::ttw::MOD_NAME.to_owned(),
        enabled: true,
        to: None,
        dry_run: false,
    };
    nvmod_api::mods::adopt(&request, &mut NoProgress, &CancelToken::new())
        .map(|_| ())
        .map_err(|e| e.summary)
}

/// The Profile the collection installs into and the names of the Mods it lists whose folders exist. The Profile is
/// made when the collection needs it and the Instance has none (named after the collection, or the one given). A
/// collection that needs Tale of Two Wastelands is refused, before anything is made, when the Instance lacks it.
pub(crate) fn present_mods(
    root: &Path,
    named: Option<&str>,
    list: &ModList,
    dry_run: bool,
) -> Result<(String, Vec<String>), String> {
    let needs = needs_ttw(list);
    // A dry run previews the collection, TTW or not; only an install needs TTW in the Instance.
    if needs && !dry_run && find_ci(&root.join("mods"), raul_drivers::ttw::MOD_NAME).is_none() {
        return Err(NEEDS_TTW.to_owned());
    }
    let (profile, exists) = target_profile(root, named, &list.profile_name(), dry_run)?;
    if !exists {
        return Ok((profile, Vec::new()));
    }
    if needs && !dry_run {
        enable_ttw(root, &profile)?;
    }
    let instance =
        NvmodInstance::open_read_only(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let present = mods::list(&instance, &profile)
        .into_iter()
        .filter(|row| row.kind == "mod" && row.installed)
        .map(|row| row.name)
        .collect();
    Ok((profile, present))
}

/// Writes each Mod that waits for the person's choices to standard error (the log), with why.
fn log_waiting(results: &[(&Step, Result_)], err: &mut dyn Write) {
    for (step, r) in results {
        if let Result_::NeedsAnswers(why) = r {
            let _ = writeln!(
                err,
                "raul modlist install: {} waits for your choices: {why}",
                step.name
            );
        }
    }
}

/// The files of the downloads folder that can be archives (not the `.meta` files), by name.
pub(crate) fn archives_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !n.to_ascii_lowercase().ends_with(".meta"))
        .collect();
    names.sort();
    names
}

/// A Mod installed with the list's FOMOD choices, and which choices those were.
type Chosen = (String, &'static str);

/// Runs the steps (or plans them, on a dry run) and keeps, for each Mod installed with the list's FOMOD choices,
/// whether they were the recommended ones.
fn install_all<'a>(
    list: &ModList,
    steps: &'a [Step],
    root: &Path,
    profile: &str,
    flags: &Flags,
    how: &How<'_>,
    stream: &mut Stream<'_>,
) -> (Vec<(&'a Step, Result_)>, Vec<Chosen>) {
    let mut choices: Vec<Chosen> = Vec::new();
    let results = run_steps(
        steps,
        flags.dry_run,
        &nvbase_jobs::cancel::requested,
        |step| {
            let entry = list.mods.iter().find(|m| m.id == step.id);
            stream.begin(&step.name);
            let (result, choice) =
                install_step(root, profile, flags.downloads.as_deref(), step, entry, how);
            stream.end(
                &step.name,
                match result {
                    Result_::Installed => End::Installed,
                    Result_::Failed(_) => End::Failed,
                    _ => End::Skipped,
                },
            );
            if let Some(c) = choice {
                choices.push((step.id.clone(), c));
            }
            result
        },
    );
    (results, choices)
}

/// How a step treats the Mod's installer.
struct How<'a> {
    /// The downloads folder the archive is in.
    downloads: &'a Path,
    /// The person's own answers (`--only <id> --answers <file>`).
    given: Option<&'a Path>,
    mode: Mode,
}

/// Installs one step; with it, for a Mod the list has FOMOD choices for, whether it went in with the recommended
/// choices or with others (`recommended` or `custom`).
fn install_step(
    root: &Path,
    profile: &str,
    downloads: Option<&Path>,
    step: &Step,
    entry: Option<&ModEntry>,
    how: &How<'_>,
) -> (Result_, Option<&'static str>) {
    let recommended = entry.and_then(|e| e.fomod.as_ref());
    let (file, choice) = if let Some(given) = how.given {
        let custom = nvmod_install::read_answers(given)
            .map(|a| recommended.is_some_and(|c| c.is_custom(&a)));
        match custom {
            Ok(custom) => (
                None,
                recommended.map(|_| if custom { "custom" } else { "recommended" }),
            ),
            Err(why) => return (Result_::Failed(why), None),
        }
    } else {
        let prepared = match entry {
            Some(e) => prepare(
                root,
                profile,
                &how.downloads.join(&step.archive),
                e,
                how.mode,
            ),
            None => Prepared::Install(None),
        };
        match prepared {
            Prepared::Ask(why) => return (Result_::NeedsAnswers(why), None),
            Prepared::Install(None) => (None, None),
            Prepared::Install(Some(answers)) => match AnswersFile::write(&answers) {
                Ok(f) => (Some(f), Some("recommended")),
                Err(why) => {
                    return (
                        Result_::Failed(format!(
                            "the recommended choices could not be written: {why}"
                        )),
                        None,
                    );
                }
            },
        }
    };
    let answers = how
        .given
        .map(Path::to_path_buf)
        .or_else(|| file.as_ref().map(|f| f.0.clone()));
    let request = InstallRequest {
        instance: root.to_path_buf(),
        downloads: downloads.map(Path::to_path_buf),
        archive: step.archive.clone(),
        profile: Some(profile.to_owned()),
        name: Some(step.name.clone()),
        dry_run: false,
        answers,
        placement: placement(&step.place),
        max_extract_bytes: None,
        extract_limits: LimitOverrides::default(),
    };
    match nvmod_api::downloads::install(&request, &mut NoProgress, &CancelToken::new()) {
        Ok(Outcome::Done(done)) => match done.install {
            InstallOutput::Questions(_) => {
                let why = if recommended.is_some() {
                    "its installer asks more than the collection's choices answer"
                } else {
                    NO_CHOICES
                };
                return (Result_::NeedsAnswers(why.to_owned()), None);
            }
            InstallOutput::Installed(_) => {}
        },
        Ok(Outcome::Cancelled) => return (Result_::Failed("cancelled".to_owned()), None),
        Err(e) => return (Result_::Failed(e.summary), None),
    }
    if !step.enabled {
        let change = ChangeRequest {
            instance: root.to_path_buf(),
            profile: Some(profile.to_owned()),
            change: Change::Disable {
                mods: vec![step.name.clone()],
            },
            dry_run: false,
        };
        if let Err(e) = nvmod_api::mods::change(&change, &mut NoProgress, &CancelToken::new()) {
            return (
                Result_::Failed(format!(
                    "installed, but switching it off failed: {}",
                    e.summary
                )),
                None,
            );
        }
    }
    (Result_::Installed, choice)
}

/// Puts the Mods the run installed, and the list's Mods in no group, into the list's groups; says why it could not.
fn group_installed(
    root: &Path,
    profile: &str,
    list: &ModList,
    results: &[(&Step, Result_)],
    err: &mut dyn Write,
) -> Option<String> {
    let fresh: Vec<String> = results
        .iter()
        .filter(|(_, r)| matches!(r, Result_::Installed))
        .map(|(s, _)| s.name.clone())
        .collect();
    match crate::modlist_groups::place(root, profile, list, &fresh) {
        Ok(grouped) => grouped.note(),
        Err(why) => {
            let _ = writeln!(err, "raul modlist install: could not group the mods: {why}");
            None
        }
    }
}

fn sort_plugins(root: &Path, profile: &str, given: Option<&Path>) -> SortEnd {
    let file = match given {
        Some(f) => f.to_path_buf(),
        None => match masterlist(root, &MasterlistPin::default(), &CurlFetcher::default()) {
            Ok(f) => f,
            Err(e) => return SortEnd::Failed(format!("{e:?}")),
        },
    };
    let request = SortRequest {
        instance: root.to_path_buf(),
        profile: Some(profile.to_owned()),
        masterlist: file,
        apply: true,
        mode: SortMode::default(),
    };
    // The sort obeys its own token only, so a stop asked for while it runs is handed to that token.
    let token = CancelToken::new();
    let over = AtomicBool::new(false);
    let ended = std::thread::scope(|scope| {
        scope.spawn(|| {
            while !over.load(Ordering::SeqCst) {
                if nvbase_jobs::cancel::requested() {
                    token.cancel();
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        });
        let ended = nvmod_api::loadorder::sort(&request, &mut NoProgress, &token);
        over.store(true, Ordering::SeqCst);
        ended
    });
    match ended {
        Ok(Outcome::Done(_)) => SortEnd::Sorted,
        Ok(Outcome::Cancelled) => SortEnd::Stopped,
        Err(e) => SortEnd::Failed(e.summary),
    }
}

/// Adds what this run installed to `.raul/modlist-state.json`, which keeps for each list and Profile the Mods the
/// list put there. It is a record for the person and for later runs; the Profile itself says what is installed.
fn write_state(
    root: &Path,
    list: &ModList,
    profile: &str,
    results: &[(&Step, Result_)],
    choices: &[(String, &'static str)],
) -> Result<(), String> {
    let path = root.join(STATE_FILE);
    let mut doc: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}));
    let mut known: BTreeMap<String, Value> = doc
        .get("lists")
        .and_then(Value::as_object)
        .map_or_else(BTreeMap::new, |o| {
            o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
        });
    let key = format!("{}@{profile}", list.id);
    let entry = known
        .entry(key)
        .or_insert_with(|| json!({ "list": list.id, "profile": profile, "installed": {} }));
    if let Some(map) = entry.get_mut("installed").and_then(Value::as_object_mut) {
        for (step, r) in results {
            if matches!(r, Result_::Installed) {
                let choice = choices
                    .iter()
                    .find(|(id, _)| *id == step.id)
                    .map(|(_, c)| *c);
                map.insert(
                    step.id.clone(),
                    json!({ "name": step.name, "archive": step.archive, "enabled": step.enabled, "choices": choice }),
                );
            }
        }
    }
    doc = json!({ "schema": "raul-modlist-state/1", "lists": known });
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(
        &tmp,
        format!(
            "{}\n",
            serde_json::to_string_pretty(&doc).unwrap_or_default()
        ),
    )
    .map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

fn status(r: &Result_) -> (&'static str, Option<&str>) {
    match r {
        Result_::Installed => ("installed", None),
        Result_::Planned => ("would-install", None),
        Result_::NeedsAnswers(why) => ("needs-answers", Some(why.as_str())),
        Result_::Cancelled => ("cancelled", None),
        Result_::Failed(why) => ("failed", Some(why.as_str())),
    }
}

fn document(
    plan: &InstallPlan,
    profile: &str,
    results: &[(&Step, Result_)],
    dry_run: bool,
    sort: Option<&str>,
    groups: Option<&str>,
    choices: &[(String, &'static str)],
) -> Value {
    let steps: Vec<Value> = results
        .iter()
        .map(|(s, r)| {
            let (state, why) = status(r);
            let choice = choices.iter().find(|(id, _)| *id == s.id).map(|(_, c)| *c);
            json!({ "position": s.position, "id": s.id, "name": s.name, "archive": s.archive,
                "place": s.place, "enabled": s.enabled, "result": state, "why": why, "choices": choice })
        })
        .collect();
    json!({ "list": plan.list, "profile": profile, "dry_run": dry_run, "present": plan.present,
        "steps": steps, "missing": plan.missing, "elsewhere": plan.elsewhere, "sort": sort,
        "groups": groups })
}

fn text_of(
    list: &ModList,
    plan: &InstallPlan,
    results: &[(&Step, Result_)],
    dry_run: bool,
    (sort, groups): (Option<&str>, Option<&str>),
) -> String {
    let mut s = format!(
        "{}: {} present, {} to install, {} without an archive{}\n",
        list.name,
        plan.present,
        plan.steps.len(),
        plan.missing.len(),
        if dry_run {
            " (dry run, nothing written)"
        } else {
            ""
        }
    );
    for (step, r) in results {
        let (state, why) = status(r);
        let off = if step.enabled { "" } else { ", switched off" };
        let _ = write!(
            s,
            "{:>4}. {state}: {} <- {} ({}{off})",
            step.position,
            step.name,
            step.archive,
            place_text(&step.place)
        );
        if let Some(why) = why {
            let _ = write!(s, ": {why}");
        }
        s.push('\n');
    }
    if !plan.missing.is_empty() {
        s.push_str("\nNo archive for these (put them in the downloads folder and run again):\n");
        for m in &plan.missing {
            let file = m.archive.as_deref().unwrap_or("no file name recorded");
            let _ = writeln!(s, "{:>4}. {} ({file})", m.position, m.name);
        }
    }
    if !plan.elsewhere.is_empty() {
        let names: Vec<&str> = plan.elsewhere.iter().map(|e| e.name.as_str()).collect();
        let _ = writeln!(
            s,
            "\nBuilt by other steps, not installed here: {}",
            names.join(", ")
        );
    }
    if results
        .iter()
        .any(|(_, r)| matches!(r, Result_::NeedsAnswers(_)))
    {
        s.push_str("\nSome Mods wait for their installer choices: choose them in the Toolbox, or install one with `raul modlist install <list> --only <id> --answers <file>`.\n");
    }
    if let Some(note) = sort {
        let _ = writeln!(s, "\nPlugins: {note}");
    } else if dry_run && list.plugins == PluginOrder::Loot && !plan.steps.is_empty() {
        s.push_str("\nPlugins: would be sorted with loot-rs\n");
    }
    if let Some(note) = groups {
        let _ = writeln!(s, "Groups: {note}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn step(position: usize, name: &str) -> Step {
        Step {
            position,
            id: name.to_lowercase(),
            name: name.to_owned(),
            archive: format!("{name}.7z"),
            place: Place::Top,
            enabled: true,
            by: raul_modlist::matcher::By::Name,
        }
    }

    #[test]
    fn a_stop_between_two_mods_keeps_the_first_and_leaves_the_second() {
        let steps = [step(1, "Alpha"), step(2, "Beta")];
        let asked = Cell::new(false);
        let mut installed = Vec::new();
        let results = run_steps(&steps, false, &|| asked.get(), |s| {
            installed.push(s.name.clone());
            asked.set(true); // Cancel is pressed while the first Mod is being installed
            Result_::Installed
        });
        assert_eq!(installed, ["Alpha"], "the second Mod is not started");
        assert!(matches!(results[0].1, Result_::Installed));
        assert!(matches!(results[1].1, Result_::Cancelled));
        let doc = document(
            &plan_of(&steps),
            "Default",
            &results,
            false,
            None,
            None,
            &[],
        );
        assert_eq!(doc["steps"][0]["result"], "installed");
        assert_eq!(doc["steps"][1]["result"], "cancelled");
    }

    #[test]
    fn a_stop_during_the_last_mod_skips_the_sort_and_fails_the_run() {
        // The last Mod's step began before the stop, so no step reads as cancelled; the stop is still there.
        let (note, sort_failed, cancelled) =
            after_steps(1, false, true, true, || panic!("the sort must not start"));
        assert!(cancelled, "the run counts as stopped");
        assert!(!sort_failed);
        assert_eq!(note.as_deref(), Some(NOT_SORTED_STOPPED));
    }

    #[test]
    fn a_stop_during_the_sort_is_a_stopped_run_not_a_sorted_one() {
        let (note, sort_failed, cancelled) =
            after_steps(1, false, false, true, || SortEnd::Stopped);
        assert!(cancelled);
        assert!(!sort_failed);
        assert_eq!(note.as_deref(), Some(NOT_SORTED_STOPPED));
    }

    #[test]
    fn without_a_stop_the_sort_runs_and_says_so() {
        let (note, sort_failed, cancelled) = after_steps(2, false, false, true, || SortEnd::Sorted);
        assert_eq!(
            (note.as_deref(), sort_failed, cancelled),
            (Some("sorted with loot-rs"), false, false)
        );
        let (_, failed, _) = after_steps(2, false, false, true, || SortEnd::Failed("x".into()));
        assert!(failed);
    }

    #[test]
    fn a_dry_run_has_nothing_to_stop() {
        let steps = [step(1, "Alpha")];
        let results = run_steps(&steps, true, &|| true, |_| Result_::Installed);
        assert!(matches!(results[0].1, Result_::Planned));
    }

    fn plan_of(steps: &[Step]) -> InstallPlan {
        InstallPlan {
            list: "tiny".into(),
            present: 0,
            skipped: 0,
            steps: steps.to_vec(),
            missing: Vec::new(),
            elsewhere: Vec::new(),
        }
    }
}
