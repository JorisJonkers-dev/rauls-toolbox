// SPDX-License-Identifier: GPL-3.0-only

//! Game paths in their one folded form.

use std::fmt;

/// A game path, folded: `/` between parts, no empty or `.` parts, lower case.
///
/// Two spellings of one file give equal `VPath`s. The README states the rule.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VPath(String);

/// Why a text is not a game path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathRefused {
    /// The path is empty, or has only separators and `.` parts.
    Empty,
    /// The path starts with a separator or a drive letter.
    Absolute,
    /// The path has a `..` part, so it could leave its folder.
    ParentPart,
    /// The path has a control character.
    ControlCharacter,
}

impl fmt::Display for PathRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "the path is empty",
            Self::Absolute => "the path is absolute",
            Self::ParentPart => "the path has a `..` part",
            Self::ControlCharacter => "the path has a control character",
        })
    }
}

impl std::error::Error for PathRefused {}

/// The parts of a raw path, with empty and `.` parts dropped.
///
/// # Errors
///
/// Returns [`PathRefused`] when the path is absolute, has a `..` part or a control character,
/// or has no parts.
pub(crate) fn parts(raw: &str) -> Result<Vec<&str>, PathRefused> {
    if raw.chars().any(char::is_control) {
        return Err(PathRefused::ControlCharacter);
    }
    if raw.starts_with(['/', '\\']) {
        return Err(PathRefused::Absolute);
    }
    let mut parts = Vec::new();
    for (index, part) in raw.split(['/', '\\']).enumerate() {
        if index == 0 && part.contains(':') {
            return Err(PathRefused::Absolute);
        }
        match part {
            "" | "." => {}
            ".." => return Err(PathRefused::ParentPart),
            part => parts.push(part),
        }
    }
    if parts.is_empty() {
        return Err(PathRefused::Empty);
    }
    Ok(parts)
}

impl VPath {
    /// Folds a raw path.
    ///
    /// # Errors
    ///
    /// Returns [`PathRefused`] when the text is not a relative path inside its folder.
    pub fn new(raw: &str) -> Result<Self, PathRefused> {
        // The same rules as `parts`, in one pass and one string: this runs once for every copy of every file.
        if raw.chars().any(char::is_control) {
            return Err(PathRefused::ControlCharacter);
        }
        if raw.starts_with(['/', '\\']) {
            return Err(PathRefused::Absolute);
        }
        let mut folded = String::with_capacity(raw.len());
        for (index, part) in raw.split(['/', '\\']).enumerate() {
            if index == 0 && part.contains(':') {
                return Err(PathRefused::Absolute);
            }
            match part {
                "" | "." => {}
                ".." => return Err(PathRefused::ParentPart),
                part => {
                    if !folded.is_empty() {
                        folded.push('/');
                    }
                    folded.push_str(part);
                }
            }
        }
        if folded.is_empty() {
            return Err(PathRefused::Empty);
        }
        if folded.is_ascii() {
            folded.make_ascii_lowercase();
            Ok(Self(folded))
        } else {
            Ok(Self(folded.to_lowercase()))
        }
    }

    /// The folded path.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for VPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spellings_of_one_file_fold_to_one_path() {
        let folded = VPath::new("textures/made/up.dds").unwrap();
        for spelling in [
            "Textures\\Made\\Up.DDS",
            "textures//made/./up.dds",
            "./TEXTURES/made/up.dds",
            "textures/made/up.dds/",
        ] {
            assert_eq!(VPath::new(spelling).unwrap(), folded, "{spelling}");
        }
        assert_eq!(folded.as_str(), "textures/made/up.dds");
    }

    #[test]
    fn folding_covers_letters_outside_ascii() {
        assert_eq!(VPath::new("ÉCOLE/Ä.txt"), VPath::new("école/ä.TXT"));
    }

    #[test]
    fn paths_that_could_leave_their_folder_are_refused() {
        assert_eq!(VPath::new("../a"), Err(PathRefused::ParentPart));
        assert_eq!(VPath::new("a/../../b"), Err(PathRefused::ParentPart));
        assert_eq!(VPath::new("a\\..\\b"), Err(PathRefused::ParentPart));
        assert_eq!(VPath::new("/etc/made-up"), Err(PathRefused::Absolute));
        assert_eq!(VPath::new("\\\\server\\share"), Err(PathRefused::Absolute));
        assert_eq!(VPath::new("C:\\made\\up"), Err(PathRefused::Absolute));
        assert_eq!(VPath::new("c:up"), Err(PathRefused::Absolute));
        assert_eq!(VPath::new(""), Err(PathRefused::Empty));
        assert_eq!(VPath::new("./."), Err(PathRefused::Empty));
        assert_eq!(VPath::new("a/b\n.txt"), Err(PathRefused::ControlCharacter));
    }

    #[test]
    fn a_name_that_only_starts_with_dots_is_a_normal_name() {
        assert_eq!(VPath::new("a/..b/...").unwrap().as_str(), "a/..b/...");
    }

    #[test]
    fn the_one_pass_fold_is_the_parts_joined_and_lower_cased() {
        for raw in [
            "a/b",
            "A\\B//c/./D.TXT",
            "ÉCOLE/Ä.txt",
            "straße/ΑΣ/x",
            "a/..b/...",
            "x/",
        ] {
            let expected = parts(raw).unwrap().join("/").to_lowercase();
            assert_eq!(VPath::new(raw).unwrap().as_str(), expected, "{raw}");
        }
    }
}
