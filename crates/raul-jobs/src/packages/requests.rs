// SPDX-License-Identifier: GPL-3.0-only

//! What the jobs of the packages are asked, and what more than one of them reads out of it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nvmod_api::install::{LimitOverrides, OnConflict, Placement};
use nvmod_api::{ErrorKind, JobError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::instance::names_instance;

/// Question id (`step/group`) to the names of the chosen options.
pub(super) type Answers = BTreeMap<String, Vec<String>>;

/// A refusal of a request before any rule is asked.
pub(super) fn refused(why: impl Into<String>) -> JobError {
    JobError::new(ErrorKind::Refused, "packages.request", why)
}

/// One answer as `question=option`. A question or an option that would not come back whole, such as one with a `=` in it,
/// is a JSON string.
fn pair(question: &str, option: &str) -> String {
    let plain = format!("{question}={option}");
    if split(&plain).is_some_and(|(q, o)| q == question && o == option) {
        return plain;
    }
    format!("{}={}", Value::from(question), Value::from(option))
}

/// The answer to `question` as `--choose` takes it: once for each option, or once with nothing when none is chosen.
pub(super) fn choice(question: &str, options: &[String]) -> Vec<String> {
    if options.is_empty() {
        return vec![pair(question, "")];
    }
    options
        .iter()
        .map(|option| pair(question, option))
        .collect()
}

/// The question and the option of one answer: around the first `=`, or around the one after a question in quotes.
fn split(choice: &str) -> Option<(String, String)> {
    let mut quoted = serde_json::Deserializer::from_str(choice).into_iter::<String>();
    if let Some(Ok(question)) = quoted.next()
        && let Some(rest) = choice[quoted.byte_offset()..].strip_prefix('=')
    {
        let option = serde_json::from_str(rest).unwrap_or_else(|_| rest.trim().to_owned());
        return Some((question, option));
    }
    let (question, option) = choice.split_once('=')?;
    Some((question.trim().to_owned(), option.trim().to_owned()))
}

/// The answers of a request: those of the file, and over them those given one by one. Two answers to the same
/// question are two chosen options.
pub(crate) fn answers(file: Option<&Path>, chosen: &[String]) -> Result<Answers, JobError> {
    let mut given = Answers::new();
    for choice in chosen {
        let Some((question, option)) = split(choice) else {
            return Err(refused(format!(
                "`{choice}` is not an answer: write the question, a `=` and the option, such as \"Step/Group=Option\""
            )));
        };
        let options = given.entry(question).or_default();
        // `Step/Group=` chooses nothing, which a group may allow.
        if !option.is_empty() {
            options.push(option);
        }
    }
    let mut all = file
        .map(nvmod_api::install::read_answers)
        .transpose()?
        .unwrap_or_default();
    all.extend(given);
    Ok(all)
}

/// What to do when the Instance has a Mod of that name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SameName {
    /// Refuse, and change nothing.
    #[default]
    Refuse,
    /// Put the new Mod in the place of the old one, which goes to the trash. Its place in the Mod list stays.
    Replace,
    /// Lay the new files over the old ones.
    Merge,
    /// Give the new Mod the next free name.
    Rename,
}

impl From<SameName> for OnConflict {
    fn from(word: SameName) -> Self {
        match word {
            SameName::Refuse => Self::Refuse,
            SameName::Replace => Self::Replace,
            SameName::Merge => Self::Merge,
            SameName::Rename => Self::Rename,
        }
    }
}

/// A request on a Profile that reads an archive, with the limits of what an archive may hold.
macro_rules! reads_archive {
    ($(#[$meta:meta])* pub struct $name:ident { $($(#[$field_meta:meta])* pub $field:ident: $kind:ty,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            /// The name of the Instance. Without it, the current Instance.
            #[serde(default)]
            pub instance: Option<String>,
            /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
            #[serde(default)]
            pub profile: Option<String>,
            $($(#[$field_meta])* pub $field: $kind,)*
            /// The most bytes that the archive may unpack to. Without it, 32 GiB.
            #[serde(default)]
            pub max_extract_bytes: Option<u64>,
            /// The most files and folders that the archive may hold. Without it, 500000.
            #[serde(default)]
            pub max_extract_entries: Option<u64>,
            /// The most bytes that one file of the archive may unpack to. Without it, 8 GiB.
            #[serde(default)]
            pub max_extract_entry_bytes: Option<u64>,
            /// How many times larger than the archive its files may be. Without it, 500.
            #[serde(default)]
            pub max_extract_ratio: Option<u64>,
            /// How many folders deep a file of the archive may be. Without it, 64.
            #[serde(default)]
            pub max_extract_depth: Option<u64>,
            /// The most steps of work that unpacking may take. Without it, 4000000.
            #[serde(default)]
            pub max_extract_operations: Option<u64>,
            /// The most seconds that unpacking may take. Without it, 30 minutes.
            #[serde(default)]
            pub max_extract_seconds: Option<u64>,
        }

        impl $name {
            /// The limits, where the request sets one.
            pub(super) fn limits(&self) -> LimitOverrides {
                let count = |value: Option<u64>| {
                    value.map(|value| usize::try_from(value).unwrap_or(usize::MAX))
                };
                LimitOverrides {
                    max_bytes: self.max_extract_bytes,
                    max_entries: count(self.max_extract_entries),
                    max_entry_bytes: self.max_extract_entry_bytes,
                    max_ratio: self.max_extract_ratio,
                    max_path_depth: count(self.max_extract_depth),
                    max_operations: self.max_extract_operations,
                    max_seconds: self.max_extract_seconds,
                }
            }
        }

        names_instance!($name);
    };
}

reads_archive! {
    /// What `mods install` is asked.
    pub struct InstallRequest {
        /// The archive of the Mod (zip, 7z, rar or tar), or a folder to install as it is.
        pub archive: PathBuf,
        /// The name of the Mod. Without it, the name of the archive without its ending.
        #[serde(default)]
        pub name: Option<String>,
        /// An answer to a question of the installer: "Step/Group=Option". Give it once for each answer.
        #[serde(default)]
        pub choose: Vec<String>,
        /// A JSON file with answers to the questions of the installer. An answer of --choose is used in the place of it.
        #[serde(default)]
        pub answers: Option<PathBuf>,
        /// What to do when the Instance has a Mod of that name.
        #[serde(default)]
        pub on_conflict: SameName,
        /// Put the Mod just below this entry of the Mod list. Without a place it goes to the top, the highest priority.
        #[serde(default)]
        pub after: Option<String>,
        /// Put the Mod at this position of the Mod list, counted from 1 at the top.
        #[serde(default)]
        pub position: Option<u64>,
        /// Install the Mod also when it is of the other game, Fallout 3 or New Vegas, and nothing in it is for the game of
        /// the Instance.
        #[serde(default)]
        pub other_game: bool,
    }
}

reads_archive! {
    /// What `mods downloads install` is asked.
    pub struct DownloadInstallRequest {
        /// The name of the archive in the downloads folder.
        pub archive: String,
        /// Another downloads folder than `downloads` of the Instance.
        #[serde(default)]
        pub downloads: Option<PathBuf>,
        /// The name of the Mod. Without it, the name of the archive without its ending.
        #[serde(default)]
        pub name: Option<String>,
        /// An answer to a question of the installer: "Step/Group=Option". Give it once for each answer.
        #[serde(default)]
        pub choose: Vec<String>,
        /// A JSON file with answers to the questions of the installer. An answer of --choose is used in the place of it.
        #[serde(default)]
        pub answers: Option<PathBuf>,
        /// What to do when the Instance has a Mod of that name.
        #[serde(default)]
        pub on_conflict: SameName,
        /// Put the Mod just below this entry of the Mod list. Without a place it goes to the top, the highest priority.
        #[serde(default)]
        pub after: Option<String>,
        /// Put the Mod at this position of the Mod list, counted from 1 at the top.
        #[serde(default)]
        pub position: Option<u64>,
        /// Install the Mod also when it is of the other game, Fallout 3 or New Vegas, and nothing in it is for the game of
        /// the Instance.
        #[serde(default)]
        pub other_game: bool,
    }
}

reads_archive! {
    /// What `mods reinstall` is asked.
    pub struct ReinstallRequest {
        /// The Mod, by the name of its folder.
        pub name: String,
        /// The archive, when it is no longer where the Mod was installed from.
        #[serde(default)]
        pub archive: Option<PathBuf>,
    }
}

reads_archive! {
    /// What `mods reconfigure` is asked.
    pub struct ReconfigureRequest {
        /// The Mod, by the name of its folder.
        pub name: String,
        /// A new answer to a question of the installer: "Step/Group=Option". Give it once for each answer. A question
        /// without a new answer keeps the old one.
        #[serde(default)]
        pub choose: Vec<String>,
        /// A JSON file with new answers. An answer of --choose is used in the place of it.
        #[serde(default)]
        pub answers: Option<PathBuf>,
        /// The archive, when it is no longer where the Mod was installed from.
        #[serde(default)]
        pub archive: Option<PathBuf>,
    }
}

reads_archive! {
    /// What `mods questions` is asked.
    pub struct QuestionsRequest {
        /// The archive of the Mod, or a folder. With --installed it is only needed when the archive is no longer where the
        /// Mod was installed from.
        #[serde(default)]
        pub archive: Option<PathBuf>,
        /// Ask about this Mod of the Instance again, with the answers it was installed with marked.
        #[serde(default)]
        pub installed: Option<String>,
        /// An answer that is given already: "Step/Group=Option". Give it once for each answer.
        #[serde(default)]
        pub choose: Vec<String>,
        /// A JSON file with answers that are given already.
        #[serde(default)]
        pub answers: Option<PathBuf>,
        /// Show also the questions that the installer can answer by itself.
        #[serde(default)]
        pub every_choice: bool,
    }
}

/// Where a new Mod goes in the Mod list.
pub(super) fn placement(
    after: Option<&String>,
    position: Option<u64>,
) -> Result<Placement, JobError> {
    match (after, position) {
        (None, None) => Ok(Placement::Top),
        (Some(name), None) => Ok(Placement::After(name.clone())),
        // The rule counts from 0; a person counts from 1, as in the list.
        (None, Some(at)) => match at.checked_sub(1) {
            Some(at) => Ok(Placement::Position(
                usize::try_from(at).unwrap_or(usize::MAX),
            )),
            None => Err(refused("the positions of the Mod list start at 1")),
        },
        (Some(_), Some(_)) => Err(refused("give one place only: after or position")),
    }
}

/// What `mods downloads list` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct DownloadsListRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// Another downloads folder than `downloads` of the Instance.
    pub downloads: Option<PathBuf>,
    /// Only the archives that belong to no Mod, and the Mods that have no archive.
    pub unmatched: bool,
    /// Show the checksums of each archive too. The first time this reads every archive.
    pub hash: bool,
}

/// What `mods downloads show` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DownloadShowRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the archive in the downloads folder.
    pub archive: String,
    /// Another downloads folder than `downloads` of the Instance.
    #[serde(default)]
    pub downloads: Option<PathBuf>,
    /// Show the checksums of the archive too, which reads all of it the first time.
    #[serde(default)]
    pub hash: bool,
}

/// What `mods downloads hide`, `unhide` and `forget` are asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DownloadRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the archive in the downloads folder.
    pub archive: String,
    /// Another downloads folder than `downloads` of the Instance.
    #[serde(default)]
    pub downloads: Option<PathBuf>,
}

/// What a job on an Instance that needs nothing else is asked: `instance undo` and `instance trash empty`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct OfInstanceRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
}

/// What `instance trash` and `instance trash clean` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct TrashRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// How many of the newest changes of each Profile are kept however old they are, this time only.
    pub keep: Option<u64>,
    /// How many days a change is kept, this time only.
    pub days: Option<u32>,
}

/// What `mods overwrite list` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct OverwriteListRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// What `mods overwrite create-mod` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OverwriteCreateModRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The name of the new Mod.
    pub name: String,
    /// Which files to take, as patterns: `*` is any part of a name, `**` any folders. Without one, all of them.
    #[serde(default)]
    pub patterns: Vec<String>,
}

/// What `mods overwrite move` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OverwriteMoveRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The file or folder inside Overwrite, written with `/`.
    pub file: String,
    /// The Mod that gets it.
    pub to: String,
}

/// What `mods overwrite delete` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OverwriteDeleteRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The files or folders inside Overwrite, written with `/`.
    pub files: Vec<String>,
}

/// What `mods overwrite sync` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct OverwriteSyncRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Only the files that this Mod has. Needed when several Mods have the same file.
    pub to: Option<String>,
}

/// What `mods overwrite sweep` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SweepRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Give the files to this Mod and not to Overwrite.
    pub to: Option<String>,
    /// A pattern of files that are copies in the prepared mods from now on, so that a program cannot write into a Mod.
    pub protect: Option<String>,
}

names_instance!(
    DownloadsListRequest,
    DownloadShowRequest,
    DownloadRequest,
    OfInstanceRequest,
    TrashRequest,
    OverwriteListRequest,
    OverwriteCreateModRequest,
    OverwriteMoveRequest,
    OverwriteDeleteRequest,
    OverwriteSyncRequest,
    SweepRequest,
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_one_by_one_replace_those_of_the_file_and_two_for_one_question_are_two_options() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("answers.json");
        std::fs::write(
            &file,
            r#"{"plan": null, "answers": {"A/One": ["Old"], "A/Two": ["Kept"]}}"#,
        )
        .unwrap();
        let chosen = ["A/One=Red", " A/One = Blue ", "A/None="].map(str::to_owned);
        let all = answers(Some(&file), &chosen).unwrap();
        let want: Answers =
            serde_json::from_str(r#"{"A/One": ["Red", "Blue"], "A/Two": ["Kept"], "A/None": []}"#)
                .unwrap();
        assert_eq!(all, want);
        let why = answers(None, &["Red".to_owned()]).unwrap_err();
        assert!(why.summary.contains("`Red` is not an answer"), "{why}");
        assert!(answers(Some(&temp.path().join("none.json")), &[]).is_err());
    }

    #[test]
    fn a_place_counts_from_1_and_there_is_one_only() {
        let name = "Roads".to_owned();
        assert_eq!(placement(None, None).unwrap(), Placement::Top);
        assert_eq!(placement(None, Some(1)).unwrap(), Placement::Position(0));
        assert_eq!(
            placement(Some(&name), None).unwrap(),
            Placement::After(name.clone())
        );
        assert!(placement(None, Some(0)).is_err());
        assert!(placement(Some(&name), Some(1)).is_err());
    }
}
