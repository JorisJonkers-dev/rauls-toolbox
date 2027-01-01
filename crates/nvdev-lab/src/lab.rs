// SPDX-License-Identifier: GPL-3.0-only

//! The lab itself: one method per request.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

use nvdata_testkit::plugin::PluginBuilder;
use nvplay_contract::protocol::{ExitCode, SCHEMA_VERSION, Verb};

use crate::driver::{EngineDriver, ProgramDriver, exit_meaning};
use crate::policy::Classified;
use crate::redact::Redactor;
use crate::request::{
    EngineCheckResult, FixtureGenerate, FixtureResult, InvalidRequest, Reply, Request, RequestKind,
    RunsListResult, StatusResult, Verdict,
};
use crate::store::{Store, StoreError, default_root};

/// What a lab is built from.
pub struct LabConfig {
    /// The folder of the lab store. It must be outside every git repository.
    pub store_root: PathBuf,
    /// The engine to drive, when one is configured.
    pub engine: Option<Box<dyn EngineDriver>>,
    /// Whether a game data folder is configured. The lab reports only this fact.
    pub game_data_configured: bool,
    /// What is replaced in text before it is stored.
    pub redactor: Redactor,
    /// The time, in seconds since the Unix epoch.
    pub clock: fn() -> u64,
}

/// The time of the system clock, in seconds since the Unix epoch.
#[must_use]
pub fn system_clock() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

impl LabConfig {
    /// A configuration with the system clock, no engine and no game data.
    #[must_use]
    pub fn new(store_root: PathBuf) -> Self {
        Self {
            store_root,
            engine: None,
            game_data_configured: false,
            redactor: Redactor::new(),
            clock: system_clock,
        }
    }
}

impl LabConfig {
    /// The configuration a front end uses: explicit settings first, then the environment.
    ///
    /// `env` looks up an environment variable. The store is `store`, else `RAUL_LAB_STORE`,
    /// else the state folder of the user. The engine is `engine`, else `RAUL_LAB_ENGINE`.
    /// Game data counts as configured when `NVENGINE_GAME_DATA` is set and not empty.
    ///
    /// # Errors
    ///
    /// Returns an error when no store folder is named and the environment gives none.
    pub fn from_settings(
        store: Option<PathBuf>,
        engine: Option<PathBuf>,
        env: impl Fn(&str) -> Option<OsString>,
    ) -> Result<Self, LabError> {
        let store_root = store
            .or_else(|| default_root(&env))
            .ok_or(StoreError::NoRoot)?;
        let store_root = std::path::absolute(store_root).map_err(StoreError::Io)?;
        let engine = engine.or_else(|| env("RAUL_LAB_ENGINE").map(PathBuf::from));
        let mut config = Self::new(store_root);
        config.engine =
            engine.map(|program| Box::new(ProgramDriver::new(program)) as Box<dyn EngineDriver>);
        config.game_data_configured =
            env("NVENGINE_GAME_DATA").is_some_and(|value| !value.is_empty());
        config.redactor = Redactor::from_environment();
        Ok(config)
    }
}

/// Why the lab did not answer a request.
#[derive(Debug)]
pub enum LabError {
    /// The parameters of the request were refused.
    Invalid(InvalidRequest),
    /// The fixture exists already. Fixtures are never overwritten.
    FixtureExists,
    /// The store failed.
    Store(StoreError),
}

impl fmt::Display for LabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) => error.fmt(f),
            Self::FixtureExists => f.write_str("a fixture with that name exists already"),
            Self::Store(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for LabError {}

impl From<StoreError> for LabError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<crate::sandbox::SandboxError> for LabError {
    fn from(error: crate::sandbox::SandboxError) -> Self {
        Self::Store(error.into())
    }
}

/// The development lab.
pub struct Lab {
    store: Store,
    engine: Option<Box<dyn EngineDriver>>,
    game_data_configured: bool,
    clock: fn() -> u64,
}

impl fmt::Debug for Lab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lab")
            .field("engine_configured", &self.engine.is_some())
            .field("game_data_configured", &self.game_data_configured)
            .finish_non_exhaustive()
    }
}

impl Lab {
    /// Opens the lab and its store.
    ///
    /// # Errors
    ///
    /// Returns an error when the store cannot be opened.
    pub fn open(config: LabConfig) -> Result<Self, LabError> {
        Ok(Self {
            store: Store::open(&config.store_root, config.redactor)?,
            engine: config.engine,
            game_data_configured: config.game_data_configured,
            clock: config.clock,
        })
    }

    /// The store of this lab.
    #[must_use]
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Answers any request.
    ///
    /// # Errors
    ///
    /// Returns [`LabError`] when the request is refused or the store fails.
    pub fn handle(&self, request: &Request) -> Result<Classified<Reply>, LabError> {
        Ok(Classified::shareable(match request {
            Request::Status => Reply::Status(self.status()?),
            Request::RunsList => Reply::RunsList(self.runs_list()?),
            Request::FixtureGenerate(fixture) => Reply::Fixture(self.fixture_generate(fixture)?),
            Request::EngineCheck => Reply::EngineCheck(self.engine_check()?),
        }))
    }

    /// Reports the state of the lab. Makes no run.
    ///
    /// # Errors
    ///
    /// Returns an error when the store cannot be read.
    pub fn status(&self) -> Result<StatusResult, LabError> {
        Ok(StatusResult {
            // The lab is part of Raul and says Raul's version (docs/features/releases.md).
            lab_version: include_str!("../../raul/version.txt")
                .trim_ascii()
                .to_owned(),
            engine_protocol: SCHEMA_VERSION,
            requests: RequestKind::ALL
                .iter()
                .map(|kind| kind.name().to_owned())
                .collect(),
            runs: self.store.runs()?.len() as u64,
            engine_configured: self.engine.is_some(),
            game_data_configured: self.game_data_configured,
        })
    }

    /// Lists the stored runs. Makes no run.
    ///
    /// # Errors
    ///
    /// Returns an error when the store cannot be read.
    pub fn runs_list(&self) -> Result<RunsListResult, LabError> {
        Ok(RunsListResult {
            runs: self.store.runs()?,
        })
    }

    /// Writes a synthetic plugin into the store and reads it back.
    ///
    /// The file holds only what the request states: made-up names and numbers. Nothing is
    /// read from a game folder.
    ///
    /// # Errors
    ///
    /// Returns an error when the parameters are refused, the fixture exists or the store
    /// fails.
    pub fn fixture_generate(&self, request: &FixtureGenerate) -> Result<FixtureResult, LabError> {
        request.validate().map_err(LabError::Invalid)?;
        let handle = format!("fixtures/{}.esp", request.name);
        if self.store.sandbox().resolve(&handle)?.exists() {
            return Err(LabError::FixtureExists);
        }
        let mut run = self
            .store
            .start_run(RequestKind::FixtureGenerate.name(), (self.clock)())?;
        let bytes = request
            .masters
            .iter()
            .fold(
                PluginBuilder::new()
                    .master_flag(request.master_flag)
                    .record_count(request.record_count),
                |builder, master| builder.master(master),
            )
            .build();
        self.store.sandbox().write(&handle, &bytes)?;
        let header = nvdata_esm::read_header(&bytes);
        let verdict = if header.is_ok() {
            Verdict::Pass
        } else {
            Verdict::Fail
        };
        self.store.log(
            &run.run_id,
            &format!(
                "wrote {handle}, {} bytes, reads back: {}",
                bytes.len(),
                header.is_ok()
            ),
        )?;
        self.store.finish_run(&mut run, verdict)?;
        let header = header.ok();
        Ok(FixtureResult {
            run_id: run.run_id,
            handle,
            bytes: bytes.len() as u64,
            is_master: header
                .as_ref()
                .is_some_and(nvdata_esm::PluginHeader::is_master),
            record_count: header
                .as_ref()
                .and_then(|header| header.record_count)
                .unwrap_or(0),
            // The fixture was written by the testkit, which writes names as UTF-8: read them back the same way.
            masters: header.map_or_else(Vec::new, |header| {
                header.master_names(nvdata_esm::Encoding::Utf8Lossy)
            }),
            verdict,
        })
    }

    /// Asks the engine program to describe itself.
    ///
    /// Only the words of the engine's answer that are verbs of the protocol are kept. Other
    /// lines are counted and dropped, so that nothing an engine prints can pass through the
    /// lab unseen.
    ///
    /// # Errors
    ///
    /// Returns an error when the store fails. An engine that is missing or does not start
    /// is a result with the verdict `unavailable`, not an error.
    pub fn engine_check(&self) -> Result<EngineCheckResult, LabError> {
        let mut run = self
            .store
            .start_run(RequestKind::EngineCheck.name(), (self.clock)())?;
        let reply = self
            .engine
            .as_ref()
            .and_then(|engine| engine.run(Verb::Describe, &[]).ok());
        let Some(reply) = reply else {
            self.store
                .log(&run.run_id, "no engine is configured, or it did not start")?;
            self.store.finish_run(&mut run, Verdict::Unavailable)?;
            return Ok(EngineCheckResult {
                run_id: run.run_id,
                verbs: Vec::new(),
                missing_verbs: Verb::ALL.map(|verb| verb.as_str().to_owned()).to_vec(),
                unknown_lines: 0,
                exit_code: None,
                verdict: Verdict::Unavailable,
            });
        };
        let mut listed = Vec::new();
        let mut unknown_lines = 0_u64;
        for line in reply
            .stdout
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
        {
            match line.parse::<Verb>() {
                Ok(verb) if !listed.contains(&verb) => listed.push(verb),
                Ok(_) => {}
                Err(_) => unknown_lines += 1,
            }
        }
        let missing: Vec<Verb> = Verb::ALL
            .into_iter()
            .filter(|verb| !listed.contains(verb))
            .collect();
        let exited_ok = reply.exit_code.and_then(exit_meaning) == Some(ExitCode::Ok);
        let verdict = if exited_ok && missing.is_empty() && unknown_lines == 0 {
            Verdict::Pass
        } else {
            Verdict::Fail
        };
        self.store.log(
            &run.run_id,
            &format!(
                "describe: exit code {:?}, {} verbs listed, {} missing, {unknown_lines} other \
                 lines, {} lines on standard error",
                reply.exit_code,
                listed.len(),
                missing.len(),
                reply.stderr.lines().count()
            ),
        )?;
        self.store.finish_run(&mut run, verdict)?;
        let names = |verbs: &[Verb]| verbs.iter().map(|verb| verb.as_str().to_owned()).collect();
        Ok(EngineCheckResult {
            run_id: run.run_id,
            verbs: names(&listed),
            missing_verbs: names(&missing),
            unknown_lines,
            exit_code: reply.exit_code,
            verdict,
        })
    }
}
