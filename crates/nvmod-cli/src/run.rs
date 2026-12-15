// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-cli
//! `nvmod run <title|path> --instance <dir> [--profile <name>] [--proton <program>] [--via-proton] [--viewer <path>] [--dry-run] [--wait]
//! [--restage] [--no-stage] [--no-profile] [--json] [-- <args>...]`: start the game or a tool through the staged view
//! (nv-linux #148).
//!
//! Order: plan (read only; `--dry-run` stops here), refuse while Mod Organizer 2 runs, take the Instance lock,
//! build or rebuild the Staging tree when it is missing or older than its inputs, start the program. A detached
//! run (the default) hands the lock to the program, so the tree stays safe until it ends.

use crate::{OK, REFUSED, ROLLED_BACK, USAGE, args::Args};
use nvmod_deploy::{Options, StageError};
use nvmod_instance::NvmodInstance;
use nvmod_plan::{InstanceLock, Launcher, LockError, ProcessLauncher};
use std::io::Write;
use std::path::{Path, PathBuf};

const USAGE_LINE: &str = "usage: nvmod run <title|path|game|nv-rs> --instance <dir> [--profile <name>] [--proton <program>] [--via-proton] [--viewer <path>] [--dry-run] [--wait] [--restage] [--no-stage] [--no-profile] [--json] [-- <args>...]";

/// What the Mod Organizer 2 check lets `nvmod run` do.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Go,
    Refuse(String),
}

/// The check "Mod Organizer 2 is running", as a decision. A run writes (it stages the Instance), so "cannot tell"
/// (the system gives no process list nvmod can read) refuses like "running" does, with its own words; only a list
/// that was read and does not hold Mod Organizer 2 lets the run go.
fn mo2_verdict(check: &nvbase_process::ProcessCheck) -> Verdict {
    use nvbase_process::ProcessCheck;
    match check {
        ProcessCheck::Running(name) => Verdict::Refuse(format!(
            "Mod Organizer 2 is running (process `{name}`); close it first, two managers must not share an Instance"
        )),
        ProcessCheck::NotRunning => Verdict::Go,
        ProcessCheck::Unknown => Verdict::Refuse(
            "cannot tell whether Mod Organizer 2 is running: this system gives no process list nvmod can read; \
             two managers must not share an Instance, so nothing is staged (a dry run is allowed)"
                .to_owned(),
        ),
    }
}

/// The flags and the options `nvmod run` takes: the parser reads them from here and a test holds `--help` to them.
const FLAGS: &[&str] = &[
    "dry-run",
    "wait",
    "restage",
    "no-stage",
    "no-profile",
    "json",
    "via-proton",
];
const OPTIONS: &[&str] = &["instance", "profile", "proton", "viewer"];

pub(crate) fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    run_with(args, out, err, &ProcessLauncher)
}

fn steam_client() -> Option<PathBuf> {
    std::env::var_os("STEAM_COMPAT_CLIENT_INSTALL_PATH")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(|h| PathBuf::from(h).join(".steam/steam"))
                .filter(|p| p.is_dir())
        })
}

fn print_plan(plan: &nvmod_plan::RunPlan, json: bool, out: &mut dyn Write) {
    if json {
        let _ = writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&plan.to_json()).unwrap_or_default()
        );
    } else {
        let _ = out.write_all(plan.to_text().as_bytes());
    }
}

/// [`run`] with the launcher chosen by the caller.
pub(crate) fn run_with(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
    launcher: &dyn Launcher,
) -> u8 {
    let (own, extra) = match args.iter().position(|a| a == "--") {
        Some(i) => (&args[..i], &args[i + 1..]),
        None => (args, &args[args.len()..]),
    };
    let a = match Args::parse(own, FLAGS, OPTIONS) {
        Ok(a) if a.positional.len() == 1 && a.option("instance").is_some() => a,
        Ok(_) => {
            let _ = writeln!(err, "{USAGE_LINE}");
            return USAGE;
        }
        Err(why) => {
            let _ = writeln!(err, "nvmod run: {why}\n{USAGE_LINE}");
            return USAGE;
        }
    };
    let refuse = |why: &str, err: &mut dyn Write| {
        let _ = writeln!(err, "nvmod run: refused: {why}");
        REFUSED
    };
    let root = Path::new(a.option("instance").unwrap_or_default());
    let instance = match NvmodInstance::open_read_only(root) {
        Ok(i) => i,
        Err(e) => return refuse(&crate::install_mod::describe_open_error(root, &e), err),
    };
    let profile = match instance.resolve_profile(a.option("profile")) {
        Ok(p) => p,
        Err(e) => return refuse(&e.to_string(), err),
    };
    let request = nvmod_api::run::PlanRequest {
        instance: root.to_path_buf(),
        profile: Some(profile.clone()),
        target: a.positional[0].clone(),
        args: extra.to_vec(),
        proton: a.option("proton").map(str::to_owned),
        steam_client: steam_client(),
        via_proton: a.flag("via-proton"),
        viewer: a
            .option("viewer")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("NV_VIEWER").map(PathBuf::from)),
        restage: a.flag("restage"),
        no_stage: a.flag("no-stage"),
    };
    let mut plan = match nvmod_api::run::plan(
        &request,
        &mut nvmod_api::NoProgress,
        &crate::process_token(),
    ) {
        Ok(nvmod_api::Outcome::Done(plan)) => plan,
        Ok(nvmod_api::Outcome::Cancelled) => return REFUSED,
        Err(e) => return crate::job_failure("run", &e, err),
    };
    let dry = a.flag("dry-run");
    if dry {
        if !a.flag("no-profile") {
            plan.notes.push(profile_note(&instance, &profile, &plan));
        }
        print_plan(&plan, a.flag("json"), out);
        return OK;
    }

    execute(&a, &instance, &profile, plan, launcher, out, err)
}

/// Where the profile's files are placed: the user data of the run folder for a native nv-rs run, else the Wine
/// prefix of the Instance (the `compatdata` folder the launch plan gives Proton), which is `Err` where there is
/// none yet, and always on Windows, whose real folders have no backend here.
fn prefix_target(
    instance: &NvmodInstance,
    plan: &nvmod_plan::RunPlan,
) -> Result<nvmod_profile::Target, String> {
    if let Some(n) = &plan.native {
        return Ok(nvmod_profile::Target::new(
            n.userdata.clone(),
            nvmod_plan::my_games(&n.userdata),
            nvmod_plan::app_data(&n.userdata),
        ));
    }
    if cfg!(windows) {
        return Err(
            "applying a profile to the Windows folders is not done by `nvmod run` yet".to_owned(),
        );
    }
    nvmod_profile::Target::from_prefix(&instance.root.join("compatdata"))
}

/// What a dry run says about applying the profile to the prefix (nothing is written).
fn profile_note(instance: &NvmodInstance, profile: &str, plan: &nvmod_plan::RunPlan) -> String {
    match prefix_target(instance, plan) {
        Err(why) => format!("profile: not applied to a prefix ({why})"),
        Ok(target) => match nvmod_profile::apply(instance, profile, &target, true) {
            Ok(r) => format!(
                "profile: `{profile}` is placed in the prefix before the start ({} change(s) planned)",
                r.actions.len()
            ),
            Err(nvmod_profile::Error::Refused(why) | nvmod_profile::Error::Failed(why)) => {
                format!("profile: cannot be applied: {why}")
            }
        },
    }
}

/// Under the lock: stage when the tree is stale, then place the profile in the prefix. `Err` is the exit code
/// after the message was written; `Ok` carries the prefix target when the profile was placed.
fn prepare(
    a: &Args,
    instance: &NvmodInstance,
    profile: &str,
    plan: &mut nvmod_plan::RunPlan,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<Option<nvmod_profile::Target>, u8> {
    let refuse = |why: &str, err: &mut dyn Write| {
        let _ = writeln!(err, "nvmod run: refused: {why}");
        REFUSED
    };
    // Plan again under the lock: whoever held it may have changed the tree.
    plan.staging =
        nvmod_plan::plan_staging(instance, profile, a.flag("restage"), a.flag("no-stage"));
    if plan.staging.builds() {
        match nvmod_deploy::stage(instance, profile, Options::default()) {
            Ok(report) => {
                if !a.flag("json") {
                    let _ = writeln!(
                        out,
                        "nvmod run: staged profile `{profile}`: {} files in {}",
                        report.manifest.files, report.tree
                    );
                }
            }
            Err(StageError::Refused(why)) => return Err(refuse(&why, err)),
            Err(StageError::Failed(why)) => {
                let _ = writeln!(err, "nvmod run: staging failed: {why}");
                return Err(ROLLED_BACK);
            }
        }
    }
    if let Some(native) = &mut plan.native {
        match nvmod_plan::prepare_run_dir(instance, profile) {
            Ok(made) => {
                native.run_dir = made.run_dir;
                native.userdata = made.userdata;
            }
            Err(why) => {
                let _ = writeln!(err, "nvmod run: preparing the run folder failed: {why}");
                return Err(ROLLED_BACK);
            }
        }
    }
    let target = if a.flag("no-profile") {
        None
    } else {
        match prefix_target(instance, plan) {
            Ok(t) => Some(t),
            Err(why) => {
                plan.notes
                    .push(format!("profile: not applied to a prefix ({why})"));
                None
            }
        }
    };
    if let Some(target) = &target {
        match nvmod_profile::apply(instance, profile, target, false) {
            Ok(r) => plan.notes.push(format!(
                "profile: `{profile}` {} in the prefix ({} change(s))",
                r.status,
                r.actions.len()
            )),
            Err(nvmod_profile::Error::Refused(why)) => return Err(refuse(&why, err)),
            Err(nvmod_profile::Error::Failed(why)) => {
                let _ = writeln!(
                    err,
                    "nvmod run: applying the profile failed: {why}; rolled back"
                );
                return Err(ROLLED_BACK);
            }
        }
    }
    Ok(target)
}

/// The writing half of a run: checks, the lock, staging and the start.
fn execute(
    a: &Args,
    instance: &NvmodInstance,
    profile: &str,
    mut plan: nvmod_plan::RunPlan,
    launcher: &dyn Launcher,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let root = instance.root.as_path();
    let refuse = |why: &str, err: &mut dyn Write| {
        let _ = writeln!(err, "nvmod run: refused: {why}");
        REFUSED
    };
    match mo2_verdict(&nvmod_plan::mo2_check(&*nvmod_plan::host_processes())) {
        Verdict::Refuse(why) => return refuse(&why, err),
        Verdict::Go => {}
    }
    let mut lock = match InstanceLock::acquire(root, &format!("run {}", plan.entry)) {
        Ok(l) => l,
        Err(LockError::Held(h)) => {
            return refuse(&format!("the Instance is in use by {h}"), err);
        }
        Err(LockError::Io(why)) => {
            return refuse(&format!("cannot take the Instance lock: {why}"), err);
        }
    };
    if let Some(old) = &lock.took_over {
        let _ = writeln!(
            err,
            "nvmod run: info: took over the lock of {old}, which is no longer running"
        );
    }
    let target = match prepare(a, instance, profile, &mut plan, out, err) {
        Ok(t) => t,
        Err(code) => return code,
    };
    print_plan(&plan, a.flag("json"), out);
    let wait = a.flag("wait");
    if let Some(native) = &plan.native {
        if let Some(dir) = native.log.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let env = &plan.command.env;
        let note = format!(
            "NV_D3D9={}  RUST_LOG={}",
            env.get("NV_D3D9").map_or("(inherited)", String::as_str),
            env.get("RUST_LOG").map_or("(inherited)", String::as_str)
        );
        let _ = std::fs::write(&native.log, nvmod_plan::log_header(native, profile, &note));
        if !a.flag("json") {
            let _ = writeln!(
                out,
                "nvmod run: the run's output goes to {}",
                native.log.display()
            );
        }
    }
    let running = match launcher.start(&plan.command, wait) {
        Ok(r) => r,
        Err(why) => {
            let _ = writeln!(err, "nvmod run: {why}");
            return ROLLED_BACK;
        }
    };
    let pid = running.pid();
    if wait {
        let waited = running.wait();
        if let Some(target) = &target
            && let Err(nvmod_profile::Error::Refused(why) | nvmod_profile::Error::Failed(why)) =
                nvmod_profile::finish(instance, target, false)
        {
            let _ = writeln!(
                err,
                "nvmod run: warning: collecting what the program changed failed: {why}"
            );
        }
        return match waited {
            Ok(code) => u8::try_from(code.clamp(0, 255)).unwrap_or(1),
            Err(why) => {
                let _ = writeln!(err, "nvmod run: {why}");
                ROLLED_BACK
            }
        };
    }
    if let Err(why) = lock.hand_over(pid, &format!("run {} (program)", plan.entry)) {
        let _ = writeln!(err, "nvmod run: warning: {why}");
    }
    if !a.flag("json") {
        let _ = writeln!(
            out,
            "nvmod run: started `{}` (pid {pid}); the Instance stays locked until it ends; run `nvmod profile finish` afterwards to collect what it changed",
            plan.entry
        );
    }
    OK
}

#[cfg(test)]
mod tests {
    use super::{FLAGS, OPTIONS, USAGE_LINE, Verdict, mo2_verdict};
    use nvbase_process::ProcessCheck;

    #[test]
    fn a_running_mo2_refuses_and_names_the_process() {
        let v = mo2_verdict(&ProcessCheck::Running("modorganizer.exe".to_owned()));
        match v {
            Verdict::Refuse(why) => assert!(why.contains("`modorganizer.exe`"), "{why}"),
            other @ Verdict::Go => panic!("{other:?}"),
        }
    }

    #[test]
    fn no_mo2_lets_the_run_go_and_an_unreadable_list_refuses_it() {
        assert_eq!(mo2_verdict(&ProcessCheck::NotRunning), Verdict::Go);
        match mo2_verdict(&ProcessCheck::Unknown) {
            Verdict::Refuse(why) => {
                assert!(why.contains("cannot tell"), "{why}");
                assert!(why.contains("no process list"), "{why}");
            }
            other @ Verdict::Go => panic!("{other:?}"),
        }
    }

    /// The lines of `--help` that belong to `nvmod run`: from its first line to the next command.
    fn help_of_run() -> String {
        let help = crate::HELP;
        let start = help.find("\n  nvmod run ").expect("the help lists run") + 1;
        let rest = &help[start..];
        let end = rest[1..]
            .match_indices("\n  nvmod ")
            .map(|(i, _)| i + 1)
            .next()
            .unwrap_or(rest.len());
        rest[..end].to_owned()
    }

    #[test]
    fn every_option_run_accepts_is_in_its_help_and_in_its_usage_line() {
        let help = help_of_run();
        for name in FLAGS.iter().chain(OPTIONS) {
            let word = format!("--{name}");
            assert!(
                help.contains(&word),
                "{word} is missing from the help of run"
            );
            assert!(
                USAGE_LINE.contains(&word),
                "{word} is missing from the usage line"
            );
        }
    }

    #[test]
    fn the_help_of_run_names_no_option_run_does_not_accept() {
        let help = help_of_run();
        for word in help.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
            if let Some(name) = word.strip_prefix("--").filter(|n| !n.is_empty()) {
                assert!(
                    FLAGS.contains(&name) || OPTIONS.contains(&name),
                    "the help of run names --{name}, which run does not take"
                );
            }
        }
    }
}
