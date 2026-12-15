// SPDX-License-Identifier: GPL-3.0-only
//! Files of a Mod that the virtual file system refuses to mount: a path that is absolute, has a `..` part or a
//! control character, and a link that leaves the Mod's folder. Each is a finding with the Mod's name and the
//! reason, so that the player sees why a file never reaches the game.

use nvdata_vfs::{Problem, Vfs, VfsBuilder};
use nvmod_core::{Finding, Severity};
use nvmod_mo2::{Mo2Instance, Mo2Profile};

/// The finding code of a refused path.
const CODE: &str = "mod.path-refused";

/// The findings for the refused paths among `problems`, in the order the VFS found them.
pub(crate) fn findings(problems: &[Problem]) -> Vec<Finding> {
    problems
        .iter()
        .filter_map(|problem| match problem {
            Problem::Refused {
                source,
                path,
                reason,
            } => Some(finding(source, path, &reason.to_string())),
            Problem::SymlinkEscape { source, path } => {
                Some(finding(source, path, "the link leaves the Mod's folder"))
            }
            _ => None,
        })
        .collect()
}

fn finding(source: &str, path: &str, reason: &str) -> Finding {
    Finding::new(
        CODE,
        Severity::Warning,
        source.to_owned(),
        format!(
            "{path}: {reason}; the file is left out of the merged view and never reaches the game"
        ),
    )
}

/// Walk the enabled Mods of `profile` and the Overwrite folder, and report what the VFS refuses.
pub(crate) fn check(instance: &Mo2Instance, profile: &Mo2Profile) -> Vec<Finding> {
    let mut builder = VfsBuilder::new().keep_native_plugins();
    let enabled: Vec<_> = profile.modlist.enabled_mods().collect();
    for entry in enabled.iter().rev() {
        builder = builder.loose_folder(&entry.name, &instance.mod_dir(&entry.name));
    }
    let vfs: Vfs = builder.build();
    findings(vfs.problems())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_vfs::PathRefused;

    #[test]
    fn a_refused_path_names_the_mod_and_the_reason() {
        let found = findings(&[Problem::Refused {
            source: "Made Up Mod".to_owned(),
            path: "a\\..\\b.txt".to_owned(),
            reason: PathRefused::ParentPart,
        }]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code, CODE);
        assert_eq!(found[0].severity, Severity::Warning);
        assert_eq!(found[0].subject, "Made Up Mod");
        assert!(
            found[0].message.contains("a\\..\\b.txt"),
            "{}",
            found[0].message
        );
        assert!(
            found[0].message.contains("`..` part"),
            "{}",
            found[0].message
        );
    }

    #[test]
    fn every_reason_of_the_vfs_is_told_in_words() {
        for reason in [
            PathRefused::Absolute,
            PathRefused::ParentPart,
            PathRefused::ControlCharacter,
            PathRefused::Empty,
        ] {
            let found = findings(&[Problem::Refused {
                source: "m".to_owned(),
                path: "p".to_owned(),
                reason,
            }]);
            assert!(found[0].message.contains(&reason.to_string()));
        }
    }

    #[test]
    fn a_link_out_of_the_folder_is_a_finding_and_other_problems_are_not() {
        let found = findings(&[
            Problem::SymlinkEscape {
                source: "m".to_owned(),
                path: "leak.txt".to_owned(),
            },
            Problem::NotUnicode {
                source: "m".to_owned(),
                path: "x".to_owned(),
            },
            Problem::CaseCollision {
                source: "m".to_owned(),
                kept: "a".to_owned(),
                ignored: "A".to_owned(),
            },
        ]);
        assert_eq!(found.len(), 1);
        assert!(found[0].message.contains("leak.txt"));
        assert!(found[0].message.contains("leaves the Mod's folder"));
    }

    #[test]
    fn nothing_refused_gives_no_finding() {
        assert_eq!(findings(&[]).len(), 0);
    }
}
