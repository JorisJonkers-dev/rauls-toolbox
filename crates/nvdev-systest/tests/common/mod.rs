// SPDX-License-Identifier: GPL-3.0-only
//! The command line of `raul` in the process of a test, on one Instance.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::Failure;
use raul_cli::Console;
use raul_jobs::{Env, Held, InstanceLocks, KnownInstance};

/// Locks that nobody else asks for: the Instance of a test is its own.
#[derive(Debug)]
struct Alone;

impl InstanceLocks for Alone {
    fn lock(&self, _: &Path, _: &str) -> Result<Box<dyn Held>, Failure> {
        Ok(Box::new(()))
    }
}

/// Runs a command that changes the Instance in the folder `instance`: `raul WORDS --yes`, answered as [`raul`] does.
pub fn change(instance: &Path, words: &[&str]) -> (u8, String, String) {
    raul(instance, &[words, &["--yes"]].concat())
}

/// Runs `raul WORDS` with the Instance in the folder `instance` as the current one. Returns the exit code, the standard
/// output and the standard error.
pub fn raul(instance: &Path, words: &[&str]) -> (u8, String, String) {
    let env = Env {
        instances: vec![KnownInstance {
            name: "main".to_owned(),
            folder: instance.to_path_buf(),
        }],
        current_instance: Some("main".to_owned()),
        locks: Some(Arc::new(Alone)),
        ..Env::default()
    };
    let registry = raul_jobs::registry(&env).expect("the registry of raul is sound");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args = ["raul"].iter().chain(words);
    let code = raul_cli::run_to(args, &registry, Console::new(&mut out, &mut err));
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (code, text(&out), text(&err))
}
