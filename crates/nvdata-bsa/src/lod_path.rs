// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-assets
//! Path normalisation shared by the archive index and the resolver.

/// The one name rule of every view of an archive, applied to one stored name (a folder name, a file name, or a whole
/// path): slashes (`/` and `\\`) at both ends are dropped, every other `/` becomes `\\`, ASCII letters become lower
/// case, and every other byte, including a non-ASCII one, stays as it is. `out` is cleared first.
///
/// Archive names are lower case with backslashes (`bsa-path-form`); accepting a forward slash and any ASCII case
/// is a project choice so that a loose-file listing and an archive index compare equal. Folding only ASCII is a
/// choice too `[hypothesis]`: the format documentation names lower case and says nothing of other letters, and the
/// bytes of a name are never re-encoded, so two archives never disagree on what a name is.
pub(crate) fn fold_into(name: &[u8], out: &mut Vec<u8>) {
    out.clear();
    let is_slash = |byte: &u8| *byte == b'\\' || *byte == b'/';
    let start = name
        .iter()
        .position(|byte| !is_slash(byte))
        .unwrap_or(name.len());
    let end = name
        .iter()
        .rposition(|byte| !is_slash(byte))
        .map_or(start, |at| at + 1);
    out.extend(name[start..end.max(start)].iter().map(|&byte| match byte {
        b'/' => b'\\',
        other => other.to_ascii_lowercase(),
    }));
}

/// [`fold_into`] into a new buffer.
pub(crate) fn fold(name: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    fold_into(name, &mut out);
    out
}

/// The path of a file: its folder and its name each folded by [`fold_into`], joined by `\\`; a part that folds to
/// nothing (the root folder, which an archive may store as an empty name) is left out with its separator.
pub(crate) fn join(folder: &[u8], file: &[u8]) -> Vec<u8> {
    let mut path = fold(folder);
    let name = fold(file);
    if !path.is_empty() && !name.is_empty() {
        path.push(b'\\');
    }
    path.extend_from_slice(&name);
    path
}

/// The lookup key of a path, as text: the name rule ([`fold_into`]) applied to the whole of it.
#[must_use]
pub fn normalise(path: &str) -> String {
    // source: bsa-path-form
    String::from_utf8_lossy(&fold(path.as_bytes())).into_owned()
}

#[cfg(test)]
mod tests {
    use super::{fold, join, normalise};

    #[test]
    fn case_and_separators_are_folded() {
        assert_eq!(
            normalise("Textures/Landscape\\Dirt.DDS"),
            "textures\\landscape\\dirt.dds"
        );
    }

    #[test]
    fn leading_and_trailing_separators_are_dropped() {
        assert_eq!(normalise("/a/b/"), "a\\b");
    }

    #[test]
    fn the_rule_trims_each_end_folds_ascii_and_keeps_other_bytes() {
        assert_eq!(fold(b"\\\\/Meshes/A\\"), b"meshes\\a");
        assert_eq!(fold(b"//"), b"");
        assert_eq!(fold(b""), b"");
        // non-ASCII bytes are kept as they are, in either case
        assert_eq!(fold("\u{c9}A\u{e9}".as_bytes()), "\u{c9}a\u{e9}".as_bytes());
        assert_eq!(fold(&[0xFF, b'Q']), [0xFF, b'q']);
    }

    #[test]
    fn a_path_joins_two_folded_parts_and_drops_an_empty_one() {
        assert_eq!(join(b"/Meshes\\", b"/A.NIF"), b"meshes\\a.nif");
        assert_eq!(join(b"", b"A.nif"), b"a.nif");
        assert_eq!(join(b"\\", b"A.nif"), b"a.nif");
        assert_eq!(join(b".", b"A.nif"), b".\\a.nif");
        assert_eq!(join(b"a", b""), b"a");
    }

    #[test]
    fn a_text_path_is_folded_by_the_same_rule() {
        for text in ["/A/B/", "x\\Y", "\u{c9}/q", ""] {
            assert_eq!(normalise(text).as_bytes(), fold(text.as_bytes()));
        }
    }
}
