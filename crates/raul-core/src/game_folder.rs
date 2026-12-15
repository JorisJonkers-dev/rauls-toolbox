// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The game folder an Instance is made from, and the one an existing Instance was made from.
//!
//! An Instance records its base copy once, when it is made (`nvmod-instance.json`, `base`). Nothing can change that
//! record afterwards, so the base has to be the New Vegas folder the person chose before the Instance is made, and an
//! Instance that points elsewhere has to be found out, not used.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// The file that holds an Instance's record.
const RECORD: &str = "nvmod-instance.json";

/// Why `base` cannot be the base copy of an Instance, `None` when it can. A base copy is a folder with a `Data`
/// folder holding `FalloutNV.esm`; anything else would make an Instance that fails at the first mod.
#[must_use]
pub fn refusal(base: &Path) -> Option<String> {
    if !base.is_dir() {
        return Some(format!("{} is not a folder", base.display()));
    }
    if !base.join("Data").is_dir() {
        return Some(format!(
            "the game folder {} has no Data folder; choose the New Vegas folder, the one with FalloutNV.exe and Data in it",
            base.display()
        ));
    }
    if !base.join("Data").join("FalloutNV.esm").is_file() {
        return Some(format!(
            "the game folder {} has no Data\\FalloutNV.esm; choose the New Vegas folder, the one with FalloutNV.exe and Data in it",
            base.display()
        ));
    }
    None
}

/// The base copy an Instance folder records, `None` when there is no readable record.
#[must_use]
pub fn recorded_base(instance: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(instance.join(RECORD)).ok()?;
    let record: Value = serde_json::from_str(&text).ok()?;
    record.get("base")?.as_str().map(PathBuf::from)
}

/// What is wrong with the Instance at `instance` when it was not made from `game`, `None` when it was, or when there
/// is no Instance (nothing to repair). The message tells the person what to do, since no command changes the base.
#[must_use]
pub fn mismatch(instance: &Path, game: &Path) -> Option<String> {
    let base = recorded_base(instance)?;
    if same_folder(&base, game) {
        return None;
    }
    Some(format!(
        "This Instance was made for {}, not for the game folder {}. Its base copy cannot be changed, so move the \
         Instance folder {} out of the way (or delete it if it holds nothing you need), then run setup again.",
        base.display(),
        game.display(),
        instance.display()
    ))
}

/// Whether two paths name one folder: equal once trailing separators are dropped, or equal as folders that exist.
fn same_folder(a: &Path, b: &Path) -> bool {
    let trim = |p: &Path| p.to_string_lossy().trim_end_matches(['/', '\\']).to_owned();
    if trim(a) == trim(b) {
        return true;
    }
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(dir: &Path) {
        std::fs::create_dir_all(dir.join("Data")).unwrap();
        std::fs::write(dir.join("Data").join("FalloutNV.esm"), b"synthetic").unwrap();
    }

    #[test]
    fn a_folder_without_a_data_folder_is_refused() {
        let dir = tempfile_dir("no-data");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(refusal(&dir).unwrap().contains("has no Data folder"));
    }

    #[test]
    fn a_folder_with_data_but_no_master_is_refused() {
        let dir = tempfile_dir("no-master");
        std::fs::create_dir_all(dir.join("Data")).unwrap();
        assert!(refusal(&dir).unwrap().contains("FalloutNV.esm"));
    }

    #[test]
    fn a_game_folder_is_accepted() {
        let dir = tempfile_dir("game");
        game(&dir);
        assert_eq!(refusal(&dir), None);
    }

    #[test]
    fn an_instance_made_for_the_same_folder_has_no_mismatch() {
        let root = tempfile_dir("same");
        let g = root.join("game");
        game(&g);
        let i = root.join("instance");
        write_record(&i, &g);
        assert_eq!(mismatch(&i, &g), None);
        assert_eq!(mismatch(&i, &g.join("")), None);
    }

    #[test]
    fn an_instance_made_for_another_folder_says_how_to_repair_it() {
        let root = tempfile_dir("other");
        let g = root.join("game");
        game(&g);
        let i = root.join("instance");
        write_record(&i, &root.join("games-nv"));
        let why = mismatch(&i, &g).unwrap();
        assert!(why.contains("run setup again"), "{why}");
        assert!(why.contains(&i.display().to_string()), "{why}");
    }

    #[test]
    fn a_folder_with_no_instance_has_nothing_to_repair() {
        let root = tempfile_dir("none");
        assert_eq!(mismatch(&root.join("instance"), &root.join("game")), None);
    }

    fn write_record(instance: &Path, base: &Path) {
        std::fs::create_dir_all(instance).unwrap();
        let text = serde_json::json!({
            "schema_version": 2,
            "base": base,
            "storefront": "steam",
            "target": "nv-rs",
        });
        std::fs::write(instance.join(RECORD), text.to_string()).unwrap();
    }

    fn tempfile_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("raul-game-folder-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }
}
