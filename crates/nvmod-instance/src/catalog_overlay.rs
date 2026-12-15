// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-catalog
//! The player's catalogue overlay on disk: the config directory of nvmod and the files of its `catalogue.d` folder.
//! `nvmod-catalog` holds the rules of the overlay and takes the files as text; reading the folder is done here.

use nvmod_catalog::{Catalog, MAX_FILE_BYTES, MAX_FILES, Note, OVERLAY_DIR};
use std::fs;
use std::path::{Path, PathBuf};

fn note(code: &'static str, subject: impl Into<String>, message: impl Into<String>) -> Note {
    Note {
        code,
        subject: subject.into(),
        message: message.into(),
    }
}

/// The config directory of nvmod: `NVMOD_CONFIG_DIR`; else `$XDG_CONFIG_HOME/nvmod` or `~/.config/nvmod`; on
/// Windows `%APPDATA%\nvmod`.
#[must_use]
pub fn config_dir() -> PathBuf {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = var("NVMOD_CONFIG_DIR") {
        return dir;
    }
    if cfg!(windows) {
        return var("APPDATA")
            .unwrap_or_else(|| PathBuf::from("."))
            .join("nvmod");
    }
    var("XDG_CONFIG_HOME")
        .or_else(|| var("HOME").map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("nvmod")
}

/// The methods of [`Catalog`] that read the config directory.
pub trait CatalogOverlayDir: Sized {
    /// The shipped catalogue plus the overlay in the config directory.
    #[must_use]
    fn user() -> Self;

    /// This catalogue plus the files of `<config>/catalogue.d`. A missing folder adds nothing.
    #[must_use]
    fn with_overlay_dir(self, config: &Path) -> Self;
}

impl CatalogOverlayDir for Catalog {
    fn user() -> Catalog {
        Catalog::builtin().with_overlay_dir(&config_dir())
    }

    fn with_overlay_dir(self, config: &Path) -> Catalog {
        let dir = config.join(OVERLAY_DIR);
        let Ok(read) = fs::read_dir(&dir) else {
            return self;
        };
        let mut names: Vec<PathBuf> = read
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "toml") && p.is_file())
            .collect();
        names.sort();
        let mut notes = Vec::new();
        if names.len() > MAX_FILES {
            notes.push(note(
                "catalog.overlay-too-many",
                OVERLAY_DIR,
                format!(
                    "{} files; only the first {MAX_FILES} (by name) are read",
                    names.len()
                ),
            ));
            names.truncate(MAX_FILES);
        }
        let mut files = Vec::new();
        for path in names {
            let name = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            match fs::metadata(&path) {
                Ok(m) if m.len() > MAX_FILE_BYTES => notes.push(note(
                    "catalog.overlay-too-large",
                    &name,
                    format!(
                        "{} bytes; the limit is {MAX_FILE_BYTES}; file ignored",
                        m.len()
                    ),
                )),
                Ok(_) => match fs::read_to_string(&path) {
                    Ok(text) => files.push((name, text)),
                    Err(e) => notes.push(note(
                        "catalog.overlay-invalid",
                        &name,
                        format!("cannot be read: {e}; file ignored"),
                    )),
                },
                Err(e) => notes.push(note(
                    "catalog.overlay-invalid",
                    &name,
                    format!("cannot be read: {e}; file ignored"),
                )),
            }
        }
        let mut catalog = self.with_overlay(&files);
        notes.append(&mut catalog.notes);
        catalog.notes = notes;
        catalog
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROV: &str =
        "[plugin.provenance]\nsource = \"s\"\nverified_on = \"2026-11-14\"\nverified = false\n";

    fn entry(id: &str, dll: &str, extra: &str) -> String {
        format!(
            "schema = 1\n[[plugin]]\nid = \"{id}\"\nname = \"N\"\ndll = \"{dll}\"\n{extra}\n{PROV}"
        )
    }

    #[test]
    fn the_folder_is_read_in_name_order_with_size_and_count_caps() {
        let tmp = std::env::temp_dir().join(format!("nvmod-overlay-{}", std::process::id()));
        let dir = tmp.join(OVERLAY_DIR);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("b.toml"), entry("b", "b.dll", "")).unwrap();
        fs::write(dir.join("a.toml"), entry("a", "a.dll", "")).unwrap();
        fs::write(dir.join("ignored.txt"), "x").unwrap();
        fs::write(
            dir.join("huge.toml"),
            vec![b'#'; usize::try_from(MAX_FILE_BYTES).unwrap() + 1],
        )
        .unwrap();
        let c = Catalog::builtin().with_overlay_dir(&tmp);
        let n = Catalog::builtin().plugins.len();
        assert_eq!(c.plugins[n].id, "a");
        assert_eq!(c.plugins[n + 1].id, "b");
        assert_eq!(c.notes.len(), 1);
        assert_eq!(c.notes[0].code, "catalog.overlay-too-large");
        for i in 0..MAX_FILES {
            fs::write(dir.join(format!("z{i:02}.toml")), "schema = 1\n").unwrap();
        }
        let c = Catalog::builtin().with_overlay_dir(&tmp);
        assert!(c.notes.iter().any(|n| n.code == "catalog.overlay-too-many"));
        let _ = fs::remove_dir_all(&tmp);
        let none = Catalog::builtin().with_overlay_dir(&tmp);
        assert_eq!(none.notes, []);
    }
}
