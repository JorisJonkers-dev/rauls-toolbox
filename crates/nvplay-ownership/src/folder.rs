// SPDX-License-Identifier: GPL-3.0-only

//! Which data folder a record belongs to.

use nvbase_digest::Sha256;

/// How many bytes from the start of the main file count.
pub const START_BYTES: usize = 64 * 1024;

/// The identity of the data folder whose main file is called `main_file`, has `size` bytes and starts with `start`.
///
/// The main file is the one that every load order of the game starts with. Whoever asks reads its first [`START_BYTES`]
/// bytes, or all of it when it is shorter; more than that is not looked at, so that a start does not wait for a file of
/// some hundred megabytes. The folder may be moved, and a mod changes nothing. Another version of the main file is
/// another folder.
#[must_use]
pub fn data_folder_id(main_file: &str, size: u64, start: &[u8]) -> String {
    let name = main_file.to_ascii_lowercase();
    let start = Sha256::of(&start[..start.len().min(START_BYTES)]).to_hex();
    let text = format!("data-folder/1\n{name}\n{size}\n{start}\n");
    format!("sha256:{}", Sha256::of(text.as_bytes()).to_hex())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_known_by_the_name_the_size_and_the_start_of_its_main_file() {
        let id = data_folder_id("Base.esm", 9, b"made up!!");
        assert_eq!(id, data_folder_id("base.ESM", 9, b"made up!!"));
        for other in [
            data_folder_id("Other.esm", 9, b"made up!!"),
            data_folder_id("Base.esm", 10, b"made up!!"),
            data_folder_id("Base.esm", 9, b"made up!?"),
        ] {
            assert_ne!(id, other);
        }
        assert!(id.starts_with("sha256:") && id.len() == 71, "{id}");
    }

    #[test]
    fn only_the_start_counts_so_nobody_has_to_read_the_rest() {
        let long = vec![7; START_BYTES + 5];
        let size = long.len() as u64;
        assert_eq!(
            data_folder_id("Base.esm", size, &long),
            data_folder_id("Base.esm", size, &long[..START_BYTES])
        );
    }
}
