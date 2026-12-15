// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-formats
//! Reading a whole file with a size limit, so that a hostile folder cannot make a reader allocate without bound.

use std::io::Read;
use std::path::Path;

/// Largest text file read, in bytes. A `modlist.txt` of 400 mods is about 15 KiB; a `meta.ini` with a long
/// description is tens of KiB.
pub const MAX_TEXT_FILE: u64 = 16 * 1024 * 1024;

/// Read a file whole, refusing one larger than [`MAX_TEXT_FILE`] (so a hostile instance cannot make a reader
/// allocate without bound).
///
/// # Errors
/// The file cannot be read, or is larger than the limit.
pub fn read_limited(path: &Path) -> std::io::Result<Vec<u8>> {
    read_limited_from(std::fs::File::open(path)?)
}

/// Read a reader whole, refusing more than [`MAX_TEXT_FILE`] bytes: the part of [`read_limited`] that does not open
/// a file, so that it can be tested and fuzzed on bytes.
///
/// # Errors
/// The reader fails, or gives more than the limit.
pub fn read_limited_from(reader: impl Read) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(MAX_TEXT_FILE + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_TEXT_FILE {
        return Err(std::io::Error::other(format!(
            "larger than {MAX_TEXT_FILE} bytes"
        )));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_limited_reads_small_files_and_refuses_missing_ones() {
        let dir = std::env::temp_dir().join(format!("nvmod-text-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), b"hi").unwrap();
        assert_eq!(read_limited(&dir.join("a.txt")).unwrap(), b"hi");
        assert!(read_limited(&dir.join("missing")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_reader_of_exactly_the_limit_is_read_and_one_byte_more_is_refused() {
        let at_limit = std::io::repeat(7).take(MAX_TEXT_FILE);
        assert_eq!(
            read_limited_from(at_limit).unwrap().len() as u64,
            MAX_TEXT_FILE
        );
        let over = std::io::repeat(7).take(MAX_TEXT_FILE + 1);
        let error = read_limited_from(over).unwrap_err();
        assert!(error.to_string().contains("larger than"), "{error}");
        assert_eq!(read_limited_from(std::io::empty()).unwrap(), b"");
    }
}
