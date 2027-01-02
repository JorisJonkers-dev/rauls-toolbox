// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Which kind of install the running `raul` is, decided from its own path, the environment and the files beside it
//! (ADR-0020). Only the installs that the file swap can replace are updatable; the others say why, in plain words.

use std::path::{Path, PathBuf};

use super::extract::INVENTORY;

/// The system the program runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    /// Linux.
    Linux,
    /// Windows.
    Windows,
    /// macOS.
    Mac,
}

impl Os {
    /// The system this build runs on.
    #[must_use]
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Linux
        }
    }

    /// The word for the system in a package name and a checksum list (`linux`, `windows`, `macos`).
    #[must_use]
    pub fn marker(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::Mac => "macos",
        }
    }
}

/// Why an install cannot be updated from inside raul.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Installed with Nix, which updates it.
    Nix,
    /// Installed by the system's package manager.
    System,
    /// macOS: updates are downloaded from the release page for now.
    Mac,
    /// The folder cannot be written by this person.
    ReadOnly,
    /// An installer (for example the Windows setup), an `AppImage` or any other way raul cannot replace file by file.
    Other,
    /// A local development build (`crate::build_info`): it is no release, so no update is offered to it.
    Development,
}

impl Reason {
    /// What to tell the person.
    #[must_use]
    pub fn plain(self) -> &'static str {
        match self {
            Self::Nix => "This copy was installed with Nix, so Nix updates it.",
            Self::System => {
                "This copy was installed by your system's package manager, so the package manager updates it."
            }
            Self::Mac => "On a Mac, download the new version from the release page.",
            Self::ReadOnly => {
                "This copy cannot change the folder it is installed in. Download the new version from the release page."
            }
            Self::Other => {
                "This copy was installed in a way that cannot update itself. Download the new version from the release page."
            }
            Self::Development => crate::build_info::NO_UPDATES,
        }
    }
}

/// How this install is updated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Layout {
    /// A folder holding `raul`, `raul-desktop` and `INSTALLED-FILES.sha256` (the tarball or the zip).
    Folder {
        /// The folder.
        root: PathBuf,
        /// The file name of the program in it.
        exe: String,
        /// The system, which decides the archive.
        os: Os,
    },
    /// Not updatable from inside raul.
    NotHere(Reason),
}

impl Layout {
    /// The release file that updates this install to `version`, or `None` when it cannot be updated.
    #[must_use]
    pub fn asset(&self, version: &str) -> Option<String> {
        match self {
            Self::Folder { os, .. } => Some(match os {
                Os::Linux => format!("raul-{version}-linux-x86_64.tar.gz"),
                Os::Windows => format!("raul-{version}-windows-x86_64.zip"),
                Os::Mac => format!("raul-{version}-macos-universal.tar.gz"),
            }),
            Self::NotHere(_) => None,
        }
    }

    /// The folder the update works in (staging, the previous version, the journal), or `None` when not updatable.
    #[must_use]
    pub fn root(&self) -> Option<&Path> {
        match self {
            Self::Folder { root, .. } => Some(root),
            Self::NotHere(_) => None,
        }
    }

    /// The folder that holds the install's `INSTALLED-FILES.sha256` and the files it lists (paths are relative to it).
    /// `exe` is the running program.
    #[must_use]
    pub fn unit_folder(&self, exe: &Path) -> Option<PathBuf> {
        match self {
            Self::Folder { .. } => exe.parent().map(Path::to_path_buf),
            Self::NotHere(_) => None,
        }
    }

    /// The command line program `raul`, which checks the new version after the swap. It is the one that can check:
    /// the window takes no commands.
    #[must_use]
    pub fn program(&self) -> Option<PathBuf> {
        match self {
            Self::Folder { root, os, .. } => {
                let suffix = if *os == Os::Windows { ".exe" } else { "" };
                Some(root.join(format!("raul{suffix}")))
            }
            Self::NotHere(_) => None,
        }
    }

    /// The window `raul-desktop`, when it is the program that updates: the new one must then also start.
    #[must_use]
    pub fn window_program(&self) -> Option<PathBuf> {
        match self {
            Self::Folder { root, exe, .. } if exe.starts_with("raul-desktop") => {
                Some(root.join(exe))
            }
            _ => None,
        }
    }
}

/// Whether a file can be made in `dir` (and then is removed).
fn writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".raul-write-test-{}", std::process::id()));
    let made = std::fs::File::create(&probe).is_ok();
    let _ = std::fs::remove_file(&probe);
    made
}

/// Decide the layout for the program at `exe`.
#[must_use]
pub fn detect(exe: &Path, os: Os) -> Layout {
    if exe.starts_with("/nix/store") {
        return Layout::NotHere(Reason::Nix);
    }
    let Some(dir) = exe.parent() else {
        return Layout::NotHere(Reason::Other);
    };
    if dir.join(INVENTORY).is_file() {
        let Some(name) = exe.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            return Layout::NotHere(Reason::Other);
        };
        return if writable(dir) {
            Layout::Folder {
                root: dir.to_path_buf(),
                exe: name,
                os,
            }
        } else {
            Layout::NotHere(Reason::ReadOnly)
        };
    }
    if os == Os::Linux && (exe.starts_with("/usr") || exe.starts_with("/opt")) {
        return Layout::NotHere(Reason::System);
    }
    if os == Os::Mac {
        // Outside an install folder (an app bundle, a build, or a copy run from anywhere else): the page link is the
        // way to a new version.
        return Layout::NotHere(Reason::Mac);
    }
    Layout::NotHere(Reason::Other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};

    #[test]
    fn a_folder_with_its_list_is_an_updatable_install() {
        let t = TempDir::new("layout-folder");
        write_file(t.path(), "raul", b"x");
        write_file(t.path(), INVENTORY, b"");
        let l = detect(&t.path().join("raul"), Os::Linux);
        assert_eq!(
            l,
            Layout::Folder {
                root: t.path().to_path_buf(),
                exe: "raul".to_owned(),
                os: Os::Linux
            }
        );
        assert_eq!(l.asset("2.0.0").unwrap(), "raul-2.0.0-linux-x86_64.tar.gz");
        assert_eq!(l.root(), Some(t.path()));
        assert_eq!(l.program(), Some(t.path().join("raul")));
        let w = detect(&t.path().join("raul.exe"), Os::Windows);
        assert_eq!(w.asset("2.0.0").unwrap(), "raul-2.0.0-windows-x86_64.zip");
        let m = detect(&t.path().join("raul"), Os::Mac);
        assert_eq!(
            m.asset("2.0.0").unwrap(),
            "raul-2.0.0-macos-universal.tar.gz"
        );
        assert_eq!(m.root(), Some(t.path()));
    }

    #[test]
    fn nix_the_system_a_mac_an_installer_and_a_build_are_not_updated_here() {
        let t = TempDir::new("layout-other");
        write_file(t.path(), "raul", b"x");
        let here = t.path().join("raul");
        for (exe, os, reason) in [
            ("/nix/store/abc-raul/bin/raul", Os::Linux, Reason::Nix),
            ("/usr/bin/raul", Os::Linux, Reason::System),
            (
                "/Applications/Raul.app/Contents/MacOS/raul",
                Os::Mac,
                Reason::Mac,
            ),
        ] {
            assert_eq!(detect(Path::new(exe), os), Layout::NotHere(reason), "{exe}");
        }
        // No list beside it: an installer's folder or a development build.
        assert_eq!(detect(&here, Os::Windows), Layout::NotHere(Reason::Other));
        for reason in [
            Reason::Nix,
            Reason::System,
            Reason::Mac,
            Reason::ReadOnly,
            Reason::Other,
        ] {
            let text = reason.plain();
            assert!(
                !text.contains("raul update") && !text.contains("--"),
                "{text}"
            );
        }
        assert_eq!(Layout::NotHere(Reason::Nix).asset("1.0.0"), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_written_is_read_only() {
        use std::os::unix::fs::PermissionsExt;
        let t = TempDir::new("layout-readonly");
        write_file(t.path(), "raul", b"x");
        write_file(t.path(), INVENTORY, b"");
        std::fs::set_permissions(t.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
        let l = detect(&t.path().join("raul"), Os::Linux);
        std::fs::set_permissions(t.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
        // Running as root can write anywhere: then there is nothing to show.
        if !matches!(l, Layout::Folder { .. }) {
            assert_eq!(l, Layout::NotHere(Reason::ReadOnly));
        }
    }
}
