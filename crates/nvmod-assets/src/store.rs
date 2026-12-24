// SPDX-License-Identifier: GPL-3.0-only

//! Reads and writes the picks of a Profile in its `profile.json` (the Profile record of
//! `nvmod-core`, schema 2), and reads the asset rules of an Instance, through [`FileSystem`]. The
//! edge file of the picks: it reads and writes, and hands plain values to the pure conversions.

use std::fmt;
use std::io;
use std::path::Path;

use nvbase_files::{Atomic, FileSystem};
use nvmod_core::{LoadError, Profile, load_profile};

use crate::id::ModId;
use crate::picks::{PickProblem, Picks};
use crate::ruleset::{MAX_BYTES, RuleSet, RuleSetError};
use crate::stored::{StoredError, from_stored, to_stored};

/// The file of a profile folder that holds the Profile record.
pub const PROFILE_FILE: &str = "profile.json";

/// The file in the folder of an Instance that holds the player's own asset rules.
pub const RULES_FILE: &str = "asset-rules.toml";

/// The asset rules of an Instance.
#[derive(Debug, Clone)]
pub struct InstanceRules {
    /// The player's rules in front of the shipped ones, or the shipped ones alone.
    pub rule_set: RuleSet,
    /// Why the player's file is not in use: one sentence, when there is a file and it is refused.
    pub problem: Option<String>,
}

/// The asset rules of the Instance in `instance_dir`: those of its [`RULES_FILE`] in front of the
/// shipped ones. A file that cannot be read as rules is refused whole, and the shipped rules stay
/// in use.
#[must_use]
pub fn load_rules(fs: &dyn FileSystem, instance_dir: &Path) -> InstanceRules {
    let shipped = RuleSet::shipped();
    match read_rules(fs, &instance_dir.join(RULES_FILE), &shipped) {
        Ok(rules) => InstanceRules {
            rule_set: rules.unwrap_or(shipped),
            problem: None,
        },
        Err(why) => InstanceRules {
            rule_set: shipped,
            problem: Some(format!(
                "{RULES_FILE} of the Instance is not used, only the rules that Raul ships: {why}"
            )),
        },
    }
}

/// `None` when there is no file.
fn read_rules(
    fs: &dyn FileSystem,
    path: &Path,
    shipped: &RuleSet,
) -> Result<Option<RuleSet>, String> {
    let size = match fs.stat(path) {
        Ok(meta) => usize::try_from(meta.len).unwrap_or(usize::MAX),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if size > MAX_BYTES {
        return Err(RuleSetError::TooLarge(size).to_string());
    }
    let bytes = fs.read(path).map_err(|error| error.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| "it is not UTF-8 text".to_owned())?;
    // Some editors put a byte order mark in front.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    RuleSet::over(text, shipped)
        .map(Some)
        .map_err(|error| error.to_string())
}

/// Why picks were not read or written.
#[derive(Debug)]
pub enum StoreError {
    /// `profile.json` exists and cannot be read.
    Unreadable(String),
    /// `profile.json` is not a Profile this build reads (malformed, or a newer schema).
    Profile(LoadError),
    /// The picks in `profile.json` are not usable picks.
    Picks(StoredError),
    /// The Profile record could not be written.
    Write(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(why) => write!(f, "{PROFILE_FILE} cannot be read: {why}"),
            Self::Profile(why) => write!(f, "{PROFILE_FILE}: {why}"),
            Self::Picks(why) => write!(f, "{PROFILE_FILE}: {why}"),
            Self::Write(why) => write!(f, "{PROFILE_FILE} cannot be written: {why}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// The Profile record of `profile_dir`, or `None` when there is no `profile.json`.
fn read_record(fs: &dyn FileSystem, profile_dir: &Path) -> Result<Option<Profile>, StoreError> {
    let bytes = match fs.read(&profile_dir.join(PROFILE_FILE)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(StoreError::Unreadable(error.to_string())),
    };
    let text = String::from_utf8(bytes)
        .map_err(|_| StoreError::Unreadable("it is not UTF-8 text".to_owned()))?;
    load_profile(&text).map(Some).map_err(StoreError::Profile)
}

/// The picks of the profile folder `profile_dir`: none when it has no `profile.json` or a
/// schema 1 one.
///
/// # Errors
///
/// [`StoreError`] when the file exists and is not a Profile this build reads, or its picks are
/// not usable picks.
pub fn load_picks(fs: &dyn FileSystem, profile_dir: &Path) -> Result<Picks, StoreError> {
    match read_record(fs, profile_dir)? {
        Some(record) => from_stored(&record.picks).map_err(StoreError::Picks),
        None => Ok(Picks::default()),
    }
}

/// The picks of a profile folder and what is wrong with them: a pick of a group the rule set lacks
/// or of a mod the Profile lacks. The picks are returned either way, so that a view can show them
/// and the player can clear them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedPicks {
    /// The stored picks.
    pub picks: Picks,
    /// Every problem, in the order of the picks; empty when the picks fit.
    pub problems: Vec<PickProblem>,
}

/// [`load_picks`], then [`Picks::validate`] against `rule_set` and the Profile's `mods`.
///
/// # Errors
///
/// [`StoreError`] as for [`load_picks`]; problems with the picks themselves are values in the
/// result, not errors.
pub fn load_checked(
    fs: &dyn FileSystem,
    profile_dir: &Path,
    rule_set: &RuleSet,
    mods: &[ModId],
) -> Result<CheckedPicks, StoreError> {
    let picks = load_picks(fs, profile_dir)?;
    let problems = picks.validate(rule_set, mods).err().unwrap_or_default();
    Ok(CheckedPicks { picks, problems })
}

/// Stores `picks` in the `profile.json` of `profile_dir`, writing the whole file at once and
/// leaving everything else in it as it was. When there is no such file, `fresh` makes the
/// record to put the picks in.
///
/// # Errors
///
/// [`StoreError`] when an existing file cannot be read as a Profile (it is left untouched) or
/// the new one cannot be written.
pub fn save_picks(
    fs: &dyn FileSystem,
    profile_dir: &Path,
    picks: &Picks,
    fresh: &dyn Fn() -> Profile,
) -> Result<(), StoreError> {
    let mut record = read_record(fs, profile_dir)?.unwrap_or_else(fresh);
    record.picks = to_stored(picks);
    record.schema_version = nvmod_core::PROFILE_SCHEMA_VERSION;
    let mut text = serde_json::to_string_pretty(&record)
        .map_err(|error| StoreError::Write(error.to_string()))?;
    text.push('\n');
    Atomic::new()
        .write(fs, &profile_dir.join(PROFILE_FILE), text.as_bytes())
        .map(|_| ())
        .map_err(|error| StoreError::Write(error.to_string()))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::assert_is_empty)]
    use super::*;
    use crate::id::{GroupId, ModId};
    use crate::picks::Pick;
    use nvbase_files::MemFs;
    use nvmod_testkit::{covers, ids};

    const DIR: &str = "/i/profiles/Default";

    fn picks(list: &[(&str, &str)]) -> Picks {
        Picks::new(
            list.iter()
                .map(|(group, name)| Pick {
                    group: GroupId::new(group).unwrap(),
                    mod_id: ModId::new(name).unwrap(),
                })
                .collect(),
        )
        .unwrap()
    }

    fn fresh() -> Profile {
        Profile::new("Default")
    }

    fn text(fs: &MemFs) -> String {
        String::from_utf8(fs.content(format!("{DIR}/{PROFILE_FILE}")).unwrap()).unwrap()
    }

    const RULES: &str = "\u{feff}schema_version = 1\nid = \"mine\"\nrule_set_version = 1\ntitle = \"Mine\"\n[[rule]]\ngroup = \"roads\"\nfolder = \"textures/odd\"\n";

    fn rules_of(fs: &MemFs) -> (Option<String>, Option<String>) {
        let loaded = load_rules(fs, Path::new("/i"));
        let place = loaded.rule_set.place("textures/odd/a.dds");
        (place.map(|p| p.group.to_string()), loaded.problem)
    }

    #[test]
    fn the_rules_of_an_instance_go_in_front_of_the_shipped_ones() {
        covers(&[ids::staging::asset_groups::PLAYER_RULES]);
        assert_eq!(rules_of(&MemFs::new().dir("/i")), (None, None));
        let fs = MemFs::new().file_bytes(format!("/i/{RULES_FILE}"), RULES);
        assert_eq!(rules_of(&fs), (Some("roads".to_owned()), None));
    }

    #[test]
    fn rules_that_cannot_be_read_are_refused_whole_with_the_reason() {
        covers(&[ids::staging::asset_groups::PLAYER_RULES_REFUSED]);
        let bad = RULES.to_owned() + "[[rule]]\ngroup = \"nogroup\"\nfolder = \"x\"\n";
        let huge = "#".repeat(MAX_BYTES + 1);
        let files: [(Vec<u8>, &str); 4] = [
            (bad.into_bytes(), "rule 2 names the group `nogroup`"),
            (vec![0xff, 0xfe], "not UTF-8"),
            (b"rule = 1".to_vec(), "cannot be read"),
            (huge.into_bytes(), "the limit is"),
        ];
        for (bytes, word) in files {
            let fs = MemFs::new().file_bytes(format!("/i/{RULES_FILE}"), bytes);
            let (group, problem) = rules_of(&fs);
            assert_eq!(group, None, "{word}");
            let problem = problem.unwrap();
            assert!(problem.starts_with(RULES_FILE), "{problem}");
            assert!(problem.contains(word), "{problem}");
        }
    }

    #[test]
    fn a_profile_without_a_record_has_no_picks() {
        let fs = MemFs::new().dir(DIR);
        assert!(load_picks(&fs, Path::new(DIR)).unwrap().is_empty());
    }

    #[test]
    fn a_schema_1_record_reads_as_no_picks() {
        covers(&[ids::staging::asset_groups::PROFILE_SCHEMA_1_NO_PICKS]);
        let v1 = r#"{"schema_version":1,"name":"Default","mods":[],"load_order":[],"active_plugins":[]}"#;
        let fs = MemFs::new().file_bytes(format!("{DIR}/{PROFILE_FILE}"), v1);
        assert!(load_picks(&fs, Path::new(DIR)).unwrap().is_empty());
    }

    #[test]
    fn saved_picks_are_read_back_in_order() {
        covers(&[ids::staging::asset_groups::PROFILE_STORES_PICKS]);
        let fs = MemFs::new().dir(DIR);
        let wanted = picks(&[("roads", "B"), ("roads", "A"), ("rocks", "A")]);
        save_picks(&fs, Path::new(DIR), &wanted, &fresh).unwrap();
        assert_eq!(load_picks(&fs, Path::new(DIR)).unwrap(), wanted);
        assert!(text(&fs).contains("\"schema_version\": 2"));
        assert!(text(&fs).ends_with("}\n"));
    }

    #[test]
    fn saving_keeps_the_rest_of_the_record_and_upgrades_a_schema_1_one() {
        let v1 = r#"{"schema_version":1,"name":"Kept","mods":[{"name":"A","enabled":true}],"load_order":["x.esm"],"active_plugins":["x.esm"]}"#;
        let fs = MemFs::new().file_bytes(format!("{DIR}/{PROFILE_FILE}"), v1);
        save_picks(&fs, Path::new(DIR), &picks(&[("roads", "A")]), &fresh).unwrap();
        let record = load_profile(&text(&fs)).unwrap();
        assert_eq!(record.name, "Kept");
        assert_eq!(record.mods.len(), 1);
        assert_eq!(record.load_order, ["x.esm"]);
        assert_eq!(record.picks.len(), 1);
        assert_eq!(record.schema_version, 2);
    }

    #[test]
    fn clearing_every_pick_writes_a_record_without_the_key() {
        let fs = MemFs::new().dir(DIR);
        save_picks(&fs, Path::new(DIR), &picks(&[("roads", "A")]), &fresh).unwrap();
        save_picks(&fs, Path::new(DIR), &Picks::default(), &fresh).unwrap();
        assert!(!text(&fs).contains("picks"));
        assert!(load_picks(&fs, Path::new(DIR)).unwrap().is_empty());
    }

    #[test]
    fn a_newer_record_is_refused_and_left_alone() {
        let v3 = r#"{"schema_version":3,"name":"N"}"#;
        let fs = MemFs::new().file_bytes(format!("{DIR}/{PROFILE_FILE}"), v3);
        let error = load_picks(&fs, Path::new(DIR)).unwrap_err();
        assert!(matches!(
            error,
            StoreError::Profile(LoadError::Newer { found: 3, .. })
        ));
        assert!(save_picks(&fs, Path::new(DIR), &Picks::default(), &fresh).is_err());
        assert_eq!(text(&fs), v3);
    }

    #[test]
    fn a_record_that_is_not_text_or_not_json_is_an_error_value() {
        let fs = MemFs::new().file_bytes(format!("{DIR}/{PROFILE_FILE}"), vec![0xff, 0xfe]);
        assert!(matches!(
            load_picks(&fs, Path::new(DIR)),
            Err(StoreError::Unreadable(_))
        ));
        let fs = MemFs::new().file_bytes(format!("{DIR}/{PROFILE_FILE}"), "{");
        assert!(matches!(
            load_picks(&fs, Path::new(DIR)),
            Err(StoreError::Profile(LoadError::Malformed(_)))
        ));
    }

    #[test]
    fn stored_picks_that_are_not_usable_are_an_error_value_naming_them() {
        let bad = r#"{"schema_version":2,"name":"N","mods":[],"load_order":[],"active_plugins":[],"picks":[{"group":"Not A Slug","mod":"A"}]}"#;
        let fs = MemFs::new().file_bytes(format!("{DIR}/{PROFILE_FILE}"), bad);
        let error = load_picks(&fs, Path::new(DIR)).unwrap_err();
        assert!(matches!(error, StoreError::Picks(_)));
        assert!(error.to_string().contains("Not A Slug"));
    }

    #[test]
    fn stored_picks_that_name_no_group_or_no_mod_are_listed_as_values() {
        covers(&[ids::staging::asset_groups::PICKS_VALIDATED_AT_LOAD]);
        let fs = MemFs::new().dir(DIR);
        let stored = picks(&[
            ("roads", "A"),
            ("nogroup", "A"),
            ("roads", "Gone"),
            ("zzz", "Gone"),
        ]);
        save_picks(&fs, Path::new(DIR), &stored, &fresh).unwrap();
        let rule_set = RuleSet::shipped();
        let mods = [ModId::new("A").unwrap()];
        let checked = load_checked(&fs, Path::new(DIR), &rule_set, &mods).unwrap();
        assert_eq!(checked.picks, stored);
        assert_eq!(
            checked.problems,
            [
                PickProblem::UnknownGroup(GroupId::new("nogroup").unwrap()),
                PickProblem::UnknownMod(ModId::new("Gone").unwrap()),
                PickProblem::UnknownGroup(GroupId::new("zzz").unwrap()),
                PickProblem::UnknownMod(ModId::new("Gone").unwrap()),
            ]
        );
        let good = picks(&[("roads", "A")]);
        save_picks(&fs, Path::new(DIR), &good, &fresh).unwrap();
        assert_eq!(
            load_checked(&fs, Path::new(DIR), &rule_set, &mods)
                .unwrap()
                .problems,
            []
        );
    }

    #[test]
    fn a_failed_write_is_an_error_value() {
        let fs = MemFs::new()
            .dir(DIR)
            .fail(nvbase_files::Op::Rename, format!("{DIR}/{PROFILE_FILE}"));
        let error = save_picks(&fs, Path::new(DIR), &picks(&[("roads", "A")]), &fresh).unwrap_err();
        assert!(matches!(error, StoreError::Write(_)), "{error}");
    }
}
