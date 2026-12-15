// SPDX-License-Identifier: GPL-3.0-only

//! The guard's rules, as pure functions over a path and the file's bytes.

use std::fmt;

use globset::GlobSet;

/// File extensions that are refused outright, whatever the file contains.
///
/// These are the game's own formats and executable formats (copyright rule 1).
const BANNED_EXTENSIONS: &[(&str, &str)] = &[
    ("esm", "game plugin"),
    ("esp", "game plugin"),
    ("bsa", "game archive"),
    ("nif", "game mesh"),
    ("kf", "game animation"),
    ("egm", "FaceGen file"),
    ("egt", "FaceGen file"),
    ("tri", "FaceGen file"),
    ("dds", "texture"),
    ("ogg", "audio"),
    ("wav", "audio"),
    ("mp3", "audio"),
    ("lip", "lip-sync file"),
    ("bik", "movie"),
    ("fos", "game save"),
    ("exe", "executable"),
    ("dll", "executable"),
    ("so", "executable"),
    ("dylib", "executable"),
];

/// Extensions of image files. An image passes only when its path is on the allow-list.
const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "gif", "bmp", "tga", "tif", "tiff", "ico", "icns", "svg",
];

/// The folders of the loot component, where a YAML file may be a copy of the community masterlist.
const LOOT_FOLDERS: &[&str] = &[
    "catalogue/loot/",
    "scripts/loot/",
    "fuzz/loot/",
    "crates/loot-",
];

/// The largest YAML file of the loot folders that is not marked synthetic, in bytes. The
/// largest tracked one is 6 KiB; the real masterlist is several hundred KiB.
pub const MAX_LOOT_YAML_BYTES: u64 = 32 * 1024;

/// What a file's first bytes say it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sniffed {
    /// A format that is never accepted.
    Banned(&'static str),
    /// An image; accepted only on the allow-list.
    Image,
    /// Nothing the guard knows.
    Unknown,
}

/// One reason a file is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Repository-relative path, with forward slashes.
    pub path: String,
    /// Why the file is refused.
    pub reason: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)
    }
}

/// The settings the rules need.
#[derive(Debug)]
pub struct Limits {
    /// Largest accepted file, in bytes.
    pub max_file_bytes: u64,
    /// Paths of the project's own images.
    pub image_allow: GlobSet,
}

/// Checks one file and returns every reason to refuse it.
///
/// `size` is the file's full size; `head` holds at least its first 64 bytes, or the whole file
/// when it is shorter.
#[must_use]
pub fn check_file(path: &str, size: u64, head: &[u8], limits: &Limits) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut refuse = |reason: String| {
        findings.push(Finding {
            path: path.to_owned(),
            reason,
        });
    };

    if size > limits.max_file_bytes {
        refuse(format!(
            "{size} bytes is over the limit of {} bytes",
            limits.max_file_bytes
        ));
    }

    let extension = extension_of(path);
    if matches!(extension.as_deref(), Some("yaml" | "yml"))
        && LOOT_FOLDERS.iter().any(|folder| path.starts_with(folder))
        && size > MAX_LOOT_YAML_BYTES
        && !is_marked_synthetic(head)
    {
        refuse(format!(
            "{size} bytes of YAML in the loot folders is over {MAX_LOOT_YAML_BYTES} and is not \
             marked synthetic: never copy masterlist data into the repository (docs/components/loot.md). \
             A generated file starts with the line `# synthetic`"
        ));
    }
    let banned_by_name = extension.as_deref().and_then(|ext| {
        BANNED_EXTENSIONS
            .iter()
            .find(|(banned, _)| *banned == ext)
            .map(|(_, what)| *what)
    });
    if let Some(what) = banned_by_name {
        refuse(format!(
            "`.{}` files ({what}) are never committed",
            extension.as_deref().unwrap_or_default()
        ));
    }

    let sniffed = sniff(head);
    if let Sniffed::Banned(what) = sniffed
        && banned_by_name.is_none()
    {
        refuse(format!(
            "the content is a {what}, whatever the file is called"
        ));
    }

    let image_by_name = extension
        .as_deref()
        .is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext));
    if (image_by_name || sniffed == Sniffed::Image) && !limits.image_allow.is_match(path) {
        refuse(
            "images are refused unless the path is on the allow-list in guard.toml; \
             never commit an image rendered from game data"
                .to_owned(),
        );
    }

    findings
}

/// Whether a file starts with the line `# synthetic` (any case), the mark of generated data.
fn is_marked_synthetic(head: &[u8]) -> bool {
    let first = head.split(|byte| *byte == b'\n').next().unwrap_or_default();
    first.len() >= 11 && first[..11].eq_ignore_ascii_case(b"# synthetic")
}

/// The lower-case extension of a path, if it has one.
fn extension_of(path: &str) -> Option<String> {
    let name = path.rsplit('/').next()?;
    let (stem, ext) = name.rsplit_once('.')?;
    (!stem.is_empty() && !ext.is_empty()).then(|| ext.to_ascii_lowercase())
}

/// Identifies a file from its first bytes.
///
/// The signatures are public facts about the container formats, not game content.
fn sniff(head: &[u8]) -> Sniffed {
    const BANNED: &[(&[u8], &str)] = &[
        (b"TES4", "game plugin"),
        (b"BSA\0", "game archive"),
        (b"Gamebryo File Format", "game mesh or animation"),
        (b"NetImmerse File Format", "game mesh or animation"),
        (b"DDS ", "texture"),
        (b"OggS", "audio file"),
        (b"ID3", "audio file"),
        (b"BIK", "movie"),
        (b"KB2", "movie"),
        (b"FO3SAVEGAME", "game save"),
        (b"MZ", "Windows executable"),
        (b"\x7fELF", "Linux executable"),
        (b"\xcf\xfa\xed\xfe", "macOS executable"),
        (b"\xce\xfa\xed\xfe", "macOS executable"),
        (b"\xca\xfe\xba\xbe", "macOS universal executable"),
    ];
    const IMAGES: &[&[u8]] = &[
        b"\x89PNG\r\n\x1a\n",
        b"\xff\xd8\xff",
        b"GIF87a",
        b"GIF89a",
        b"BM",
        b"II*\0",
        b"MM\0*",
        b"\0\0\x01\0",
        b"icns",
    ];

    if let Some((_, what)) = BANNED.iter().find(|(magic, _)| head.starts_with(magic)) {
        return Sniffed::Banned(what);
    }
    if head.starts_with(b"RIFF") && head.len() >= 12 {
        return match &head[8..12] {
            b"WAVE" => Sniffed::Banned("audio file"),
            b"WEBP" => Sniffed::Image,
            _ => Sniffed::Unknown,
        };
    }
    if IMAGES.iter().any(|magic| head.starts_with(magic)) {
        return Sniffed::Image;
    }
    Sniffed::Unknown
}

/// Whether a commit message carries a Developer Certificate of Origin sign-off.
///
/// Only the sign-off is checked. Attribution trailers are neither required nor refused.
#[must_use]
pub fn has_sign_off(message: &str) -> bool {
    message.lines().any(|line| {
        line.strip_prefix("Signed-off-by: ").is_some_and(|rest| {
            let rest = rest.trim();
            rest.split_once('<').is_some_and(|(name, mail)| {
                !name.trim().is_empty() && mail.ends_with('>') && mail.contains('@')
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use globset::{Glob, GlobSetBuilder};

    use super::*;

    fn limits(allow: &[&str]) -> Limits {
        let mut builder = GlobSetBuilder::new();
        for glob in allow {
            builder.add(Glob::new(glob).unwrap());
        }
        Limits {
            max_file_bytes: 1024,
            image_allow: builder.build().unwrap(),
        }
    }

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    fn roomy() -> Limits {
        Limits {
            max_file_bytes: 1 << 20,
            image_allow: GlobSetBuilder::new().build().unwrap(),
        }
    }

    #[test]
    fn a_large_yaml_file_in_the_loot_folders_is_refused_unless_marked_synthetic() {
        let big = MAX_LOOT_YAML_BYTES + 1;
        for path in [
            "crates/loot-core/tests/x/masterlist.yaml",
            "catalogue/loot/a.yml",
            "scripts/loot/oracle/b.yaml",
            "fuzz/loot/seeds/c.yaml",
        ] {
            let found = check_file(path, big, b"plugins:\n  - name: A.esp\n", &roomy());
            assert_eq!(found.len(), 1, "{path}");
            assert!(found[0].reason.contains("masterlist"));
            let marked = check_file(path, big, b"# Synthetic: made by synth_data\n", &roomy());
            assert_eq!(marked, Vec::new(), "{path}");
        }
    }

    #[test]
    fn a_small_yaml_file_or_one_elsewhere_passes() {
        let head = b"plugins: []\n";
        let small = MAX_LOOT_YAML_BYTES;
        assert_eq!(
            check_file("crates/loot-core/a.yaml", small, head, &roomy()),
            Vec::new()
        );
        assert_eq!(
            check_file(
                "crates/nvdata-esm/a.yaml",
                MAX_LOOT_YAML_BYTES + 1,
                head,
                &roomy()
            ),
            Vec::new()
        );
        // Only YAML is read here; other large files fall under the general limit.
        assert_eq!(
            check_file(
                "crates/loot-core/a.json",
                MAX_LOOT_YAML_BYTES + 1,
                head,
                &roomy()
            ),
            Vec::new()
        );
    }

    #[test]
    fn plain_source_file_passes() {
        assert_eq!(
            check_file("crates/a/src/lib.rs", 20, b"fn main() {}", &limits(&[])),
            []
        );
    }

    #[test]
    fn game_plugin_is_refused_by_name() {
        let findings = check_file("testdata/Fake.ESM", 4, b"text", &limits(&[]));
        assert_eq!(findings.len(), 1);
        assert!(findings[0].reason.contains("game plugin"));
    }

    #[test]
    fn game_plugin_is_refused_by_content_under_another_name() {
        let findings = check_file("notes/data.bin", 8, b"TES4\0\0\0\0", &limits(&[]));
        assert_eq!(findings.len(), 1);
        assert!(findings[0].reason.contains("game plugin"));
    }

    #[test]
    fn large_file_is_refused() {
        let findings = check_file("docs/big.txt", 50 * 1024 * 1024, b"aaaa", &limits(&[]));
        assert_eq!(findings.len(), 1);
        assert!(findings[0].reason.contains("over the limit"));
    }

    #[test]
    fn image_is_refused_off_the_allow_list() {
        assert_eq!(check_file("docs/shot.png", 16, PNG, &limits(&[])).len(), 1);
    }

    #[test]
    fn image_is_refused_by_content_under_another_name() {
        assert_eq!(check_file("docs/shot.txt", 16, PNG, &limits(&[])).len(), 1);
    }

    #[test]
    fn image_passes_on_the_allow_list() {
        let limits = limits(&["docs/assets/**"]);
        assert_eq!(check_file("docs/assets/logo.png", 16, PNG, &limits), []);
        assert_eq!(check_file("docs/other/logo.png", 16, PNG, &limits).len(), 1);
    }

    #[test]
    fn allow_list_never_admits_a_game_format() {
        let limits = limits(&["**"]);
        assert_eq!(
            check_file("docs/assets/a.dds", 4, b"DDS ", &limits).len(),
            1
        );
    }

    #[test]
    fn wave_and_webp_are_told_apart() {
        assert_eq!(
            sniff(b"RIFF\0\0\0\0WAVEfmt "),
            Sniffed::Banned("audio file")
        );
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Sniffed::Image);
    }

    #[test]
    fn dotfile_has_no_extension() {
        assert_eq!(extension_of(".gitignore"), None);
        assert_eq!(extension_of("a/b.tar.GZ").as_deref(), Some("gz"));
    }

    #[test]
    fn sign_off_is_required_and_trailers_are_ignored() {
        let signed = "fix: a thing\n\nSigned-off-by: A Person <a@example.org>\n";
        let with_trailer = format!("{signed}Co-authored-by: Some Agent <agent@example.org>\n");
        assert!(has_sign_off(signed));
        assert!(has_sign_off(&with_trailer));
        assert!(!has_sign_off("fix: a thing\n"));
        assert!(!has_sign_off(
            "fix: a thing\n\nCo-authored-by: Some Agent <agent@example.org>\n"
        ));
        assert!(!has_sign_off("fix\n\nSigned-off-by: <a@example.org>\n"));
    }
}
