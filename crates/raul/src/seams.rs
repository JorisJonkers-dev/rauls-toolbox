// SPDX-License-Identifier: GPL-3.0-only

//! What the program puts behind the seams of the jobs: the lock of an Instance, which `nvmod` and the launcher take
//! too, the one runner that starts programs and hands them the id of this run, the engines that are programs, `curl` for
//! the network, and the free space of a folder.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use nvbase_fetch_curl::CurlFetcher;
use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvbase_time::{Clock, SystemClock};
use nvplay_contract::describe::Description;
use nvplay_contract::events::Event;
use nvplay_contract::plan::LaunchPlan;
use raul_core::instance_lock::stop::{self, Holding};
use raul_core::instance_lock::{InstanceGuard, LockRefused};
use raul_core::nexus::key::{FileStore, KeyStore, Places};
use raul_core::nexus::{KeyError, KeySource, Secret};
use raul_engine::{Ended, EngineAdapter, EngineError};
use raul_engine_nvengine::ProgramEngine;
use raul_jobs::{Engines, Env, Exit, Held, InstanceLocks, NexusKeys, Program, Programs, Stores};
use raul_runner::{Call, Runner, STOP_GRACE, StopHandle, ToolError, first_line};
use raul_store::{GameStore, Store};
use raul_store_gog::Gog;
use raul_store_steam::Steam;

/// The lock file of each Instance.
#[derive(Debug)]
struct LockFiles;

impl InstanceLocks for LockFiles {
    fn lock(&self, folder: &Path, command: &str) -> Result<Box<dyn Held>, Failure> {
        match InstanceGuard::acquire(folder, command) {
            Ok(guard) => Ok(Box::new(guard)),
            Err(refused @ LockRefused::InUse(_)) => Err(Failure::refused(refused.to_string())),
            Err(refused @ LockRefused::Io(_)) => Err(Failure::failed(refused.to_string())),
        }
    }

    fn holding(&self, folder: &Path) -> Result<Option<Holding>, Failure> {
        stop::holding(folder).map_err(Failure::failed)
    }

    fn ask_to_stop(&self, folder: &Path, holding: &Holding) -> Result<(), Failure> {
        stop::ask(folder, holding).map_err(Failure::failed)
    }

    fn stop_asked(&self, folder: &Path) -> bool {
        stop::asked(folder)
    }

    fn forget_stop(&self, folder: &Path, holding: &Holding) {
        stop::forget(folder, holding);
    }
}

/// How many programs run that a job started.
static RUNNING: Mutex<usize> = Mutex::new(0);
/// Told whenever one of them has ended.
static ENDED: Condvar = Condvar::new();

/// Counts a program as running for as long as this lives.
struct Counted;

impl Counted {
    fn new() -> Self {
        *RUNNING.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        Self
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        *RUNNING.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        ENDED.notify_all();
    }
}

/// Waits until no program runs that a job started, for `limit` at most. Returns whether none runs any more.
pub fn programs_ended(limit: Duration) -> bool {
    let running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
    let (running, _) = ENDED
        .wait_timeout_while(running, limit, |running| *running > 0)
        .unwrap_or_else(PoisonError::into_inner);
    *running == 0
}

/// The module that the log names for a line that a program printed.
const OUTPUT: &str = "output";

/// Starts programs with the runner of the Toolbox.
#[derive(Debug)]
struct Started;

impl Programs for Started {
    fn run(
        &self,
        program: &Program,
        line: &mut dyn FnMut(&str),
        cancel: &CancelToken,
    ) -> Outcome<i32, Failure> {
        self.run_to_exit(program, line, cancel)
            .map(|exit| exit.code)
    }

    fn run_to_exit(
        &self,
        program: &Program,
        line: &mut dyn FnMut(&str),
        cancel: &CancelToken,
    ) -> Outcome<Exit, Failure> {
        // The runner obeys the token of the run that this thread works for.
        let _scope = cancel.scope();
        let _counted = Counted::new();
        let mut runner = Runner {
            // A tool may work for hours, and the game runs as long as somebody plays.
            timeout: program.time_limit.unwrap_or(Duration::MAX),
            // A game may print for hours, and that is no reason to end it. A tool that never stops is one.
            max_output: if program.whole_env {
                usize::MAX
            } else {
                Runner::default().max_output
            },
            env: program.env.clone().into_iter().collect(),
            ..Runner::default()
        };
        if program.whole_env {
            runner = runner.inherit_all();
        }
        let call = Call {
            cwd: program.folder.as_deref(),
            expected_sha256: program.sha256.as_deref(),
            ..Call::new(&program.name, &program.file, &program.args)
        };
        let mut line = |text: &str| {
            if program.logged {
                // The runner says which program it is.
                tracing::info!(target: OUTPUT, "{text}");
            }
            line(text);
        };
        match runner.run_streaming(&call, &StopHandle::new(), STOP_GRACE, &mut line) {
            Ok(ended) if ended.stopped => Outcome::Cancelled,
            Ok(ended) => match ended.exit_code {
                Some(code) => Outcome::Completed(Exit {
                    code,
                    first_error: Some(first_line(&ended.stderr).to_owned())
                        .filter(|line| !line.is_empty()),
                }),
                None => Outcome::Failed(Failure::failed(format!(
                    "{} was ended by the system",
                    program.name
                ))),
            },
            Err(refused @ (ToolError::Unverifiable { .. } | ToolError::Refused { .. })) => {
                Outcome::Failed(Failure::refused(refused.to_string()))
            }
            Err(error) => Outcome::Failed(Failure::failed(error.to_string())),
        }
    }
}

/// The engines that are programs and speak the contract of the launch plan.
#[derive(Debug)]
struct EnginePrograms;

impl Engines for EnginePrograms {
    fn at(&self, program: &Path, work: &Path) -> Box<dyn EngineAdapter> {
        Box::new(CountedEngine(ProgramEngine::new(
            program.to_owned(),
            work.to_owned(),
        )))
    }
}

/// An engine that counts as a running program while it does something, so that Raul does not end before it.
struct CountedEngine(ProgramEngine);

impl EngineAdapter for CountedEngine {
    fn describe(&self) -> Result<Description, EngineError> {
        let _counted = Counted::new();
        self.0.describe()
    }

    fn check(
        &self,
        plan: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        cancel: &CancelToken,
    ) -> Result<Ended, EngineError> {
        let _counted = Counted::new();
        self.0.check(plan, progress, cancel)
    }

    fn play(
        &self,
        plan: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        cancel: &CancelToken,
    ) -> Result<Ended, EngineError> {
        let _counted = Counted::new();
        self.0.play(plan, progress, cancel)
    }
}

/// The folder of the Steam client: the one that Steam says itself to what it starts, else the usual link in the home
/// folder.
fn steam_client() -> Option<PathBuf> {
    let said = std::env::var_os("STEAM_COMPAT_CLIENT_INSTALL_PATH").map(PathBuf::from);
    let usual = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".steam/steam"));
    said.into_iter().chain(usual).find(|folder| folder.is_dir())
}

/// The places of the Nexus API key: the environment, the keyring of the system, and a file beside the settings.
#[derive(Debug)]
struct Keys(Places);

fn no_key(error: &KeyError) -> Failure {
    Failure::refused(error.to_string())
}

impl NexusKeys for Keys {
    fn find(&self) -> Result<Option<(Secret, KeySource)>, Failure> {
        self.0.find().map_err(|error| no_key(&error))
    }

    fn set(&self, key: Secret) -> Result<(), Failure> {
        self.0.set(&key).map(|_| ()).map_err(|error| no_key(&error))
    }

    fn clear(&self) -> Result<bool, Failure> {
        self.0.clear().map_err(|error| no_key(&error))
    }
}

/// The stores that sold the game, and what is kept of a sign-in: the sessions where the key of Nexus Mods is kept too, and
/// the number of this machine in a file beside the settings.
struct RealStores {
    steam: Steam<CurlFetcher>,
    gog: Gog<CurlFetcher>,
    steam_session: Places,
    gog_session: Places,
    salt: FileStore,
}

impl RealStores {
    fn beside(settings: &Path) -> Self {
        Self {
            steam: Steam::new(CurlFetcher::default()),
            gog: Gog::new(CurlFetcher::default()),
            steam_session: Places::of_secret("steam-session", Some(settings)),
            gog_session: Places::of_secret("gog-session", Some(settings)),
            salt: FileStore::at(settings.join("account-salt")),
        }
    }
}

impl std::fmt::Debug for RealStores {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entry(&self.steam).entry(&self.gog).finish()
    }
}

impl Stores for RealStores {
    fn game_store(&self, store: Store) -> &dyn GameStore {
        match store {
            Store::Steam => &self.steam,
            Store::Gog => &self.gog,
        }
    }

    fn session(&self, store: Store) -> &dyn KeyStore {
        match store {
            Store::Steam => &self.steam_session,
            Store::Gog => &self.gog_session,
        }
    }

    fn salt(&self) -> &dyn KeyStore {
        &self.salt
    }

    fn clock(&self) -> &dyn Clock {
        &SystemClock
    }
}

/// `env` with the seams filled in, and the folders that `raul-core` knows.
pub fn fill(env: Env) -> Env {
    let settings = env.settings_file.as_deref().and_then(Path::parent);
    let keys = Places::of_machine(settings);
    let stores = settings.map(|settings| Arc::new(RealStores::beside(settings)) as Arc<dyn Stores>);
    Env {
        nexus_keys: Some(Arc::new(Keys(keys))),
        stores,
        data: raul_core::data::folder(),
        tools: Some(raul_core::pinned::Store::default_location()),
        locks: Some(Arc::new(LockFiles)),
        programs: Some(Arc::new(Started)),
        engines: Some(Arc::new(EnginePrograms)),
        steam_client: steam_client(),
        fetcher: Some(Arc::new(CurlFetcher::default())),
        free_space: Some(raul_core::space::free_bytes),
        ..env
    }
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::FailureKind;

    use super::*;

    #[test]
    fn one_command_at_a_time_has_the_lock_of_an_instance() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join("nvmod-instance.json"), "{}\n").unwrap();
        let env = fill(Env::default());
        let held = env.lock(temp.path(), "mods enable").unwrap();
        let refused = env.lock(temp.path(), "sort").err().unwrap();
        assert_eq!(refused.kind, FailureKind::Refused);
        assert!(refused.summary.contains("in use"), "{refused}");
        drop(held);
        assert!(env.lock(temp.path(), "sort").is_ok());
    }

    #[test]
    fn the_program_may_lock_start_and_fetch_and_knows_its_folders() {
        let env = fill(Env::default());
        assert!(env.locks.is_some() && env.programs().is_ok());
        let nowhere = Path::new("not/there");
        let engine = env.engines().unwrap().at(nowhere, nowhere);
        assert!(matches!(engine.describe(), Err(EngineError::DidNotRun(_))));
        let fetcher = format!("{:?}", env.fetcher().unwrap());
        assert!(fetcher.contains("curl"), "{fetcher}");
        assert_eq!(env.data, raul_core::data::folder());
        assert!(env.tools.is_some());
    }

    #[test]
    fn a_nexus_key_is_kept_beside_the_settings_and_no_failure_repeats_it() {
        let temp = tempfile::tempdir().unwrap();
        let env = fill(Env {
            settings_file: Some(temp.path().join("config.toml")),
            ..Env::default()
        });
        let keys = env.nexus_keys().unwrap();
        // A test is a debug build, which leaves the keyring closed, so the key goes to the file.
        keys.set(Secret::new("made-up-key").unwrap()).unwrap();
        assert!(temp.path().join("nexus-api-key").is_file());
        assert!(keys.clear().unwrap() && !keys.clear().unwrap());
        assert!(!format!("{env:?}").contains("made-up-key"));
        std::fs::write(temp.path().join("nexus-api-key"), "no key").unwrap();
        if std::env::var_os("NEXUS_API_KEY").is_none() {
            let failure = keys.find().unwrap_err();
            assert_eq!(failure.kind, FailureKind::Refused);
            assert!(!failure.summary.contains("no key"), "{failure}");
        }
    }

    /// The made-up store of the tests lets everybody in. What a program is built with is this.
    #[test]
    fn a_program_asks_the_real_stores_and_no_others() {
        let temp = tempfile::tempdir().unwrap();
        let env = fill(Env {
            settings_file: Some(temp.path().join("config.toml")),
            ..Env::default()
        });
        let shown = format!("{:?}", env.stores().unwrap());
        for real in [
            "https://api.steampowered.com",
            "https://auth.gog.com",
            "https://embed.gog.com",
        ] {
            assert!(shown.contains(real), "{shown}");
        }
        assert_eq!(shown.matches("http").count(), 3, "{shown}");
        assert!(
            fill(Env::default()).stores().is_err(),
            "there is no place for a session"
        );
    }

    #[test]
    fn a_session_and_the_number_of_the_machine_are_kept_beside_the_settings() {
        let temp = tempfile::tempdir().unwrap();
        let env = fill(Env {
            settings_file: Some(temp.path().join("config.toml")),
            ..Env::default()
        });
        let stores = env.stores().unwrap();
        let secret = Secret::new("made-up-session").unwrap();
        // A test is a debug build, which leaves the keyring closed.
        for (store, file) in [(Store::Steam, "steam-session"), (Store::Gog, "gog-session")] {
            stores.session(store).set(&secret).unwrap();
            assert!(temp.path().join(file).is_file());
            stores.session(store).clear().unwrap();
            assert!(!temp.path().join(file).exists());
        }
        stores.salt().set(&secret).unwrap();
        assert!(temp.path().join("account-salt").is_file());
        assert!(!format!("{env:?}").contains("made-up-session"));
    }

    #[test]
    fn the_free_space_of_a_folder_is_known_and_that_of_a_folder_that_is_not_there_does_not_fail() {
        let temp = tempfile::tempdir().unwrap();
        let free = fill(Env::default()).free_space.unwrap();
        assert!(free(temp.path()).is_some());
        let _ = free(&temp.path().join("not/there"));
    }

    #[cfg(unix)]
    fn shell(script: &str) -> Program {
        Program {
            name: "a shell".to_owned(),
            file: "/bin/sh".into(),
            args: vec!["-c".into(), script.into()],
            ..Program::default()
        }
    }

    #[cfg(unix)]
    fn run(program: &Program, cancel: &CancelToken) -> (Outcome<i32, Failure>, Vec<String>) {
        let mut lines = Vec::new();
        let env = fill(Env::default());
        let ended = env.programs().unwrap().run(
            program,
            &mut |line| {
                lines.push(line.to_owned());
                if line == "stop me" {
                    cancel.cancel();
                }
            },
            cancel,
        );
        (ended, lines)
    }

    #[test]
    #[cfg(unix)]
    fn a_program_gets_the_run_id_and_its_variables_and_gives_its_lines_and_exit_code() {
        let temp = tempfile::tempdir().unwrap();
        let session = nvdiag_log::Session::start(nvdiag_log::Config {
            op: "test".to_owned(),
            version: "0".to_owned(),
            state_dir: Some(temp.path().to_owned()),
            redactor: nvdiag_log::Redactor::new(),
            stderr_level: tracing::level_filters::LevelFilter::OFF,
            write_file: true,
        });
        let mut program = shell("echo $NVMOD_RUN_ID; echo $MINE; pwd; exit 3");
        program.env.insert("MINE".to_owned(), "a b".to_owned());
        program.folder = Some("/".into());
        let (ended, lines) = run(&program, &CancelToken::new());
        assert_eq!(ended, Outcome::Completed(3));
        assert_eq!(lines, [session.run_id(), "a b", "/"]);
    }

    #[test]
    #[cfg(unix)]
    fn a_cancel_stops_the_program_and_a_program_that_is_not_the_pinned_one_is_refused() {
        let (ended, _) = run(&shell("echo stop me; sleep 600"), &CancelToken::new());
        assert_eq!(ended, Outcome::Cancelled);
        let mut pinned = shell("echo started");
        pinned.sha256 = Some("0".repeat(64));
        let (ended, lines) = run(&pinned, &CancelToken::new());
        assert!(
            matches!(&ended, Outcome::Failed(failure) if failure.kind == FailureKind::Refused),
            "{ended:?}"
        );
        assert!(lines.is_empty(), "it was not started");
    }

    #[test]
    #[cfg(unix)]
    fn a_program_past_its_time_limit_is_ended_and_its_first_error_is_said() {
        let mut slow = shell("echo no room left >&2; sleep 600");
        slow.time_limit = Some(Duration::from_secs(1));
        let (ended, _) = run(&slow, &CancelToken::new());
        let Outcome::Failed(failure) = ended else {
            panic!("not ended: {ended:?}");
        };
        assert!(failure.summary.contains("it was stopped"), "{failure}");
        assert!(failure.summary.contains("no room left"), "{failure}");
        let broken = shell("echo first line >&2; echo second >&2; exit 4");
        let env = fill(Env::default());
        let exit = env.programs().unwrap().run_to_exit(
            &broken,
            &mut |_| panic!("the standard error is no output"),
            &CancelToken::new(),
        );
        let wanted = Exit {
            code: 4,
            first_error: Some("first line".to_owned()),
        };
        assert_eq!(exit, Outcome::Completed(wanted));
    }
}
