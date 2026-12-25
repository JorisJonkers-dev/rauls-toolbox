// SPDX-License-Identifier: GPL-3.0-only

//! `raul config`: where the game copies are, and which Instance is the current one. The Instances are shown by name;
//! no other folder is a setting. The file is read again at each run, so that a program that stays open shows and
//! changes what is in it now.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::{Failure, Outcome};
use raul_core::config::{ConfigError, Key, SettingsText, check};
use raul_job::{ChangingEntry, Entry, Face, Faces, Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::config_file::{env_from, parse};
use crate::env::Env;
use crate::family::Family;
use crate::instance::clean;

const PAGE: &str = "game-discovery";

/// What a settings file starts with when `config set` makes it.
const NEW_FILE: &str = "schema_version = 1\n";

/// A setting of Raul.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Setting {
    /// The folder of the player's copy of Fallout: New Vegas.
    #[serde(rename = "game.newvegas")]
    NewVegas,
    /// The folder of the player's copy of Fallout 3.
    #[serde(rename = "game.fallout3")]
    Fallout3,
    /// The name of the current Instance, which a command works on when it is not told another.
    #[serde(rename = "instance")]
    Instance,
    /// Whether Raul makes a backup of the lists of a Profile by itself before it changes them: `on` or `off`.
    #[serde(rename = "backup.automatic")]
    AutomaticBackup,
}

impl Setting {
    const ALL: [Setting; 4] = [
        Setting::NewVegas,
        Setting::Fallout3,
        Setting::Instance,
        Setting::AutomaticBackup,
    ];

    fn name(self) -> &'static str {
        match self {
            Setting::NewVegas => "game.newvegas",
            Setting::Fallout3 => "game.fallout3",
            Setting::Instance => "instance",
            Setting::AutomaticBackup => "backup.automatic",
        }
    }

    /// The table and the key of the file.
    fn place(self) -> (&'static str, &'static str) {
        match self {
            Setting::NewVegas => ("game", "newvegas"),
            Setting::Fallout3 => ("game", "fallout3"),
            Setting::Instance => ("instances", "current"),
            Setting::AutomaticBackup => ("backup", "automatic"),
        }
    }
}

/// What `config list` is asked: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ConfigListRequest {}

/// What `config get` and `config unset` are asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigKeyRequest {
    /// The setting: `game.newvegas`, `game.fallout3`, `instance` or `backup.automatic`.
    pub key: Setting,
}

/// What `config set` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigSetRequest {
    /// The setting: `game.newvegas`, `game.fallout3`, `instance` or `backup.automatic`.
    pub key: Setting,
    /// The folder of the game, the name of the Instance, or `on` or `off`.
    pub value: String,
}

/// One setting and its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ConfigValue {
    /// The setting.
    pub key: Setting,
    /// Its value. None when it is not set.
    pub value: Option<String>,
}

/// An Instance that the settings know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ConfigInstance {
    /// Its name, as `--instance` takes it.
    pub name: String,
    /// Its folder.
    pub folder: String,
    /// Whether it is the current one, which a command works on when it is not told another.
    pub current: bool,
}

/// The settings of Raul.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ConfigList {
    /// The settings file. It need not be there yet.
    pub file: String,
    /// Every setting.
    pub settings: Vec<ConfigValue>,
    /// The Instances, by name.
    pub instances: Vec<ConfigInstance>,
}

/// A change to one setting. It is the plan of the change and also its outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConfigChange {
    /// The setting.
    pub key: Setting,
    /// The value before. None when it was not set.
    pub old: Option<String>,
    /// The value now. None when it is not set.
    pub new: Option<String>,
}

impl ConfigChange {
    fn line(&self) -> String {
        format!(
            "{}: {} -> {}",
            self.key.name(),
            shown(self.old.as_deref()),
            shown(self.new.as_deref())
        )
    }

    fn text(&self) -> String {
        if self.old == self.new {
            return format!(
                "nothing to change: {} is {}",
                self.key.name(),
                shown(self.new.as_deref())
            );
        }
        self.line()
    }
}

fn switch(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

fn shown(value: Option<&str>) -> &str {
    value.unwrap_or("(not set)")
}

pub(super) fn failure(error: &ConfigError) -> Failure {
    match error {
        ConfigError::WriteFailed(why) => Failure::failed(why.clone()),
        other => Failure::refused(other.to_string()),
    }
}

/// The settings file of `env`, as it is now.
fn read(env: &Env) -> Result<SettingsText, Failure> {
    let file = env.settings_file.as_deref().ok_or_else(|| {
        Failure::refused("this machine has no folder for the settings of Raul, so there are none")
    })?;
    SettingsText::read(file, NEW_FILE).map_err(|error| failure(&error))
}

/// What the settings in `text` mean: every value, and the Instances.
fn meaning(text: &SettingsText) -> Result<ConfigList, Failure> {
    let settings = parse(text.text())
        .map_err(|why| Failure::refused(format!("{}: {why}", text.file().display())))?;
    let env = env_from(&settings, None, None, None);
    let folder = |folder: &Path| folder.display().to_string();
    let value = |key| match key {
        Setting::NewVegas => settings.new_vegas.as_deref().map(folder),
        Setting::Fallout3 => settings.fallout3.as_deref().map(folder),
        Setting::Instance => env.current_instance.clone(),
        Setting::AutomaticBackup => Some(switch(env.automatic_backup).to_owned()),
    };
    Ok(ConfigList {
        file: folder(text.file()),
        settings: Setting::ALL
            .into_iter()
            .map(|key| ConfigValue {
                key,
                value: value(key),
            })
            .collect(),
        instances: env
            .instances
            .iter()
            .map(|instance| ConfigInstance {
                name: instance.name.clone(),
                folder: folder(&instance.folder),
                // As a command chooses it: the only Instance is the current one without a setting.
                current: env
                    .resolve_instance(None)
                    .is_ok_and(|current| current.name == instance.name),
            })
            .collect(),
    })
}

impl ConfigList {
    fn value(&self, key: Setting) -> Option<String> {
        self.settings
            .iter()
            .find(|setting| setting.key == key)
            .and_then(|setting| setting.value.clone())
    }

    fn text(&self) -> String {
        let mut lines = vec![format!("settings in {}", self.file)];
        for setting in &self.settings {
            let value = shown(setting.value.as_deref());
            lines.push(format!("  {} = {value}", setting.key.name()));
        }
        if self.instances.is_empty() {
            lines.push("no Instance yet; make one with `raul instance init`".to_owned());
        } else {
            lines.push("Instances (a star marks the current one)".to_owned());
        }
        for instance in &self.instances {
            let star = if instance.current { "*" } else { " " };
            lines.push(format!("  {star} {}  {}", instance.name, instance.folder));
        }
        lines.join("\n")
    }
}

/// `value` as the file holds it, when it may be the value of `key`.
fn checked(key: Setting, value: &str, now: &ConfigList) -> Result<toml::Value, Failure> {
    let of_game = match key {
        Setting::NewVegas => Key::GameNewVegas,
        Setting::Fallout3 => Key::GameFallout3,
        Setting::Instance => {
            let names: Vec<&str> = now
                .instances
                .iter()
                .map(|known| known.name.as_str())
                .collect();
            if names.contains(&value) {
                return Ok(toml::Value::String(value.to_owned()));
            }
            let known = if names.is_empty() {
                "there is none yet; make one with `raul instance init`".to_owned()
            } else {
                format!("the Instances are {}", names.join(", "))
            };
            return Err(Failure::refused(format!(
                "there is no Instance `{value}`; {known}"
            )));
        }
        Setting::AutomaticBackup => {
            return match value {
                "on" => Ok(toml::Value::Boolean(true)),
                "off" => Ok(toml::Value::Boolean(false)),
                _ => Err(Failure::refused(format!(
                    "backup.automatic is `on` or `off`, not `{value}`"
                ))),
            };
        }
    };
    let folder = check(of_game, Path::new(value)).map_err(Failure::refused)?;
    folder
        .to_str()
        .map(|folder| toml::Value::String(folder.to_owned()))
        .ok_or_else(|| Failure::refused(format!("{} is not valid Unicode", folder.display())))
}

/// The value of the file as [`meaning`] shows it.
fn as_shown(value: &toml::Value) -> String {
    match value {
        toml::Value::Boolean(on) => switch(*on).to_owned(),
        toml::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// Works out the change of `key` to `value`, or to nothing, and returns it with the text to write.
fn change(
    env: &Env,
    key: Setting,
    value: Option<&str>,
) -> Result<(ConfigChange, SettingsText), Failure> {
    let mut text = read(env)?;
    let before = meaning(&text)?;
    let value = value
        .map(|value| checked(key, value, &before))
        .transpose()?;
    let old = before.value(key);
    // The value that is there already may be one that no line of the file says, such as the Instance `default`.
    if value.is_none() || value.as_ref().map(as_shown) != old {
        let (table, name) = key.place();
        text.put(Some(table), name, value.as_ref())
            .map_err(|error| failure(&error))?;
    }
    let new = meaning(&text)?.value(key);
    Ok((ConfigChange { key, old, new }, text))
}

/// A job that changes one setting: `asked` is the setting and its new value.
fn changing<R>(env: &Env, spec: JobSpec, asked: fn(&R) -> (Setting, Option<&str>)) -> Arc<dyn Job>
where
    R: serde::de::DeserializeOwned + 'static,
{
    let (for_plan, for_apply) = (env.clone(), env.clone());
    Arc::new(ChangingEntry::new(
        spec,
        move |request: &R, _progress, _cancel| {
            let (key, value) = asked(request);
            Outcome::from_result(change(&for_plan, key, value).map(|(change, _)| Planned {
                changes: if change.old == change.new {
                    Vec::new()
                } else {
                    vec![change.line()]
                },
                data: change,
            }))
        },
        move |request: R, planned: ConfigChange, _progress, _cancel| {
            let (key, value) = asked(&request);
            Outcome::from_result(change(&for_apply, key, value).and_then(|(now, text)| {
                if now != planned {
                    return Err(Failure::refused(
                        "the plan is out of date: the settings changed since it was made. Nothing was done; make the \
                         plan again",
                    ));
                }
                text.write().map_err(|error| failure(&error))?;
                Ok(now)
            }))
        },
        ConfigChange::text,
        clean,
    ))
}

/// The faces that may change a setting: the person at the command line and in the window.
const PERSON: Faces = Faces::only(Face::Cli).with(Face::Window);

const LIST_HELP: &str = "Shows the settings file, every setting with its value, and the Instances with their folders. \
A star marks the current Instance, which a command works on when --instance does not name another. It reads only.";

const GET_HELP: &str = "Prints the value of one setting and nothing else, for a script. Nothing is printed when it is \
not set. The settings are game.newvegas and game.fallout3, the folders of your copies of the games; instance, the name \
of the current Instance; and backup.automatic, whether Raul makes a backup of the lists of a Profile by itself.";

const SET_HELP: &str = "Changes one setting. game.newvegas and game.fallout3 take the folder of your copy of that \
game, and a folder without that game is refused; instance takes the name of an Instance that `raul config list` shows; \
backup.automatic takes on or off, and is on when it is not set. \
The command shows the old and the new value and asks first; --yes does not ask and --dry-run only shows. Only the line \
of the setting changes in the file; your comments stay. Exit code 2 when the value is refused.";

const UNSET_HELP: &str = "Takes one setting out of the settings file. Nothing else is removed: a game copy and an \
Instance stay where they are. The command shows the old value and asks first; --yes does not ask and --dry-run only \
shows.";

/// Adds the jobs of `raul config` to `family`.
pub(super) fn jobs(env: &Env, family: Family) -> Result<Family, SpecError> {
    let list = JobSpec::of::<ConfigListRequest, ConfigList>(
        &["config", "list"],
        "Show the settings of Raul and the Instances.",
        LIST_HELP,
        PAGE,
    )
    .finish()?;
    let get = JobSpec::of::<ConfigKeyRequest, ConfigValue>(
        &["config", "get"],
        "Print one setting of Raul.",
        GET_HELP,
        PAGE,
    )
    .positional("key")
    .finish()?;
    let set = JobSpec::of::<ConfigSetRequest, ConfigChange>(
        &["config", "set"],
        "Change one setting of Raul.",
        SET_HELP,
        PAGE,
    )
    .positional("key")
    .positional("value")
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let unset = JobSpec::of::<ConfigKeyRequest, ConfigChange>(
        &["config", "unset"],
        "Take one setting of Raul out.",
        UNSET_HELP,
        PAGE,
    )
    .positional("key")
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let (for_list, for_get) = (env.clone(), env.clone());
    Ok(family
        .job(Arc::new(Entry::new(
            list,
            move |_request: ConfigListRequest, _progress, _cancel| {
                Outcome::from_result(read(&for_list).and_then(|text| meaning(&text)))
            },
            ConfigList::text,
            clean,
        )))
        .job(Arc::new(Entry::new(
            get,
            move |request: ConfigKeyRequest, _progress, _cancel| {
                Outcome::from_result(read(&for_get).and_then(|text| meaning(&text)).map(|list| {
                    ConfigValue {
                        key: request.key,
                        value: list.value(request.key),
                    }
                }))
            },
            |found: &ConfigValue| found.value.clone().unwrap_or_default(),
            clean,
        )))
        .job(changing(env, set, |request: &ConfigSetRequest| {
            (request.key, Some(&request.value))
        }))
        .job(changing(env, unset, |request: &ConfigKeyRequest| {
            (request.key, None)
        })))
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::FailureKind;
    use serde_json::json;

    use super::*;
    use crate::instance::tests::World;

    const TEXT: &str = "# my settings\nschema_version = 1\n\n[storage]\nroot = \"ROOT\"\n\n[instances.folders]\n\
                        modded = \"MODDED\" # the big one\n";

    /// A made-up machine with a settings file, which lists the Instance `modded` and has one in the storage folder.
    fn world() -> World {
        let mut world = World::empty();
        let file = world.root().join("config.toml");
        let folder =
            |name: &str| toml::Value::String(world.root().join(name).display().to_string());
        let text = TEXT
            .replace("\"ROOT\"", &folder("storage").to_string())
            .replace("\"MODDED\"", &folder("modded").to_string());
        std::fs::write(&file, text).unwrap();
        world.env.settings_file = Some(file);
        world
    }

    fn file(world: &World) -> String {
        std::fs::read_to_string(world.root().join("config.toml")).unwrap()
    }

    #[test]
    fn the_list_shows_every_setting_and_the_instances_by_name() {
        let world = world();
        let done = world.ok(&["config", "list"], json!({}));
        assert_eq!(done.value["settings"][0]["key"], "game.newvegas");
        assert_eq!(done.value["settings"][0]["value"], json!(null));
        assert_eq!(done.value["settings"][2]["value"], "default");
        let names: Vec<_> = done.value["instances"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| {
                (
                    one["name"].as_str().unwrap(),
                    one["current"].as_bool().unwrap(),
                )
            })
            .collect();
        assert_eq!(names, [("default", true), ("modded", false)]);
        assert!(
            done.text.contains("game.newvegas = (not set)"),
            "{}",
            done.text
        );
        assert!(done.text.contains("* default  "), "{}", done.text);
        assert!(!done.text.contains("storage.root"), "{}", done.text);
    }

    #[test]
    fn the_only_instance_is_the_current_one_without_a_setting() {
        let world = world();
        let current = |names: &[&str]| -> Vec<bool> {
            let folders = names.iter().map(|name| {
                let folder = world.root().join(name).display().to_string();
                format!("{name} = {}\n", toml::Value::String(folder))
            });
            let text = format!("[instances.folders]\n{}", folders.collect::<String>());
            std::fs::write(world.root().join("config.toml"), text).unwrap();
            let done = world.ok(&["config", "list"], json!({}));
            let instances = done.value["instances"].as_array().unwrap();
            instances
                .iter()
                .map(|one| one["current"].as_bool().unwrap())
                .collect()
        };
        assert_eq!(current(&["one"]), [true]);
        assert_eq!(
            current(&["one", "two"]),
            [false, false],
            "a command asks which"
        );
    }

    #[test]
    fn a_setting_is_set_with_a_plan_and_the_rest_of_the_file_stays() {
        let world = world();
        let before = file(&world);
        let request = json!({"key": "instance", "value": "modded"});
        let plan = world.plan(&["config", "set"], request.clone());
        assert_eq!(plan.changes, ["instance: default -> modded"]);
        let done = world.ok(&["config", "set"], request.clone());
        assert_eq!(done.text, "instance: default -> modded");
        assert_eq!(
            file(&world),
            format!("{before}\n[instances]\ncurrent = \"modded\"\n")
        );
        assert_eq!(world.plan(&["config", "set"], request).changes.len(), 0);
        let got = world.ok(&["config", "get"], json!({"key": "instance"}));
        assert_eq!(got.text, "modded");
        let done = world.ok(&["config", "unset"], json!({"key": "instance"}));
        assert_eq!(done.text, "instance: modded -> default");
        assert_eq!(file(&world), format!("{before}\n[instances]\n"));
    }

    #[test]
    fn the_backup_by_itself_is_on_until_it_is_turned_off() {
        let world = world();
        let before = file(&world);
        let get = |world: &World| {
            world
                .ok(&["config", "get"], json!({"key": "backup.automatic"}))
                .text
        };
        assert_eq!(get(&world), "on");
        let off = json!({"key": "backup.automatic", "value": "off"});
        let done = world.ok(&["config", "set"], off.clone());
        assert_eq!(done.text, "backup.automatic: on -> off");
        assert_eq!(
            file(&world),
            format!("{before}\n[backup]\nautomatic = false\n")
        );
        assert_eq!(world.plan(&["config", "set"], off).changes.len(), 0);
        let env = env_from(&parse(&file(&world)).unwrap(), None, None, None);
        assert!(!env.automatic_backup);
        world.ok(&["config", "unset"], json!({"key": "backup.automatic"}));
        assert_eq!(get(&world), "on");
        let why = world.refused(
            &["config", "set"],
            json!({"key": "backup.automatic", "value": "maybe"}),
        );
        assert_eq!(why, "backup.automatic is `on` or `off`, not `maybe`");
    }

    #[test]
    fn a_game_folder_is_kept_only_when_that_game_is_in_it() {
        let world = world();
        let game = world.game().display().to_string();
        let done = world.ok(
            &["config", "set"],
            json!({"key": "game.newvegas", "value": game}),
        );
        assert_eq!(done.value["new"], json!(game));
        let got = world.ok(&["config", "get"], json!({"key": "game.newvegas"}));
        assert_eq!(got.text, game);
        for (key, value) in [
            ("game.fallout3", game.as_str()),
            ("game.newvegas", world.root().to_str().unwrap()),
            ("game.newvegas", ""),
            ("instance", "nobody"),
        ] {
            world.refused(&["config", "set"], json!({"key": key, "value": value}));
        }
        let why = world.refused(
            &["config", "set"],
            json!({"key": "instance", "value": "nobody"}),
        );
        assert!(why.contains("the Instances are default, modded"), "{why}");
        let got = world.ok(&["config", "get"], json!({"key": "game.fallout3"}));
        assert_eq!((got.text.as_str(), &got.value["value"]), ("", &json!(null)));
    }

    #[test]
    fn a_plan_is_refused_when_the_setting_changed_since() {
        let world = world();
        let game = world.game().display().to_string();
        let plan = world.plan(
            &["config", "set"],
            json!({"key": "game.newvegas", "value": game}),
        );
        std::fs::write(
            world.root().join("config.toml"),
            "[game]\nnewvegas = \"/theirs\"\n",
        )
        .unwrap();
        assert!(world.out_of_date(&["config", "set"], plan));
        assert_eq!(file(&world), "[game]\nnewvegas = \"/theirs\"\n");
    }

    #[test]
    fn a_file_that_cannot_be_read_right_is_refused_and_stays() {
        let mut world = world();
        for text in ["not toml", "schema_version = 9\n", "[game]\nnewvegas = 3\n"] {
            std::fs::write(world.root().join("config.toml"), text).unwrap();
            for path in [["config", "list"], ["config", "unset"]] {
                let request = if path[1] == "list" {
                    json!({})
                } else {
                    json!({"key": "instance"})
                };
                world.refused(&path, request);
            }
            assert_eq!(file(&world), text);
        }
        world.env.settings_file = None;
        let why = world.refused(&["config", "list"], json!({}));
        assert!(why.contains("no folder for the settings"), "{why}");
        let refused = world.run(&["config", "get"], json!({"key": "storage.root"}));
        assert!(
            matches!(refused, Outcome::Failed(failure) if failure.kind == FailureKind::Invalid)
        );
    }
}
