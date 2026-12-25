// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! How `raul-legacy run` starts and stops nv-rs. The plan and what goes before the start are in `run`.
//!
//! In a build that links the engine the game is a child of this binary in the play mode, not a separate program:
//! [`PlayLauncher`] starts it with `--play-mode <DATA> [arguments]`. Such a build calls [`enable`]; every other build
//! starts the program that `--viewer` names.

use nvmod_plan::{LaunchSpec, Launcher, Running};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// The reserved first argument of the play mode.
pub const PLAY_MODE_ARG: &str = "--play-mode";

/// The environment variable that names the stop file (the engine's `fork_play::STOP_FILE_ENV`).
pub const STOP_FILE_ENV: &str = "NV_STOP_FILE";

/// The name of the stop file inside the run folder.
pub const STOP_FILE_NAME: &str = "play.stop";

static ENABLED: AtomicBool = AtomicBool::new(false);

/// Makes `raul-legacy run` start the game in the play mode of this binary. A build that links the engine calls it.
pub fn enable() {
    ENABLED.store(true, Ordering::SeqCst);
}

/// Whether [`enable`] was called.
#[must_use]
pub fn enabled() -> bool {
    ENABLED.load(Ordering::SeqCst)
}

/// The stop file of a run whose folder is `run_dir`.
#[must_use]
pub fn stop_file(run_dir: &Path) -> PathBuf {
    run_dir.join(STOP_FILE_NAME)
}

/// Asks the running game to stop between two frames: the engine's watcher sees the file and ends the game with
/// status 143 after its exit hooks and the pipeline-cache flush.
///
/// # Errors
/// The file could not be created.
pub fn request_stop(run_dir: &Path) -> std::io::Result<()> {
    std::fs::write(stop_file(run_dir), b"stop")
}

/// Starts a program through the runner of Raul (`raul-runner`).
#[derive(Debug, Default, Clone, Copy)]
pub struct RaulLauncher;

/// A program that was started. When it is dropped without a wait (the game, which outlives the run) its exit is still
/// collected, so whoever runs this in process sees the game end.
struct Child(Option<raul_runner::Started>);

impl Running for Child {
    fn pid(&self) -> u32 {
        self.0.as_ref().map_or(0, raul_runner::Started::pid)
    }

    fn wait(mut self: Box<Self>) -> Result<i32, String> {
        self.0.take().map_or(Ok(1), raul_runner::Started::wait)
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        if let Some(started) = self.0.take() {
            started.reap_in_background();
        }
    }
}

impl Launcher for RaulLauncher {
    fn start(&self, spec: &LaunchSpec, attached: bool) -> Result<Box<dyn Running>, String> {
        raul_runner::start_program(
            &spec.program,
            &spec.args,
            &spec.env,
            &spec.working_dir,
            attached,
            spec.log.as_deref(),
        )
        .map(|started| Box::new(Child(Some(started))) as Box<dyn Running>)
    }
}

/// Starts this binary in the play mode when it is the program of the plan; any other program is started as planned.
pub struct PlayLauncher<'a> {
    exe: String,
    inner: &'a dyn Launcher,
}

impl<'a> PlayLauncher<'a> {
    /// A launcher for the binary at `exe`, starting through `inner`.
    #[must_use]
    pub fn new(exe: &Path, inner: &'a dyn Launcher) -> Self {
        Self {
            exe: exe.to_string_lossy().into_owned(),
            inner,
        }
    }
}

impl Launcher for PlayLauncher<'_> {
    fn start(&self, spec: &LaunchSpec, attached: bool) -> Result<Box<dyn Running>, String> {
        if spec.program != self.exe {
            return self.inner.start(spec, attached);
        }
        // Tale of Two Wastelands needs its values in the Profile's Fallout.ini; a failure is said, not fatal.
        match raul_core::game_ini::sync_run_folder(&spec.working_dir) {
            Ok(raul_core::game_ini::Outcome::Changed(said)) => {
                eprintln!(
                    "raul-legacy run: game settings for this Profile: {}",
                    said.join(", ")
                );
            }
            Ok(_) => {}
            Err(why) => eprintln!("raul-legacy run: the game settings could not be checked: {why}"),
        }
        let mut play = spec.clone();
        play.args.insert(0, PLAY_MODE_ARG.to_owned());
        // A file left from an earlier run would stop this one at once.
        let stop = stop_file(&spec.working_dir);
        match std::fs::remove_file(&stop) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("the old stop request could not be cleared: {e}")),
        }
        play.env.insert(
            STOP_FILE_ENV.to_owned(),
            stop.to_string_lossy().into_owned(),
        );
        self.inner.start(&play, attached)
    }
}

/// What a plain person is told about how the game ended, by the exit code it left (the engine's documented
/// classes, `fork_play::ExitClass`). A code is only a hint: the game's own code can equal one of these, so the log has
/// the last word; `asked_stop` says the stop file was asked for.
#[must_use]
pub fn exit_words(code: i32, asked_stop: bool) -> Option<&'static str> {
    match code {
        0 => None,
        1 => Some("the game could not start; check the game folder"),
        2 => Some("the game did not understand how it was started"),
        3 => Some(
            "the game stopped because it ran into something it cannot do yet; the log says what",
        ),
        69 => Some("this computer refused to start the game; check the graphics driver"),
        143 if asked_stop => Some("the game was stopped as asked"),
        143 => Some("the game was stopped"),
        _ => Some("the game ended unexpectedly; the log says why"),
    }
}

/// `raul-legacy run --stop --instance <dir> [--profile <name>] [--json]`: asks a running game to stop between two frames.
/// Without a profile every run folder of the Instance is asked, since only one game runs at a time.
pub fn stop(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let Some(instance) = value_of(args, "--instance") else {
        let _ = writeln!(
            err,
            "usage: raul-legacy run --stop --instance <dir> [--profile <name>] [--json]"
        );
        return crate::USAGE;
    };
    let runs = Path::new(instance).join("run");
    let folders: Vec<PathBuf> = match value_of(args, "--profile") {
        Some(profile) => vec![runs.join(profile)],
        None => std::fs::read_dir(&runs).map_or_else(
            |_| Vec::new(),
            |d| {
                d.filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| p.is_dir())
                    .collect()
            },
        ),
    };
    let mut asked = Vec::new();
    for folder in folders.iter().filter(|f| f.is_dir()) {
        if let Err(e) = request_stop(folder) {
            let _ = writeln!(err, "raul-legacy run: the stop could not be asked for: {e}");
            return crate::FAILED;
        }
        asked.push(folder.to_string_lossy().into_owned());
    }
    if args.iter().any(|a| a == "--json") {
        let _ = writeln!(out, "{}", serde_json::json!({ "stop_asked": asked }));
    } else if asked.is_empty() {
        let _ = writeln!(out, "no game was started from this Instance");
    } else {
        let _ = writeln!(out, "asked the game to stop");
    }
    crate::OK
}

/// `raul-legacy run`: `args` are the words after `run`. In a build that links the engine ([`enable`]) the game is this
/// binary in the play mode. `log` says whether the command leaves a run log.
pub(crate) fn run(
    args: &[String],
    state: Option<&Path>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    if !enabled() {
        return crate::run::run(args, None, &RaulLauncher, state, out, err);
    }
    let Ok(exe) = std::env::current_exe() else {
        let _ = writeln!(
            err,
            "raul-legacy run: the path of this program is not known"
        );
        return crate::FAILED;
    };
    let launcher = PlayLauncher::new(&exe, &RaulLauncher);
    let code = crate::run::run(args, Some(exe.clone()), &launcher, state, out, err);
    if args.iter().any(|a| a == "--wait") {
        let asked = value_of(args, "--instance").is_some_and(|instance| {
            std::fs::read_dir(Path::new(instance).join("run")).is_ok_and(|folders| {
                folders
                    .filter_map(Result::ok)
                    .any(|folder| stop_file(&folder.path()).exists())
            })
        });
        if let Some(words) = exit_words(i32::from(code), asked) {
            let _ = writeln!(err, "raul-legacy run: {words}");
        }
    }
    code
}

fn value_of<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let at = args.iter().position(|a| a == flag)?;
    args.get(at + 1).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use nvbase_process::{HostProcesses, PidCheck, find_pid};
    use raul_testkit::{covers, ids};
    use std::sync::Mutex;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    struct Idle;
    impl Running for Idle {
        fn pid(&self) -> u32 {
            0
        }
        fn wait(self: Box<Self>) -> Result<i32, String> {
            Ok(0)
        }
    }

    #[derive(Default)]
    struct Recording(Mutex<Vec<LaunchSpec>>);
    impl Launcher for Recording {
        fn start(&self, spec: &LaunchSpec, _attached: bool) -> Result<Box<dyn Running>, String> {
            self.0.lock().unwrap().push(spec.clone());
            Ok(Box::new(Idle))
        }
    }

    fn spec(program: &str, dir: &Path) -> LaunchSpec {
        LaunchSpec {
            program: program.to_owned(),
            args: words("/run/folder -x"),
            env: std::collections::BTreeMap::new(),
            working_dir: dir.to_path_buf(),
            log: None,
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("raul-play-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_viewer_is_started_as_this_binary_in_the_play_mode_with_a_stop_file() {
        let dir = scratch("viewer");
        let inner = Recording::default();
        PlayLauncher::new(Path::new("/opt/raul"), &inner)
            .start(&spec("/opt/raul", &dir), false)
            .unwrap();
        let started = inner.0.lock().unwrap();
        assert_eq!(started[0].program, "/opt/raul");
        assert_eq!(started[0].args, words("--play-mode /run/folder -x"));
        assert_eq!(
            started[0].env[STOP_FILE_ENV],
            stop_file(&dir).to_string_lossy()
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_profile_with_tale_of_two_wastelands_gets_its_game_settings_before_the_game_starts() {
        covers(&[ids::play::launch::TTW_SETTINGS]);
        let root = scratch("ttw-ini");
        let run = root.join("run/Default");
        std::fs::create_dir_all(&run).unwrap();
        std::fs::create_dir_all(root.join("profiles/Default")).unwrap();
        std::fs::write(
            root.join("profiles/Default/plugins.txt"),
            "*TaleOfTwoWastelands.esm\n",
        )
        .unwrap();
        std::fs::write(
            run.join("Fallout_default.ini"),
            "[General]\nSCharGenQuest=00102037\n",
        )
        .unwrap();
        let inner = Recording::default();
        PlayLauncher::new(Path::new("/opt/raul"), &inner)
            .start(&spec("/opt/raul", &run), false)
            .unwrap();
        let ini = nvmod_plan::my_games(&run.join("userdata")).join("Fallout.ini");
        assert!(
            std::fs::read_to_string(ini)
                .unwrap()
                .contains("SCharGenQuest=001FFFF8")
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn another_program_is_started_as_asked() {
        let dir = scratch("other");
        let inner = Recording::default();
        PlayLauncher::new(Path::new("/opt/raul"), &inner)
            .start(&spec("/usr/bin/tool", &dir), false)
            .unwrap();
        let started = inner.0.lock().unwrap();
        assert_eq!(started[0].args, words("/run/folder -x"));
        assert!(started[0].env.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_old_stop_request_is_cleared_at_start_and_a_new_one_is_a_file() {
        let dir = scratch("stop");
        request_stop(&dir).unwrap();
        assert!(stop_file(&dir).is_file());
        let inner = Recording::default();
        PlayLauncher::new(Path::new("/opt/raul"), &inner)
            .start(&spec("/opt/raul", &dir), true)
            .unwrap();
        assert!(!stop_file(&dir).exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn raul_s_own_launcher_starts_a_program_waits_for_it_and_logs_its_output() {
        let dir = scratch("launcher");
        let log = dir.join("run.log");
        let me = std::env::current_exe().unwrap();
        let spec = LaunchSpec {
            program: me.to_string_lossy().into_owned(),
            args: words("--list"),
            env: std::collections::BTreeMap::new(),
            working_dir: dir.clone(),
            log: Some(log.clone()),
        };
        let running = RaulLauncher.start(&spec, false).unwrap();
        assert!(running.pid() > 0);
        assert_eq!(running.wait(), Ok(0));
        assert!(std::fs::read_to_string(&log).unwrap().contains("tests"));
        let missing = LaunchSpec {
            program: dir.join("nothing").to_string_lossy().into_owned(),
            ..spec
        };
        assert!(RaulLauncher.start(&missing, true).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn exit_codes_have_plain_words_and_a_finished_game_has_none() {
        covers(&[ids::play::launch::EXIT_WORDS]);
        assert_eq!(exit_words(0, false), None);
        for code in [1, 2, 3, 69, 143, 77] {
            let words = exit_words(code, false).unwrap();
            assert!(
                !words.contains("exit") && !words.contains("code"),
                "{words}"
            );
        }
        assert_ne!(exit_words(143, true), exit_words(143, false));
    }

    #[test]
    fn stop_asks_every_run_folder_or_the_named_one() {
        covers(&[ids::play::launch::STOP]);
        let inst = scratch("stopcmd");
        for p in ["Default", "Other"] {
            std::fs::create_dir_all(inst.join("run").join(p)).unwrap();
        }
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let i = inst.to_string_lossy().into_owned();
        let args = words(&format!("--stop --instance {i} --profile Other --json"));
        assert_eq!(stop(&args, &mut out, &mut err), crate::OK);
        assert!(stop_file(&inst.join("run/Other")).is_file());
        assert!(!stop_file(&inst.join("run/Default")).exists());
        let args = words(&format!("--stop --instance {i}"));
        assert_eq!(stop(&args, &mut out, &mut err), crate::OK);
        assert!(stop_file(&inst.join("run/Default")).is_file());
        assert_eq!(stop(&words("--stop"), &mut out, &mut err), crate::USAGE);
        std::fs::remove_dir_all(&inst).unwrap();
    }

    /// A game that was started and let go of must not stay a zombie of this process once it ends, or "is it running"
    /// keeps answering yes for as long as this process lives.
    #[cfg(unix)]
    #[test]
    fn a_program_let_go_of_is_collected_when_it_ends_so_it_no_longer_counts_as_running() {
        let dir = scratch("reap");
        let spec = LaunchSpec {
            program: "sleep".to_owned(),
            args: vec!["0.3".to_owned()],
            env: std::collections::BTreeMap::new(),
            working_dir: dir,
            log: None,
        };
        let running = RaulLauncher.start(&spec, false).unwrap();
        let pid = running.pid();
        assert_eq!(find_pid(&HostProcesses, pid), PidCheck::Running, "it runs");
        drop(running); // The run returns and lets go of the game.
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while find_pid(&HostProcesses, pid) != PidCheck::NotRunning {
            assert!(
                std::time::Instant::now() < end,
                "the ended program still counts as running"
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    #[test]
    fn a_program_that_is_waited_for_gives_its_exit_code_once() {
        let spec = LaunchSpec {
            program: if cfg!(windows) { "cmd" } else { "sh" }.to_owned(),
            args: if cfg!(windows) {
                words("/C exit 3")
            } else {
                words("-c")
            }
            .into_iter()
            .chain(if cfg!(windows) {
                vec![]
            } else {
                vec!["exit 3".to_owned()]
            })
            .collect(),
            env: std::collections::BTreeMap::new(),
            working_dir: scratch("wait"),
            log: None,
        };
        let running = RaulLauncher.start(&spec, false).unwrap();
        assert_eq!(running.wait(), Ok(3));
    }
}
