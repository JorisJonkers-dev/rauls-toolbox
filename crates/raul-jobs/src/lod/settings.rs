// SPDX-License-Identifier: GPL-3.0-only

//! `raul lod settings`: what the LOD of a Profile is built with. The file is `raul-lod.toml` in the folder of the
//! Profile, and it holds only what was set.

use std::fmt::Write as _;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, ProgressSink};
use raul_drivers::lod::on_folder::ProfileLod;
use raul_drivers::lod::run_in_progress;
use raul_drivers::lod::settings::{
    self, Edit, Preview, Refusal, RefusalCode, SettingsDoc, catalogue,
};
use raul_job::{Entry, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{LodIn, PAGE, opened, read};
use crate::env::{Env, KnownInstance};
use crate::on_instance::{NamesInstance, on_instance_beside};

/// What `lod settings set` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsSetIn {
    /// The setting, such as `output.trees`. `raul lod settings show` lists them.
    pub key: String,
    /// The value: `true` or `false`, a number, or the names of a list. No value empties a list.
    #[serde(default)]
    pub value: Vec<String>,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
}

/// What `lod settings unset` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsUnsetIn {
    /// The setting that takes its default again.
    pub key: String,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
}

/// A request that changes the settings.
trait Edits: NamesInstance {
    /// The name of the Profile.
    fn profile(&self) -> Option<&str>;
}

macro_rules! names_a_profile {
    ($($request:ty),*) => {$(
        impl NamesInstance for $request {
            fn instance(&self) -> Option<&str> {
                self.instance.as_deref()
            }
        }

        impl Edits for $request {
            fn profile(&self) -> Option<&str> {
                self.profile.as_deref()
            }
        }
    )*};
}

names_a_profile!(LodIn, SettingsSetIn, SettingsUnsetIn);

/// The failure that a refusal of the settings is, with the same words.
fn refused(refusal: &Refusal) -> Failure {
    if refusal.code == RefusalCode::WriteFailed {
        Failure::failed(refusal.line())
    } else {
        Failure::refused(refusal.line())
    }
}

/// The settings that are not there unless somebody sets them.
const NONE_WHEN_UNSET: [&str; 3] = [
    "memory_cap_mib",
    "terrain.drop_under_water",
    "terrain.drop_unseen",
];

/// A value as a line shows it. Nothing set means that there is no limit and that every face is kept, and for the others
/// that the generator decides.
fn shown(key: &str, value: &Value) -> String {
    match value {
        Value::Null if NONE_WHEN_UNSET.contains(&key) => "(none)".to_owned(),
        Value::Null => "(decided at run time)".to_owned(),
        other => other.to_string(),
    }
}

fn default_of(key: &str) -> String {
    shown(key, &settings::default_value(key).unwrap_or(Value::Null))
}

/// What a change would do. It holds the values it found, so a plan is refused when they are other ones by the time it
/// is applied.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SettingsPlan {
    profile: String,
    preview: Preview,
}

impl SettingsPlan {
    fn lines(&self, edit: &Edit) -> Vec<String> {
        let mut lines: Vec<String> = self
            .preview
            .differences
            .iter()
            .map(|change| {
                let key = &change.key;
                match (&change.before, &change.after) {
                    (Some(before), Some(after)) => {
                        format!(
                            "change {key} from {} to {}",
                            shown(key, before),
                            shown(key, after)
                        )
                    }
                    (None, Some(after)) => {
                        format!(
                            "set {key} to {} (default {})",
                            shown(key, after),
                            default_of(key)
                        )
                    }
                    (Some(before), None) => format!(
                        "remove {key} = {}, which makes it {} again",
                        shown(key, before),
                        default_of(key)
                    ),
                    (None, None) => key.clone(),
                }
            })
            .collect();
        if lines.is_empty() {
            return lines;
        }
        if *edit == Edit::Reset {
            lines.push("keep the settings of now, for one `raul lod settings undo`".to_owned());
        }
        if self.preview.drops_restore_point {
            lines.push(
                "forget the settings that the last `raul lod settings reset` kept".to_owned(),
            );
        }
        lines
    }
}

fn text(document: &SettingsDoc) -> String {
    let mut text = String::new();
    match &document.change {
        Some(change) if change.changed => {
            let _ = writeln!(text, "changed {}", change.keys.join(", "));
            if let Some(point) = &document.restore_point {
                let _ = writeln!(
                    text,
                    "the settings of before are kept in {}; undo with `raul lod settings undo`",
                    point.display()
                );
            }
        }
        Some(_) => text.push_str("nothing to change\n"),
        None => {
            let _ = writeln!(text, "Profile `{}`:", document.profile);
            // The same setting of another terrain level has the same explanation, which is there once.
            let mut explained: Vec<&str> = Vec::new();
            for option in &document.options {
                let _ = writeln!(
                    text,
                    "{} {} = {}  (default {})",
                    if option.overridden { "*" } else { " " },
                    option.key,
                    shown(&option.key, &option.value),
                    shown(&option.key, &option.default)
                );
                if !explained.contains(&option.help.as_str()) {
                    explained.push(&option.help);
                    let _ = writeln!(text, "      {}. {}", option.label, option.help);
                }
            }
            text.push_str("  * is set in the file of the Profile\n");
            if document.restore_point.is_some() {
                text.push_str(
                    "  `raul lod settings undo` brings back what the last reset removed\n",
                );
            }
        }
    }
    if document.run_in_progress {
        let _ = writeln!(text, "{}", catalogue::RUN_IN_PROGRESS);
    }
    for warning in &document.warnings {
        let value = warning
            .value
            .as_ref()
            .map_or_else(String::new, |value| format!(" `{value}`"));
        let _ = writeln!(text, "warning: {}{value}: {}", warning.key, warning.what);
    }
    text
}

fn change(
    instance: &KnownInstance,
    edit: &Edit,
    plan: &SettingsPlan,
) -> Result<SettingsDoc, Failure> {
    let profile =
        ProfileLod::open(&instance.folder, Some(&plan.profile)).map_err(Failure::refused)?;
    let done = || {
        let at = profile.settings()?;
        // A plan without a line was not shown to anybody, so it writes nothing either.
        if plan.lines(edit).is_empty() {
            let mut document = profile.settings_document(None)?;
            document.change = Some(settings::Change {
                action: match edit {
                    Edit::Set { .. } => settings::ChangeAction::Set,
                    Edit::Unset { .. } => settings::ChangeAction::Unset,
                    Edit::Reset => settings::ChangeAction::Reset,
                    Edit::Undo => settings::ChangeAction::Undo,
                },
                keys: Vec::new(),
                changed: false,
                dry_run: false,
                file_removed: !document.exists,
                restore_point: document.restore_point.clone(),
            });
            return Ok(document);
        }
        let change = match edit {
            Edit::Set { key, words } => {
                settings::set(&at, key, &settings::parse_value(key, words)?)
            }
            Edit::Unset { key } => settings::unset(&at, key),
            Edit::Reset => settings::reset(&at, false),
            Edit::Undo => settings::undo(&at),
        }?;
        profile.settings_document(Some(change))
    };
    done().map_err(|refusal: Refusal| refused(&refusal))
}

/// Whether the LOD of the Profile is being made. That run read its settings when it began, so a change of them is one for
/// the next run and does not have to wait.
fn run_goes(instance: &KnownInstance, request: &Value) -> bool {
    let profile = request.get("profile").and_then(Value::as_str);
    ProfileLod::open(&instance.folder, profile)
        .is_ok_and(|open| run_in_progress(&instance.folder, open.profile()))
}

/// A job that changes the settings.
fn changing<R>(
    env: &Env,
    verb: &str,
    summary: &str,
    help: &str,
    places: &[&str],
    edit: fn(&R) -> Edit,
) -> Result<Arc<dyn Job>, SpecError>
where
    R: Edits + JsonSchema + DeserializeOwned + 'static,
{
    let mut draft = JobSpec::of::<R, SettingsDoc>(&["lod", "settings", verb], summary, help, PAGE)
        .changes(true);
    for name in places {
        draft = draft.positional(name);
    }
    on_instance_beside(
        env,
        draft.finish()?,
        run_goes,
        move |instance, request: &R, _: &mut dyn ProgressSink, _: &CancelToken| {
            let edit = edit(request);
            let planned = ProfileLod::open(&instance.folder, request.profile())
                .map_err(Failure::refused)
                .and_then(|profile| {
                    let preview = profile
                        .settings()
                        .and_then(|at| settings::preview(&at, &edit))
                        .map_err(|refusal| refused(&refusal))?;
                    let data = SettingsPlan {
                        profile: profile.profile().to_owned(),
                        preview,
                    };
                    Ok(Planned {
                        changes: data.lines(&edit),
                        data,
                    })
                });
            read(planned)
        },
        move |instance,
              request: R,
              plan: SettingsPlan,
              _: &mut dyn ProgressSink,
              _: &CancelToken| { read(change(instance, &edit(&request), &plan)) },
        text,
        |_| Verdict::Clean,
    )
}

fn show(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<LodIn, SettingsDoc>(
        &["lod", "settings", "show"],
        "Show the LOD settings of a Profile.",
        "Lists every LOD setting of a Profile with its value, its default and what it does. A star marks what the \
         file of the Profile sets. It also names what the settings would quietly build nothing for, such as a world that no plugin has.",
        PAGE,
    )
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: LodIn, _: &mut dyn ProgressSink, _: &CancelToken| {
            read(
                opened(
                    &env,
                    request.instance.as_deref(),
                    request.profile.as_deref(),
                )
                .and_then(|profile| {
                    profile
                        .settings_document(None)
                        .map_err(|refusal| refused(&refusal))
                }),
            )
        },
        text,
        |_: &SettingsDoc| Verdict::Clean,
    )))
}

/// The jobs of this file.
pub(super) fn jobs(env: &Env) -> Result<[Arc<dyn Job>; 5], SpecError> {
    Ok([
        show(env)?,
        changing(
            env,
            "set",
            "Change a LOD setting of a Profile.",
            "Sets one LOD setting in the file of the Profile. The value is checked first, by the rules of the setting \
             and by the generator, and a wrong one changes nothing. The next `raul lod generate` builds with it.",
            &["key", "value"],
            |request: &SettingsSetIn| Edit::Set {
                key: request.key.clone(),
                words: request.value.clone(),
            },
        )?,
        changing(
            env,
            "unset",
            "Give a LOD setting of a Profile its default again.",
            "Removes one LOD setting from the file of the Profile, so that it takes its default, also when a later \
             version of Raul has another default. It also removes a setting that this version does not know.",
            &["key"],
            |request: &SettingsUnsetIn| Edit::Unset {
                key: request.key.clone(),
            },
        )?,
        changing(
            env,
            "reset",
            "Give every LOD setting of a Profile its default again.",
            "Removes every setting of the generator from the file of the Profile. The leave to write inside a git \
             working tree stays. The file as it was is kept, and `raul lod settings undo` puts it back.",
            &[],
            |_: &LodIn| Edit::Reset,
        )?,
        changing(
            env,
            "undo",
            "Take back the last `lod settings reset`.",
            "Puts the settings back that the last `raul lod settings reset` removed. It goes back one step, and a change \
             of a setting after the reset ends it.",
            &[],
            |_: &LodIn| Edit::Undo,
        )?,
    ])
}
