// SPDX-License-Identifier: GPL-3.0-only

//! `raul sort check`: what the rules say about a Load order as it is. It sorts nothing and writes nothing.

use std::path::PathBuf;
use std::sync::Arc;

use loot_api::api;
use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::sort_apply::{self, CheckRequest};
use raul_job::{Entry, Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::files::{Files, options};
use super::says::RulesFrom;
use super::source::Source;
use super::{FILE_PARAMS, PAGE, RulesSay, files_faces, hide_home};
use crate::env::Env;
use crate::instance::game_of_instance;
use crate::nvmod::{carry, needs_staging};

/// What `sort check` is asked: a Profile, or the files of a Load order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SortCheckIn {
    /// The name of the Instance to check. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile to check. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// A masterlist file to check with. Without it, the one that this Raul pins, downloaded when it is not here yet.
    pub masterlist: Option<PathBuf>,
    /// Count a broken rule of the groups as a problem too.
    pub strict_groups: bool,
    /// A language for the text of the messages, the most wanted one first, such as `de`. Without one, English.
    pub language: Vec<String>,
    /// A `plugins.txt` to check in the place of a Profile. It needs `data` and `masterlist`.
    pub plugins: Option<PathBuf>,
    /// The `Data` folder that holds the plugins of `plugins`.
    pub data: Option<PathBuf>,
    /// The game folder, which a rule names with `..`. Without it, the parent of `data`. Only with `plugins`.
    pub game_dir: Option<PathBuf>,
    /// Another folder that holds plugins and files, searched before `data`. Only with `plugins`.
    pub extra_data: Vec<PathBuf>,
    /// A file that takes the place of the prelude of the masterlist. Only with `plugins`.
    pub prelude: Option<PathBuf>,
    /// A userlist, which is merged over the masterlist. Only with `plugins`.
    pub userlist: Option<PathBuf>,
}

/// What `sort check` found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Checked {
    /// The Profile. None for a check of files.
    pub profile: Option<String>,
    /// The masterlist file that it was checked with.
    pub masterlist: PathBuf,
    /// What the rules say.
    pub says: RulesSay,
}

impl Checked {
    fn text(&self) -> String {
        let what = self
            .profile
            .as_ref()
            .map_or_else(|| "the files".to_owned(), |p| format!("Profile `{p}`"));
        let mut lines = vec![if self.says.problems == 0 {
            format!("{what}: no rule is broken")
        } else {
            format!("{what}: the Load order breaks rules")
        }];
        lines.extend(self.says.lines(&self.masterlist));
        api::without_home(&lines.join("\n"))
    }
}

/// The files that `request` names, `None` when it means a Profile.
fn files(request: &SortCheckIn) -> Result<Option<Files>, Failure> {
    let invalid = |text: &str| Err(Failure::invalid(text));
    let Some(plugins) = &request.plugins else {
        let of_files = request.data.is_some()
            || request.game_dir.is_some()
            || !request.extra_data.is_empty()
            || request.prelude.is_some()
            || request.userlist.is_some();
        if of_files {
            return invalid(
                "`data`, `game-dir`, `extra-data`, `prelude` and `userlist` belong to a check of files, which needs \
                 `plugins`",
            );
        }
        return Ok(None);
    };
    if request.instance.is_some() || request.profile.is_some() {
        return invalid("name a Profile or the files of a Load order, not both");
    }
    let (Some(data), Some(masterlist)) = (&request.data, &request.masterlist) else {
        return invalid("a check of files needs `plugins`, `data` and `masterlist`");
    };
    Ok(Some(Files {
        masterlist: masterlist.clone(),
        prelude: request.prelude.clone(),
        userlist: request.userlist.clone(),
        plugins: plugins.clone(),
        data: data.clone(),
        game_dir: request.game_dir.clone(),
        extra_data: request.extra_data.clone(),
    }))
}

fn check_files(
    files: Files,
    request: &SortCheckIn,
    cancel: &CancelToken,
) -> Outcome<Checked, Failure> {
    let read = match files.read() {
        Ok(read) => read,
        Err(failure) => return Outcome::Failed(failure),
    };
    let options = options(
        &files,
        &read,
        request.strict_groups,
        &request.language,
        cancel,
    );
    match api::check(
        &read.load_order,
        &read.masterlist,
        read.userlist.as_ref(),
        &files.data,
        &options,
    ) {
        Ok(output) => Outcome::Completed(Checked {
            profile: None,
            says: RulesSay::of_check(&output, RulesFrom::new(read.masterlist.identity(), None)),
            masterlist: files.masterlist,
        }),
        Err(api::SortError::Cancelled) => Outcome::Cancelled,
        Err(error) => Outcome::Failed(Failure::refused(error.to_string())),
    }
}

fn check_profile(
    env: &Env,
    source: &Source,
    request: &SortCheckIn,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Checked, Failure> {
    // Before the rules are fetched: without the plugins they say nothing.
    let instance = env.resolve_instance(request.instance.as_deref());
    let staged = instance.and_then(|instance| {
        needs_staging(instance, request.profile.as_deref())?;
        Ok((
            instance.folder.clone(),
            source.for_game(game_of_instance(instance)),
        ))
    });
    let (folder, source) = match staged {
        Ok(staged) => staged,
        Err(failure) => return Outcome::Failed(failure),
    };
    let (masterlist, older) =
        match source.masterlist(request.masterlist.as_deref(), &folder, progress) {
            Ok(found) => found,
            Err(failure) => return Outcome::Failed(failure),
        };
    let check = CheckRequest {
        instance: folder,
        profile: request.profile.clone(),
        masterlist: masterlist.clone(),
        strict_groups: request.strict_groups,
        languages: request.language.clone(),
    };
    carry(
        progress,
        cancel,
        |progress, cancel| sort_apply::check(&check, progress, cancel),
        |checked| Checked {
            profile: Some(checked.profile),
            says: RulesSay::of_check(
                &checked.output,
                RulesFrom::new(checked.masterlist, source.version_of(&masterlist)),
            )
            .noting(older),
            masterlist,
        },
    )
}

const HELP: &str = "Says what the rules of the masterlist say about a Load order as it is: the messages about each \
plugin, the rules that the order breaks, the plugins that are not installed, and which masterlist said it. For a plugin with \
a message it lists its pages and the Bash Tags of its description too; --json has them for every plugin. It changes no \
Load order. The pinned \
masterlist, that of the game of the Instance, is downloaded when it is not on this machine yet. It checks a Profile, which must have prepared mods, or the \
files of a Load order with --plugins, --data and --masterlist. The exit code is 0 when no rule is broken, 1 when one is, 2 when it cannot be checked. With \
--strict-groups a broken rule of the groups counts too.";

/// `sort check`: what the rules say about a Load order.
pub(super) fn check(env: &Env, source: &Source) -> Result<Arc<dyn Job>, SpecError> {
    let mut spec = JobSpec::of::<SortCheckIn, Checked>(
        &["sort", "check"],
        "Say what the rules of the masterlist say about a Load order as it is.",
        HELP,
        PAGE,
    )
    .report(true);
    for param in FILE_PARAMS {
        spec = spec.path_param(param).param_faces(param, files_faces());
    }
    let (env, source) = (env.clone(), source.clone());
    Ok(Arc::new(Entry::new(
        spec.finish()?,
        move |request: SortCheckIn, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            hide_home(match files(&request) {
                Ok(Some(files)) => check_files(files, &request, cancel),
                Ok(None) => check_profile(&env, &source, &request, progress, cancel),
                Err(failure) => Outcome::Failed(failure),
            })
        },
        Checked::text,
        |checked: &Checked| checked.says.verdict(),
    )))
}
