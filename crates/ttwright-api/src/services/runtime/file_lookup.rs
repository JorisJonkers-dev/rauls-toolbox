// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use nvbase_files::{CaseFold, OsFs};
use std::path::{Path, PathBuf};

/// Find a file with case-insensitive matching for Linux compatibility.
///
/// The path as given when it exists; otherwise each part is matched without regard to case (Unicode folding, as
/// Windows does): an exact spelling wins, then the first by name.
pub fn find_file_case_insensitive(path: &Path) -> Option<PathBuf> {
    nvbase_files::find_path_ci(&OsFs, path, CaseFold::Unicode)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_path_is_found_in_any_case_below_a_folder_that_exists() {
        let root = std::env::temp_dir().join(format!("ttw-lookup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = Dir(root);
        std::fs::create_dir_all(dir.0.join("Data/Sub")).unwrap();
        std::fs::write(dir.0.join("Data/Sub/File.TXT"), b"x").unwrap();
        // A case-insensitive disk (macOS, Windows) answers with the path as given.
        let found = find_file_case_insensitive(&dir.0.join("data/sub/file.txt")).unwrap();
        assert_eq!(
            found.to_string_lossy().to_lowercase(),
            dir.0
                .join("data/sub/file.txt")
                .to_string_lossy()
                .to_lowercase()
        );
        assert_eq!(find_file_case_insensitive(&dir.0.join("data/none")), None);
    }
}
