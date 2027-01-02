// SPDX-License-Identifier: GPL-3.0-only

//! What the jobs may read of the machine they run on, as plain values: where Raul's settings file is, which game
//! folders and Instances the settings name, and which Instance is current. What a job does to the machine through
//! another crate is a seam here: the lock of an Instance, the start of a program, the network and the free space of a
//! folder. A face builds one `Env` when the program starts and passes it to [`crate::registry`]; no entry reads the
//! environment or the disk for it.
//!
//! A job takes an Instance and a Profile by name. [`Env::resolve_instance`] turns the name of an Instance (or its
//! absence) into a folder, with no disk access. Which Profile is active is in the Instance's own file and nowhere
//! else, so a job passes the name of a Profile on as it is, and none leaves the choice to the Instance.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::Failure;
use nvplay_install::Places;

use crate::seams::{Engines, Fetches, Held, InstanceLocks, NexusKeys, Programs, Stores, Typing};

/// An Instance that Raul knows, by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownInstance {
    /// The name a person types.
    pub name: String,
    /// The Instance folder.
    pub folder: PathBuf,
}

/// What the entries need from the program that builds the registry: the seams, and nothing global.
#[derive(Debug, Clone, Default)]
pub struct Env {
    /// The settings file the rest was read from, when the machine has a place for it. It need not exist.
    pub settings_file: Option<PathBuf>,
    /// Why the settings file could not be read, when it could not. A job that needs the settings says so.
    pub settings_problem: Option<String>,
    /// Folders that the settings name as holding the game. `game find` looks at them as well as at the folders it
    /// is given.
    pub known_game_folders: Vec<PathBuf>,
    /// The usual places of this machine, where `game find` looks besides. None in a program that must not look.
    pub places: Option<Places>,
    /// The Instances the settings name.
    pub instances: Vec<KnownInstance>,
    /// The name of the current Instance, which a job uses when it is not told one.
    pub current_instance: Option<String>,
    /// Whether a job makes a backup by itself before it changes the lists of a Profile, when the last one is too old.
    pub automatic_backup: bool,
    /// The folder of the run logs, which `logs` reads. None in a program that must not look.
    pub logs: Option<PathBuf>,
    /// The folder where Raul keeps its own data, such as the engines. None when the machine has no place for it.
    pub data: Option<PathBuf>,
    /// The store of the tools and data files with a pinned version, which `nvmod` uses too. None in a program that
    /// must not look.
    pub tools: Option<PathBuf>,
    /// The locks of the Instances. Without them every job that changes an Instance refuses.
    pub locks: Option<Arc<dyn InstanceLocks>>,
    /// Starts programs. None in a program that must not start any.
    pub programs: Option<Arc<dyn Programs>>,
    /// The folder of the Steam client, which Proton asks for. None when there is none.
    pub steam_client: Option<PathBuf>,
    /// Starts the engines that are programs of their own. None in a program that must not start any.
    pub engines: Option<Arc<dyn Engines>>,
    /// Fetches files. None in a program that must not reach the network.
    pub fetcher: Option<Arc<dyn Fetches>>,
    /// The API key of Nexus Mods. None in a program that must not look for one.
    pub nexus_keys: Option<Arc<dyn NexusKeys>>,
    /// The stores that sold the game, with the sessions of the player. None in a program that must not reach one.
    pub stores: Option<Arc<dyn Stores>>,
    /// Reads what the player types while a job runs. None in a program that has no terminal.
    pub typing: Option<Arc<dyn Typing>>,
    /// Tells how many bytes are free where a folder is, or nothing when the system does not say. None in a program
    /// that must not look. An answer that is not known stops no job.
    pub free_space: Option<fn(&Path) -> Option<u64>>,
}

impl Env {
    /// The Instance a job works on: the one called `name`, or without a name the current one, or the only one.
    ///
    /// # Errors
    ///
    /// A refusal that says what is missing: no Instance is set up, the name is not known, the current Instance is not
    /// in the list, or there are several and none is named.
    pub fn resolve_instance(&self, name: Option<&str>) -> Result<&KnownInstance, Failure> {
        let known = || {
            if self.instances.is_empty() {
                "none".to_owned()
            } else {
                self.instances
                    .iter()
                    .map(|instance| instance.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        };
        let by_name = |wanted: &str| self.instances.iter().find(|i| i.name == wanted);
        match (name, self.current_instance.as_deref()) {
            (Some(wanted), _) => by_name(wanted).ok_or_else(|| {
                Failure::refused(format!(
                    "no Instance is called `{wanted}` (known: {})",
                    known()
                ))
            }),
            (None, Some(current)) => by_name(current).ok_or_else(|| {
                Failure::refused(format!(
                    "the current Instance `{current}` is not known (known: {})",
                    known()
                ))
            }),
            (None, None) => match self.instances.as_slice() {
                [only] => Ok(only),
                [] => Err(Failure::refused(self.no_instance_text())),
                _ => Err(Failure::refused(format!(
                    "there are several Instances ({}); name one with --instance",
                    known()
                ))),
            },
        }
    }

    fn no_instance_text(&self) -> String {
        match (&self.settings_problem, &self.settings_file) {
            (Some(problem), _) => {
                format!("no Instance is set up: the settings cannot be read: {problem}")
            }
            (None, Some(_)) => {
                "no Instance is set up: the settings know none; `raul setup` makes one".to_owned()
            }
            (None, None) => "no Instance is set up: this machine has no settings file".to_owned(),
        }
    }

    /// Takes the lock of the Instance in `folder` for the command `command`. It is held until the result is dropped.
    /// A job on a known Instance is made with [`crate::on_instance()`], which does this.
    ///
    /// # Errors
    ///
    /// A refusal when this program has no locks, and what [`InstanceLocks::lock`] says otherwise.
    pub fn lock(&self, folder: &Path, command: &str) -> Result<Box<dyn Held>, Failure> {
        self.locks_to_change()?.lock(folder, command)
    }

    fn locks_to_change(&self) -> Result<&dyn InstanceLocks, Failure> {
        self.locks.as_deref().ok_or_else(|| {
            Failure::refused("this program cannot lock an Instance, so it changes none")
        })
    }

    /// Asks whether nobody works on the Instance in `folder`, and takes no lock. This is for what only reads, such as a
    /// plan: it says early that a change has to wait, and is never in the way of another command itself.
    ///
    /// # Errors
    ///
    /// A refusal when somebody holds the Instance, when nobody can say whether somebody does, and when this program has
    /// no locks.
    pub fn is_free(&self, folder: &Path) -> Result<(), Failure> {
        let why = match self.locks_to_change()?.holding(folder) {
            Ok(None) => return Ok(()),
            // What it does is not said: that may be the name of a tool of the player.
            Ok(Some(holding)) => format!(
                "the Instance is in use by another job (process {}); wait for it to end",
                holding.pid
            ),
            Err(doubt) => format!("the Instance seems to be in use: {}", doubt.summary),
        };
        Err(Failure::refused(why))
    }

    /// What starts programs.
    ///
    /// # Errors
    ///
    /// A refusal when this program starts none.
    pub fn programs(&self) -> Result<&dyn Programs, Failure> {
        self.programs
            .as_deref()
            .ok_or_else(|| Failure::refused("this program starts no other programs"))
    }

    /// The locks of the Instances.
    ///
    /// # Errors
    ///
    /// A refusal when this program has none.
    pub fn locks(&self) -> Result<&dyn InstanceLocks, Failure> {
        self.locks
            .as_deref()
            .ok_or_else(|| Failure::refused("this program cannot lock an Instance"))
    }

    /// What starts the engines that are programs of their own.
    ///
    /// # Errors
    ///
    /// A refusal when this program starts none.
    pub fn engines(&self) -> Result<&dyn Engines, Failure> {
        self.engines
            .as_deref()
            .ok_or_else(|| Failure::refused("this program starts no engines"))
    }

    /// What fetches files.
    ///
    /// # Errors
    ///
    /// A refusal when this program fetches none.
    pub fn fetcher(&self) -> Result<&dyn Fetches, Failure> {
        self.fetcher
            .as_deref()
            .ok_or_else(|| Failure::refused("this program downloads no files"))
    }

    /// Where the API key of Nexus Mods is.
    ///
    /// # Errors
    ///
    /// A refusal when this program knows of none.
    pub fn nexus_keys(&self) -> Result<&dyn NexusKeys, Failure> {
        self.nexus_keys
            .as_deref()
            .ok_or_else(|| Failure::refused("this program has no place for a Nexus API key"))
    }

    /// The stores that sold the game.
    ///
    /// # Errors
    ///
    /// A refusal when this program reaches none, or this machine has no folder for the settings.
    pub fn stores(&self) -> Result<&dyn Stores, Failure> {
        self.stores.as_deref().ok_or_else(|| {
            Failure::refused("this program has no place to keep a sign-in to a store")
        })
    }
}

#[cfg(test)]
mod tests {
    use nvbase_fetch::{FetchRequest, ScriptedFetcher, Step, TempFile};
    use nvbase_jobs::{CancelToken, FailureKind, NoProgress};
    use raul_core::instance_lock::stop::Holding;

    use super::*;
    use crate::instance::tests::held_by;

    fn instance(name: &str) -> KnownInstance {
        KnownInstance {
            name: name.to_owned(),
            folder: PathBuf::from(format!("/i/{name}")),
        }
    }

    fn env(names: &[&str], current: Option<&str>) -> Env {
        Env {
            instances: names.iter().map(|n| instance(n)).collect(),
            current_instance: current.map(str::to_owned),
            ..Env::default()
        }
    }

    #[test]
    fn a_name_picks_the_instance_of_that_name() {
        let env = env(&["a", "b"], Some("a"));
        assert_eq!(env.resolve_instance(Some("b")).unwrap(), &instance("b"));
    }

    #[test]
    fn a_name_that_is_not_known_is_a_refusal_that_lists_the_known_ones() {
        let env = env(&["a", "b"], None);
        assert_eq!(
            env.resolve_instance(Some("c")).unwrap_err(),
            Failure::refused("no Instance is called `c` (known: a, b)")
        );
        assert_eq!(
            Env::default().resolve_instance(Some("c")).unwrap_err(),
            Failure::refused("no Instance is called `c` (known: none)")
        );
    }

    #[test]
    fn without_a_name_the_current_instance_is_used_even_when_there_are_several() {
        let env = env(&["a", "b"], Some("b"));
        assert_eq!(env.resolve_instance(None).unwrap(), &instance("b"));
    }

    #[test]
    fn a_current_instance_that_is_not_in_the_list_is_a_refusal() {
        let env = env(&["a"], Some("z"));
        assert_eq!(
            env.resolve_instance(None).unwrap_err(),
            Failure::refused("the current Instance `z` is not known (known: a)")
        );
    }

    #[test]
    fn without_a_name_and_no_current_the_only_instance_is_used() {
        assert_eq!(
            env(&["a"], None).resolve_instance(None).unwrap(),
            &instance("a")
        );
    }

    #[test]
    fn several_instances_and_no_name_is_a_refusal() {
        assert_eq!(
            env(&["a", "b"], None).resolve_instance(None).unwrap_err(),
            Failure::refused("there are several Instances (a, b); name one with --instance")
        );
    }

    #[test]
    fn no_instance_says_why_by_what_the_settings_were() {
        let mut env = Env::default();
        assert_eq!(
            env.resolve_instance(None).unwrap_err(),
            Failure::refused("no Instance is set up: this machine has no settings file")
        );
        env.settings_file = Some(PathBuf::from("/c/config.toml"));
        assert!(
            env.resolve_instance(None)
                .unwrap_err()
                .summary
                .contains("`raul setup` makes one")
        );
        env.settings_problem = Some("not valid".to_owned());
        assert_eq!(
            env.resolve_instance(None).unwrap_err(),
            Failure::refused("no Instance is set up: the settings cannot be read: not valid")
        );
    }

    #[test]
    fn a_program_without_locks_programs_or_a_network_says_so() {
        let env = Env::default();
        let failure = env.lock(Path::new("/i"), "x").err().unwrap();
        assert!(failure.summary.contains("cannot lock an Instance"));
        let failure = env.is_free(Path::new("/i")).unwrap_err();
        assert!(failure.summary.contains("cannot lock an Instance"));
        let failure = env.programs().err().unwrap();
        assert!(failure.summary.contains("starts no other programs"));
        let failure = env.engines().err().unwrap();
        assert!(failure.summary.contains("starts no engines"));
        let failure = env.fetcher().err().unwrap();
        assert!(failure.summary.contains("downloads no files"));
        let failure = env.nexus_keys().err().unwrap();
        assert!(failure.summary.contains("no place for a Nexus API key"));
    }

    /// Locks that say who holds an Instance by the name of its folder, and that nobody may take.
    #[derive(Debug)]
    struct Told;

    impl InstanceLocks for Told {
        fn lock(&self, _: &Path, _: &str) -> Result<Box<dyn Held>, Failure> {
            panic!("a question takes no lock")
        }

        fn holding(&self, folder: &Path) -> Result<Option<Holding>, Failure> {
            match folder.to_str() {
                Some("other") => Ok(Some(held_by(0, "run Some Tool"))),
                Some("doubt") => Err(Failure::failed("made-up doubt")),
                _ => Ok(None),
            }
        }
    }

    #[test]
    fn whether_an_instance_is_free_is_asked_without_its_lock() {
        let env = Env {
            locks: Some(Arc::new(Told)),
            ..Env::default()
        };
        let why = |folder: &str| {
            let failure = env.is_free(Path::new(folder)).unwrap_err();
            assert_eq!(failure.kind, FailureKind::Refused);
            failure.summary
        };
        assert_eq!(env.is_free(Path::new("free")), Ok(()));
        assert_eq!(
            why("other"),
            "the Instance is in use by another job (process 0); wait for it to end"
        );
        assert_eq!(
            why("doubt"),
            "the Instance seems to be in use: made-up doubt"
        );
    }

    #[test]
    fn a_job_fetches_with_what_the_program_put_in() {
        let script = Arc::new(ScriptedFetcher::new([Step::file("made up")]));
        let env = Env {
            fetcher: Some(script.clone()),
            ..Env::default()
        };
        let temp = tempfile::tempdir().unwrap();
        let mut file = TempFile::create(&temp.path().join("list")).unwrap();
        let request = FetchRequest::new("https://example.invalid/list".parse().unwrap(), 100);
        let done = env
            .clone()
            .fetcher()
            .unwrap()
            .fetch(&request, &mut file, &mut NoProgress, &CancelToken::new())
            .unwrap();
        assert_eq!(done.bytes, 7);
        assert_eq!(script.asked(), [request]);
    }
}
