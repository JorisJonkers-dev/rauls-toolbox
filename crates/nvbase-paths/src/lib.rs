// SPDX-License-Identifier: GPL-3.0-only

//! Relative paths that cannot leave their root, and the home folder written as `~`.
//!
//! Paths arrive from untrusted input: mod archives, launch plans, mod lists. A [`RelPath`]
//! exists only when the path stays inside whatever folder it is later joined to.

#![forbid(unsafe_code)]

use std::fmt;
use std::path::{Path, PathBuf};

/// A relative path made of plain names: no `..`, no root, no drive prefix, no empty part.
///
/// Parts are stored with `/` between them, whatever separator the input used.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RelPath(String);

/// Why a path was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelPathError {
    /// The path is empty.
    Empty,
    /// The path starts at a root or a drive, or has a drive in it.
    Absolute,
    /// The path has a `..` part.
    ParentStep,
    /// The path holds a control character (strict reading only).
    Control,
    /// The path holds a `:`, which names a drive or an alternate data stream on Windows (strict reading only).
    Colon,
    /// The path holds one of `<>"|?*`, which Windows cannot hold in a name (strict reading only).
    Character,
    /// A part ends in a dot or a space (strict reading only). Windows leaves them out, so the file gets another name.
    Ending,
    /// A part is a Windows device name such as `CON` or `COM1`, with or without an extension (strict reading
    /// only).
    Reserved,
}

impl fmt::Display for RelPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "the path is empty",
            Self::Absolute => "the path is absolute",
            Self::ParentStep => "the path steps out of its folder with `..`",
            Self::Control => "the path holds a control character",
            Self::Colon => "the path holds a `:`",
            Self::Character => {
                "the path holds one of `<>\"|?*`, which Windows cannot hold in a name"
            }
            Self::Ending => "a part of the path ends in a dot or a space, which Windows leaves out",
            Self::Reserved => "the path uses a reserved Windows name",
        })
    }
}

impl std::error::Error for RelPathError {}

/// The names Windows keeps for devices.
const RESERVED: [&str; 30] = [
    "CON",
    "PRN",
    "AUX",
    "NUL",
    "COM1",
    "COM2",
    "COM3",
    "COM4",
    "COM5",
    "COM6",
    "COM7",
    "COM8",
    "COM9",
    "LPT1",
    "LPT2",
    "LPT3",
    "LPT4",
    "LPT5",
    "LPT6",
    "LPT7",
    "LPT8",
    "LPT9",
    "CONIN$",
    "CONOUT$",
    "COM\u{b9}",
    "COM\u{b2}",
    "COM\u{b3}",
    "LPT\u{b9}",
    "LPT\u{b2}",
    "LPT\u{b3}",
];

/// Whether `part` starts with a drive, such as `C:`. Joined to a folder on Windows, it takes the place of the folder.
fn starts_with_drive(part: &str) -> bool {
    part.as_bytes().get(1) == Some(&b':')
}

/// Whether Windows can hold a file called `part` under exactly this name.
fn check_for_windows(part: &str) -> Result<(), RelPathError> {
    let stem = part.split('.').next().unwrap_or(part).trim_end_matches(' ');
    if part.contains(['<', '>', '"', '|', '?', '*']) {
        Err(RelPathError::Character)
    } else if part.ends_with(['.', ' ']) {
        Err(RelPathError::Ending)
    } else if RESERVED.iter().any(|r| stem.eq_ignore_ascii_case(r)) {
        Err(RelPathError::Reserved)
    } else {
        Ok(())
    }
}

impl RelPath {
    /// Parses a path that may use `/` or `\` between its parts.
    ///
    /// `.` parts and repeated separators are dropped.
    ///
    /// # Errors
    ///
    /// Returns a [`RelPathError`] when the path is empty, absolute, or has a `..` or a drive anywhere in it.
    pub fn parse(input: &str) -> Result<Self, RelPathError> {
        let is_separator = |c: char| c == '/' || c == '\\';
        if input.starts_with(is_separator) {
            return Err(RelPathError::Absolute);
        }
        let mut parts = Vec::new();
        for part in input.split(is_separator) {
            match part {
                "" | "." => {}
                ".." => return Err(RelPathError::ParentStep),
                name if starts_with_drive(name) => return Err(RelPathError::Absolute),
                name => parts.push(name),
            }
        }
        if parts.is_empty() {
            return Err(RelPathError::Empty);
        }
        Ok(Self(parts.join("/")))
    }

    /// Like [`RelPath::parse`], and also refuses what cannot be a file name on every system a mod may be
    /// unpacked on: a control character, a `:` anywhere, one of `<>"|?*`, a part that ends in a dot or a space (Windows
    /// leaves those out, and the file gets another name), and a part whose stem before the first `.` is a Windows
    /// device name (`CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, `LPT1` to `LPT9`, `CONIN$`, `CONOUT$`, in any case).
    ///
    /// The checks run in this order, and the first that fails names the error: control character, absolute,
    /// colon, then each part in turn (`..`, then a character, an ending or a name that Windows does not take).
    ///
    /// # Errors
    ///
    /// Returns a [`RelPathError`] naming the first rule the path breaks.
    pub fn parse_strict(input: &str) -> Result<Self, RelPathError> {
        if input.chars().any(char::is_control) {
            return Err(RelPathError::Control);
        }
        let unified = input.replace('\\', "/");
        if unified.starts_with('/') || starts_with_drive(&unified) {
            return Err(RelPathError::Absolute);
        }
        if unified.contains(':') {
            return Err(RelPathError::Colon);
        }
        let mut parts = Vec::new();
        for part in unified.split('/') {
            match part {
                "" | "." => {}
                ".." => return Err(RelPathError::ParentStep),
                name => {
                    check_for_windows(name)?;
                    parts.push(name);
                }
            }
        }
        if parts.is_empty() {
            return Err(RelPathError::Empty);
        }
        Ok(Self(parts.join("/")))
    }

    /// Whether `path`, as a manifest stores it, is already in its own clean form: `/` between plain parts, and
    /// nothing that [`RelPath::parse_strict`] would refuse or rewrite (no `\`, no `.` or empty part, no repeated
    /// or leading separator).
    #[must_use]
    pub fn is_clean(path: &str) -> bool {
        Self::parse_strict(path).is_ok_and(|p| p.0 == path)
    }

    /// The path with `/` between its parts.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The path below `root`.
    #[must_use]
    pub fn under(&self, root: &Path) -> PathBuf {
        self.0
            .split('/')
            .fold(root.to_path_buf(), |path, part| path.join(part))
    }
}

/// What can be part of a path in a message: a letter, a digit, a separator, `.`, `_`, `-` or `~`.
fn is_path_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '/' | '\\' | '.' | '_' | '-' | '~')
}

/// `text` with the home folder `home` written as `~` where it is a whole path: it starts the text or follows a
/// character that is not part of a path, and it ends the text or is followed by a separator or a character that is
/// not part of a path. `/home/al` in `/home/alice/x` is left alone, and so is `/x/home/al`.
///
/// A trailing separator of `home` is ignored (`$HOME` may end with one). A `home` that is empty, or a lone
/// separator (the root, not a home folder), replaces nothing.
#[must_use]
pub fn tilde(text: &str, home: &str) -> String {
    let home = home.trim_end_matches(['/', '\\']);
    if home.is_empty() {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(home) {
        out.push_str(&rest[..at]);
        rest = &rest[at + home.len()..];
        let starts = !out.chars().next_back().is_some_and(is_path_char);
        let ends = rest
            .chars()
            .next()
            .is_none_or(|c| matches!(c, '/' | '\\') || !is_path_char(c));
        out.push_str(if starts && ends { "~" } else { home });
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_paths_are_normalised() {
        assert_eq!(
            RelPath::parse("Meshes\\Armor//./a.x").unwrap().as_str(),
            "Meshes/Armor/a.x"
        );
    }

    #[test]
    fn paths_that_leave_the_root_are_refused() {
        assert_eq!(RelPath::parse("a/../../b"), Err(RelPathError::ParentStep));
        assert_eq!(RelPath::parse("/etc/passwd"), Err(RelPathError::Absolute));
        assert_eq!(
            RelPath::parse("\\\\server\\share"),
            Err(RelPathError::Absolute)
        );
        assert_eq!(RelPath::parse("C:\\Windows"), Err(RelPathError::Absolute));
        assert_eq!(RelPath::parse("./"), Err(RelPathError::Empty));
    }

    #[test]
    fn a_drive_inside_a_path_is_refused() {
        // On Windows a part that names a drive replaces everything before it when it is joined.
        for p in ["a/C:/x", "a\\b\\d:", "a/z:evil.txt", "./C:x"] {
            assert_eq!(RelPath::parse(p), Err(RelPathError::Absolute), "{p}");
            assert_eq!(RelPath::parse_strict(p), Err(RelPathError::Colon), "{p}");
        }
        assert_eq!(RelPath::parse("a/bc:d").unwrap().as_str(), "a/bc:d");
    }

    #[test]
    fn strict_reading_refuses_a_character_windows_cannot_hold() {
        for c in ['<', '>', '"', '|', '?', '*'] {
            let p = format!("textures/a{c}b.dds");
            assert_eq!(RelPath::parse_strict(&p), Err(RelPathError::Character));
            assert!(!RelPath::is_clean(&p));
            assert!(RelPath::parse(&p).is_ok());
        }
    }

    #[test]
    fn strict_reading_refuses_a_part_that_ends_in_a_dot_or_a_space() {
        for p in [
            "a.",
            "a ",
            "textures /a.dds",
            "x/...",
            "x/.. /y",
            "a. .",
            "con ",
        ] {
            assert_eq!(RelPath::parse_strict(p), Err(RelPathError::Ending), "{p}");
        }
        for p in [" a", ".hidden", "read me .txt", "a..b"] {
            assert_eq!(RelPath::parse_strict(p).unwrap().as_str(), p, "{p}");
        }
    }

    #[test]
    fn strict_reading_accepts_what_the_plain_reading_accepts_when_the_names_are_ordinary() {
        let plain = "Meshes\\Armor//./a.x";
        assert_eq!(RelPath::parse_strict(plain), RelPath::parse(plain));
    }

    #[test]
    fn strict_reading_refuses_a_control_character_before_anything_else() {
        assert_eq!(RelPath::parse_strict("/a\u{7}"), Err(RelPathError::Control));
        assert_eq!(RelPath::parse_strict("a\nb"), Err(RelPathError::Control));
        assert_eq!(RelPath::parse_strict("a\0"), Err(RelPathError::Control));
    }

    #[test]
    fn strict_reading_refuses_a_root_or_a_drive_as_absolute() {
        for p in ["/etc", "\\\\server\\share", "C:\\x", "c:x"] {
            assert_eq!(RelPath::parse_strict(p), Err(RelPathError::Absolute), "{p}");
        }
    }

    #[test]
    fn strict_reading_refuses_a_colon_anywhere_after_the_absolute_check() {
        assert_eq!(RelPath::parse_strict("ab:c"), Err(RelPathError::Colon));
        assert_eq!(
            RelPath::parse_strict("a/b.txt:stream"),
            Err(RelPathError::Colon)
        );
        assert_eq!(RelPath::parse_strict("ab/c:"), Err(RelPathError::Colon));
    }

    #[test]
    fn strict_reading_refuses_a_parent_step_even_after_a_good_part() {
        assert_eq!(
            RelPath::parse_strict("a/../b"),
            Err(RelPathError::ParentStep)
        );
        assert_eq!(
            RelPath::parse_strict("..\\b"),
            Err(RelPathError::ParentStep)
        );
    }

    #[test]
    fn strict_reading_refuses_a_device_name_by_its_stem_in_any_case_at_any_depth() {
        for p in [
            "con",
            "Aux.txt",
            "dir/NUL",
            "a/com1.tar.gz",
            "LPT9",
            "x/prn.y/z",
            "aux .txt",
            "conin$",
            "CONOUT$.log",
            "com\u{b9}",
            "LPT\u{b3}.dds",
        ] {
            assert_eq!(RelPath::parse_strict(p), Err(RelPathError::Reserved), "{p}");
        }
    }

    #[test]
    fn strict_reading_keeps_names_that_only_look_like_device_names() {
        for p in [
            "console",
            "com10",
            "COM0",
            "lpt",
            "nul_x",
            "a.con",
            "cat/auxiliary.nif",
        ] {
            assert_eq!(RelPath::parse_strict(p).unwrap().as_str(), p, "{p}");
        }
    }

    #[test]
    fn strict_reading_refuses_an_empty_path() {
        for p in ["", ".", "./", ".//.", "./."] {
            assert_eq!(RelPath::parse_strict(p), Err(RelPathError::Empty), "{p:?}");
        }
    }

    #[test]
    fn strict_reading_normalises_what_it_accepts() {
        assert_eq!(
            RelPath::parse_strict("a\\b//./c").unwrap().as_str(),
            "a/b/c"
        );
    }

    #[test]
    fn a_clean_path_is_one_that_strict_reading_would_not_change() {
        for p in ["a", "a/b", "Saves/Save 1.fos", "x.y/z"] {
            assert!(RelPath::is_clean(p), "{p}");
        }
    }

    #[test]
    fn a_path_that_needs_rewriting_or_is_refused_is_not_clean() {
        for p in [
            "", "/a", "\\a", "a\\b", "a//b", "./a", "a/./b", "a/", "a/../b", "c:/a", "ab:c", "con",
            "a\tb",
        ] {
            assert!(!RelPath::is_clean(p), "{p:?}");
        }
    }

    #[test]
    fn every_error_says_what_is_wrong() {
        let all = [
            RelPathError::Empty,
            RelPathError::Absolute,
            RelPathError::ParentStep,
            RelPathError::Control,
            RelPathError::Colon,
            RelPathError::Character,
            RelPathError::Ending,
            RelPathError::Reserved,
        ];
        let texts: std::collections::BTreeSet<String> =
            all.iter().map(ToString::to_string).collect();
        assert_eq!(texts.len(), all.len());
    }

    #[test]
    fn joined_path_stays_below_the_root() {
        let root = Path::new("root");
        assert!(RelPath::parse("a/b").unwrap().under(root).starts_with(root));
    }

    #[test]
    fn the_home_folder_becomes_a_tilde_where_it_is_a_whole_path() {
        assert_eq!(tilde("/home/al/out", "/home/al"), "~/out");
        assert_eq!(tilde("cannot read /home/al", "/home/al"), "cannot read ~");
        assert_eq!(
            tilde("in '/home/al/x' and (/home/al)", "/home/al"),
            "in '~/x' and (~)"
        );
        assert_eq!(tilde("/home/al and /home/al/b", "/home/al"), "~ and ~/b");
    }

    #[test]
    fn a_home_that_is_only_the_start_of_a_longer_name_is_left_alone() {
        assert_eq!(tilde("/home/alice/x", "/home/al"), "/home/alice/x");
        assert_eq!(tilde("/home/al2", "/home/al"), "/home/al2");
        assert_eq!(tilde("/home/al.bak", "/home/al"), "/home/al.bak");
    }

    #[test]
    fn a_home_inside_a_longer_path_is_left_alone() {
        assert_eq!(tilde("/x/home/al/y", "/home/al"), "/x/home/al/y");
        assert_eq!(tilde("C:\\x/home/al", "/home/al"), "C:\\x/home/al");
        assert_eq!(tilde("~/home/al", "/home/al"), "~/home/al");
    }

    #[test]
    fn a_backslash_is_a_separator_too() {
        assert_eq!(tilde("C:\\Users\\al\\x", "C:\\Users\\al"), "~\\x");
        assert_eq!(tilde("C:\\Users\\alex", "C:\\Users\\al"), "C:\\Users\\alex");
    }

    #[test]
    fn a_trailing_separator_of_the_home_is_ignored() {
        assert_eq!(tilde("/home/al/x", "/home/al/"), "~/x");
        assert_eq!(tilde("C:\\u\\x", "C:\\u\\"), "~\\x");
    }

    #[test]
    fn an_empty_home_or_the_root_replaces_nothing() {
        assert_eq!(tilde("/usr/bin", ""), "/usr/bin");
        assert_eq!(tilde("/usr/bin", "/"), "/usr/bin");
        assert_eq!(tilde("", "/home/al"), "");
    }

    #[test]
    fn text_without_the_home_is_unchanged() {
        assert_eq!(tilde("nothing here", "/home/al"), "nothing here");
    }

    #[test]
    fn a_home_next_to_text_that_is_not_ascii_is_handled_as_a_path() {
        assert_eq!(
            tilde("/home/j\u{f6}rg/Data: l\u{e4}uft nicht", "/home/j\u{f6}rg"),
            "~/Data: l\u{e4}uft nicht"
        );
        assert_eq!(
            tilde("\u{e4}/home/j\u{f6}rg/Data", "/home/j\u{f6}rg"),
            "\u{e4}/home/j\u{f6}rg/Data"
        );
    }

    #[test]
    fn a_path_may_start_after_a_colon_a_comma_or_a_space() {
        assert_eq!(tilde("Data: /home/al/Data", "/home/al"), "Data: ~/Data");
        assert_eq!(
            tilde("/home/x/a, /home/x/b, /home/x/c", "/home/x"),
            "~/a, ~/b, ~/c"
        );
    }

    #[test]
    fn a_home_inside_a_longer_word_or_name_is_left_alone() {
        assert_eq!(tilde("see/home/al/Data", "/home/al"), "see/home/al/Data");
        assert_eq!(tilde("/home/al_2/Data", "/home/al"), "/home/al_2/Data");
    }

    proptest::proptest! {
        #[test]
        fn an_accepted_strict_path_is_clean_stays_below_its_root_and_reads_back_the_same(
            input in "[a-zA-Z0-9 ._:/?|\\\\-]{0,24}"
        ) {
            if let Ok(path) = RelPath::parse_strict(&input) {
                proptest::prop_assert!(RelPath::is_clean(path.as_str()));
                proptest::prop_assert_eq!(RelPath::parse_strict(path.as_str()).unwrap(), path.clone());
                let root = Path::new("root");
                proptest::prop_assert!(path.under(root).starts_with(root));
                proptest::prop_assert!(!path.as_str().split('/').any(|p| p.is_empty() || p == "." || p == ".."));
                proptest::prop_assert!(!path.as_str().contains([':', '\\', '?', '|']));
                proptest::prop_assert!(!path.as_str().split('/').any(|p| p.ends_with(['.', ' '])));
            }
        }

        #[test]
        fn strict_reading_never_accepts_what_plain_reading_refuses(input in "\\PC{0,16}") {
            if RelPath::parse(&input).is_err() {
                proptest::prop_assert!(RelPath::parse_strict(&input).is_err());
            }
        }
    }
}
