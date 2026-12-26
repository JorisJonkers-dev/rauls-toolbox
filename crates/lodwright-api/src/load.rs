// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-api
//! Finding and reading the plugins of a load order in a data folder, choosing worlds, and reading the other files a
//! caller names.

use nvbase_files::FileSystem as _;
use std::path::{Path, PathBuf};

use lodwright_contract::{Sha256Stream, TerrainRequest};
use lodwright_core::plugin;
use lodwright_core::worldspace::Worldspace;

use crate::Error;

/// The plugins of a load order, parsed, and the digest of the files they came from.
#[derive(Debug)]
pub struct LoadedPlugins {
    /// Plugin names (as given) and contents, in load order.
    pub plugins: Vec<(String, plugin::Plugin)>,
    /// `sha256:` over each plugin's lowercase name, size and contents, in load order. A hash, never content.
    pub inputs_digest: String,
}

impl LoadedPlugins {
    /// Forgets the land that `terrain` leaves out (`exclude_plugins` and `only_plugins`), as a run does.
    ///
    /// # Errors
    /// As [`land_counts`].
    pub fn leave_out_land(&mut self, terrain: &TerrainRequest) -> Result<(), Error> {
        let names: Vec<String> = self.plugins.iter().map(|(name, _)| name.clone()).collect();
        self.forget_land(&land_counts(terrain, &names)?);
        Ok(())
    }

    /// Forgets the land of each plugin whose land does not count.
    pub(crate) fn forget_land(&mut self, counts: &[bool]) {
        for ((_, plugin), counts) in self.plugins.iter_mut().zip(counts) {
            if !counts {
                plugin.forget_land();
            }
        }
    }
}

/// Whether the land of each of `plugins` counts, by `terrain.exclude_plugins` and `terrain.only_plugins`.
///
/// # Errors
/// `request_invalid` when a rule names a plugin that is not in the load order.
pub(crate) fn land_counts(
    terrain: &TerrainRequest,
    plugins: &[String],
) -> Result<Vec<bool>, Error> {
    lodwright_gen::land_counts(terrain, plugins)
        .map_err(|e| Error::new("request_invalid", "the request is not valid").with_detail(e))
}

/// Plugin names from a load-order text file: one per line, blank lines and `#` comments skipped, a leading `*`
/// (the active marker of a plugins list) removed.
pub fn parse_load_order(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.trim_start_matches('*').trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

/// The file of plugin `name` in `data`, matched without regard to case (a Windows game folder on Linux often
/// differs in case from the names in a load order).
///
/// # Errors
/// `plugin_name_invalid` for a name that is not a file name, `data_unreadable`, or `plugin_not_found`.
pub fn find_plugin(data: &Path, name: &str) -> Result<PathBuf, Error> {
    if name.contains(['/', '\\']) || name == ".." || name == "." {
        return Err(Error::new(
            "plugin_name_invalid",
            format!("plugin name {name:?} must be a file name"),
        ));
    }
    nvbase_files::OsFs.list(data).map_err(|e| {
        Error::new("data_unreadable", "cannot read the data folder").with_detail(e.to_string())
    })?;
    nvbase_files::find_ci(
        &nvbase_files::OsFs,
        data,
        name,
        nvbase_files::Want::Any,
        nvbase_files::CaseFold::Ascii,
    )
    .ok_or_else(|| {
        Error::new(
            "plugin_not_found",
            format!("plugin {name} not found in the data folder"),
        )
    })
}

/// Read every plugin of the load order, in order.
///
/// # Errors
/// As [`load_plugins_with`].
pub fn load_plugins(data: &Path, names: &[String]) -> Result<LoadedPlugins, Error> {
    load_plugins_with(data, names, plugin::ReadOptions::default())
}

/// Read every plugin of the load order, keeping what `options` asks for.
///
/// # Errors
/// `no_plugins`, the errors of [`find_plugin`], `plugin_unreadable`, `plugin_invalid`, or `master_order` when a
/// master comes after a plugin that needs it or is missing.
pub fn load_plugins_with(
    data: &Path,
    names: &[String],
    options: plugin::ReadOptions,
) -> Result<LoadedPlugins, Error> {
    load_plugins_asking(data, names, options, &mut |_| Ok(()))
}

/// [`load_plugins_with`], with `may` asked before each plugin is read, with the size of its file. When it refuses, its
/// error is the answer.
pub(crate) fn load_plugins_asking(
    data: &Path,
    names: &[String],
    options: plugin::ReadOptions,
    may: &mut dyn FnMut(u64) -> Result<(), Error>,
) -> Result<LoadedPlugins, Error> {
    if names.is_empty() {
        return Err(Error::new("no_plugins", "no plugins given"));
    }
    let mut plugins = Vec::with_capacity(names.len());
    let mut digest = Sha256Stream::new();
    let mut headers = Vec::with_capacity(names.len());
    for name in names {
        let path = find_plugin(data, name)?;
        may(std::fs::metadata(&path).map_or(0, |m| m.len()))?;
        let bytes = std::fs::read(&path).map_err(|e| {
            Error::new("plugin_unreadable", format!("cannot read plugin {name}"))
                .with_detail(e.to_string())
        })?;
        digest.update(name.to_ascii_lowercase().as_bytes());
        digest.update(&(bytes.len() as u64).to_le_bytes());
        digest.update(&bytes);
        // The header read for the check of the order of masters: Windows-1252 names, and a cut field refused.
        let header = nvdata_esm::read_header_with(&bytes, nvdata_esm::Rules::LODWRIGHT)
            .map_err(|e| Error::new("plugin_invalid", format!("plugin {name}: {e}")))?;
        headers.push((
            name.clone(),
            header.master_names(nvdata_esm::Encoding::Windows1252),
        ));
        let parsed = plugin::read_with(&bytes, options)
            .map_err(|e| Error::new("plugin_invalid", format!("plugin {name}: {e}")))?;
        plugins.push((name.clone(), parsed));
    }
    nvdata_esm::check_master_order(&headers)
        .map_err(|reason| Error::new("master_order", reason))?;
    Ok(LoadedPlugins {
        plugins,
        inputs_digest: digest.finish(),
    })
}

/// The worlds of `worlds` that `wanted` names, matched without regard to case; every world when `wanted` is
/// `None`.
///
/// # Errors
/// `world_not_found` when no world has that name (the error lists the names there are), `no_worlds` when
/// `wanted` is `None` and there are none.
pub fn select_worlds<'a>(
    worlds: &'a [Worldspace],
    wanted: Option<&str>,
) -> Result<Vec<&'a Worldspace>, Error> {
    let names = || {
        worlds
            .iter()
            .map(Worldspace::name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    match wanted {
        Some(name) => {
            let found: Vec<&Worldspace> = worlds
                .iter()
                .filter(|w| w.name().eq_ignore_ascii_case(name))
                .collect();
            if found.is_empty() {
                Err(Error::new(
                    "world_not_found",
                    format!("no worldspace named {name}; found: {}", names()),
                ))
            } else {
                Ok(found)
            }
        }
        None if worlds.is_empty() => Err(Error::new(
            "no_worlds",
            "the plugins define no worldspace with terrain",
        )),
        None => Ok(worlds.iter().collect()),
    }
}

/// Read every plugin of the load order (in order) and assemble all the worldspaces at once.
///
/// # Errors
/// As [`load_plugins`], and `load_order_invalid` when the worldspaces cannot be assembled.
pub fn load_worlds(data: &Path, names: &[String]) -> Result<Vec<Worldspace>, Error> {
    let loaded = load_plugins(data, names)?;
    Worldspace::from_load_order(&loaded.plugins)
        .map_err(|e| Error::new("load_order_invalid", e.to_string()))
}

/// The text of `file`.
pub(crate) fn read_text(file: &Path) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| e.to_string())
}

/// Whether `dir` is a folder whose entries can be listed.
pub(crate) fn is_readable_folder(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok()
}

/// The size of `file`, which must be a regular file. The error does not name the path.
pub(crate) fn file_size(file: &Path) -> Result<u64, String> {
    let metadata =
        std::fs::metadata(file).map_err(|e| format!("cannot read the file: {}", e.kind()))?;
    if metadata.is_file() {
        Ok(metadata.len())
    } else {
        Err("not a regular file".to_owned())
    }
}

/// At most `limit` bytes from the start of `file`. The error does not name the path.
pub(crate) fn read_start(file: &Path, limit: u64) -> Result<Vec<u8>, String> {
    use std::io::Read as _;
    let mut start = Vec::new();
    std::fs::File::open(file)
        .and_then(|opened| opened.take(limit).read_to_end(&mut start))
        .map_err(|e| format!("cannot read the file: {}", e.kind()))?;
    Ok(start)
}

/// Write `bytes` to `file`: all of them, or nothing. They go to a new file next to it, which then takes its name.
pub(crate) fn write_bytes(file: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut name = file.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let part = file.with_file_name(name);
    std::fs::write(&part, bytes)
        .and_then(|()| std::fs::rename(&part, file))
        .map_err(|e| {
            let _ = std::fs::remove_file(&part);
            e.to_string()
        })
}

/// The plugin names of the load-order file `file` (see [`parse_load_order`]).
///
/// # Errors
/// `load_order_unreadable`.
pub fn read_load_order(file: &Path) -> Result<Vec<String>, Error> {
    read_text(file)
        .map(|text| parse_load_order(&text))
        .map_err(|e| {
            Error::new("load_order_unreadable", "cannot read the load-order file").with_detail(e)
        })
}

#[cfg(test)]
mod tests {
    use super::{find_plugin, load_plugins, load_worlds, parse_load_order};
    use lodwright_testkit::land::Heights;
    use lodwright_testkit::world::{SyntheticWorld, world_plugin};
    use lodwright_testkit::{covers, ids};

    fn temp(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("lodwright-load-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_load_order_file_skips_comments_blanks_and_active_markers() {
        covers(&[ids::generate::run::LOAD_ORDER_FILE]);
        let text = "# plugins\n\n*FalloutNV.esm\n  *DeadMoney.esm  \nMyMod.esp\n*\n";
        assert_eq!(
            parse_load_order(text),
            ["FalloutNV.esm", "DeadMoney.esm", "MyMod.esp"]
        );
    }

    #[test]
    fn plugins_are_found_without_regard_to_case() {
        covers(&[ids::generate::run::LOAD_ORDER_FILE]);
        let dir = temp("case");
        std::fs::write(dir.join("FALLOUTNV.ESM"), b"x").unwrap();
        assert_eq!(
            find_plugin(&dir, "FalloutNV.esm").unwrap(),
            dir.join("FALLOUTNV.ESM")
        );
    }

    #[test]
    fn an_exact_case_match_wins() {
        let dir = temp("exact");
        std::fs::write(dir.join("a.esm"), b"x").unwrap();
        std::fs::write(dir.join("A.ESM"), b"x").unwrap();
        assert_eq!(find_plugin(&dir, "a.esm").unwrap(), dir.join("a.esm"));
    }

    #[test]
    fn a_missing_plugin_is_named_and_the_path_is_not_echoed() {
        let dir = temp("missing");
        let err = find_plugin(&dir, "Nope.esm").unwrap_err();
        assert_eq!(err.code, "plugin_not_found");
        assert_eq!(err.summary, "plugin Nope.esm not found in the data folder");
    }

    #[test]
    fn names_with_separators_are_refused() {
        let dir = temp("sep");
        for bad in ["../x.esm", "a/b.esm", "a\\b.esm", "..", "."] {
            assert!(find_plugin(&dir, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn an_unreadable_data_folder_is_an_error() {
        let err = find_plugin(std::path::Path::new("/definitely/not/here"), "a.esm").unwrap_err();
        assert_eq!(err.code, "data_unreadable");
        assert!(err.summary.starts_with("cannot read the data folder"));
        assert!(
            !err.summary.contains(['/', '\\']),
            "the summary is plain prose: {}",
            err.summary
        );
        assert!(err.detail.is_some(), "the OS error text is in the detail");
    }

    #[test]
    fn worlds_load_through_a_master_and_an_override() {
        let dir = temp("load");
        let base = SyntheticWorld::new(0xA00, "Mojave").cell(0, 0, Heights::flat(8.0));
        let patch = SyntheticWorld::new(0xA00, "Mojave").cell(1, 0, Heights::flat(16.0));
        std::fs::write(dir.join("Base.esm"), world_plugin(&[], &base, false)).unwrap();
        std::fs::write(
            dir.join("patch.esp"),
            world_plugin(&["Base.esm"], &patch, true),
        )
        .unwrap();
        let worlds = load_worlds(&dir, &["Base.esm".into(), "Patch.esp".into()]).unwrap();
        assert_eq!(worlds.len(), 1);
        assert_eq!(worlds[0].cell_count(), 2);
    }

    #[test]
    fn the_inputs_digest_changes_with_plugin_contents_and_not_with_the_folder() {
        covers(&[ids::generate::run::INPUTS_DIGEST]);
        let world = SyntheticWorld::new(0xA00, "W").cell(0, 0, Heights::flat(8.0));
        let other = SyntheticWorld::new(0xA00, "W").cell(0, 0, Heights::flat(16.0));
        let (one, two, three) = (temp("d1"), temp("d2"), temp("d3"));
        std::fs::write(one.join("A.esm"), world_plugin(&[], &world, false)).unwrap();
        std::fs::write(two.join("a.ESM"), world_plugin(&[], &world, false)).unwrap();
        std::fs::write(three.join("A.esm"), world_plugin(&[], &other, false)).unwrap();
        let digest =
            |dir: &std::path::Path| load_plugins(dir, &["A.esm".into()]).unwrap().inputs_digest;
        assert_eq!(digest(&one), digest(&two));
        assert_ne!(digest(&one), digest(&three));
        assert!(digest(&one).starts_with("sha256:"));
    }

    #[test]
    fn errors_name_the_plugin_that_failed() {
        let dir = temp("bad");
        std::fs::write(dir.join("Bad.esp"), b"not a plugin at all, just text").unwrap();
        let err = load_worlds(&dir, &["Bad.esp".into()]).unwrap_err();
        assert_eq!(err.code, "plugin_invalid");
        assert!(err.summary.starts_with("plugin Bad.esp: "), "{err}");
        let err = load_worlds(&dir, &[]).unwrap_err();
        assert!(err.summary.contains("no plugins given"));
        let world = SyntheticWorld::new(1, "W").cell(0, 0, Heights::flat(8.0));
        std::fs::write(
            dir.join("Orphan.esp"),
            world_plugin(&["Gone.esm"], &world, false),
        )
        .unwrap();
        let err = load_worlds(&dir, &["Orphan.esp".into()]).unwrap_err();
        assert_eq!(err.summary, "master Gone.esm is not in the load order");
    }
}
