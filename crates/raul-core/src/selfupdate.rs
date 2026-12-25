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
    /// The `AppImage` it comes from.
    pub appimage: Option<PathBuf>,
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
        let variable = |name| std::env::var_os(name).map(PathBuf::from);
        let exe = std::env::current_exe().unwrap_or_default();
        Self {
            appimage: own_appimage(&exe, variable("APPIMAGE"), variable("APPDIR")),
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
        layout::detect(&self.exe, self.appimage.as_deref(), self.os)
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
            matches!(layout, Layout::Folder { .. } | Layout::Bundle { .. }),
        )
    }

    /// Settles an update that was installed before this start ([`install::settle_at_start`]), whatever build this is.
    /// Without one it only looks whether a file is there, and writes nothing.
    ///
    /// # Errors
    /// As [`install::settle_at_start`].
    pub fn settle(&self) -> Result<Startup, swap::Error> {
        let journal = Path::new(swap::WORK).join("journal.json");
        // The update works in the folder of the program or of its AppImage, or in the one that holds the app bundle.
        let mut near = self
            .exe
            .ancestors()
            .skip(1)
            .take(4)
            .chain(self.appimage.as_deref().and_then(Path::parent));
        if !near.any(|folder| folder.join(&journal).is_file()) {
            return Ok(Startup::Nothing);
        }
        let layout = self.place();
        let Some(root) = layout.root() else {
            return Ok(Startup::Nothing);
        };
        install::settle_at_start(root, &|| {
            let report = self.check_in(&layout, None);
            report.problems.into_iter().next().map_or(Ok(()), Err)
        })
    }
}

/// The `AppImage` that `exe` runs from. The variable `APPIMAGE` alone does not say it: a terminal that is an `AppImage`
/// itself hands its own to every program in it, and an update would then replace the terminal. The program must be in
/// the folder that this `AppImage` is mounted at.
fn own_appimage(exe: &Path, image: Option<PathBuf>, mounted: Option<PathBuf>) -> Option<PathBuf> {
    let mounted = mounted?;
    let real = mounted.canonicalize().unwrap_or(mounted);
    image.filter(|_| real.is_absolute() && exe.starts_with(real))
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
            appimage: None,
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

    #[test]
    fn an_appimage_and_an_app_bundle_are_settled_where_their_update_works() {
        let temp = TempDir::new("running-single");
        write_file(temp.path(), "raul.AppImage", b"raul 1");
        write_file(&swap::staging_dir(temp.path()), "raul.AppImage", NEW);
        let settle = |running: &Running, files: &[&str]| {
            let files: Vec<String> = files.iter().map(|file| (*file).to_owned()).collect();
            swap::apply(temp.path(), &files, "1.0.0", "2.0.0").unwrap();
            running.settle()
        };
        let mut running = Running {
            exe: temp.path().join("mounted/usr/bin/raul"),
            appimage: Some(temp.path().join("raul.AppImage")),
            os: Os::Linux,
            version: "2.0.0".to_owned(),
            development: false,
        };
        assert_eq!(settle(&running, &["raul.AppImage"]), Ok(Startup::Confirmed));

        let list = format!("Raul.app/{}", extract::INVENTORY);
        let program = format!("Raul.app/{}", layout::BUNDLE_PROGRAM);
        for (folder, bytes) in [
            (temp.path().to_path_buf(), &b"raul 1"[..]),
            (swap::staging_dir(temp.path()), NEW),
        ] {
            let sums = format!(
                "{}  {}\n",
                raul_runner::sha256_hex(bytes),
                layout::BUNDLE_PROGRAM
            );
            write_file(&folder, &program, bytes);
            write_file(&folder, &list, sums.as_bytes());
        }
        running.exe = temp.path().join(&program);
        running.appimage = None;
        running.os = Os::Mac;
        assert_eq!(settle(&running, &[&program, &list]), Ok(Startup::Confirmed));
    }

    #[test]
    fn a_start_without_an_update_writes_nothing() {
        let temp = TempDir::new("running-plain");
        write_file(temp.path(), extract::INVENTORY, b"");
        let running = Running {
            exe: temp.path().join("raul"),
            appimage: Some(temp.path().join("raul.AppImage")),
            os: Os::Linux,
            version: "2.0.0".to_owned(),
            development: true,
        };
        assert_eq!(running.settle(), Ok(Startup::Nothing));
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
        assert_eq!(running.layout(), Layout::NotHere(Reason::Development));
    }

    #[test]
    fn the_appimage_of_another_program_is_not_this_install() {
        let temp = TempDir::new("running-appimage");
        write_file(temp.path(), "mount/usr/bin/raul", b"");
        let mounted = temp.path().canonicalize().unwrap().join("mount");
        let image = || Some(PathBuf::from("/apps/terminal.AppImage"));
        let of = |exe: &Path, dir| own_appimage(exe, image(), dir);
        let inside = mounted.join("usr/bin/raul");
        assert_eq!(of(&inside, Some(mounted.clone())), image());
        assert_eq!(of(&temp.path().join("raul"), Some(mounted)), None);
        assert_eq!(of(&inside, None), None);
        assert_eq!(of(&inside, Some(PathBuf::new())), None);
    }
}
