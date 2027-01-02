// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The engine program (ADR-0026): the engine is a program the Toolbox starts and updates by itself, in the storage
//! folder, never inside the install. This module keeps the store (one folder per installed engine and a pointer file
//! that names the active and the previous one), chooses what the channel offers, and installs and goes back to an
//! engine. Every network and program call goes through a trait, so the tests run with no network and no engine.
//!
//! Two engine products are managed, each with its own releases, tag prefix, program name and store ([`Product`]).
//! Stable offers only the engines in [`TESTED`] (the list this Toolbox release was tested with, ADR-0026 decision 3);
//! Rolling offers the newest release.

use std::fs;
use std::path::{Path, PathBuf};

use nvbase_fetch::Fetcher;
use raul_runner::{Call, Runner};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::selfupdate::extract::{self, Limits};
use crate::selfupdate::fetch::{get, release_pages, text, words};
use crate::selfupdate::verify;

/// An engine product whose releases the store installs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Product {
    /// The older engine, from `JorisJonkers-dev/nv-rs` (tags `v<version>`).
    NvRs,
    /// The engine of this repository, from `JorisJonkers-dev/rauls-toolbox` (tags `nvengine-v<version>`).
    NvEngine,
}

impl Product {
    /// The repository whose releases are read.
    #[must_use]
    pub fn repo(self) -> &'static str {
        match self {
            Self::NvRs => "JorisJonkers-dev/nv-rs",
            Self::NvEngine => "JorisJonkers-dev/rauls-toolbox",
        }
    }

    /// The prefix of the release tag; the version follows it.
    #[must_use]
    pub fn tag_prefix(self) -> &'static str {
        match self {
            Self::NvRs => "v",
            Self::NvEngine => "nvengine-v",
        }
    }

    /// The program inside an engine archive.
    #[must_use]
    pub fn program(self) -> &'static str {
        match self {
            Self::NvRs => "nv-rs-engine",
            Self::NvEngine => "nvengine",
        }
    }

    /// How many leading folders of a name in the archive are dropped: an nvengine archive holds one folder,
    /// `nvengine-<version>-<system>-<arch>/`; an nv-rs archive holds its program at the top.
    fn strip(self) -> usize {
        match self {
            Self::NvRs => 0,
            Self::NvEngine => 1,
        }
    }

    /// The address of the release list.
    #[must_use]
    pub fn releases_url(self) -> String {
        format!(
            "https://api.github.com/repos/{}/releases?per_page=50",
            self.repo()
        )
    }

    /// The store folder under the data folder.
    #[must_use]
    pub fn store_dir(self) -> &'static str {
        match self {
            Self::NvRs => "engine",
            Self::NvEngine => "engines/nvengine",
        }
    }
}

/// The engine versions this Toolbox release was tested with (ADR-0026 decision 3). Stable offers only these. Each
/// Toolbox release carries its own list; nothing is tested yet, so Stable offers no engine until one is added.
pub const TESTED: &[&str] = &[];

/// The contract major this launcher speaks (`raul-engine/1`). An engine that serves it is compatible.
pub const CONTRACT_MAJOR: u32 = 1;

/// The contract name in the describe document.
pub const CONTRACT: &str = "raul-engine";

/// The capability ids the launcher needs from an engine. An engine without one of them is not offered.
pub const REQUIRED_CAPABILITIES: &[&str] = &["describe", "check", "play"];

/// The pointer file in the engine store.
pub const POINTER_FILE: &str = "active.json";

/// The start of the name of an engine that is being deleted.
const REMOVED: &str = ".removed-";

/// The version of the engine linked into this build (`engine/crates/nvengine/version.txt`, read by `build.rs`). It runs
/// when no engine package is active.
pub const BUILT_IN_VERSION: &str = env!("NV_RS_VERSION");

/// The largest archive accepted, in bytes.
pub const MAX_ARCHIVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// The largest answer accepted that is read as text (the release list, a manifest), in bytes.
pub const MAX_TEXT_BYTES: u64 = 4 * 1024 * 1024;

/// The largest list of checksums accepted, in bytes.
const MAX_SUMS_BYTES: u64 = 1024 * 1024;

/// The part of an asset's name that says which system it is for.
#[must_use]
pub fn system_marker() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

/// Which engine releases a channel may offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    /// Only the engines the Toolbox has tested.
    #[default]
    Stable,
    /// The newest engine release, dev builds included.
    Rolling,
}

/// What is said when a channel offers no engine. Stable offers only engines the Toolbox has tested, and no engine build has
/// been tested and listed yet; the message says so, and that Rolling exists.
#[must_use]
pub fn none_offered(channel: Channel) -> String {
    let base = format!("no engine is offered on the {} channel", channel.name());
    match channel {
        Channel::Stable => format!(
            "{base}: no engine build has been tested and listed yet. The rolling channel offers the newest build"
        ),
        Channel::Rolling => base,
    }
}

impl Channel {
    /// The word the person types and the documents use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Channel::Stable => "stable",
            Channel::Rolling => "rolling",
        }
    }

    /// Reads a channel name; `None` for anything else.
    #[must_use]
    pub fn parse(word: &str) -> Option<Channel> {
        match word {
            "stable" => Some(Channel::Stable),
            "rolling" | "latest" => Some(Channel::Rolling),
            _ => None,
        }
    }
}

/// How a release is marked: only a `release` is supported for players (the describe document's `kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Supported for players.
    Release,
    /// A development build: Rolling only.
    Dev,
    /// A preview build: Rolling only.
    Preview,
}

/// The `engine` member of the describe document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineDoc {
    /// The engine's name (`nv-rs` or `nvengine`).
    pub name: String,
    /// The release version.
    pub version: String,
    /// How the release is marked.
    pub kind: Kind,
    /// The Toolbox channels that may offer it.
    #[serde(default)]
    pub channels: Vec<Channel>,
    /// When it was published, when the engine says.
    #[serde(default)]
    pub released_at: Option<String>,
    /// What is new, one plain sentence per item.
    #[serde(default)]
    pub release_notes: Vec<String>,
    /// The target triple it was built for.
    #[serde(default)]
    pub target: String,
}

/// What `<program> describe --json` prints (`raul-engine-describe.v1`). Unknown fields are ignored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Describe {
    /// `raul-engine`.
    pub contract: String,
    /// Every contract major the engine serves.
    pub contract_majors: Vec<u32>,
    /// The engine itself.
    pub engine: EngineDoc,
    /// The capability ids the engine has.
    pub capabilities: Vec<String>,
}

/// Whether an engine can be used by this launcher: it serves contract major 1 and has every required capability.
///
/// # Errors
/// The plain words of what is missing.
pub fn compatible(d: &Describe) -> Result<(), String> {
    if d.contract != CONTRACT {
        return Err(format!(
            "this is not a raul engine (it says {})",
            d.contract
        ));
    }
    if !d.contract_majors.contains(&CONTRACT_MAJOR) {
        return Err(format!(
            "this engine does not speak contract {CONTRACT_MAJOR}"
        ));
    }
    let missing: Vec<&str> = REQUIRED_CAPABILITIES
        .iter()
        .copied()
        .filter(|c| !d.capabilities.iter().any(|have| have == c))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("this engine lacks {}", missing.join(", ")))
    }
}

/// One downloadable engine release for this system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Candidate {
    /// The version, without the tag prefix.
    pub version: String,
    /// How the release is marked, from its archive's name.
    pub kind: Kind,
    /// The release page.
    pub page: String,
    /// The archive's file name and address.
    pub archive_name: String,
    /// The archive's address.
    pub archive_url: String,
    /// The address of the `SHA256SUMS-<system>` that lists the archive.
    pub sums_url: String,
    /// The address of the release's `release-manifest.json`, which carries what is new, when it is published. An
    /// nv-rs release has one; an nvengine release has none.
    pub manifest_url: Option<String>,
}

/// What is new in an engine release, from its `release-manifest.json` (`release_notes`). Missing notes are none.
///
/// # Errors
/// When the text is not a JSON object.
pub fn manifest_notes(text: &str) -> Result<Vec<String>, String> {
    #[derive(Deserialize)]
    struct Manifest {
        #[serde(default)]
        release_notes: Vec<String>,
    }
    let m: Manifest =
        serde_json::from_str(text).map_err(|e| format!("engine release manifest: {e}"))?;
    Ok(m.release_notes)
}

/// The release archive for `system`: a `.tar.gz` when there is one, else a `.zip` (Windows).
fn archive_of<'a>(assets: &'a [GithubAsset], system: &str) -> Option<&'a GithubAsset> {
    let named = |ext: &str| {
        assets.iter().find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.contains(system) && n.ends_with(ext)
        })
    };
    named(".tar.gz").or_else(|| named(".zip"))
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

/// The engine releases of `product` in `releases_json` (the GitHub Releases list) that have an archive for `system`,
/// newest first. Only tags with the product's prefix (`v` for nv-rs, `nvengine-v` for nvengine) are read; other
/// products' releases, drafts and tags that are not a version are skipped. A dev or preview archive is marked by its
/// name. For nvengine, every file must be at the release's own download address ([`verify::address_of`]); a release
/// with a file anywhere else is skipped. nv-rs keeps the address the release page gives.
///
/// # Errors
/// When `releases_json` is not that list.
pub fn candidates(
    releases_json: &str,
    system: &str,
    product: Product,
) -> Result<Vec<Candidate>, String> {
    candidates_and_skips(releases_json, system, product).map(|(all, _)| all)
}

/// [`candidates`], and whether a release was skipped because a file of it lies at another address than the
/// release's own ([`verify::address_of`]); such a release is not used.
///
/// # Errors
/// When `releases_json` is not that list.
fn candidates_and_skips(
    releases_json: &str,
    system: &str,
    product: Product,
) -> Result<(Vec<Candidate>, bool), String> {
    let releases: Vec<GithubRelease> =
        serde_json::from_str(releases_json).map_err(|e| format!("engine release list: {e}"))?;
    let prefix = product.tag_prefix();
    let mut out: Vec<(Version, Candidate)> = Vec::new();
    let mut skipped_elsewhere = false;
    for r in releases.into_iter().filter(|r| !r.draft) {
        let Some(version_text) = r.tag_name.strip_prefix(prefix) else {
            continue;
        };
        // For nv-rs the prefix is `v`: a tag `nvengine-v1.0.0` must not read as nv-rs version `nvengine-v1.0.0`.
        if product == Product::NvRs
            && !version_text
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit())
        {
            continue;
        }
        let Ok(version) = Version::parse(version_text) else {
            continue;
        };
        // For our own engine, every file must be at this release's own address; one anywhere else refuses the
        // release. nv-rs keeps the address the release page gives.
        if product == Product::NvEngine
            && r.assets.iter().any(|a| {
                a.browser_download_url != verify::address_of(product.repo(), &r.tag_name, &a.name)
            })
        {
            skipped_elsewhere = true;
            continue;
        }
        let archive = archive_of(&r.assets, system);
        let sums = r
            .assets
            .iter()
            .find(|a| a.name == format!("SHA256SUMS-{system}"))
            .or_else(|| r.assets.iter().find(|a| a.name == "SHA256SUMS"));
        let (Some(archive), Some(sums)) = (archive, sums) else {
            continue;
        };
        // For nvengine the addresses are pinned to the release's own; for nv-rs the page's are kept.
        let url_of = |asset: &GithubAsset| {
            if product == Product::NvEngine {
                verify::address_of(product.repo(), &r.tag_name, &asset.name)
            } else {
                asset.browser_download_url.clone()
            }
        };
        let manifest_url = r
            .assets
            .iter()
            .find(|a| a.name == "release-manifest.json")
            .map(url_of);
        let lower = archive.name.to_ascii_lowercase();
        let marked = r.prerelease && product == Product::NvEngine;
        let kind = if marked || lower.contains("preview") {
            Kind::Preview
        } else if lower.contains("dev") {
            Kind::Dev
        } else {
            Kind::Release
        };
        out.push((
            version.clone(),
            Candidate {
                version: version.to_string(),
                kind,
                page: r.html_url,
                archive_name: archive.name.clone(),
                archive_url: url_of(archive),
                sums_url: url_of(sums),
                manifest_url,
            },
        ));
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    Ok((out.into_iter().map(|(_, c)| c).collect(), skipped_elsewhere))
}

/// The newest candidate the channel may offer: on Stable only a `release` whose version is in `tested`; on Rolling
/// any. `candidates` is newest first.
#[must_use]
pub fn offered(candidates: &[Candidate], channel: Channel, tested: &[&str]) -> Option<Candidate> {
    candidates
        .iter()
        .find(|c| match channel {
            Channel::Rolling => true,
            Channel::Stable => c.kind == Kind::Release && tested.contains(&c.version.as_str()),
        })
        .cloned()
}

/// The engine store's pointer: the channel, the active engine and the one before it. No active engine means the
/// engine built into the Toolbox runs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pointer {
    /// The channel updates follow.
    #[serde(default)]
    pub channel: Channel,
    /// The engine that runs, by version.
    #[serde(default)]
    pub active: Option<String>,
    /// The engine Go back returns to.
    #[serde(default)]
    pub previous: Option<String>,
}

/// Reads the pointer in the store `root`; a missing file is the default pointer.
///
/// # Errors
/// When the file exists and cannot be read or parsed.
pub fn read_pointer(root: &Path) -> Result<Pointer, String> {
    let path = root.join(POINTER_FILE);
    match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|e| format!("{} is not readable: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Pointer::default()),
        Err(e) => Err(format!("{} cannot be read ({})", path.display(), e.kind())),
    }
}

/// Writes the pointer atomically: a temporary file, then a rename.
///
/// # Errors
/// When the folder or the file cannot be written.
pub fn write_pointer(root: &Path, pointer: &Pointer) -> Result<(), String> {
    fs::create_dir_all(root)
        .map_err(|e| format!("{} cannot be made ({})", root.display(), e.kind()))?;
    let path = root.join(POINTER_FILE);
    let tmp = root.join(format!("{POINTER_FILE}.tmp"));
    let text = serde_json::to_string_pretty(pointer).map_err(|e| e.to_string())?;
    fs::write(&tmp, text)
        .map_err(|e| format!("{} cannot be written ({})", tmp.display(), e.kind()))?;
    fs::rename(&tmp, &path)
        .map_err(|e| format!("{} cannot be replaced ({})", path.display(), e.kind()))
}

/// The versions installed in the store `root`, newest first.
#[must_use]
pub fn installed(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut versions: Vec<Version> = entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| Version::parse(&e.file_name().to_string_lossy()).ok())
        .collect();
    versions.sort_by(|a, b| b.cmp(a));
    versions.iter().map(Version::to_string).collect()
}

/// What `raul engine status` reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    /// The channel updates follow.
    pub channel: Channel,
    /// The engine that runs; `None` is the one built into the Toolbox.
    pub active: Option<String>,
    /// The engine Go back returns to.
    pub previous: Option<String>,
    /// The engines kept in the store, newest first.
    pub installed: Vec<String>,
    /// The version of the engine built into this Toolbox.
    pub built_in: String,
}

/// The status of the store `root`.
///
/// # Errors
/// When the pointer file cannot be read.
pub fn status(root: &Path) -> Result<Status, String> {
    let p = read_pointer(root)?;
    Ok(Status {
        channel: p.channel,
        active: p.active,
        previous: p.previous,
        installed: installed(root),
        built_in: BUILT_IN_VERSION.to_owned(),
    })
}

/// Sets the channel updates follow. Nothing is installed or removed.
///
/// # Errors
/// When the pointer cannot be read or written.
pub fn set_channel(root: &Path, channel: Channel) -> Result<Status, String> {
    let mut p = read_pointer(root)?;
    p.channel = channel;
    write_pointer(root, &p)?;
    status(root)
}

/// Why an engine is not removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// It is the one that runs.
    Active,
    /// It is the one Go back returns to.
    Previous,
    /// It is not in the store.
    NotInstalled,
}

impl Status {
    /// Why the engine `version` is not removed. None when it can be.
    #[must_use]
    pub fn kept(&self, version: &str) -> Option<Kept> {
        if self.active.as_deref() == Some(version) {
            Some(Kept::Active)
        } else if self.previous.as_deref() == Some(version) {
            Some(Kept::Previous)
        } else if self.installed.iter().any(|v| v == version) {
            None
        } else {
            Some(Kept::NotInstalled)
        }
    }
}

/// Deletes what an earlier [`remove`] left, such as a file that another program held then.
fn sweep(root: &Path) {
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(REMOVED) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// Removes the installed engine `version` from the store. The one that runs and the one Go back returns to are kept.
///
/// # Errors
/// When it is not installed, is in use, or cannot be removed.
pub fn remove(root: &Path, version: &str) -> Result<Status, String> {
    match status(root)?.kept(version) {
        Some(Kept::Active | Kept::Previous) => {
            return Err(format!(
                "engine {version} is in use or is the one that a rollback returns to, so it is kept"
            ));
        }
        Some(Kept::NotInstalled) => return Err(format!("engine {version} is not installed")),
        None => {}
    }
    let failed = |e: std::io::Error| format!("engine {version} cannot be removed ({})", e.kind());
    // Out of the list first, so that an engine whose files go only in part is not taken for a whole one.
    let gone = root.join(format!("{REMOVED}{version}"));
    sweep(root);
    fs::rename(root.join(version), &gone).map_err(failed)?;
    fs::remove_dir_all(&gone).map_err(failed)?;
    status(root)
}

/// The engine that a rollback returns to.
///
/// # Errors
/// When there is none, or its folder is gone.
pub fn earlier(root: &Path) -> Result<String, String> {
    let status = status(root)?;
    let previous = status
        .previous
        .ok_or("there is no earlier engine to roll back to")?;
    if status.installed.contains(&previous) {
        Ok(previous)
    } else {
        Err(format!(
            "engine {previous}, the earlier one, is not installed any more"
        ))
    }
}

/// Goes back to the previous engine: the two pointers swap, so Go back again returns to this one.
///
/// # Errors
/// When there is no previous engine, its folder is gone, or the pointer cannot be written.
pub fn rollback(root: &Path) -> Result<Status, String> {
    let previous = earlier(root)?;
    let mut p = read_pointer(root)?;
    p.previous = p.active.replace(previous);
    write_pointer(root, &p)?;
    status(root)
}

/// The text at `url`: the release list, or a release's manifest.
///
/// # Errors
/// The plain words of why it could not be read.
pub fn read(fetcher: &dyn Fetcher, url: &str) -> Result<String, String> {
    text(fetcher, url, MAX_TEXT_BYTES).map_err(words)
}

/// The engine program: asks it what it is.
pub trait Probe {
    /// `<binary> describe --json`, read.
    ///
    /// # Errors
    /// The plain words of why the program could not answer.
    fn describe(&self, binary: &Path) -> Result<Describe, String>;

    /// `<binary> check --instance <instance> --json`: the engine's own install check against the Instance.
    ///
    /// # Errors
    /// The plain words of why the check failed or could not run.
    fn check(&self, binary: &Path, instance: &Path) -> Result<(), String>;
}

/// The engine program as a [`Probe`]: runs `describe --json` through the Runner.
#[derive(Debug, Clone, Copy, Default)]
pub struct Program;

impl Probe for Program {
    fn describe(&self, binary: &Path) -> Result<Describe, String> {
        let args = [std::ffi::OsString::from("describe"), "--json".into()];
        let out = Runner::default()
            .run(&Call::new(PROGRAM_NAME, binary, &args))
            .map_err(|e| e.to_string())?;
        serde_json::from_slice(&out.stdout)
            .map_err(|e| format!("the engine did not describe itself: {e}"))
    }

    fn check(&self, binary: &Path, instance: &Path) -> Result<(), String> {
        let args = [
            std::ffi::OsString::from("check"),
            "--instance".into(),
            instance.as_os_str().to_owned(),
            "--json".into(),
        ];
        let out = Runner::default()
            .run(&Call::new(PROGRAM_NAME, binary, &args))
            .map_err(|e| format!("the engine check did not run: {e}"))?;
        let doc: serde_json::Value = serde_json::from_slice(&out.stdout)
            .map_err(|e| format!("the engine check did not answer: {e}"))?;
        if doc.get("ok") == Some(&serde_json::Value::Bool(false)) {
            let why = doc["error"].as_str().unwrap_or("no reason was given");
            return Err(format!("the engine check failed: {why}"));
        }
        Ok(())
    }
}

/// The program name used in runner calls; the product's own name is in the archive.
const PROGRAM_NAME: &str = "engine";

/// A step of an update, for the person's progress line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// The phase: `download`, `verify`, `unpack`, `check` or `switch`.
    pub phase: &'static str,
    /// What is being done, for people.
    pub message: String,
}

/// What an update installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Installed {
    /// The engine that now runs.
    pub active: String,
    /// The engine before it, which Go back returns to.
    pub previous: Option<String>,
    /// Whether the engine was already installed and only became the active one.
    pub reused: bool,
}

/// Why an engine was not installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    /// The channel offers none, or not the one that was asked for.
    NotOffered(String),
    /// What was downloaded is not what its release says, or is no engine that this program can use.
    Bad(String),
    /// The network, the storage or the engine's own check failed.
    Failed(String),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (Self::NotOffered(why) | Self::Bad(why) | Self::Failed(why)) = self;
        f.write_str(why)
    }
}

impl std::error::Error for UpdateError {}

impl From<String> for UpdateError {
    fn from(why: String) -> Self {
        Self::Failed(why)
    }
}

/// The engine of `all` that an update gets: the newest one that `channel` offers, or the one named by `to`.
fn choose(
    all: &[Candidate],
    channel: Channel,
    tested: &[&str],
    to: Option<&str>,
) -> Result<Candidate, UpdateError> {
    let Some(version) = to else {
        return offered(all, channel, tested)
            .ok_or_else(|| UpdateError::NotOffered(none_offered(channel)));
    };
    let found = all.iter().find(|c| c.version == version).ok_or_else(|| {
        UpdateError::NotOffered(format!("engine {version} is not published for this system"))
    })?;
    if channel == Channel::Stable && !tested.contains(&version) {
        return Err(UpdateError::NotOffered(format!(
            "engine {version} is not tested with this Toolbox yet, so Stable does not offer it"
        )));
    }
    Ok(found.clone())
}

/// The engine that [`install`] would get for the store `root`. It reads the release list and changes nothing.
///
/// # Errors
/// As [`install`], as far as the list tells.
pub fn wanted(
    root: &Path,
    fetcher: &dyn Fetcher,
    system: &str,
    tested: &[&str],
    to: Option<&str>,
    product: Product,
) -> Result<Candidate, UpdateError> {
    let channel = read_pointer(root)?.channel;
    let found = |all: &[Candidate]| match to {
        Some(version) => all.iter().any(|c| c.version == version),
        None => offered(all, channel, tested).is_some(),
    };
    // Stable offers nothing when nothing is tested, so there is nothing to look further for.
    let hopeless = channel == Channel::Stable && tested.is_empty();
    let (all, _) = listed(fetcher, system, product, &|all| hopeless || found(all))?;
    choose(&all, channel, tested, to)
}

/// The releases of `product`, from as many pages of the list as it takes until `found` holds for one of them,
/// and whether a release was skipped because a file of it lies at another address than the release's own.
fn listed(
    fetcher: &dyn Fetcher,
    system: &str,
    product: Product,
    found: &dyn Fn(&[Candidate]) -> bool,
) -> Result<(Vec<Candidate>, bool), UpdateError> {
    let list = release_pages(fetcher, &product.releases_url(), MAX_TEXT_BYTES, &|page| {
        candidates(page, system, product).is_ok_and(|all| found(&all))
    })
    .map_err(words)?;
    Ok(candidates_and_skips(&list, system, product)?)
}

/// The newest release of `product` that is for players, or the one named by `to`. It changes nothing.
///
/// # Errors
/// [`UpdateError::NotOffered`] when there is none for this system — and says so when a release was found whose
/// files do not lie where they belong, for that one is not used —, [`UpdateError::Failed`] when the list cannot
/// be read.
pub fn newest(
    fetcher: &dyn Fetcher,
    system: &str,
    to: Option<&str>,
    product: Product,
) -> Result<Candidate, UpdateError> {
    let fits = |c: &Candidate| {
        to.map_or_else(
            || c.kind == Kind::Release && !c.version.contains('-'),
            |version| c.version == version,
        )
    };
    let (all, skipped_elsewhere) = listed(fetcher, system, product, &|all| all.iter().any(fits))?;
    all.into_iter().find(fits).ok_or_else(|| {
        UpdateError::NotOffered(match (to, skipped_elsewhere) {
            (Some(version), true) => format!(
                "engine {version} is not offered: a release was found whose files do not lie where they \
                 belong, and it is not used"
            ),
            (Some(version), false) => format!("engine {version} is not published for this system"),
            (None, true) => {
                "a release of the engine was found whose files do not lie where they belong, and it is not used"
                    .to_owned()
            }
            (None, false) => "no release of the engine is published for this system".to_owned(),
        })
    })
}

/// Installs the release that [`newest`] gives and makes it the active one, for an engine that has no channel and no
/// check of an Instance (nvengine). The archive is checked against its line in `SHA256SUMS-<system>` and unpacked,
/// and the program must say, through `version_of`, that it is the version of the release. On any failure the engine
/// that was active stays.
///
/// # Errors
/// As [`install`].
pub fn install_release(
    root: &Path,
    fetcher: &dyn Fetcher,
    system: &str,
    to: Option<&str>,
    version_of: &dyn Fn(&Path) -> Result<String, String>,
    progress: &mut dyn FnMut(Progress),
    product: Product,
) -> Result<Installed, UpdateError> {
    sweep(root);
    let pointer = read_pointer(root)?;
    let chosen = newest(fetcher, system, to, product)?;
    let said = |binary: &Path| {
        let said = version_of(binary)?;
        if said == chosen.version {
            Ok(())
        } else {
            Err(UpdateError::Bad(format!(
                "the archive is engine {} but says {said}",
                chosen.version
            )))
        }
    };
    let reused = installed(root).contains(&chosen.version);
    if let Some(binary) = find_program(&root.join(&chosen.version), product) {
        said(&binary)?;
    } else {
        stage_and_place(root, &chosen, fetcher, product, progress, &|binary, _| {
            said(binary)
        })?;
    }
    if pointer.active.as_deref() == Some(chosen.version.as_str()) {
        return Ok(Installed {
            active: chosen.version,
            previous: pointer.previous,
            reused,
        });
    }
    switch(root, chosen.version, reused, progress)
}

/// What an unpacked engine must pass before it is put in the store.
type Accept<'a> = dyn Fn(&Path, &mut dyn FnMut(Progress)) -> Result<(), UpdateError> + 'a;

/// [`install_into`] with a staging folder that is emptied before and after.
fn stage_and_place(
    root: &Path,
    chosen: &Candidate,
    fetcher: &dyn Fetcher,
    product: Product,
    progress: &mut dyn FnMut(Progress),
    accept: &Accept<'_>,
) -> Result<(), UpdateError> {
    let stage = root.join(format!(".staging-{}", chosen.version));
    let _ = fs::remove_dir_all(&stage);
    let result = install_into(&stage, root, chosen, fetcher, progress, product, accept);
    let _ = fs::remove_dir_all(&stage);
    result
}

/// Makes the installed engine `version` the active one.
fn switch(
    root: &Path,
    version: String,
    reused: bool,
    progress: &mut dyn FnMut(Progress),
) -> Result<Installed, UpdateError> {
    progress(Progress {
        phase: "switch",
        message: format!("Making engine {version} the active one"),
    });
    // Read again: the download takes a while, and the channel may have been set meanwhile.
    let mut pointer = read_pointer(root)?;
    pointer.previous = pointer.active.replace(version.clone());
    write_pointer(root, &pointer)?;
    Ok(Installed {
        active: version,
        previous: pointer.previous,
        reused,
    })
}

/// What is new in the engine `chosen`. The notes are optional: a manifest that is not there or cannot be read has none.
#[must_use]
pub fn notes(fetcher: &dyn Fetcher, chosen: &Candidate) -> Vec<String> {
    let text = chosen
        .manifest_url
        .as_deref()
        .and_then(|url| read(fetcher, url).ok());
    text.and_then(|text| manifest_notes(&text).ok())
        .unwrap_or_default()
}

/// [`install`] for a caller that only tells the words of an error.
///
/// # Errors
/// As [`install`].
#[allow(clippy::too_many_arguments)]
pub fn update(
    root: &Path,
    fetcher: &dyn Fetcher,
    probe: &dyn Probe,
    system: &str,
    tested: &[&str],
    instance: Option<&Path>,
    to: Option<&str>,
    progress: &mut dyn FnMut(Progress),
    product: Product,
) -> Result<Installed, String> {
    install(
        root, fetcher, probe, system, tested, instance, to, progress, product,
    )
    .map_err(|error| error.to_string())
}

/// Installs the newest engine the channel offers (or the one named by `to`) next to the active one and makes it
/// active. The archive is checked against its `SHA256SUMS-<system>` line, unpacked into a staging folder, asked to
/// describe itself and to run its own install check against `instance`, and refused (and removed) if either fails.
/// Only then does the pointer switch, and the switch takes effect at the next play. The previous engine stays active
/// on any failure.
///
/// # Errors
/// The plain words of why nothing was installed. The store is left as it was. Without an `instance` nothing is
/// checked, so nothing is installed.
#[allow(clippy::too_many_arguments)]
pub fn install(
    root: &Path,
    fetcher: &dyn Fetcher,
    probe: &dyn Probe,
    system: &str,
    tested: &[&str],
    instance: Option<&Path>,
    to: Option<&str>,
    progress: &mut dyn FnMut(Progress),
    product: Product,
) -> Result<Installed, UpdateError> {
    let instance = instance.ok_or_else(|| {
        "the engine check runs against an Instance, and there is none; `raul instance init` makes one"
            .to_owned()
    })?;
    sweep(root);
    let pointer = read_pointer(root)?;
    progress(Progress {
        phase: "download",
        message: "Looking for the engine".to_owned(),
    });
    let chosen = wanted(root, fetcher, system, tested, to, product)?;
    if pointer.active.as_deref() == Some(chosen.version.as_str()) {
        return Ok(Installed {
            active: chosen.version,
            previous: pointer.previous,
            reused: true,
        });
    }
    let reused = installed(root).contains(&chosen.version);
    if reused {
        progress(Progress {
            phase: "check",
            message: format!("Checking engine {} before it runs", chosen.version),
        });
        let binary = find_program(&root.join(&chosen.version), product).ok_or_else(|| {
            format!(
                "engine {} has no {} program",
                chosen.version,
                product.program()
            )
        })?;
        probe.check(&binary, instance)?;
    } else {
        stage_and_place(
            root,
            &chosen,
            fetcher,
            product,
            progress,
            &|binary, progress| {
                progress(Progress {
                    phase: "check",
                    message: "Asking the engine what it is".to_owned(),
                });
                let described = probe.describe(binary)?;
                compatible(&described).map_err(UpdateError::Bad)?;
                if described.engine.version != chosen.version {
                    return Err(UpdateError::Bad(format!(
                        "the archive is engine {} but says {}",
                        chosen.version, described.engine.version
                    )));
                }
                progress(Progress {
                    phase: "check",
                    message: "Running the engine's own check on the Instance".to_owned(),
                });
                probe.check(binary, instance)?;
                Ok(())
            },
        )?;
    }
    switch(root, chosen.version, reused, progress)
}

fn install_into(
    stage: &Path,
    root: &Path,
    chosen: &Candidate,
    fetcher: &dyn Fetcher,
    progress: &mut dyn FnMut(Progress),
    product: Product,
    accept: &Accept<'_>,
) -> Result<(), UpdateError> {
    fs::create_dir_all(stage)
        .map_err(|e| format!("{} cannot be made ({})", stage.display(), e.kind()))?;
    // A name of our own: the one of the release page could lead out of the folder.
    let archive = stage.join("archive");
    let sums = stage.join("SHA256SUMS");
    progress(Progress {
        phase: "download",
        message: format!("Downloading engine {}", chosen.version),
    });
    get(fetcher, &chosen.sums_url, &sums, MAX_SUMS_BYTES).map_err(words)?;
    get(fetcher, &chosen.archive_url, &archive, MAX_ARCHIVE_BYTES).map_err(words)?;
    progress(Progress {
        phase: "verify",
        message: "Checking the download".to_owned(),
    });
    let text = fs::read_to_string(&sums)
        .map_err(|e| format!("SHA256SUMS cannot be read ({})", e.kind()))?;
    let listed = verify::parse_sums(&text).map_err(|e| UpdateError::Bad(e.to_string()))?;
    let want = listed
        .iter()
        .find(|(name, _)| *name == chosen.archive_name)
        .map(|(_, hash)| hash.clone())
        .ok_or_else(|| {
            UpdateError::Bad(format!(
                "{} is not listed in SHA256SUMS",
                chosen.archive_name
            ))
        })?;
    let got = verify::hash_file(&archive).map_err(|e| e.to_string())?;
    if got != want {
        return Err(UpdateError::Bad(format!(
            "the download of engine {} does not match its checksum",
            chosen.version
        )));
    }
    progress(Progress {
        phase: "unpack",
        message: "Unpacking the engine".to_owned(),
    });
    let unpacked = stage.join("unpacked");
    if chosen.archive_name.to_ascii_lowercase().ends_with(".zip") {
        extract::extract_zip(&archive, &unpacked, product.strip(), Limits::default())
    } else {
        extract::extract_tar_gz(&archive, &unpacked, product.strip(), Limits::default())
    }
    .map_err(|e| UpdateError::Bad(e.to_string()))?;
    let binary = find_program(&unpacked, product).ok_or_else(|| {
        UpdateError::Bad(format!(
            "engine {} has no {} program",
            chosen.version,
            product.program()
        ))
    })?;
    accept(&binary, progress)?;
    fs::create_dir_all(root)
        .map_err(|e| format!("{} cannot be made ({})", root.display(), e.kind()))?;
    let dest = root.join(&chosen.version);
    fs::rename(&unpacked, &dest)
        .map_err(|e| format!("{} cannot be put in place ({})", dest.display(), e.kind()))?;
    Ok(())
}

/// The program of an unpacked engine. It sits at the top of what was unpacked, so the engine runs from
/// `<store>/<version>/<program>` (`<program>.exe` in a Windows archive).
fn find_program(unpacked: &Path, product: Product) -> Option<PathBuf> {
    let name = product.program();
    [name.to_owned(), format!("{name}.exe")]
        .iter()
        .map(|n| unpacked.join(n))
        .find(|p| p.is_file())
}

/// Where the program of nvengine is looked for: the store `engines/nvengine` under the data folder, with the old
/// hand-built path `engines/nvengine/nvengine` as a fallback. There was no release of it before, so a person who
/// built it put it at the old path.
#[must_use]
pub fn nvengine_program(data: &Path) -> PathBuf {
    let store = store(data, Product::NvEngine);
    if let Ok(pointer) = read_pointer(&store)
        && let Some(version) = pointer.active
        && let Some(program) = find_program(&store.join(version), Product::NvEngine)
    {
        return program;
    }
    let name = format!("nvengine{}", std::env::consts::EXE_SUFFIX);
    data.join("engines").join("nvengine").join(name)
}

/// The store of the engine `product` under the data folder `data`.
#[must_use]
pub fn store(data: &Path, product: Product) -> PathBuf {
    data.join(product.store_dir())
}

/// The program of the active nv-rs engine in the store under the data folder `data`. None when no version is active, or
/// its folder has no program.
///
/// # Errors
/// When the pointer file cannot be read.
pub fn nv_rs_program(data: &Path) -> Result<Option<PathBuf>, String> {
    let store = store(data, Product::NvRs);
    let active = read_pointer(&store)?.active;
    Ok(active.and_then(|version| find_program(&store.join(version), Product::NvRs)))
}

#[cfg(test)]
mod tests;
