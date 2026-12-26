// SPDX-License-Identifier: GPL-3.0-only

//! `raul sort files`: the sort of a Load order that is in files, for a person who has no Instance. It prints the order
//! and writes nothing.

use std::path::PathBuf;
use std::sync::Arc;

use loot_api::api::{self, PluginSlot, SortError, SortMode, SortOptions};
use loot_api::on_files::{self, FilePaths, FromFiles};
use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::sort_apply::Slot;
use nvmod_instance::{Game, of_load_order, values};
use raul_job::{Entry, Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::says::RulesFrom;
use super::{FILE_PARAMS, MovedPlugin, PAGE, Placed, RulesSay, files_faces, hide_home, moves};

/// How `sort files` orders the plugins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum FilesMode {
    /// The whole sort: the order that LOOT would make.
    #[default]
    Full,
    /// Keep the order there is, and move only the plugins that break a rule.
    Minimal,
}

/// What `sort files` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SortFilesIn {
    /// The masterlist file.
    pub masterlist: PathBuf,
    /// The `plugins.txt` that gives the Load order.
    pub plugins: PathBuf,
    /// The `Data` folder that holds the plugins.
    pub data: PathBuf,
    /// How to order the plugins: `full` for the whole sort, `minimal` to move only the plugins that break a rule.
    #[serde(default)]
    pub mode: FilesMode,
    /// Count a broken rule of the groups as a problem too.
    #[serde(default)]
    pub strict_groups: bool,
    /// A language for the text of the messages, the most wanted one first, such as `de`. Without one, English.
    #[serde(default)]
    pub language: Vec<String>,
    /// The game folder, which a rule names with `..`. Without it, the parent of `data`.
    #[serde(default)]
    pub game_dir: Option<PathBuf>,
    /// Another folder that holds plugins and files, searched before `data`.
    #[serde(default)]
    pub extra_data: Vec<PathBuf>,
    /// A file that takes the place of the prelude of the masterlist.
    #[serde(default)]
    pub prelude: Option<PathBuf>,
    /// A userlist, which is merged over the masterlist.
    #[serde(default)]
    pub userlist: Option<PathBuf>,
}

/// The files of a Load order and of the rules for it.
pub(super) struct Files {
    pub masterlist: PathBuf,
    pub prelude: Option<PathBuf>,
    pub userlist: Option<PathBuf>,
    pub plugins: PathBuf,
    pub data: PathBuf,
    pub game_dir: Option<PathBuf>,
    pub extra_data: Vec<PathBuf>,
}

impl Files {
    /// What the files hold.
    pub fn read(&self) -> Result<FromFiles, Failure> {
        on_files::read(&FilePaths {
            masterlist: &self.masterlist,
            prelude: self.prelude.as_deref(),
            userlist: self.userlist.as_deref(),
            plugins: &self.plugins,
        })
        .map_err(|error| Failure::refused(error.to_string()))
    }
}

/// The options of a sort or a check of `files`, which hold what is in `read`. The main file in the Load order says which
/// game it is of.
pub(super) fn options(
    files: &Files,
    read: &FromFiles,
    strict_groups: bool,
    languages: &[String],
    cancel: &CancelToken,
) -> SortOptions {
    let names: Vec<&str> = read.load_order.iter().map(|s| s.name.as_str()).collect();
    let game = of_load_order(&names).unwrap_or(Game::NewVegas);
    let mut options = SortOptions::default()
        .with_early_loaders(values(game).early_loaders())
        .with_strict_groups(strict_groups)
        .with_languages(languages.iter().cloned())
        .with_additional_data_dirs(files.extra_data.iter())
        .with_cancel(nvmod_api::job::loot_token(cancel));
    options.game_dir.clone_from(&files.game_dir);
    options
}

/// What `sort files` found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SortedFiles {
    /// The sorted Load order. A plugin that is not in the `Data` folder stays behind the plugin that it followed.
    pub order: Vec<Placed>,
    /// The plugins that have another place than in the file: the fewest that make the new order of the old one.
    pub moved: Vec<MovedPlugin>,
    /// The masterlist file that it was sorted with.
    pub masterlist: PathBuf,
    /// What the rules say about the plugins.
    pub says: RulesSay,
}

impl SortedFiles {
    fn text(&self) -> String {
        let mut lines: Vec<String> = self
            .order
            .iter()
            .enumerate()
            .map(|(index, placed)| {
                let active = if placed.active { '*' } else { ' ' };
                format!("{:>4} {active} {}", index + 1, placed.plugin)
            })
            .collect();
        if self.moved.is_empty() {
            lines.push("the Load order is sorted already".to_owned());
        }
        lines.extend(self.moved.iter().map(MovedPlugin::line));
        lines.extend(self.says.lines(&self.masterlist));
        lines.push("nothing was written".to_owned());
        api::without_home(&lines.join("\n"))
    }
}

/// `names` in their order, each as active as `load_order` has it.
fn slots(names: Vec<String>, load_order: &[PluginSlot]) -> Vec<Slot> {
    names
        .into_iter()
        .map(|name| Slot {
            active: load_order
                .iter()
                .any(|slot| slot.active && slot.name.eq_ignore_ascii_case(&name)),
            name,
        })
        .collect()
}

fn run(request: SortFilesIn, cancel: &CancelToken) -> Outcome<SortedFiles, Failure> {
    let files = Files {
        masterlist: request.masterlist,
        prelude: request.prelude,
        userlist: request.userlist,
        plugins: request.plugins,
        data: request.data,
        game_dir: request.game_dir,
        extra_data: request.extra_data,
    };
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
    )
    .with_mode(match request.mode {
        FilesMode::Full => SortMode::Full,
        FilesMode::Minimal => SortMode::MinimalChange,
    });
    let output = match api::sort_with(
        &read.load_order,
        &read.masterlist,
        read.userlist.as_ref(),
        &files.data,
        &options,
    ) {
        Ok(output) => output,
        Err(SortError::Cancelled) => return Outcome::Cancelled,
        Err(error) => {
            return Outcome::Failed(Failure::refused(format!(
                "the Load order cannot be sorted: {error}"
            )));
        }
    };
    let found: Vec<String> = read.load_order.iter().map(|s| s.name.clone()).collect();
    let found = slots(found, &read.load_order);
    let sorted = output.order_with_not_installed(&read.load_order);
    let sorted = slots(sorted, &read.load_order);
    Outcome::Completed(SortedFiles {
        moved: moves(&found, &sorted, &output.explanations),
        order: sorted.iter().map(Placed::from).collect(),
        says: RulesSay::of_sort(&output, RulesFrom::new(read.masterlist.identity(), None)),
        masterlist: files.masterlist,
    })
}

const HELP: &str = "Sorts a Load order that is in files: the plugins.txt of --plugins, the plugins in the folder of \
--data and the rules of --masterlist. It prints the sorted order, the moves and what the rules say, and writes nothing. \
It is for a Load order that is in no Instance; `raul sort` sorts a Profile. The exit code is 0 when no rule is broken \
in the sorted order, 1 when one is, 2 when a file cannot be read or the rules contradict each other.";

/// `sort files`: the sort of a Load order in files.
pub(super) fn files() -> Result<Arc<dyn Job>, SpecError> {
    let mut spec = JobSpec::of::<SortFilesIn, SortedFiles>(
        &["sort", "files"],
        "Sort a Load order that is in files, and print it.",
        HELP,
        PAGE,
    )
    .faces(files_faces())
    .report(true);
    for param in FILE_PARAMS {
        spec = spec.path_param(param);
    }
    Ok(Arc::new(Entry::new(
        spec.finish()?,
        |request: SortFilesIn, _progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            hide_home(run(request, cancel))
        },
        SortedFiles::text,
        |sorted: &SortedFiles| sorted.says.verdict(),
    )))
}
