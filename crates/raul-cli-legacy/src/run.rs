// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-cli
//! `raul-legacy run <game|nv-rs> --instance <dir>`: starts nv-rs with a Profile of an Instance.
//!
//! The order: plan, which only reads (`--dry-run` stops here), refuse while Mod Organizer 2 runs, take the lock of the
//! Instance, build the Staging tree when it is missing or older than what it is made of, place the Profile in the user
//! data of the run folder, start the program. A run in the background, which is the default, hands the lock to the
//! program, so the tree stays safe until it ends.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use nvdiag_log::{Config, Redactor, Session};
use nvmod_api::run::{PlanRequest, PrepareRequest, Staging};
use nvmod_api::{CancelToken, ErrorKind, JobError, NoProgress, Outcome};
use nvmod_instance::NvmodInstance;
use nvmod_plan::{InstanceLock, Launcher, LockError, Native, RunPlan};
use nvmod_profile::{Error as ProfileError, Target};
use tracing::level_filters::LevelFilter;

use crate::{FAILED, OK, REFUSED, USAGE};

const USAGE_LINE: &str = "usage: raul-legacy run <game|nv-rs> --instance <dir> [--profile <name>] [--viewer <program>] [--dry-run] [--wait] [--restage] [--no-stage] [--no-profile] [--json] [--log-level <level>] [-- <args>...]";
const FLAGS: &[&str] = &[
    "dry-run",
    "wait",
    "restage",
    "no-stage",
    "no-profile",
    "json",
];
const OPTIONS: &[&str] = &["instance", "profile", "viewer", "log-level"];

/// The words after `run`.
#[derive(Debug, Default, PartialEq, Eq)]
struct Words {
    engine: String,
    instance: PathBuf,
    flags: Vec<String>,
    options: BTreeMap<String, String>,
    level: Option<LevelFilter>,
    /// What follows `--`: the arguments of the program.
    extra: Vec<String>,
}

impl Words {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut parsed = Self::default();
        let mut engines = Vec::new();
        let mut words = args.iter();
        while let Some(word) = words.next() {
            if word == "--" {
                parsed.extra = words.by_ref().cloned().collect();
                break;
            }
            match word.strip_prefix("--") {
                None => engines.push(word.clone()),
                Some(name) if FLAGS.contains(&name) => parsed.flags.push(name.to_owned()),
                Some(name) if OPTIONS.contains(&name) => {
                    let value = words
                        .next()
                        .ok_or_else(|| format!("--{name} needs a value"))?;
                    parsed.options.insert(name.to_owned(), value.clone());
                }
                Some("via-proton" | "proton") => {
                    return Err("the game's own engine is started with `raul play`".to_owned());
                }
                Some(name) => return Err(format!("unknown option --{name}")),
            }
        }
        parsed.engine = match <[String; 1]>::try_from(engines) {
            Ok([engine]) if matches!(engine.as_str(), "game" | "nv-rs") => engine,
            Ok([other]) => {
                return Err(format!(
                    "this program starts nv-rs only: `raul run {other}` starts a program of the Instance"
                ));
            }
            Err(_) => return Err("say what to start: game or nv-rs".to_owned()),
        };
        parsed.instance = parsed
            .options
            .get("instance")
            .map(PathBuf::from)
            .ok_or("--instance is missing")?;
        if let Some(level) = parsed.options.get("log-level") {
            parsed.level = Some(level.parse().map_err(|_| {
                format!("--log-level: `{level}` is not off, error, warn, info, debug or trace")
            })?);
        }
        Ok(parsed)
    }

    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|flag| flag == name)
    }

    fn staging(&self) -> Staging {
        match (self.flag("no-stage"), self.flag("restage")) {
            (true, _) => Staging::Leave,
            (false, true) => Staging::Again,
            (false, false) => Staging::WhenOld,
        }
    }
}

/// `raul-legacy run`: `args` are the words after `run`, `viewer` is the program of nv-rs when `--viewer` names none, and
/// `launcher` starts it. The command leaves a run log, in `state` or else in the person's own folder.
pub(crate) fn run(
    args: &[String],
    viewer: Option<PathBuf>,
    launcher: &dyn Launcher,
    state: Option<&Path>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let words = match Words::parse(args) {
        Ok(words) => words,
        Err(why) => {
            let _ = writeln!(err, "raul-legacy run: {why}\n{USAGE_LINE}");
            return USAGE;
        }
    };
    let level = words.level.or_else(|| {
        std::env::var("NVMOD_LOG")
            .ok()
            .and_then(|level| level.parse().ok())
    });
    let session = Session::start(Config {
        op: "run".to_owned(),
        version: raul_core::build_info::VERSION.to_owned(),
        state_dir: state.map(Path::to_owned),
        redactor: Redactor::new()
            .with_home()
            .with_folder(&words.instance, "$INSTANCE"),
        stderr_level: level.unwrap_or(LevelFilter::WARN),
        write_file: true,
    });
    let code = start(&words, viewer, launcher, out, err).unwrap_or_else(|(code, why)| {
        let _ = writeln!(err, "raul-legacy run: {why}");
        code
    });
    session.finish(code);
    code
}

/// An exit code and the words that go with it.
type Stop = (u8, String);

fn refused(why: &str) -> Stop {
    (REFUSED, format!("refused: {why}"))
}

fn of_the_job(e: &JobError) -> Stop {
    if e.kind == ErrorKind::Refused {
        refused(&e.summary)
    } else {
        (FAILED, e.summary.clone())
    }
}

fn start(
    words: &Words,
    viewer: Option<PathBuf>,
    launcher: &dyn Launcher,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<u8, Stop> {
    let instance = NvmodInstance::open_read_only(&words.instance).map_err(|e| {
        refused(&format!(
            "{} is not an Instance ({e})",
            words.instance.display()
        ))
    })?;
    let profile = instance
        .resolve_profile(words.options.get("profile").map(String::as_str))
        .map_err(|e| refused(&e.to_string()))?;
    let request = PlanRequest {
        instance: words.instance.clone(),
        profile: Some(profile.clone()),
        target: "nv-rs".to_owned(),
        args: words.extra.clone(),
        proton: None,
        steam_client: None,
        via_proton: false,
        viewer: words
            .options
            .get("viewer")
            .map(PathBuf::from)
            .or(viewer)
            .or_else(|| std::env::var_os("NV_VIEWER").map(PathBuf::from)),
        restage: words.flag("restage"),
        no_stage: words.flag("no-stage"),
    };
    if words.engine == "game" && instance.config.target != nvmod_api::target::Target::NvRs {
        return Err(refused(
            "this Instance is played with the engine of the game: `raul play` starts it, and `raul engine use nv-rs` chooses nv-rs",
        ));
    }
    let mut plan = match nvmod_api::run::plan(&request, &mut NoProgress, &CancelToken::new()) {
        Ok(Outcome::Done(plan)) => plan,
        Ok(Outcome::Cancelled) => return Ok(REFUSED),
        Err(e) => return Err(of_the_job(&e)),
    };
    if words.flag("dry-run") {
        if !words.flag("no-profile")
            && let Some(native) = &plan.native
        {
            let target = user_data(native);
            plan.notes.push(
                match nvmod_profile::apply(&instance, &profile, &target, true) {
                    Ok(report) => format!(
                        "profile: `{profile}` is placed before the start ({} change(s) planned)",
                        report.actions.len()
                    ),
                    Err(ProfileError::Refused(why) | ProfileError::Failed(why)) => {
                        format!("profile: cannot be placed: {why}")
                    }
                },
            );
        }
        print_plan(&plan, words.flag("json"), out);
        return Ok(OK);
    }
    execute(words, &instance, &profile, plan, launcher, out, err)
}

/// Where nv-rs reads the lists, the INIs and the saves of the Profile.
fn user_data(native: &Native) -> Target {
    Target::new(
        native.userdata.clone(),
        nvmod_plan::my_games(&native.userdata),
        nvmod_plan::app_data(&native.userdata),
    )
}

fn print_plan(plan: &RunPlan, json: bool, out: &mut dyn Write) {
    let text = if json {
        serde_json::to_string_pretty(&plan.to_json()).unwrap_or_default() + "\n"
    } else {
        plan.to_text()
    };
    let _ = out.write_all(text.as_bytes());
}

/// The half of a run that writes: the checks, the lock, the Staging tree, the Profile and the start.
fn execute(
    words: &Words,
    instance: &NvmodInstance,
    profile: &str,
    mut plan: RunPlan,
    launcher: &dyn Launcher,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<u8, Stop> {
    let quiet = words.flag("json");
    let processes = nvmod_plan::host_processes();
    nvmod_api::run::may_start(&nvmod_plan::mo2_check(&*processes)).map_err(|why| refused(&why))?;
    let mut lock =
        InstanceLock::acquire(&instance.root, &format!("run {}", plan.entry)).map_err(|e| {
            refused(&match e {
                LockError::Held(holder) => format!("the Instance is in use by {holder}"),
                LockError::Io(why) => format!("the lock of the Instance cannot be taken: {why}"),
            })
        })?;
    if let Some(old) = &lock.took_over {
        let _ = writeln!(
            err,
            "raul-legacy run: took over the lock of {old}, which no longer runs"
        );
    }
    crate::addons::before_game(&instance.root, profile, err);
    // Who held the lock may have changed the tree since the plan, and so may the add-ons.
    plan.staging = nvmod_plan::plan_staging(
        instance,
        profile,
        words.flag("restage"),
        words.flag("no-stage"),
    );
    let prepare = PrepareRequest {
        instance: instance.root.clone(),
        profile: Some(profile.to_owned()),
        staging: words.staging(),
        place: false,
        back_up_saves: false,
    };
    let prepared = match nvmod_api::run::prepare(
        &prepare,
        &*processes,
        &mut NoProgress,
        &CancelToken::new(),
    ) {
        Ok(Outcome::Done(prepared)) => prepared,
        Ok(Outcome::Cancelled) => return Ok(REFUSED),
        Err(e) => return Err(of_the_job(&e)),
    };
    if let Some(files) = prepared.staged
        && !quiet
    {
        let _ = writeln!(
            out,
            "raul-legacy run: staged the Profile `{profile}`: {files} files"
        );
    }
    if let Err(why) = raul_core::capabilities::write_provided(&instance.root) {
        let _ = writeln!(
            err,
            "raul-legacy run: warning: what the engine can do was not written for the Doctor: {why}"
        );
    }
    let target = place(words, instance, profile, &mut plan)?;
    print_plan(&plan, quiet, out);
    if let Some(native) = &plan.native {
        if let Some(folder) = native.log.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let header = log_header(native, profile, &plan.command.env);
        let _ = std::fs::write(&native.log, header);
        if !quiet {
            let _ = writeln!(
                out,
                "raul-legacy run: the output of the game goes to {}",
                native.log.display()
            );
        }
    }
    let running = launcher
        .start(&plan.command, words.flag("wait"))
        .map_err(|why| (FAILED, why))?;
    let pid = running.pid();
    if words.flag("wait") {
        let ended = running.wait();
        if let Some(target) = &target
            && let Err(ProfileError::Refused(why) | ProfileError::Failed(why)) =
                nvmod_profile::finish(instance, target, false)
        {
            let _ = writeln!(
                err,
                "raul-legacy run: warning: what the game changed was not collected: {why}"
            );
        }
        return ended
            .map(|code| u8::try_from(code.clamp(0, 255)).unwrap_or(1))
            .map_err(|why| (FAILED, why));
    }
    if let Err(why) = lock.hand_over(pid, &format!("run {} (program)", plan.entry)) {
        let _ = writeln!(err, "raul-legacy run: warning: {why}");
    }
    if !quiet {
        let _ = writeln!(
            out,
            "raul-legacy run: started `{}` (pid {pid}). The Instance stays locked until it ends; `raul profile finish` collects what it changed",
            plan.entry
        );
    }
    Ok(OK)
}

/// Makes the run folder and places the Profile in its user data. Returns that user data when the Profile is in it.
fn place(
    words: &Words,
    instance: &NvmodInstance,
    profile: &str,
    plan: &mut RunPlan,
) -> Result<Option<Target>, Stop> {
    let Some(native) = &mut plan.native else {
        plan.notes.push(
            "the Profile is not placed: on Windows nv-rs still reads the plugin list, the INIs and the saves of your \
             own folders"
                .to_owned(),
        );
        return Ok(None);
    };
    let made = nvmod_plan::prepare_run_dir(instance, profile)
        .map_err(|why| (FAILED, format!("the run folder was not made: {why}")))?;
    native.run_dir = made.run_dir;
    native.userdata = made.userdata;
    if words.flag("no-profile") {
        return Ok(None);
    }
    let target = user_data(native);
    match nvmod_profile::apply(instance, profile, &target, false) {
        Ok(report) => plan.notes.push(format!(
            "profile: `{profile}` {} ({} change(s))",
            report.status,
            report.actions.len()
        )),
        Err(ProfileError::Refused(why)) => return Err(refused(&why)),
        Err(ProfileError::Failed(why)) => {
            return Err((
                FAILED,
                format!("placing the Profile failed, and what it did is undone: {why}"),
            ));
        }
    }
    Ok(Some(target))
}

/// The first lines of the log of a run.
fn log_header(native: &Native, profile: &str, env: &BTreeMap<String, String>) -> String {
    let said = |name: &str| env.get(name).map_or("(inherited)", String::as_str);
    let note = format!("NV_D3D9={}  RUST_LOG={}", said("NV_D3D9"), said("RUST_LOG"));
    nvmod_plan::log_header(native, profile, &note)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn the_words_of_a_run_are_read_and_what_follows_two_dashes_is_the_programs() {
        let read = Words::parse(&words(
            "nv-rs --instance /i --wait --log-level debug -- --wait x",
        ))
        .unwrap();
        assert_eq!(read.engine, "nv-rs");
        assert_eq!(read.instance, PathBuf::from("/i"));
        assert!(read.flag("wait") && !read.flag("json"));
        assert_eq!(read.level, Some(LevelFilter::DEBUG));
        assert_eq!(read.extra, words("--wait x"));
        assert_eq!(read.staging(), Staging::WhenOld);
    }

    #[test]
    fn what_this_program_does_not_start_names_the_command_of_raul_that_does() {
        for (line, said) in [
            ("LOOT --instance /i", "`raul run LOOT`"),
            ("game --instance /i --via-proton", "`raul play`"),
            ("--instance /i", "say what to start"),
            ("game", "--instance is missing"),
            ("game --instance", "--instance needs a value"),
            ("game --instance /i --log-level loud", "`loud` is not"),
            ("game --instance /i --nope", "unknown option --nope"),
        ] {
            let why = Words::parse(&words(line)).unwrap_err();
            assert!(why.contains(said), "{line}: {why}");
        }
    }

    #[test]
    fn every_option_is_in_the_usage_line_and_in_the_help() {
        for name in FLAGS.iter().chain(OPTIONS) {
            let word = format!("--{name}");
            assert!(USAGE_LINE.contains(&word), "{word}");
            assert!(crate::HELP.contains(&word), "{word}");
        }
    }
}
