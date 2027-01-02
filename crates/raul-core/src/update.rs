// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The opt-in update check (ADR-0005): pull-only, run only when the person asks or has turned
//! it on, and it sends nothing that identifies them. It reads the Toolbox's GitHub Releases and offers the newest
//! published release whose tag is `raul-v<version>` that is newer than the running one; drafts, pre-releases and
//! releases of other products (the engine) are never offered.

use std::path::{Path, PathBuf};

use nvbase_fetch::Fetcher;
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::selfupdate::fetch::{release_pages, words};
use crate::selfupdate::verify::TAG_PREFIX;

/// Where the Toolbox's releases are listed.
pub const RELEASES_URL: &str =
    "https://api.github.com/repos/JorisJonkers-dev/rauls-toolbox/releases?per_page=50";

/// The largest release list accepted, in bytes.
pub const MAX_LIST_BYTES: u64 = 4 * 1024 * 1024;

/// A release newer than the running one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Release {
    /// Version without the leading `raul-v`.
    pub version: String,
    /// The release page.
    pub url: String,
    /// The day it was published, `YYYY-MM-DD` (empty when GitHub does not say).
    pub published: String,
    /// What is new, per part (`What's new`): the release's `### <part>` sections, each with its bullet lines.
    /// A part with no heading is the Toolbox.
    pub notes: Vec<PartNotes>,
}

/// The "What's new" lines of one part of a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PartNotes {
    /// The part's name, as the release heading names it (`Toolbox`, `Engine`, `nvmod`, ...).
    pub part: String,
    /// One line per bullet, without the bullet mark.
    pub lines: Vec<String>,
}

/// The part a release-notes line belongs to when no `### ` heading comes before it.
pub const TOOLBOX: &str = "Toolbox";

/// The "What's new" of a release body: its `### <part>` sections and their bullet lines (`- ` or `* `), in order. A
/// part with no bullet lines is left out.
#[must_use]
pub fn notes_of(body: &str) -> Vec<PartNotes> {
    let mut parts: Vec<PartNotes> = Vec::new();
    let mut current = TOOLBOX.to_owned();
    for line in body.lines().map(str::trim) {
        if let Some(heading) = line.strip_prefix("### ") {
            heading.trim().clone_into(&mut current);
        } else if let Some(text) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let text = text.trim();
            if text.is_empty() {
                continue;
            }
            match parts.iter_mut().find(|p| p.part == current) {
                Some(p) => p.lines.push(text.to_owned()),
                None => parts.push(PartNotes {
                    part: current.clone(),
                    lines: vec![text.to_owned()],
                }),
            }
        }
    }
    parts
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    body: String,
}

/// How the game's window is while a benchmark runs (Settings: "Game window" on the Benchmarks page,
/// `raul-legacy bench game --window`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BenchWindow {
    /// No window: the game draws offscreen.
    #[serde(rename = "headless")]
    Headless,
    /// A window that starts minimized and silent; it can be opened to watch and ignores input.
    #[default]
    #[serde(rename = "minimized")]
    Minimized,
    /// The whole screen, with a frame rate counter; it ignores input.
    #[serde(rename = "fullscreen")]
    FullScreen,
}

impl BenchWindow {
    /// Every mode, in the order a control lists them.
    pub const ALL: [BenchWindow; 3] = [
        BenchWindow::Headless,
        BenchWindow::Minimized,
        BenchWindow::FullScreen,
    ];

    /// The mode as written in the settings file and on the command line.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Headless => "headless",
            Self::Minimized => "minimized",
            Self::FullScreen => "fullscreen",
        }
    }

    /// The mode a word names (`minimised` and `full-screen` too); `None` for anything else.
    #[must_use]
    pub fn parse(word: &str) -> Option<BenchWindow> {
        match word.trim().to_ascii_lowercase().as_str() {
            "headless" => Some(Self::Headless),
            "minimized" | "minimised" => Some(Self::Minimized),
            "fullscreen" | "full-screen" | "full_screen" => Some(Self::FullScreen),
            _ => None,
        }
    }
}

/// The person's settings that the update check needs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Check for a newer release when the GUI starts. Off unless the person turns it on.
    #[serde(default)]
    pub check_for_updates: bool,
    /// The person said once, in the LOD settings view, that they understand the advanced LOD settings, which
    /// unlocks them from then on. It is the app's own preference, not a LOD setting: Restore defaults keeps it.
    #[serde(default)]
    pub lod_advanced_understood: bool,
    /// How the game's window is while a benchmark runs; minimized unless the person chose otherwise.
    #[serde(default)]
    pub benchmark_window: BenchWindow,
}

impl Settings {
    /// The settings file in the Toolbox's configuration folder ([`crate::config::folder`]), or `None` when the
    /// environment names no such folder (a relative fallback would scatter settings files across working folders).
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        crate::config::folder().map(|f| f.join("settings.toml"))
    }

    /// Reads `path`; a missing or unreadable file gives the defaults (checks off).
    #[must_use]
    pub fn load(path: &Path) -> Settings {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Writes these settings into `path`, keeping every other key the file holds, and creating its folder.
    ///
    /// # Errors
    ///
    /// When the existing file does not parse (it is left as it is), or the folder or file cannot be written.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let mut table = match std::fs::read_to_string(path) {
            Ok(text) => text
                .parse::<toml::Table>()
                .map_err(|e| std::io::Error::other(format!("{}: {e}", path.display())))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => toml::Table::new(),
            Err(e) => return Err(e),
        };
        table.insert(
            "check_for_updates".into(),
            toml::Value::Boolean(self.check_for_updates),
        );
        table.insert(
            "lod_advanced_understood".into(),
            toml::Value::Boolean(self.lod_advanced_understood),
        );
        table.insert(
            "benchmark_window".into(),
            toml::Value::String(self.benchmark_window.word().to_owned()),
        );
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(
            path,
            toml::to_string(&table).map_err(std::io::Error::other)?,
        )
    }
}

/// A version as semver, from a tag `raul-v<version>` or a bare version `0.2.0`, `0.3.0-rc.1`, `0.2.0+linux.5`.
fn parse(version: &str) -> Option<Version> {
    let stripped = version
        .strip_prefix(TAG_PREFIX)
        .or_else(|| version.strip_prefix('v'))
        .unwrap_or(version);
    Version::parse(stripped).ok()
}

/// Whether `version` is the placeholder every build from the source tree carries: the workspace says `0.0.0`, and only
/// a release workflow stamps the tag's version into it (`release.yml`). Such a build is not a
/// release, so it has no release to compare with and is never offered one.
#[must_use]
pub fn unstamped(version: &str) -> bool {
    parse(version).is_some_and(|v| v.major == 0 && v.minor == 0 && v.patch == 0)
}

/// The tag of the release that a person names, who may leave out the `raul-v`. `None` when it is no version.
#[must_use]
pub fn tag_of(asked: &str) -> Option<String> {
    parse(asked).map(|version| format!("{TAG_PREFIX}{version}"))
}

/// Whether the release `tag` is newer than `running`. A name that is no version is not.
#[must_use]
pub fn is_newer(tag: &str, running: &str) -> bool {
    parse(tag)
        .zip(parse(running))
        .is_some_and(|(tag, running)| tag.cmp_precedence(&running).is_gt())
}

/// Every published raul release in `releases_json` (the GitHub Releases API list) that is newer than `current`, newest
/// first, so the person sees what each release between the running one and the newest one changed. Releases whose tag
/// does not start with `raul-v` (the engine's `nvengine-v`, for example) are skipped, as are drafts and pre-releases.
///
/// Versions compare by semver precedence: a pre-release comes before its release (`0.2.0-dev.7` is older than
/// `0.2.0`), and build metadata is ignored (`0.2.0+linux.5` is the same release as `0.2.0`). A release whose tag
/// has a pre-release part is never offered, even when GitHub does not mark it as a pre-release; a tag that is not
/// semver is skipped.
///
/// # Errors
///
/// When `releases_json` is not that list, or `current` is not a semver version.
pub fn newer_releases(current: &str, releases_json: &str) -> Result<Vec<Release>, String> {
    let releases: Vec<GithubRelease> =
        serde_json::from_str(releases_json).map_err(|e| format!("release list: {e}"))?;
    let running = parse(current).ok_or_else(|| format!("{current} is not a version"))?;
    let mut newer: Vec<(Version, GithubRelease)> = releases
        .into_iter()
        .filter(|r| !r.draft && !r.prerelease)
        .filter(|r| r.tag_name.starts_with(TAG_PREFIX))
        .filter_map(|r| parse(&r.tag_name).map(|v| (v, r)))
        .filter(|(v, _)| v.pre.is_empty())
        .filter(|(v, _)| v.cmp_precedence(&running).is_gt())
        .collect();
    newer.sort_by(|a, b| b.0.cmp_precedence(&a.0));
    Ok(newer
        .into_iter()
        .map(|(_, r)| Release {
            version: r.tag_name.trim_start_matches(TAG_PREFIX).to_string(),
            url: r.html_url,
            published: r
                .published_at
                .split('T')
                .next()
                .unwrap_or_default()
                .to_owned(),
            notes: notes_of(&r.body),
        })
        .collect())
}

/// Fetches the release list and returns every release newer than `current`, newest first.
///
/// # Errors
///
/// When it cannot be fetched, is too large, or is not a release list.
pub fn check(fetcher: &dyn Fetcher, current: &str) -> Result<Vec<Release>, String> {
    let list =
        release_pages(fetcher, RELEASES_URL, MAX_LIST_BYTES, &holds_a_release).map_err(words)?;
    newer_releases(current, &list)
}

/// Whether this page of the release list holds a published release of Raul.
fn holds_a_release(page: &str) -> bool {
    serde_json::from_str::<Vec<GithubRelease>>(page).is_ok_and(|releases| {
        releases.iter().any(|r| {
            !r.draft
                && !r.prerelease
                && r.tag_name
                    .strip_prefix(TAG_PREFIX)
                    .and_then(|v| Version::parse(v).ok())
                    .is_some_and(|v| v.pre.is_empty())
        })
    })
}

#[cfg(test)]
mod release_notes_tests {
    use nvbase_fetch::{ScriptedFetcher, Step};

    use super::*;

    /// A full page of releases of the engine, with `extra` in the place of the last one.
    fn page(extra: Option<&str>) -> String {
        let mut releases: Vec<serde_json::Value> = (0..crate::selfupdate::fetch::PER_PAGE)
            .map(|i| serde_json::json!({"tag_name": format!("nvengine-v1.{i}.0")}))
            .collect();
        if let Some(tag) = extra {
            releases.pop();
            releases.push(serde_json::json!({ "tag_name": tag }));
        }
        serde_json::to_string(&releases).unwrap()
    }

    fn found(fetcher: &ScriptedFetcher) -> (Vec<String>, Vec<String>) {
        let versions = check(fetcher, "0.4.0").unwrap();
        let asked = fetcher.asked();
        (
            versions.into_iter().map(|r| r.version).collect(),
            asked.iter().map(|r| r.url.as_str().to_owned()).collect(),
        )
    }

    #[test]
    fn pages_are_read_until_one_holds_a_release_of_raul_and_no_further() {
        let fetcher = ScriptedFetcher::new([
            Step::file(page(None)),
            Step::file(page(Some("raul-v0.6.0"))),
            Step::file("[]"),
        ]);
        let (versions, asked) = found(&fetcher);
        assert_eq!(versions, ["0.6.0"]);
        assert_eq!(
            asked,
            [RELEASES_URL.to_owned(), format!("{RELEASES_URL}&page=2")]
        );
    }

    #[test]
    fn the_end_of_the_list_and_the_limit_of_pages_stop_the_reading() {
        let short = ScriptedFetcher::new([Step::file(page(None)), Step::file("[]")]);
        assert_eq!(found(&short).1.len(), 2);
        let limit = crate::selfupdate::fetch::MAX_PAGES;
        let endless = ScriptedFetcher::new((0..=limit).map(|_| Step::file(page(None))));
        let (versions, asked) = found(&endless);
        assert_eq!((versions.len(), asked.len()), (0, limit));
    }

    #[test]
    fn bullets_go_to_the_part_of_the_heading_before_them_and_the_first_part_is_the_toolbox() {
        let body = "## What's new\n- Install a mod from an archive\n\n### Engine\n* The engine updates on its own\n- \n### nvmod\nNo bullets here\n- Undo the last change\n";
        let parts = notes_of(body);
        assert_eq!(parts.len(), 3);
        assert_eq!(
            parts[0],
            PartNotes {
                part: TOOLBOX.into(),
                lines: vec!["Install a mod from an archive".into()]
            }
        );
        assert_eq!(parts[1].part, "Engine");
        assert_eq!(parts[1].lines, ["The engine updates on its own"]);
        assert_eq!(parts[2].lines, ["Undo the last change"]);
    }

    #[test]
    fn a_body_with_no_bullets_has_no_notes() {
        assert_eq!(notes_of(""), Vec::new());
        assert_eq!(notes_of("### Engine\nthanks!\n"), Vec::new());
    }

    #[test]
    fn every_raul_release_between_the_running_one_and_the_newest_is_listed_newest_first() {
        let list = r#"[
          {"tag_name":"raul-v0.6.0","html_url":"u6","published_at":"2026-11-21T10:00:00Z","body":"- Six\n"},
          {"tag_name":"raul-v0.7.0","html_url":"u7","published_at":"2026-11-25T10:00:00Z","body":"- Seven\n"},
          {"tag_name":"raul-v0.5.0","html_url":"u5","published_at":"2026-11-01T10:00:00Z","body":"- Five\n"},
          {"tag_name":"raul-v0.7.1-rc.1","html_url":"urc","published_at":"2026-11-26T10:00:00Z","body":""},
          {"tag_name":"raul-v0.6.5","html_url":"udraft","draft":true,"published_at":"2026-11-27T10:00:00Z","body":"- Draft\n"},
          {"tag_name":"nvengine-v0.9.0","html_url":"ueng","published_at":"2026-11-28T10:00:00Z","body":"- Engine\n"}
        ]"#;
        let all = newer_releases("0.5.0", list).unwrap();
        let versions: Vec<&str> = all.iter().map(|r| r.version.as_str()).collect();
        assert_eq!(
            versions,
            ["0.7.0", "0.6.0"],
            "the engine release is skipped"
        );
        assert_eq!(all[1].notes[0].lines, ["Six"]);
        assert_eq!(
            newer_releases("0.7.0", list).unwrap(),
            [],
            "the newest of the list is not newer than itself"
        );
    }

    #[test]
    fn many_engine_releases_before_the_raul_one_do_not_hide_it() {
        // The engine's releases, which are newer, come first.
        let mut releases: Vec<serde_json::Value> = (0..25)
            .map(|i| {
                serde_json::json!({
                    "tag_name": format!("nvengine-v1.{i}.0"),
                    "html_url": "ueng",
                    "published_at": "2026-11-28T10:00:00Z",
                    "body": "- Engine\n"
                })
            })
            .collect();
        releases.push(serde_json::json!({
            "tag_name": "raul-v0.6.0",
            "html_url": "u6",
            "published_at": "2026-11-21T10:00:00Z",
            "body": "- Six\n"
        }));
        releases.push(serde_json::json!({
            "tag_name": "raul-v0.5.0",
            "html_url": "u5",
            "published_at": "2026-11-01T10:00:00Z",
            "body": "- Five\n"
        }));
        let list = serde_json::to_string(&releases).unwrap();
        let all = newer_releases("0.4.0", &list).unwrap();
        let versions: Vec<&str> = all.iter().map(|r| r.version.as_str()).collect();
        assert_eq!(
            versions,
            ["0.6.0", "0.5.0"],
            "the engine releases are skipped"
        );
    }

    #[test]
    fn a_release_is_named_with_or_without_the_prefix() {
        assert_eq!(tag_of("0.6.0").as_deref(), Some("raul-v0.6.0"));
        assert_eq!(tag_of("v0.6.0").as_deref(), Some("raul-v0.6.0"));
        assert_eq!(tag_of("raul-v0.6.0").as_deref(), Some("raul-v0.6.0"));
        for wrong in ["", "latest", "v1", "../v0.6.0", "0.6.0/x"] {
            assert_eq!(tag_of(wrong), None, "{wrong}");
        }
        assert!(is_newer("raul-v0.10.0", "0.9.0"));
        assert!(!is_newer("raul-v0.9.0", "0.9.0") && !is_newer("latest", "0.9.0"));
    }

    #[test]
    fn a_newer_release_carries_its_day_and_its_notes() {
        let list = r#"[{"tag_name":"raul-v0.6.0","html_url":"https://example.invalid/0.6.0","published_at":"2026-11-21T10:00:00Z","body":"- Profiles: switch the whole setup at once\n"}]"#;
        let r = newer_releases("0.5.0", list).unwrap().remove(0);
        assert_eq!(r.published, "2026-11-21");
        assert_eq!(
            r.notes[0].lines,
            ["Profiles: switch the whole setup at once"]
        );
    }
}
