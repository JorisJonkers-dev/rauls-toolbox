// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Installing a newer raul over the running one (ADR-0020): the portable core, tested on synthetic folders.
//! Nothing here touches the network or starts a program; the verified, staged files come from the caller.

pub mod extract;
pub mod fetch;
pub mod flow;
pub mod install;
pub mod layout;
pub mod selfcheck;
pub mod swap;
pub mod verify;

use std::path::{Path, PathBuf};

use install::Startup;
use layout::{Layout, Os, Reason};
use selfcheck::Report;

/// The copy of raul that a program runs from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    /// The program.
    pub exe: PathBuf,
    /// The system it runs on.
    pub os: Os,
    /// Its version.
    pub version: String,
    /// Whether it is a build from a checkout, which is no release and gets no updates.
    pub development: bool,
}

impl Running {
    /// The program that calls this, which is `version`. Call it before an update moves files: on Linux the system then
    /// gives the new place of the old program.
    #[must_use]
    pub fn this_program(version: &str) -> Self {
        let exe = std::env::current_exe().unwrap_or_default();
        Self {
            exe,
            os: Os::current(),
            version: version.to_owned(),
            development: crate::build_info::development(),
        }
    }

    /// How this copy is updated: a development build not at all, any other by where it is.
    #[must_use]
    pub fn layout(&self) -> Layout {
        if self.development {
            return Layout::NotHere(Reason::Development);
        }
        self.place()
    }

    fn place(&self) -> Layout {
        layout::detect(&self.exe, self.os)
    }

    /// The check of this copy by itself. `expect` is the version that the update was meant to bring.
    #[must_use]
    pub fn check_itself(&self, expect: Option<&str>) -> Report {
        self.check_in(&self.place(), expect)
    }

    fn check_in(&self, layout: &Layout, expect: Option<&str>) -> Report {
        selfcheck::run_in_process(
            &layout.unit_folder(&self.exe).unwrap_or_default(),
            &self.version,
            expect,
            true,
        )
    }

    /// Settles an update that was installed before this start ([`install::settle_at_start`]), whatever build this is.
    /// Without one it only looks whether a file is there, and writes nothing. Both programs do this when they start:
    /// a power cut during the exchange can leave either one of them missing.
    ///
    /// # Errors
    /// As [`install::settle_at_start`].
    pub fn settle(&self) -> Result<Startup, swap::Error> {
        let Some(folder) = self.journal_folder() else {
            return Ok(Startup::Nothing);
        };
        let layout = self.place();
        let Some(root) = layout.root() else {
            // The exchange may have stopped with the list of files moved away, and then the place cannot be told.
            return self.recover();
        };
        debug_assert_eq!(root, folder);
        install::settle_at_start(root, &|| {
            let report = self.check_in(&layout, None);
            report.problems.into_iter().next().map_or(Ok(()), Err)
        })
    }

    /// Only undoes an exchange that was interrupted. It is for the commands of `raul update`, which judge a finished one
    /// themselves.
    ///
    /// # Errors
    /// As [`swap::recover`].
    pub fn recover(&self) -> Result<Startup, swap::Error> {
        let Some(folder) = self.journal_folder() else {
            return Ok(Startup::Nothing);
        };
        if swap::journal(&folder)?.is_some_and(|j| j.state == swap::State::Swapping) {
            swap::recover(&folder)?;
            Ok(Startup::Recovered)
        } else {
            Ok(Startup::Nothing)
        }
    }

    /// The folder of the program, when an update left its journal there.
    fn journal_folder(&self) -> Option<PathBuf> {
        let journal = Path::new(swap::WORK).join("journal.json");
        let folder = self.exe.parent()?;
        folder.join(journal).is_file().then(|| folder.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::{TempDir, write_file};

    use super::*;

    const NEW: &[u8] = b"raul 2";

    /// A folder with version 2.0.0, just installed over 1.0.0 and not confirmed. Its list says that the program is
    /// `listed`.
    fn installed(listed: &[u8]) -> (TempDir, Running) {
        let temp = TempDir::new("running");
        let list = |program: &[u8]| format!("{}  raul\n", raul_runner::sha256_hex(program));
        write_file(temp.path(), "raul", b"raul 1");
        write_file(temp.path(), extract::INVENTORY, list(b"raul 1").as_bytes());
        let staging = swap::staging_dir(temp.path());
        write_file(&staging, "raul", NEW);
        write_file(&staging, extract::INVENTORY, list(listed).as_bytes());
        let files = ["raul", extract::INVENTORY].map(str::to_owned);
        swap::apply(temp.path(), &files, "1.0.0", "2.0.0").unwrap();
        let running = Running {
            exe: temp.path().join("raul"),
            os: Os::Linux,
            version: "2.0.0".to_owned(),
            development: false,
        };
        (temp, running)
    }

    #[test]
    fn the_first_start_of_a_new_version_confirms_it_and_later_ones_find_nothing() {
        let (_temp, running) = installed(NEW);
        assert!(running.check_itself(Some("2.0.0")).ok);
        assert!(!running.check_itself(Some("3.0.0")).ok);
        assert_eq!(running.settle(), Ok(Startup::Confirmed));
        assert_eq!(running.settle(), Ok(Startup::Nothing));
    }

    #[test]
    fn a_new_version_with_a_changed_file_is_taken_out_again() {
        let (temp, running) = installed(b"something else");
        assert!(matches!(running.settle(), Ok(Startup::RolledBack(_))));
        assert_eq!(std::fs::read(temp.path().join("raul")).unwrap(), b"raul 1");
    }

    /// Version 2.0.0 with both programs, installed over 1.0.0, and 3.0.0 staged. Gives the files of the unit.
    fn two_programs() -> (TempDir, Vec<String>) {
        let temp = TempDir::new("running-power-cut");
        let list = |version: u8| {
            let sum = |name: &str| raul_runner::sha256_hex(format!("{name} {version}").as_bytes());
            format!("{}  raul\n{}  raul-desktop\n", sum("raul"), sum("desktop"))
        };
        let stage = |folder: &Path, version: u8| {
            write_file(folder, "raul", format!("raul {version}").as_bytes());
            write_file(
                folder,
                "raul-desktop",
                format!("desktop {version}").as_bytes(),
            );
            write_file(folder, extract::INVENTORY, list(version).as_bytes());
        };
        let files: Vec<String> = [extract::INVENTORY, "raul", "raul-desktop"]
            .map(str::to_owned)
            .to_vec();
        stage(temp.path(), 1);
        stage(&swap::staging_dir(temp.path()), 2);
        swap::apply(temp.path(), &files, "1.0.0", "2.0.0").unwrap();
        swap::confirm(temp.path()).unwrap();
        stage(&swap::staging_dir(temp.path()), 3);
        (temp, files)
    }

    fn is_version(folder: &Path, version: u8) -> bool {
        [("raul", "raul"), ("raul-desktop", "desktop")]
            .iter()
            .all(|(file, name)| {
                std::fs::read_to_string(folder.join(file))
                    .is_ok_and(|text| text == format!("{name} {version}"))
            })
            && folder.join(extract::INVENTORY).is_file()
    }

    #[test]
    fn a_power_cut_at_any_step_is_ended_by_the_next_start_of_either_program() {
        // Moving the kept version aside, noting that, and two renames for each of three files.
        let steps = 8;
        for program in ["raul", "raul-desktop"] {
            for stop in 0..steps {
                // The same again with the repair itself cut off after each of its own steps.
                for repair in 0..=steps {
                    let (temp, files) = two_programs();
                    let cut = swap::apply_until(temp.path(), &files, &[], "2.0.0", "3.0.0", stop);
                    assert!(cut.is_err(), "stop {stop}");
                    // A program that a power cut took away does not start; the other one does.
                    if !temp.path().join(program).is_file() {
                        continue;
                    }
                    swap::recover_until(temp.path(), repair);
                    if !temp.path().join(program).is_file() {
                        continue;
                    }
                    let running = Running {
                        exe: temp.path().join(program),
                        os: Os::Linux,
                        version: "2.0.0".to_owned(),
                        development: false,
                    };
                    running.settle().unwrap();
                    let at = format!("{program}, stop {stop}, repair {repair}");
                    assert!(is_version(temp.path(), 2), "{at}");
                    let kept = temp.path().join(swap::WORK).join("previous");
                    assert!(is_version(&kept, 1), "the way back is kept: {at}");
                    assert_eq!(running.settle(), Ok(Startup::Nothing), "{at}");
                }
            }
        }
    }

    #[test]
    fn one_of_the_two_programs_is_there_after_a_power_cut_at_any_step() {
        for stop in 0..8 {
            let (temp, files) = two_programs();
            let _ = swap::apply_until(temp.path(), &files, &[], "2.0.0", "3.0.0", stop);
            let there = ["raul", "raul-desktop"]
                .iter()
                .any(|p| temp.path().join(p).is_file());
            assert!(there, "stop {stop}");
        }
    }

    #[test]
    fn a_start_without_an_update_writes_nothing() {
        let temp = TempDir::new("running-plain");
        write_file(temp.path(), extract::INVENTORY, b"");
        let running = Running {
            exe: temp.path().join("raul"),
            os: Os::Linux,
            version: "2.0.0".to_owned(),
            development: true,
        };
        assert_eq!(running.settle(), Ok(Startup::Nothing));
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
        assert_eq!(running.layout(), Layout::NotHere(Reason::Development));
    }
}
