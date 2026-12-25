// SPDX-License-Identifier: GPL-3.0-only
//! The backup that is made by itself before a command changes the lists of a Profile: which commands those are, whether
//! the last backup is old enough for a new one, and what happens to it when the command fails.

use super::from_backup;
use crate::{ErrorKind, JobError};
use nvmod_backup::{Config, Manifest, Presence, clock};
use nvmod_instance::NvmodInstance;
use std::path::Path;

const JOB: &str = "backup.automatic";

/// Whether the command of these words changes the lists of a Profile. A preview changes nothing: the caller asks only
/// about a command that writes.
#[must_use]
pub fn changes_lists(command: &[&str]) -> bool {
    match command {
        ["install" | "sort", ..]
        | ["mods", "overwrite", "create-mod", ..]
        | ["mods", "downloads", "install", ..] => true,
        ["mods", what, ..] => matches!(
            *what,
            "adopt"
                | "category"
                | "clone"
                | "create"
                | "disable"
                | "enable"
                | "hide"
                | "install"
                | "note"
                | "reconfigure"
                | "reinstall"
                | "remove"
                | "rename"
                | "reorder"
                | "separator"
                | "unhide"
        ),
        ["plugins", what, ..] => {
            matches!(*what, "enable" | "disable" | "move" | "lock" | "unlock")
        }
        ["modlist", what, ..] => matches!(*what, "install" | "fill" | "enable"),
        ["profile", what, ..] => matches!(*what, "apply" | "set"),
        ["addons", what, ..] => *what == "apply",
        _ => false,
    }
}

/// The backup of one Profile that may be due.
#[derive(Debug)]
pub struct Automatic {
    instance: NvmodInstance,
    profile: String,
    config: Config,
    before: Presence,
}

impl Automatic {
    /// The backup of the Profile `wanted` of the Instance in `folder`, or of the only one there is. None when there is no
    /// such Profile: then there are no lists to lose, and the command says itself what is wrong with its request.
    #[must_use]
    pub fn of(folder: &Path, wanted: Option<&str>) -> Option<Self> {
        let instance = NvmodInstance::open_read_only(folder).ok()?;
        let profile = instance.resolve_profile(wanted).ok()?;
        Some(Self {
            // One backup too many costs less than none, so a damaged file of settings does not stop this one.
            config: nvmod_backup::load_config(&instance).unwrap_or_default(),
            before: nvmod_backup::presence(&instance),
            instance,
            profile,
        })
    }

    /// The Profile.
    #[must_use]
    pub fn profile(&self) -> &str {
        &self.profile
    }

    /// Whether the last backup is as old as the interval of the Instance (`interval_secs` in `.nvmod/backups.json`, an
    /// hour without it), or there is none.
    ///
    /// # Errors
    /// [`ErrorKind::Refused`] when a restore did not finish: the lists are then no state that anyone wants back.
    pub fn due(&self) -> Result<bool, JobError> {
        nvmod_backup::due(&self.instance, &self.profile, clock::now(), &self.config)
            .map_err(|error| from_backup(error, JOB))
    }

    /// Makes the backup.
    ///
    /// # Errors
    /// As [`Automatic::due`]; [`ErrorKind::Failed`] when it cannot be written.
    pub fn make(self) -> Result<Made, JobError> {
        nvmod_instance::restore_note::check_finished(&self.instance, &self.profile)
            .map_err(|why| JobError::new(ErrorKind::Refused, JOB, why))?;
        let made = nvmod_backup::create(&self.instance, &self.profile, clock::now(), false)
            .map_err(|error| from_backup(error, JOB))?;
        Ok(Made { of: self, made })
    }
}

/// A backup that was made by itself.
#[derive(Debug)]
pub struct Made {
    of: Automatic,
    made: Manifest,
}

impl Made {
    /// Its id, which `backup restore` takes.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.made.id
    }

    /// To call when the command did not work: a backup of lists that are still the same is removed again, so that a
    /// command that did nothing leaves nothing. Returns whether the backup is still there.
    #[must_use]
    pub fn after_a_failure(&self) -> bool {
        let of = &self.of;
        let needed = !nvmod_backup::is_as_now(&of.instance, &self.made);
        if !needed {
            nvmod_backup::discard(&of.instance, &of.profile, &self.made.id, of.before);
        }
        needed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::BaseBuilder;

    #[test]
    fn the_commands_that_change_the_lists_get_a_backup_and_no_other() {
        for yes in [
            "install",
            "sort",
            "mods install",
            "mods separator add",
            "mods downloads install",
            "plugins lock",
            "modlist install",
            "profile set",
        ] {
            let words: Vec<&str> = yes.split(' ').collect();
            assert!(changes_lists(&words), "{yes}");
        }
        for no in [
            "mods list",
            "mods downloads hide",
            "mods overwrite move",
            "plugins list",
            "modlist fetch",
            "profile select",
            "backup restore",
            "play",
            "",
        ] {
            let words: Vec<&str> = no.split(' ').collect();
            assert!(!changes_lists(&words), "{no}");
        }
    }

    #[test]
    fn a_backup_is_due_by_the_interval_and_goes_again_when_the_command_changed_nothing() {
        let temp = TempDir::new("automatic-backup");
        let (game, root) = (temp.path().join("game"), temp.path().join("inst"));
        BaseBuilder::steam().write(&game);
        let instance = NvmodInstance::create(&root, &game).unwrap();
        assert!(Automatic::of(&root, Some("Missing")).is_none());
        instance.create_profile("Default").unwrap();
        let of = || Automatic::of(&root, Some("Default")).unwrap();
        let backups = || nvmod_backup::list(&instance, "Default").len();
        let set = |interval: u64| {
            std::fs::create_dir_all(root.join(".nvmod")).unwrap();
            std::fs::write(
                root.join(".nvmod").join("backups.json"),
                format!("{{\"interval_secs\": {interval}}}"),
            )
            .unwrap();
        };
        set(u64::MAX);
        assert!(of().due().unwrap(), "there is none yet");
        let made = of().make().unwrap();
        assert!(!of().due().unwrap(), "the last one is new enough");
        set(0);
        assert!(of().due().unwrap(), "the last one is too old");

        assert!(!made.after_a_failure(), "the lists are the same");
        assert_eq!(backups(), 0);
        let made = of().make().unwrap();
        let lists = instance.profile_dir("Default").join("modlist.txt");
        std::fs::write(lists, "+Half\r\n").unwrap();
        assert!(made.after_a_failure(), "the command stopped half way");
        assert_eq!(backups(), 1);
    }
}
