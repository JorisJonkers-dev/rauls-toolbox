// SPDX-License-Identifier: GPL-3.0-only

//! `ports/sources.toml`: every source, its tier, and how one of its files scans.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};

/// The environment variable that overrides the cache folder of `sources.toml`.
pub const CACHE_ENV: &str = "RAUL_UPSTREAM_CACHE";

/// What may happen with a source's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Tier {
    /// The owner's old umbrella repository: seed and reference.
    #[serde(rename = "home")]
    Home,
    /// May be copied with a ledger entry.
    A,
    /// May be copied only where a reviewer confirms nothing is derived from the game.
    B,
    /// Original code may be ported; code derived from the game never.
    #[serde(rename = "mixed")]
    Mixed,
    /// Reference only: never fetched, never opened by the build side.
    C,
}

/// What the scan says about one file of a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum ScanResult {
    /// Compatible licence, no exclusion: may be read and ported.
    Clear,
    /// May be read; a reviewer must confirm the piece before it is ported.
    Review,
    /// Never shown to the build side and never ported.
    Excluded,
}

impl fmt::Display for ScanResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Clear => "clear",
            Self::Review => "review",
            Self::Excluded => "excluded",
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    defaults: Defaults,
    sources: BTreeMap<String, RawSource>,
    #[serde(default)]
    marker_exemptions: Vec<MarkerExemption>,
}

/// One file that may hold one marker string, because the string there does not label code
/// translated from the game.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkerExemption {
    /// The exact path of the file, from the repository root.
    pub path: String,
    /// The marker string the file may hold.
    pub marker: String,
    /// What the string labels in this file, and under which licence that work is taken.
    pub reason: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Defaults {
    cache: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSource {
    url: String,
    branch: Option<String>,
    license: String,
    tier: Tier,
    #[serde(rename = "take")]
    _take: String,
    #[serde(default, rename = "notes")]
    _notes: Option<String>,
    #[serde(default)]
    excluded_paths: Vec<String>,
    #[serde(default)]
    markers: Vec<String>,
    #[serde(default)]
    review_paths: Vec<String>,
}

/// One source of `sources.toml`.
#[derive(Debug)]
pub struct Source {
    /// The source's id: its key in the file.
    pub id: String,
    /// Where the source lives.
    pub url: String,
    /// The branch to read; `None` is the default branch.
    pub branch: Option<String>,
    /// The SPDX expression of the source, or `none`.
    pub license: String,
    /// The source's tier.
    pub tier: Tier,
    /// Strings that label code translated from the game.
    pub markers: Vec<String>,
    excluded: GlobSet,
    review: GlobSet,
}

impl Source {
    /// A tier A source with the given id and URL, for tests.
    #[cfg(test)]
    pub fn for_test(id: &str, url: &str) -> Self {
        Self {
            id: id.to_owned(),
            url: url.to_owned(),
            branch: None,
            license: "GPL-3.0-only".to_owned(),
            tier: Tier::A,
            markers: Vec::new(),
            excluded: GlobSet::empty(),
            review: GlobSet::empty(),
        }
    }

    /// Whether the build side may read or take anything from this source at all.
    #[must_use]
    pub fn readable(&self) -> bool {
        self.tier != Tier::C && self.license != "none"
    }
}

/// The contents of `ports/sources.toml`.
#[derive(Debug)]
pub struct Sources {
    cache: String,
    by_id: BTreeMap<String, Source>,
    exemptions: Vec<MarkerExemption>,
}

impl Sources {
    /// Parses the text of a sources file.
    pub fn parse(text: &str) -> Result<Self> {
        let raw: RawFile = toml::from_str(text).context("the sources file is not valid")?;
        let mut sources = BTreeMap::new();
        for (id, source) in raw.sources {
            if source.tier != Tier::Mixed
                && !(source.markers.is_empty() && source.review_paths.is_empty())
            {
                bail!("source `{id}`: markers and review_paths are for mixed sources only");
            }
            if !matches!(source.tier, Tier::Mixed | Tier::B) && !source.excluded_paths.is_empty() {
                bail!("source `{id}`: excluded_paths are for mixed and B sources only");
            }
            if source.markers.iter().any(|marker| marker.trim().is_empty()) {
                bail!("source `{id}`: an empty marker would match every file");
            }
            let globs = |patterns: &[String]| -> Result<GlobSet> {
                let mut builder = GlobSetBuilder::new();
                for pattern in patterns {
                    builder.add(
                        Glob::new(pattern)
                            .with_context(|| format!("source `{id}`: bad glob `{pattern}`"))?,
                    );
                }
                Ok(builder.build()?)
            };
            let entry = Source {
                excluded: globs(&source.excluded_paths)?,
                review: globs(&source.review_paths)?,
                id: id.clone(),
                url: source.url,
                branch: source.branch,
                license: source.license,
                tier: source.tier,
                markers: source.markers,
            };
            sources.insert(id, entry);
        }
        for exemption in &raw.marker_exemptions {
            if exemption.path.contains(['*', '?', '['])
                || exemption.path.ends_with('/')
                || exemption.path.trim().is_empty()
            {
                bail!(
                    "marker exemption `{}`: name one exact file, not a pattern or a folder",
                    exemption.path
                );
            }
            if exemption.reason.trim().len() < 20 {
                bail!(
                    "marker exemption `{}`: say what the string labels there and its licence",
                    exemption.path
                );
            }
            if !sources
                .values()
                .any(|source| source.markers.contains(&exemption.marker))
            {
                bail!(
                    "marker exemption `{}`: `{}` is not a marker of any source",
                    exemption.path,
                    exemption.marker
                );
            }
        }
        Ok(Self {
            cache: raw.defaults.cache,
            by_id: sources,
            exemptions: raw.marker_exemptions,
        })
    }

    /// Loads `ports/sources.toml` from the repository root.
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join("ports/sources.toml");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        Self::parse(&text)
    }

    /// The source with this id.
    pub fn get(&self, id: &str) -> Result<&Source> {
        self.by_id
            .get(id)
            .with_context(|| format!("`{id}` is not a source in ports/sources.toml"))
    }

    /// Every source, ordered by id.
    pub fn iter(&self) -> impl Iterator<Item = &Source> {
        self.by_id.values()
    }

    /// The files that may each hold one named marker string.
    #[must_use]
    pub fn marker_exemptions(&self) -> &[MarkerExemption] {
        &self.exemptions
    }

    /// Whether this exact file may hold this marker string.
    #[must_use]
    pub fn marker_exempt(&self, path: &str, marker: &str) -> bool {
        self.exemptions
            .iter()
            .any(|exemption| exemption.path == path && exemption.marker == marker)
    }

    /// The marker strings of all sources.
    #[must_use]
    pub fn all_markers(&self) -> BTreeSet<&str> {
        self.iter()
            .flat_map(|source| source.markers.iter().map(String::as_str))
            .collect()
    }

    /// The cache folder: `override_dir` when given, else the file's default with `~` replaced
    /// by `home`.
    ///
    /// The cache must be an absolute path outside the repository `root`, so that nothing
    /// fetched can ever be committed.
    pub fn cache_dir(
        &self,
        root: &Path,
        override_dir: Option<&str>,
        home: Option<&Path>,
    ) -> Result<PathBuf> {
        let text = override_dir.unwrap_or(&self.cache);
        let dir = match text.strip_prefix("~/") {
            Some(rest) => home
                .context("the cache path starts with `~` but no home folder is known")?
                .join(rest),
            None => PathBuf::from(text),
        };
        if !dir.is_absolute() {
            bail!(
                "the upstream cache `{}` is not an absolute path",
                dir.display()
            );
        }
        if dir.starts_with(root) || root.starts_with(&dir) {
            bail!(
                "the upstream cache `{}` must be outside the repository: nothing fetched is ever committed",
                dir.display()
            );
        }
        Ok(dir)
    }
}

/// Whether `haystack` holds `needle`.
#[must_use]
pub fn contains(haystack: &[u8], needle: &str) -> bool {
    let needle = needle.as_bytes();
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

/// Classifies one file of a source.
///
/// `path` is relative to the source's root, with `/` between its parts. `content` is looked at
/// only for mixed sources.
#[must_use]
pub fn classify(source: &Source, path: &str, content: &[u8]) -> ScanResult {
    if !source.readable() {
        return ScanResult::Excluded;
    }
    match source.tier {
        Tier::C => ScanResult::Excluded,
        Tier::Home | Tier::A => ScanResult::Clear,
        Tier::B => {
            if source.excluded.is_match(path) {
                ScanResult::Excluded
            } else {
                ScanResult::Review
            }
        }
        Tier::Mixed => {
            if source.excluded.is_match(path)
                || source
                    .markers
                    .iter()
                    .any(|marker| contains(content, marker))
            {
                ScanResult::Excluded
            } else if source.review.is_match(path) {
                ScanResult::Review
            } else {
                ScanResult::Clear
            }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A synthetic sources file. Its marker is made up.
    pub const SAMPLE: &str = r#"
        [defaults]
        cache = "~/.cache/made-up/upstream"

        [sources.owned]
        url = "https://example.org/owned"
        license = "GPL-3.0-only"
        tier = "A"
        take = "everything"

        [sources.careful]
        url = "https://example.org/careful"
        license = "MIT"
        tier = "B"
        take = "a decoder"

        [sources.blend]
        url = "https://example.org/blend"
        branch = "dev"
        license = "GPL-3.0-or-later"
        tier = "mixed"
        take = "original code"
        excluded_paths = ["**/engine-made-up/**", "research/map/**"]
        markers = ["MADE-UP MARKER"]
        review_paths = ["**/extender-*/**"]

        [sources.closed]
        url = "https://example.org/closed"
        license = "none"
        tier = "C"
        take = "nothing"

        [sources.unlicensed]
        url = "https://example.org/unlicensed"
        license = "none"
        tier = "A"
        take = "nothing"
    "#;

    pub fn sample() -> Sources {
        Sources::parse(SAMPLE).unwrap()
    }

    #[test]
    fn tiers_decide_the_result_for_plain_sources() {
        let sources = sample();
        let scan = |id: &str| classify(sources.get(id).unwrap(), "src/lib.rs", b"fn main() {}");
        assert_eq!(scan("owned"), ScanResult::Clear);
        assert_eq!(scan("careful"), ScanResult::Review);
        assert_eq!(scan("closed"), ScanResult::Excluded);
        assert_eq!(scan("unlicensed"), ScanResult::Excluded);
    }

    #[test]
    fn a_mixed_source_is_split_by_path_and_marker() {
        let sources = sample();
        let blend = sources.get("blend").unwrap();
        let scan = |path: &str, content: &str| classify(blend, path, content.as_bytes());
        assert_eq!(
            scan("crates/launcher/src/steam.rs", "fn find() {}"),
            ScanResult::Clear
        );
        assert_eq!(
            scan("crates/engine-made-up/src/a.rs", "fn a() {}"),
            ScanResult::Excluded
        );
        assert_eq!(
            scan("engine-made-up/src/a.rs", "fn a() {}"),
            ScanResult::Excluded
        );
        assert_eq!(scan("research/map/notes.md", "notes"), ScanResult::Excluded);
        assert_eq!(
            scan(
                "crates/launcher/src/b.rs",
                "// MADE-UP MARKER sub_401000\nfn b() {}"
            ),
            ScanResult::Excluded
        );
        assert_eq!(
            scan("crates/extender-x/src/c.rs", "fn c() {}"),
            ScanResult::Review
        );
        assert_eq!(
            scan("crates/extender-x/src/d.rs", "/* MADE-UP MARKER */"),
            ScanResult::Excluded
        );
    }

    #[test]
    fn a_marker_exemption_names_one_file_one_marker_and_a_reason() {
        let entry = |path: &str, marker: &str, reason: &str| {
            format!(
                "{SAMPLE}\n[[marker_exemptions]]\npath = \"{path}\"\nmarker = \"{marker}\"\nreason = \"{reason}\"\n"
            )
        };
        let reason = "labels a port of a made-up open tool under MPL-2.0";
        let sources =
            Sources::parse(&entry("crates/a/src/t.rs", "MADE-UP MARKER", reason)).unwrap();
        assert!(sources.marker_exempt("crates/a/src/t.rs", "MADE-UP MARKER"));
        assert!(!sources.marker_exempt("crates/a/src/u.rs", "MADE-UP MARKER"));
        assert!(!sources.marker_exempt("crates/a/src/t.rs", "OTHER"));
        assert!(!sample().marker_exempt("crates/a/src/t.rs", "MADE-UP MARKER"));
        for (path, marker, reason) in [
            ("crates/a/**", "MADE-UP MARKER", reason),
            ("crates/a/", "MADE-UP MARKER", reason),
            ("crates/a/src/t.rs", "NOT A MARKER", reason),
            ("crates/a/src/t.rs", "MADE-UP MARKER", "ok"),
        ] {
            assert!(
                Sources::parse(&entry(path, marker, reason)).is_err(),
                "{path} {marker}"
            );
        }
    }

    #[test]
    fn markers_of_all_sources_are_collected() {
        assert_eq!(
            sample().all_markers().into_iter().collect::<Vec<_>>(),
            ["MADE-UP MARKER"]
        );
    }

    #[test]
    fn a_tier_b_source_may_exclude_vendored_folders() {
        let sources = Sources::parse(
            "[defaults]\ncache = \"/c\"\n[sources.b]\nurl = \"u\"\nlicense = \"MIT\"\ntier = \"B\"\n\
             take = \"x\"\nexcluded_paths = [\"vendor/**\"]\n",
        )
        .unwrap();
        let b = sources.get("b").unwrap();
        assert_eq!(classify(b, "vendor/a/b.cpp", b""), ScanResult::Excluded);
        assert_eq!(classify(b, "src/a.cpp", b""), ScanResult::Review);
        let bad = "[defaults]\ncache = \"/c\"\n[sources.a]\nurl = \"u\"\nlicense = \"MIT\"\ntier = \"A\"\n\
                   take = \"x\"\nexcluded_paths = [\"vendor/**\"]\n";
        assert!(Sources::parse(bad).is_err());
    }

    #[test]
    fn the_register_lets_only_the_named_folders_of_a_mixed_allow_list_through() {
        let text = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../ports/sources.toml"),
        )
        .unwrap();
        let sources = Sources::parse(&text).unwrap();
        let source = sources.get("openfnv").unwrap();
        assert_eq!(source.tier, Tier::Mixed);
        let scan = |path: &str| classify(source, path, b"");
        for clear in [
            "crates/openfnv-data/src/lib.rs",
            "crates/openfnv-formats-esm/src/lib.rs",
            "crates/openfnv-formats-bsa/Cargo.toml",
            "crates/openfnv-formats-dds/src/a/b.rs",
            "crates/openfnv-formats-nif/tests/t.rs",
            "xtask/src/main.rs",
        ] {
            assert_eq!(scan(clear), ScanResult::Clear, "{clear}");
        }
        for excluded in [
            "README.md",
            "docs/parity/ledger.md",
            "parity/pin.toml",
            "tools/parity/tests/t.py",
            "tools/oracle/a.py",
            "Cargo.toml",
            "crates/openfnv-world/src/lib.rs",
            "crates/openfnv-render/src/lib.rs",
            "crates/openfnv-core/src/form_id.rs",
            "crates/openfnv-data-extra/src/lib.rs",
            "crates/openfnv-formats-esm-extra/src/lib.rs",
            "crates/openfnv-formats-x/src/lib.rs",
            "crates/openfnv-formats-nifty/src/lib.rs",
            "crates/openfnv-d/src/lib.rs",
            "crates/other/src/lib.rs",
            "crates/lib.rs",
            "crates",
            "xtask-extra/src/lib.rs",
            "xtas/src/lib.rs",
            "docs/adr/0001-record-architecture-decisions.md",
            "src/main.rs",
        ] {
            assert_eq!(scan(excluded), ScanResult::Excluded, "{excluded}");
        }
    }

    #[test]
    fn exclusions_on_a_plain_source_and_unknown_keys_are_refused() {
        let bad = SAMPLE.replace("take = \"everything\"", "take = \"x\"\nmarkers = [\"M\"]");
        assert!(Sources::parse(&bad).is_err());
        let bad = SAMPLE.replace("take = \"everything\"", "take = \"x\"\nlicense = \"MIT\"");
        assert!(Sources::parse(&bad).is_err());
        let bad = SAMPLE.replace("[\"MADE-UP MARKER\"]", "[\" \"]");
        assert!(Sources::parse(&bad).is_err());
    }

    #[test]
    fn the_cache_must_be_absolute_and_outside_the_repository() {
        // Absolute on every system: `/work` and `/home` have no drive on Windows, so the fixtures
        // are built under the temporary folder, which is absolute everywhere.
        let sources = sample();
        let base = std::env::temp_dir().join("made-up-cache-test");
        let root = base.join("work").join("repo");
        let home = base.join("home").join("someone");
        let cache = base.join("tmp").join("cache");
        assert_eq!(
            sources.cache_dir(&root, None, Some(&home)).unwrap(),
            home.join(".cache").join("made-up").join("upstream")
        );
        assert_eq!(
            sources.cache_dir(&root, cache.to_str(), None).unwrap(),
            cache
        );
        assert!(sources.cache_dir(&root, None, None).is_err());
        assert!(
            sources
                .cache_dir(&root, Some("relative/cache"), Some(&home))
                .is_err()
        );
        assert!(
            sources
                .cache_dir(&root, root.join("cache").to_str(), Some(&home))
                .is_err()
        );
        assert!(
            sources
                .cache_dir(&root, base.join("work").to_str(), Some(&home))
                .is_err()
        );
    }
}
