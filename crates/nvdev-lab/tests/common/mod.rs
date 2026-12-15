// SPDX-License-Identifier: GPL-3.0-only

//! Helpers shared by the integration tests of the lab.

#![allow(
    dead_code,
    reason = "each test binary uses its own part of these helpers"
)]

use nvdev_lab::driver::{DriverError, EngineDriver, EngineReply};
use nvdev_lab::{Lab, LabConfig};
use nvplay_contract::protocol::Verb;

/// A fixed time: 2026-12-13 00:00:00 UTC.
pub const NOW: u64 = 1_797_120_000;

/// An engine that answers every verb with a fixed reply.
pub struct FakeEngine(pub Result<EngineReply, DriverError>);

impl EngineDriver for FakeEngine {
    fn run(&self, _verb: Verb, _args: &[String]) -> Result<EngineReply, DriverError> {
        self.0.clone()
    }
}

/// A lab with a store in a new temporary folder and a fixed clock.
pub fn lab(engine: Option<FakeEngine>) -> (tempfile::TempDir, Lab) {
    let dir = tempfile::tempdir().unwrap();
    let mut config = LabConfig::new(dir.path().join("store"));
    config.clock = || NOW;
    config.engine = engine.map(|engine| Box::new(engine) as Box<dyn EngineDriver>);
    (dir, Lab::open(config).unwrap())
}

/// An engine reply with the given exit code and standard output.
pub fn reply(exit_code: i32, stdout: &str) -> EngineReply {
    EngineReply {
        exit_code: Some(exit_code),
        stdout: stdout.to_owned(),
        stderr: String::new(),
    }
}
