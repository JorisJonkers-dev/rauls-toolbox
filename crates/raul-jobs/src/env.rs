// SPDX-License-Identifier: GPL-3.0-only

//! What the jobs may read of the machine they run on, as plain values: where Raul's settings file is, which game
//! folders and Instances the settings name, and which Instance and Profile are current. A face builds one `Env` when
//! the program starts and passes it to [`crate::registry`]; no entry reads the environment or the disk for it.
//!
//! A job takes an Instance and a Profile by name. [`Env::resolve_instance`] and [`Env::resolve_profile`] turn the
//! name (or its absence) into a folder, with no disk access.

use std::path::PathBuf;

use nvbase_jobs::Failure;
use nvplay_install::Places;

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
    /// The name of the current Profile, which a job uses when it is not told one. None leaves the choice to the
    /// Instance: its active Profile, or the only one it has.
    pub current_profile: Option<String>,
    /// The folder of the run logs, which `logs` reads. None in a program that must not look.
    pub logs: Option<PathBuf>,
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
            (Some(problem), _) => format!("no Instance is set up: the settings cannot be read: {problem}"),
            (None, Some(_)) => {
                "no Instance is set up: `storage.root` is not set in the settings (see `raul-legacy config`)".to_owned()
            }
            (None, None) => "no Instance is set up: this machine has no settings file".to_owned(),
        }
    }

    /// The Profile a job works on: the one called `name`, or without a name the current one, or none, which leaves
    /// the choice to the Instance.
    #[must_use]
    pub fn resolve_profile(&self, name: Option<&str>) -> Option<String> {
        name.map(str::to_owned)
            .or_else(|| self.current_profile.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                .contains("`storage.root` is not set")
        );
        env.settings_problem = Some("not valid".to_owned());
        assert_eq!(
            env.resolve_instance(None).unwrap_err(),
            Failure::refused("no Instance is set up: the settings cannot be read: not valid")
        );
    }

    #[test]
    fn a_profile_by_name_wins_over_the_current_one_and_none_is_left_to_the_instance() {
        let mut env = Env::default();
        assert_eq!(env.resolve_profile(None), None);
        env.current_profile = Some("Main".to_owned());
        assert_eq!(env.resolve_profile(None).as_deref(), Some("Main"));
        assert_eq!(env.resolve_profile(Some("Alt")).as_deref(), Some("Alt"));
    }
}
