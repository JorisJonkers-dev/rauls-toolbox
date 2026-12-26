// SPDX-License-Identifier: GPL-3.0-only

//! Signing in to a store on the command line, with the made-up store and the run log on.
//!
//! What no lower level could show: that nothing somebody types is in the output or in the log of a whole command line. The
//! built program is asked in `program.rs`.

use std::path::Path;
use std::sync::{Arc, Mutex};

use nvbase_keys::KeyStore;
use nvbase_time::Clock;
use nvdiag_log::{Config, Redactor, Session};
use nvplay_contract::game::Game;
use raul_cli::Console;
use raul_jobs::{Env, Stores, Typing};
use raul_store::{GameStore, Store};
use raul_store_testkit::{CODE, KEPT, MadeUpStores, NAME, PASSWORD, PASTED, secrets_in};
use tracing::level_filters::LevelFilter;

#[derive(Debug)]
struct MadeUp(MadeUpStores);

impl Stores for MadeUp {
    fn game_store(&self, store: Store) -> &dyn GameStore {
        self.0.store(store)
    }

    fn session(&self, store: Store) -> &dyn KeyStore {
        self.0.session(store)
    }

    fn salt(&self) -> &dyn KeyStore {
        self.0.salt()
    }

    fn clock(&self) -> &dyn Clock {
        self.0.clock()
    }
}

/// Types these lines and nothing after them.
#[derive(Debug, Default)]
struct Types(Mutex<Vec<&'static str>>);

impl Typing for Types {
    fn line(&self, _hidden: bool) -> Option<String> {
        self.0.lock().unwrap().pop().map(str::to_owned)
    }
}

/// The names of the files under `folder` that hold a secret of the sign-in. It passes over the one that is `locked`: Windows
/// lets nobody read it.
fn told(folder: &Path, locked: Option<&Path>, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            told(&path, locked, found);
        } else if Some(path.as_path()) != locked {
            let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
            let name = path.file_name().unwrap().to_string_lossy();
            found.extend(
                secrets_in(&text)
                    .iter()
                    .map(|secret| format!("{name}: {secret}")),
            );
        }
    }
}

#[test]
fn nothing_of_a_sign_in_is_in_the_output_the_log_or_a_file() {
    let temp = tempfile::tempdir().unwrap();
    let (config, state) = (temp.path().join("config"), temp.path().join("state"));
    let stores = Arc::new(MadeUp(MadeUpStores::new(&config, &Game::ALL)));
    let typing = Arc::new(Types::default());
    let env = Env {
        stores: Some(stores.clone()),
        typing: Some(typing.clone()),
        data: Some(temp.path().join("data")),
        ..Env::default()
    };
    let registry = raul_jobs::registry(&env).unwrap();
    let log = Session::start(Config {
        op: "account login".to_owned(),
        version: String::new(),
        state_dir: Some(state.clone()),
        redactor: Redactor::new(),
        stderr_level: LevelFilter::OFF,
        write_file: true,
    });
    let mut said = String::new();
    let mut raul = |words: &str, typed: &[&'static str]| {
        *typing.0.lock().unwrap() = typed.iter().rev().copied().collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let args = ["raul", "account"].into_iter().chain(words.split(' '));
        let code = raul_cli::run_to(args, &registry, Console::new(&mut out, &mut err));
        let text = [out, err]
            .map(|bytes| String::from_utf8(bytes).unwrap())
            .concat();
        said.push_str(&text);
        (code, text)
    };

    let (code, text) = raul("login --steam --password", &[NAME, PASSWORD, "wrong", CODE]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("you are signed in to Steam"), "{text}");
    let (code, text) = raul("login --gog --json", &[PASTED]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("\"address\""), "{text}");
    let (code, _) = raul("login --steam --password", &[NAME, "wrong"]);
    assert_eq!(code, 2);
    assert_eq!(raul("status --json", &[]).0, 0);
    assert_eq!(raul("renew", &[]).0, 0);
    assert_eq!(raul("logout --steam --dry-run", &[]).0, 0);
    let mut found = Vec::new();
    // The empty file beside the log that says that this run goes on.
    let live = log.log_path().unwrap().with_extension("live");
    assert_eq!(std::fs::metadata(&live).unwrap().len(), 0);
    told(temp.path(), Some(&live), &mut found);
    found.sort_unstable();
    let kept = [
        format!("gog-session: {KEPT}"),
        format!("steam-session: {KEPT}"),
    ];
    assert_eq!(
        found, kept,
        "a session is where it is kept and nowhere else"
    );
    assert_eq!(raul("logout --steam --yes", &[]).0, 0);
    assert_eq!(raul("logout --gog --yes", &[]).0, 0);
    let file = log.log_path().unwrap().to_owned();
    log.finish(0);
    assert!(
        std::fs::read_to_string(file)
            .unwrap()
            .contains("account login")
    );

    assert_eq!(secrets_in(&said), [""; 0], "{said}");
    let mut found = Vec::new();
    told(temp.path(), None, &mut found);
    assert_eq!(found, [""; 0]);
}
