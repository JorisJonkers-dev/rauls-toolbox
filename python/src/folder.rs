// SPDX-License-Identifier: GPL-3.0-only

//! The plugins in a folder, and the order in which they load.

use std::borrow::Cow;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use nvdata_loadorder::pluginlist::parse_plugin_list;

use crate::failure::{Failure, guarded};
use crate::loaded::PluginFile;

/// The plugin files at the top of a folder, the oldest first; those of one time by name.
///
/// # Errors
/// [`Failure::System`] when the folder cannot be read.
pub fn plugins_in(folder: &Path) -> Result<Vec<PathBuf>, Failure> {
    let failed = |error| Failure::system(folder, error);
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        if is_plugin(&path) && path.is_file() {
            let time = fs::metadata(&path).and_then(|about| about.modified());
            let time = time.map_err(|error| Failure::system(&path, error))?;
            found.push((time, path));
        }
    }
    found.sort();
    Ok(found.into_iter().map(|(_, path)| path).collect())
}

fn is_plugin(path: &Path) -> bool {
    path.extension().is_some_and(|ending| {
        ["esm", "esp"]
            .iter()
            .any(|known| ending.eq_ignore_ascii_case(known))
    })
}

pub(crate) fn name_of(path: &Path) -> Cow<'_, str> {
    path.file_name().unwrap_or_default().to_string_lossy()
}

/// Whether two paths have the same file name; capitals do not matter.
pub(crate) fn same_name(one: &Path, other: &Path) -> bool {
    name_of(one).to_lowercase() == name_of(other).to_lowercase()
}

/// The same files with every master before the others. The mark in the header says what a master is.
///
/// # Errors
/// As [`PluginFile::open`].
pub fn masters_first(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>, Failure> {
    let (mut masters, mut others) = (Vec::new(), Vec::new());
    for path in paths {
        let plugin = guarded(Some(&path), || PluginFile::open(&path))?;
        if plugin.header.is_master() {
            &mut masters
        } else {
            &mut others
        }
        .push(path);
    }
    masters.append(&mut others);
    Ok(masters)
}

/// The plugins of a folder in the order of the game: masters first, then by the time of the file.
///
/// `[documented: LOOT, "Introduction To Load Orders",
/// https://loot.github.io/docs/help/introduction-to-load-orders/]`: masters load before the other plugins, a setting
/// inside the plugin makes it one, and for Fallout 3 and New Vegas the times of the files give the order. What two files
/// with one time do is open; here the name decides.
///
/// # Errors
/// As [`plugins_in`] and [`masters_first`].
pub fn in_the_order_of_the_game(folder: &Path) -> Result<Vec<PathBuf>, Failure> {
    masters_first(plugins_in(folder)?)
}

/// The plugins of a folder that these names say, in their order. Capitals do not matter, unless the folder has two plugins
/// that differ in nothing else.
///
/// # Errors
/// [`Failure::System`] for a name that no plugin in the folder has.
pub fn by_name<S: AsRef<str>>(folder: &Path, names: &[S]) -> Result<Vec<PathBuf>, Failure> {
    let there = plugins_in(folder)?;
    let find = |name: &S| {
        let name = name.as_ref();
        let like = |path: &&PathBuf| name_of(path).to_lowercase() == name.to_lowercase();
        let found = there.iter().filter(like);
        let found = found.min_by_key(|path| name_of(path) != name);
        found.cloned().ok_or_else(|| {
            let reason = "the folder has no plugin with this name";
            let error = io::Error::new(io::ErrorKind::NotFound, reason);
            Failure::system(&folder.join(name), error)
        })
    };
    names.iter().map(find).collect()
}

/// The names in a `loadorder.txt` or a `plugins.txt`.
///
/// # Errors
/// [`Failure::System`] when the file cannot be read.
pub fn names_in(list: &Path) -> Result<Vec<String>, Failure> {
    let bytes = fs::read(list).map_err(|error| Failure::system(list, error))?;
    Ok(parse_plugin_list(&bytes))
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::time::{Duration, SystemTime};

    use nvdata_testkit::modfolder::ModFolder;
    use nvdata_testkit::plugin_file::PluginFile as Made;
    use nvdata_testkit::{TempDir, case_sensitive};

    use super::*;

    fn names(paths: &[PathBuf]) -> Vec<String> {
        let names = paths.iter().filter_map(|path| path.file_name());
        names
            .map(|name| name.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_folder_loads_its_masters_first_and_then_the_older_file() {
        let place = TempDir::new("python-folder");
        let plugin = |master| Made::new().master_flag(master).build();
        // The newest plugin is a master, and only the mark in the file says so.
        let folder = ModFolder::new(place.path().join("Data"))
            .file("b.esp", &plugin(false))
            .file("a.ESP", &plugin(false))
            .file("marked.esp", &plugin(true))
            .file("notes.txt", b"no plugin")
            .file("folder.esm/a.esp", &plugin(false))
            .write();
        for (at, name) in [(1, "b.esp"), (2, "a.ESP"), (3, "marked.esp")] {
            let file = File::options().write(true).open(folder.join(name));
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000 + 60 * at);
            file.unwrap().set_modified(time).unwrap();
        }
        let order = in_the_order_of_the_game(&folder).unwrap();
        assert_eq!(names(&order), ["marked.esp", "b.esp", "a.ESP"]);
        assert_eq!(
            names(&by_name(&folder, &["A.esp", "b.esp"]).unwrap()),
            ["a.ESP", "b.esp"]
        );
        if case_sensitive(place.path()) {
            // The other spelling is a file of its own there, and it is the older one.
            let _ = ModFolder::new(&folder)
                .file("a.esp", &plugin(false))
                .write();
            let file = File::options().write(true).open(folder.join("a.esp"));
            file.unwrap().set_modified(SystemTime::UNIX_EPOCH).unwrap();
            for name in ["a.ESP", "a.esp"] {
                assert_eq!(names(&by_name(&folder, &[name]).unwrap()), [name]);
            }
        }
        let gone = by_name(&folder, &["b.esp", "gone.esp"]).unwrap_err();
        assert!(matches!(gone, Failure::System { path, .. } if path == folder.join("gone.esp")));
    }
}
