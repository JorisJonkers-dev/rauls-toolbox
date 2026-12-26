// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-conflicts
//! The one place the conflicts of a base copy read the folder tree, and the names at the top of a folder of files.

/// The base copy's files: every file, `meta.ini` and `.mohidden` names included (they are game files there).
pub(crate) fn collect_base(
    dir: &std::path::Path,
    prefix: &str,
    out: &mut Vec<(String, std::path::PathBuf)>,
) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            collect_base(&entry.path(), &format!("{name}/"), out);
        } else if kind.is_file() {
            out.push((name, entry.path()));
        }
    }
}

/// The `.override` files of archives that lie at the top of `dir`. Empty when it cannot be read.
pub(crate) fn override_files_in(dir: &std::path::Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let is_one = nvdata_vfs::override_file::is_marker(&name) && entry.path().is_file();
            is_one.then_some(name)
        })
        .collect()
}
