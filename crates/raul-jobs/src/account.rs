// SPDX-License-Identifier: GPL-3.0-only

//! The accounts that Raul uses: `raul account`. Here is the API key of Nexus Mods; the accounts of the stores are in
//! [`store`]. The key comes from standard input, from the environment or from a field of the window, never from the command
//! line or a request, and nothing here ever says it: no outcome, no plan, no message and no log.

mod asking;
mod copies;
mod store;

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{Failure, Outcome};
use raul_core::nexus::fetched::FetchedTransport;
use raul_core::nexus::redact::redact;
use raul_core::nexus::{
    Identity, KeyError, KeySource, NexusApi, NexusClient, NexusError, Secret, key,
};
use raul_job::{ChangingEntry, Entry, Face, Faces, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::env::Env;
use crate::family::Family;
use crate::instance::clean;

pub use asking::Answers;
pub(crate) use store::{Beside, before_start, login_for_window};

const PAGE: &str = "nexus-key";

/// The variable that holds a key instead of a saved one.
const VARIABLE: &str = key::ENV_VAR;

/// Where a key is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum KeyPlace {
    /// The variable `NEXUS_API_KEY` in the environment.
    Environment,
    /// The keyring of the system.
    Keyring,
    /// A file in the folder of the settings that only the person can read.
    File,
}

impl KeyPlace {
    fn of(source: KeySource) -> Self {
        match source {
            KeySource::Env => Self::Environment,
            KeySource::Keyring => Self::Keyring,
            KeySource::File => Self::File,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::Environment => "the variable NEXUS_API_KEY",
            Self::Keyring => "the keyring of the system",
            Self::File => "a file beside the settings that only you can read",
        }
    }
}

/// What the commands of `account nexus-key` are asked: nothing. The key itself is no parameter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct NexusKeyRequest {}

/// A key of Nexus Mods that the player typed into the window. It is hidden from the moment that it is read: no `Debug`
/// output has it, and what is not even a text is told as a wrong key and not repeated.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "Value")]
pub struct TypedKey(Result<Secret, KeyError>);

impl From<Value> for TypedKey {
    fn from(typed: Value) -> Self {
        Self(Secret::new(typed.as_str().unwrap_or_default()))
    }
}

/// What `account nexus-key set` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NexusKeySaved {
    /// Where the key is that Raul uses now. It is the environment when a variable is set there, which comes before the
    /// key that was saved.
    pub used: KeyPlace,
}

/// What `account nexus-key clear` is about to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Clearing {
    /// Where a key was found.
    found: Option<KeyPlace>,
}

/// What `account nexus-key clear` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NexusKeyCleared {
    /// Whether there was a saved key.
    pub removed: bool,
    /// Whether Raul still has a key, because one is in the environment.
    pub still_in_environment: bool,
}

/// What Nexus Mods says to the key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NexusKeyStatus {
    /// Where the key is. None when there is none.
    pub place: Option<KeyPlace>,
    /// Whether Nexus Mods takes the key.
    pub accepted: bool,
    /// The account that the key belongs to.
    pub account: Option<NexusAccount>,
}

/// An account of Nexus Mods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NexusAccount {
    /// Its name.
    pub name: String,
    /// Whether it is a Premium account, for which Raul can download files.
    pub premium: bool,
    /// Whether it is a Supporter account.
    pub supporter: bool,
}

impl NexusKeySaved {
    fn text(&self) -> String {
        let place = match self.used {
            KeyPlace::Environment => format!(
                "the key is saved, but {VARIABLE} is set in the environment and is used instead"
            ),
            place => format!("the key is saved in {}", place.words()),
        };
        format!("{place}. Check it with `raul account nexus-key status`")
    }
}

impl NexusKeyCleared {
    fn text(&self) -> String {
        let done = if self.removed {
            "the saved key is removed"
        } else {
            "there was no saved key"
        };
        if self.still_in_environment {
            format!("{done}. {VARIABLE} is still set in the environment; take it out there")
        } else {
            done.to_owned()
        }
    }
}

impl NexusKeyStatus {
    fn text(&self) -> String {
        let Some(place) = self.place else {
            return "there is no Nexus API key. Save one with `raul account nexus-key set`, which reads it from \
                    standard input"
                .to_owned();
        };
        let Some(account) = &self.account else {
            return format!(
                "Nexus Mods does not take the key in {}. Make a new one on the page of your account there, and save it \
                 with `raul account nexus-key set`",
                place.words()
            );
        };
        let kind = if account.premium {
            "a Premium account"
        } else {
            "no Premium account, so files are downloaded by hand"
        };
        format!(
            "Nexus Mods takes the key in {}\nit belongs to {}, {kind}",
            place.words(),
            account.name
        )
    }

    fn verdict(&self) -> Verdict {
        if self.accepted {
            Verdict::Clean
        } else {
            Verdict::Problem
        }
    }
}

/// The file that remembers the name of the account that a key belonged to, for the window.
fn remembered(env: &Env) -> Option<PathBuf> {
    Some(env.settings_file.as_ref()?.with_file_name("settings.toml"))
}

/// Forgets the name of the account: another key may belong to another one. `done` is what happened to the key by then.
fn forget(env: &Env, done: &str) -> Result<(), Failure> {
    remembered(env).map_or(Ok(()), |file| {
        Identity::forget(&file).map_err(|error| {
            Failure::failed(format!(
                "the key is {done}, but the name of the account of the key before is still in the settings: {error}"
            ))
        })
    })
}

/// Saves `key`. `again` says how to give another one when this one is none.
fn save(env: &Env, key: Result<Secret, KeyError>, again: &str) -> Result<NexusKeySaved, Failure> {
    let keys = env.nexus_keys()?;
    let key = key.map_err(|error| match error {
        KeyError::Invalid(why) => Failure::invalid(format!("{why}, so nothing was saved. {again}")),
        KeyError::Unavailable(why) => Failure::failed(format!("{why}, so nothing was saved")),
    })?;
    keys.set(key)?;
    forget(env, "saved")?;
    let used = keys.find()?.map(|(_, source)| KeyPlace::of(source));
    let used =
        used.ok_or_else(|| Failure::failed("the key was saved, and is not there any more"))?;
    Ok(NexusKeySaved { used })
}

/// What a removal would do. A place that holds something that is no key can be cleared as well, so a failure to read it
/// is no reason to stop.
fn clearing(env: &Env) -> Result<Planned<Clearing>, Failure> {
    let found = env
        .nexus_keys()?
        .find()
        .map(|found| found.map(|(_, source)| KeyPlace::of(source)));
    let mut changes = match &found {
        Ok(None) => Vec::new(),
        Ok(Some(KeyPlace::Environment)) => vec![format!(
            "remove the saved Nexus API key, if there is one. {VARIABLE} in the environment stays"
        )],
        Ok(Some(place)) => vec![format!("remove the Nexus API key from {}", place.words())],
        Err(why) => vec![format!("remove the Nexus API key ({why})")],
    };
    if remembered(env).is_some_and(|file| Identity::load(&file).is_some()) {
        changes.push("forget the name of the account that the window remembers".to_owned());
    }
    Ok(Planned {
        changes,
        data: Clearing {
            found: found.unwrap_or_default(),
        },
    })
}

fn clear(env: &Env) -> Result<NexusKeyCleared, Failure> {
    let keys = env.nexus_keys()?;
    let removed = keys.clear()?;
    let left = keys.find().ok().flatten();
    forget(env, "removed")?;
    Ok(NexusKeyCleared {
        removed,
        still_in_environment: left.is_some(),
    })
}

fn status(env: &Env) -> Result<NexusKeyStatus, Failure> {
    let Some((key, source)) = env.nexus_keys()?.find()? else {
        return Ok(NexusKeyStatus {
            place: None,
            accepted: false,
            account: None,
        });
    };
    let place = KeyPlace::of(source);
    let transport = FetchedTransport::new(env.fetcher()?);
    let client = NexusClient::new(transport, key.clone(), env!("CARGO_PKG_VERSION"));
    let account = match client.validate() {
        Ok(who) => Some(NexusAccount {
            name: who.name,
            premium: who.is_premium,
            supporter: who.is_supporter,
        }),
        Err(NexusError::Unauthorized) => None,
        Err(error) => {
            return Err(Failure::failed(format!(
                "there is a key in {}, but Nexus Mods could not be asked about it: {}",
                place.words(),
                redact(&error.to_string(), Some(&key))
            )));
        }
    };
    Ok(NexusKeyStatus {
        place: Some(place),
        accepted: account.is_some(),
        account,
    })
}

const SET_HELP: &str = "Saves your API key of Nexus Mods, which you make on the page of your account there. The key is \
the first line of standard input: paste it when the command asks, or give it with `raul account nexus-key set < file`. \
It is never an argument, because other programs can read those. It is kept in the keyring of macOS or Windows, and on \
Linux in a file beside the settings that only you can read. An earlier key is replaced. The variable NEXUS_API_KEY, when \
it is set, is used instead of a saved key.";

const CLEAR_HELP: &str = "Removes the saved API key of Nexus Mods from the keyring and from the file beside the \
settings. The command asks first; --yes does not ask and --dry-run only shows. The key itself still works until you \
revoke it on the page of your account at Nexus Mods. The variable NEXUS_API_KEY is not Raul's to change.";

const STATUS_HELP: &str = "Says where the API key of Nexus Mods is, and asks Nexus Mods whether it takes the key and \
which account it belongs to. The key itself is never shown. Exit code 1 when there is no key or it is not taken, and 4 \
when Nexus Mods cannot be asked.";

/// The faces of the person. A tool server learns nothing about the account of a player.
const PERSON: Faces = Faces::only(Face::Cli).with(Face::Window);

/// The command that saves a key.
const SET: &[&str] = &["account", "nexus-key", "set"];

/// `account nexus-key set` for the window, which hands `key` over beside the request. The job is in no registry, so no
/// face finds it or can ask for it with a request.
pub(crate) fn set_typed(env: &Env, key: TypedKey) -> Result<Arc<dyn Job>, SpecError> {
    let again = "Copy the whole key from the page of your account at Nexus Mods";
    set(env, move || key.0.clone(), again)
}

/// `account nexus-key set`, with the key that `typed` reads. It has no plan: a question needs standard input, and that
/// is where the key comes from.
fn set(
    env: &Env,
    typed: impl Fn() -> Result<Secret, KeyError> + Send + Sync + 'static,
    again: &'static str,
) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<NexusKeyRequest, NexusKeySaved>(
        SET,
        "Save the API key of Nexus Mods.",
        SET_HELP,
        PAGE,
    )
    .faces(Faces::only(Face::Cli))
    .changes(true)
    .no_plan("the key comes from standard input, where a question would be answered")
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |_request: NexusKeyRequest, _progress, _cancel| {
            Outcome::from_result(save(&env, typed(), again))
        },
        NexusKeySaved::text,
        clean,
    )))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    let clear_spec = JobSpec::of::<NexusKeyRequest, NexusKeyCleared>(
        &["account", "nexus-key", "clear"],
        "Remove the saved API key of Nexus Mods.",
        CLEAR_HELP,
        PAGE,
    )
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let status_spec = JobSpec::of::<NexusKeyRequest, NexusKeyStatus>(
        &["account", "nexus-key", "status"],
        "Check the API key of Nexus Mods.",
        STATUS_HELP,
        PAGE,
    )
    .faces(PERSON)
    .finish()?;
    let again = "Give the key on standard input: `raul account nexus-key set < file`";
    let (for_plan, for_clear, for_status) = (env.clone(), env.clone(), env.clone());
    let family = Family::new().group(&["account"], "Set and check the accounts that Raul uses.");
    Ok(store::jobs(env, family)?
        .group(
            &["account", "nexus-key"],
            "The API key with which Raul asks Nexus Mods.",
        )
        .job(set(env, key::typed, again)?)
        .job(Arc::new(ChangingEntry::new(
            clear_spec,
            move |_request: &NexusKeyRequest, _progress, _cancel| {
                Outcome::from_result(clearing(&for_plan))
            },
            move |_request: NexusKeyRequest, _planned: Clearing, _progress, _cancel| {
                Outcome::from_result(clear(&for_clear))
            },
            NexusKeyCleared::text,
            clean,
        )))
        .job(Arc::new(Entry::new(
            status_spec,
            move |_request: NexusKeyRequest, _progress, _cancel| {
                Outcome::from_result(status(&for_status))
            },
            NexusKeyStatus::text,
            NexusKeyStatus::verdict,
        ))))
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use nvbase_fetch::{FetchError, ScriptedFetcher, Step};
    use nvbase_jobs::{CancelToken, FailureKind, NoProgress};
    use serde_json::json;

    use super::*;
    use crate::instance::tests::World;
    use crate::runner::{RunEvent, RunResult, Runner, StartError};
    use crate::seams::NexusKeys;

    const KEY: &str = "made-up-key-0123";
    const WHO: &str =
        r#"{"user_id":3,"name":"Made Up","key":"made-up-key-0123","is_premium":false}"#;

    /// Keys in memory: one from the environment and one that is saved.
    #[derive(Debug, Default)]
    struct Keys {
        variable: Option<Secret>,
        saved: Mutex<Option<Secret>>,
        broken: bool,
    }

    impl NexusKeys for Keys {
        fn find(&self) -> Result<Option<(Secret, KeySource)>, Failure> {
            if self.broken {
                return Err(Failure::refused("the place holds no key"));
            }
            if let Some(key) = &self.variable {
                return Ok(Some((key.clone(), KeySource::Env)));
            }
            let saved = self.saved.lock().unwrap().clone();
            Ok(saved.map(|key| (key, KeySource::File)))
        }

        fn set(&self, key: Secret) -> Result<(), Failure> {
            *self.saved.lock().unwrap() = Some(key);
            Ok(())
        }

        fn clear(&self) -> Result<bool, Failure> {
            Ok(self.saved.lock().unwrap().take().is_some())
        }
    }

    fn world(keys: Keys, answers: impl IntoIterator<Item = Step>) -> World {
        let mut world = World::empty();
        world.env.nexus_keys = Some(Arc::new(keys));
        world.env.fetcher = Some(Arc::new(ScriptedFetcher::new(answers)));
        let settings = world.root().join("settings.toml");
        let old = "user_name = \"Old\"\nis_premium = true\nvalidated_at = 1\n";
        std::fs::write(settings, format!("# mine\n\n[nexus]\n{old}")).unwrap();
        world.env.settings_file = Some(world.root().join("config.toml"));
        world
    }

    fn holding(key: &str) -> Keys {
        Keys {
            saved: Mutex::new(Secret::new(key).ok()),
            ..Keys::default()
        }
    }

    fn typed(world: &World, line: &'static str) -> Outcome<raul_job::Done, Failure> {
        let job = set(&world.env, move || Secret::new(line), "Again").unwrap();
        job.run(json!({}), &mut NoProgress, &CancelToken::new())
    }

    fn settings(world: &World) -> String {
        std::fs::read_to_string(world.root().join("settings.toml")).unwrap()
    }

    #[test]
    fn a_typed_key_is_saved_and_said_nowhere() {
        let world = world(holding("older"), []);
        let Outcome::Completed(done) = typed(&world, KEY) else {
            panic!("the key was not saved");
        };
        assert_eq!(done.value, json!({"used": "file"}));
        assert!(!done.text.contains(KEY), "{}", done.text);
        let (key, _) = world.env.nexus_keys().unwrap().find().unwrap().unwrap();
        assert_eq!(key.expose(), KEY);
        assert_eq!(settings(&world), "# mine\n\n[nexus]\n");
        assert!(!format!("{:?}", world.env).contains(KEY));
        let job = set(&world.env, || Secret::new(KEY), "Again").unwrap();
        assert_eq!(job.spec().faces, Faces::only(Face::Cli));
        assert_eq!(job.spec().params.len(), 0, "the key is no parameter");
    }

    /// Everything that a window gets and may keep of a save: the events, and what `Debug` says of what it holds.
    fn from_the_window(world: &World, message: &serde_json::Value) -> (Vec<RunEvent>, String) {
        let key: TypedKey = serde_json::from_value(message.clone()).unwrap();
        let runner = Runner::over(&world.env).unwrap();
        let held = format!("{key:?} {runner:?}");
        let handle = runner.save_nexus_key(key).unwrap();
        assert_eq!(handle.job(), "account_nexus_key_set");
        assert!(handle.writes());
        let running = format!("{handle:?}");
        let events = handle.finish();
        let sent = serde_json::to_string(&events).unwrap();
        let said = format!("{held} {running} {events:?} {sent}");
        (events, said)
    }

    #[test]
    fn a_key_from_the_window_is_saved_and_no_event_and_no_debug_output_has_it() {
        let world = world(holding("older"), []);
        let (events, said) = from_the_window(&world, &json!(format!(" {KEY}\n")));
        let started = RunEvent::Started {
            job: "account_nexus_key_set".to_owned(),
            changes: true,
        };
        assert_eq!(events[0], started);
        let Some(RunEvent::Finished {
            result: RunResult::Completed { value, .. },
        }) = events.last()
        else {
            panic!("the key was not saved: {events:?}");
        };
        assert_eq!(*value, json!({"used": "file"}));
        assert!(!said.contains(KEY), "{said}");
        let (key, _) = world.env.nexus_keys().unwrap().find().unwrap().unwrap();
        assert_eq!(key.expose(), KEY);
        assert_eq!(settings(&world), "# mine\n\n[nexus]\n");
    }

    #[test]
    fn what_the_window_sends_and_is_no_key_is_refused_without_repeating_it() {
        let world = world(holding("older"), []);
        for (message, quoted) in [
            (json!("two words"), "two words"),
            (json!(["a", "made-up-list"]), "made-up-list"),
            (json!(123_456_789), "123456789"),
        ] {
            let (events, said) = from_the_window(&world, &message);
            let Some(RunEvent::Finished {
                result:
                    RunResult::Failed {
                        failure,
                        exit_code: 5,
                    },
            }) = events.last()
            else {
                panic!("that is no key: {events:?}");
            };
            assert!(failure.summary.contains("nothing was saved"), "{failure}");
            assert!(!failure.summary.contains("raul account"), "{failure}");
            assert!(!said.contains(quoted), "{said}");
        }
        let (key, _) = world.env.nexus_keys().unwrap().find().unwrap().unwrap();
        assert_eq!(key.expose(), "older");
    }

    #[test]
    fn no_request_of_the_window_can_carry_a_key() {
        let world = world(holding("older"), []);
        let runner = Runner::over(&world.env).unwrap();
        for request in [json!({}), json!({"key": KEY})] {
            let refused = runner.start("account_nexus_key_set", &request).unwrap_err();
            let unknown = StartError::UnknownJob("account_nexus_key_set".to_owned());
            assert_eq!(refused, unknown);
            assert!(!refused.to_string().contains(KEY));
        }
        // One that has jobs and no machine saves nothing.
        let registry = raul_job::Registry::new(vec![], vec![]).unwrap();
        let key = TypedKey::from(json!(KEY));
        let refused = Runner::new(Arc::new(registry)).save_nexus_key(key);
        assert!(matches!(refused, Err(StartError::UnknownJob(_))));
    }

    #[test]
    fn what_is_no_key_is_refused_without_repeating_it_and_the_old_one_stays() {
        let world = world(holding("older"), []);
        let Outcome::Failed(failure) = typed(&world, "two words") else {
            panic!("that is no key");
        };
        assert_eq!(failure.kind, FailureKind::Invalid);
        assert!(!failure.summary.contains("two words"), "{failure}");
        let (key, _) = world.env.nexus_keys().unwrap().find().unwrap().unwrap();
        assert_eq!(key.expose(), "older");
    }

    #[test]
    fn a_key_in_the_environment_comes_first_and_is_never_removed() {
        let keys = Keys {
            variable: Secret::new("from-the-variable").ok(),
            ..holding(KEY)
        };
        let world = world(keys, []);
        let Outcome::Completed(done) = typed(&world, KEY) else {
            panic!("the key was not saved");
        };
        assert!(done.text.contains("is used instead"), "{}", done.text);
        let done = world.ok(&["account", "nexus-key", "clear"], json!({}));
        assert_eq!(
            done.value,
            json!({"removed": true, "still_in_environment": true})
        );
        assert!(done.text.contains(VARIABLE), "{}", done.text);
    }

    #[test]
    fn a_saved_key_is_removed_with_a_plan_and_so_is_one_that_cannot_be_read() {
        let clear = ["account", "nexus-key", "clear"];
        let some = world(holding(KEY), []);
        let plan = some.plan(&clear, json!({}));
        assert_eq!(plan.changes.len(), 2, "the key and the name of its account");
        assert!(!format!("{plan:?}").contains(KEY));
        some.ok(&clear, json!({}));
        assert_eq!(settings(&some), "# mine\n\n[nexus]\n");
        assert_eq!(some.plan(&clear, json!({})).changes.len(), 0);
        let broken = Keys {
            broken: true,
            ..holding(KEY)
        };
        let done = world(broken, []).ok(&clear, json!({}));
        assert_eq!(done.value["removed"], true);
    }

    #[test]
    fn the_status_says_who_the_key_belongs_to_and_never_the_key() {
        let status = ["account", "nexus-key", "status"];
        let good = world(holding(KEY), [Step::file(WHO)]);
        let done = good.ok(&status, json!({}));
        assert_eq!(done.value["account"]["name"], "Made Up");
        assert_eq!(done.value["place"], "file");
        assert!(done.text.contains("by hand"), "{}", done.text);
        assert!(!format!("{done:?}").contains(KEY), "{done:?}");

        let refused = world(holding(KEY), [Step::Fails(FetchError::Refused(401))]);
        let done = refused.ok(&status, json!({}));
        assert_eq!(
            (done.verdict, &done.value["accepted"]),
            (Verdict::Problem, &json!(false))
        );
        let none = world(Keys::default(), []).ok(&status, json!({}));
        assert_eq!(none.verdict, Verdict::Problem);
        assert!(none.text.contains("standard input"), "{}", none.text);

        let echoed = FetchError::Offline(format!("apikey: {KEY}"));
        let offline = world(holding(KEY), [Step::Fails(echoed)]);
        let Outcome::Failed(failure) = offline.run(&status, json!({})) else {
            panic!("nobody was asked");
        };
        assert_eq!(failure.kind, FailureKind::Failed);
        assert!(!failure.summary.contains(KEY), "{failure}");
    }
}
