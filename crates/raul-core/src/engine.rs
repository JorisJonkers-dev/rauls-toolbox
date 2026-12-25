// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The engine program (ADR-0026): the engine is a program the Toolbox starts and updates by itself, in the storage
//! folder, never inside the install. This module keeps the store (one folder per installed engine and a pointer file
//! that names the active and the previous one), chooses what the channel offers, and installs and goes back to an
//! engine. Every network and program call goes through a trait, so the tests run with no network and no engine.
//!
//! The engine's own GitHub Releases are the source (`nv-rs`). Stable offers only the engines in [`TESTED`] (the list
//! this Toolbox release was tested with, ADR-0026 decision 3); Rolling offers the newest release.

use std::fs;
use std::path::{Path, PathBuf};

use nvbase_fetch::Fetcher;
use raul_runner::{Call, Runner};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::selfupdate::extract::{self, Limits};
use crate::selfupdate::fetch::{get, text, words};
use crate::selfupdate::verify;

/// Where the engine's releases are listed.
pub const RELEASES_URL: &str =
    "https://api.github.com/repos/JorisJonkers-dev/nv-rs/releases?per_page=20";

/// The engine versions this Toolbox release was tested with (ADR-0026 decision 3). Stable offers only these. Each
/// Toolbox release carries its own list; nothing is tested yet, so Stable offers no engine until one is added.
pub const TESTED: &[&str] = &[];

/// The contract major this launcher speaks (`raul-engine/1`). An engine that serves it is compatible.
pub const CONTRACT_MAJOR: u32 = 1;

/// The contract name in the describe document.
pub const CONTRACT: &str = "raul-engine";

/// The capability ids the launcher needs from an engine. An engine without one of them is not offered.
pub const REQUIRED_CAPABILITIES: &[&str] = &["describe", "check", "play"];

/// The program inside an engine archive.
pub const PROGRAM: &str = "nv-rs-engine";

/// The pointer file in the engine store.
pub const POINTER_FILE: &str = "active.json";

/// The start of the name of an engine that is being deleted.
const REMOVED: &str = ".removed-";

/// The version of the engine linked into this build (`engine/crates/nvengine`, read from the root release manifest by `build.rs`). It runs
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
    /// The engine's name (`nv-rs`).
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
    /// The version, without a leading `v`.
    pub version: String,
    /// How the release is marked, from its archive's name.
    pub kind: Kind,
    /// The release page.
    pub page: String,
    /// The archive's file name and address.
    pub archive_name: String,
    /// The archive's address.
    pub archive_url: String,
    /// The address of the `SHA256SUMS` that lists the archive.
    pub sums_url: String,
    /// The address of the release's `release-manifest.json`, which carries what is new, when it is published.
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
    html_url: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

/// The engine releases in `releases_json` (the GitHub Releases list) that have an archive for `system`, newest first.
/// A dev or preview archive is marked by its name. A release whose tag is not a version is skipped.
///
/// # Errors
/// When `releases_json` is not that list.
pub fn candidates(releases_json: &str, system: &str) -> Result<Vec<Candidate>, String> {
    let releases: Vec<GithubRelease> =
        serde_json::from_str(releases_json).map_err(|e| format!("engine release list: {e}"))?;
    let mut out: Vec<(Version, Candidate)> = Vec::new();
    for r in releases.into_iter().filter(|r| !r.draft) {
        let Ok(version) = Version::parse(r.tag_name.trim_start_matches('v')) else {
            continue;
        };
        let archive = archive_of(&r.assets, system);
        let sums = r
            .assets
            .iter()
            .find(|a| a.name == format!("SHA256SUMS-{system}"))
            .or_else(|| r.assets.iter().find(|a| a.name == "SHA256SUMS"));
        let (Some(archive), Some(sums)) = (archive, sums) else {
            continue;
        };
        let manifest_url = r
            .assets
            .iter()
            .find(|a| a.name == "release-manifest.json")
            .map(|a| a.browser_download_url.clone());
        let lower = archive.name.to_ascii_lowercase();
        let kind = if lower.contains("preview") {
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
                archive_url: archive.browser_download_url.clone(),
                sums_url: sums.browser_download_url.clone(),
                manifest_url,
            },
        ));
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(out.into_iter().map(|(_, c)| c).collect())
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
                "engine {version} is in use or is the one Go back returns to, so it is kept"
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

/// The engine that Go back returns to.
///
/// # Errors
/// When there is none, or its folder is gone.
pub fn earlier(root: &Path) -> Result<String, String> {
    let status = status(root)?;
    let previous = status
        .previous
        .ok_or("there is no earlier engine to go back to")?;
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
            .run(&Call::new(PROGRAM, binary, &args))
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
            .run(&Call::new(PROGRAM, binary, &args))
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
) -> Result<Candidate, UpdateError> {
    let channel = read_pointer(root)?.channel;
    let all = candidates(&read(fetcher, RELEASES_URL)?, system)?;
    choose(&all, channel, tested, to)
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
) -> Result<Installed, String> {
    install(root, fetcher, probe, system, tested, instance, to, progress)
        .map_err(|error| error.to_string())
}

/// Installs the newest engine the channel offers (or the one named by `to`) next to the active one and makes it
/// active. The archive is checked against its `SHA256SUMS` line, unpacked into a staging folder, asked to describe
/// itself and to run its own install check against `instance`, and refused (and removed) if either fails. Only then
/// does the pointer switch, and the switch takes effect at the next play. The previous engine stays active on any
/// failure.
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
) -> Result<Installed, UpdateError> {
    let instance = instance.ok_or_else(|| {
        "the engine check runs against an Instance, and none is configured (raul config sets one)"
            .to_owned()
    })?;
    sweep(root);
    let pointer = read_pointer(root)?;
    progress(Progress {
        phase: "download",
        message: "Looking for the engine".to_owned(),
    });
    let chosen = wanted(root, fetcher, system, tested, to)?;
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
        let binary = find_program(&root.join(&chosen.version))
            .ok_or_else(|| format!("engine {} has no {PROGRAM} program", chosen.version))?;
        probe.check(&binary, instance)?;
    } else {
        let stage = root.join(format!(".staging-{}", chosen.version));
        let _ = fs::remove_dir_all(&stage);
        let result = install_into(&stage, root, &chosen, fetcher, probe, instance, progress);
        let _ = fs::remove_dir_all(&stage);
        result?;
    }
    progress(Progress {
        phase: "switch",
        message: format!("Making engine {} the active one", chosen.version),
    });
    // Read again: the download takes a while, and the channel may have been set meanwhile.
    let mut pointer = read_pointer(root)?;
    pointer.previous = pointer.active.replace(chosen.version.clone());
    write_pointer(root, &pointer)?;
    Ok(Installed {
        active: chosen.version,
        previous: pointer.previous,
        reused,
    })
}

fn install_into(
    stage: &Path,
    root: &Path,
    chosen: &Candidate,
    fetcher: &dyn Fetcher,
    probe: &dyn Probe,
    instance: &Path,
    progress: &mut dyn FnMut(Progress),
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
        extract::extract_zip(&archive, &unpacked, 0, Limits::default())
    } else {
        extract::extract_tar_gz(&archive, &unpacked, 0, Limits::default())
    }
    .map_err(|e| UpdateError::Bad(e.to_string()))?;
    let binary = find_program(&unpacked).ok_or_else(|| {
        UpdateError::Bad(format!(
            "engine {} has no {PROGRAM} program",
            chosen.version
        ))
    })?;
    progress(Progress {
        phase: "check",
        message: "Asking the engine what it is".to_owned(),
    });
    let described = probe.describe(&binary)?;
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
    probe.check(&binary, instance)?;
    fs::create_dir_all(root)
        .map_err(|e| format!("{} cannot be made ({})", root.display(), e.kind()))?;
    let dest = root.join(&chosen.version);
    fs::rename(&unpacked, &dest)
        .map_err(|e| format!("{} cannot be put in place ({})", dest.display(), e.kind()))?;
    Ok(())
}

/// The program in an unpacked archive. It sits at the top of the archive, so the engine runs from
/// `<store>/<version>/nv-rs-engine` (`nv-rs-engine.exe` in a Windows archive).
fn find_program(unpacked: &Path) -> Option<PathBuf> {
    [PROGRAM, "nv-rs-engine.exe"]
        .iter()
        .map(|name| unpacked.join(name))
        .find(|p| p.is_file())
}

/// Where the program of nvengine is looked for: `engines/nvengine/nvengine` (`nvengine.exe` on Windows) in the data
/// folder `data`. There is no release of it yet, so nothing puts it there but a person who built it.
#[must_use]
pub fn nvengine_program(data: &Path) -> PathBuf {
    let name = format!("nvengine{}", std::env::consts::EXE_SUFFIX);
    data.join("engines").join("nvengine").join(name)
}

/// The store of the nv-rs engines under the data folder `data`.
#[must_use]
pub fn store(data: &Path) -> PathBuf {
    data.join("engine")
}

/// The program of the active nv-rs engine in the store under the data folder `data`. None when no version is active, or
/// its folder has no program.
///
/// # Errors
/// When the pointer file cannot be read.
pub fn nv_rs_program(data: &Path) -> Result<Option<PathBuf>, String> {
    let store = store(data);
    let active = read_pointer(&store)?.active;
    Ok(active.and_then(|version| find_program(&store.join(version))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_programs_of_the_engines_are_found_under_the_data_folder() {
        let temp = TempDir::new("engine-programs");
        let data = temp.path();
        let at = nvengine_program(data);
        assert!(at.starts_with(data.join("engines")), "{}", at.display());
        assert_eq!(nv_rs_program(data), Ok(None));
        let store = data.join("engine");
        let pointer = Pointer {
            active: Some("1.2.0".to_owned()),
            ..Pointer::default()
        };
        write_pointer(&store, &pointer).unwrap();
        assert_eq!(nv_rs_program(data), Ok(None), "the version is gone");
        fs::create_dir_all(store.join("1.2.0")).unwrap();
        fs::write(store.join("1.2.0").join(PROGRAM), b"x").unwrap();
        assert_eq!(
            nv_rs_program(data),
            Ok(Some(store.join("1.2.0").join(PROGRAM)))
        );
        fs::write(store.join(POINTER_FILE), "{").unwrap();
        assert!(nv_rs_program(data).is_err());
    }
    use nvbase_fetch::{FetchDone, FetchError, FetchRequest, ScriptedFetcher, Step, TempFile};
    use nvbase_jobs::{CancelToken, ProgressSink};
    use nvdata_testkit::TempDir;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    const SYSTEM: &str = "linux";

    const LIST: &str = r#"[
      {"tag_name":"v0.28.0","draft":false,"html_url":"https://example.invalid/r/0.28.0","assets":[
        {"name":"nv-rs-linux-x86_64-dev.tar.gz","browser_download_url":"https://example.invalid/a28dev.tgz"},
        {"name":"SHA256SUMS","browser_download_url":"https://example.invalid/s28"}]},
      {"tag_name":"v0.27.0","draft":false,"html_url":"https://example.invalid/r/0.27.0","assets":[
        {"name":"nv-rs-linux-x86_64.tar.gz","browser_download_url":"https://example.invalid/a27.tgz"},
        {"name":"SHA256SUMS-linux","browser_download_url":"https://example.invalid/s27"}]},
      {"tag_name":"v0.26.0","draft":true,"html_url":"","assets":[]},
      {"tag_name":"nightly","draft":false,"html_url":"","assets":[]}
    ]"#;

    fn describe_json(version: &str, caps: &str) -> String {
        format!(
            r#"{{"contract":"raul-engine","contract_majors":[1],"engine":{{"name":"nv-rs","version":"{version}","kind":"release","channels":["stable","rolling"],"target":"x86_64-unknown-linux-gnu","release_notes":["Tells when the LOD is out of date"],"future":1}},"capabilities":{caps},"unknown":true}}"#
        )
    }

    fn good_describe(version: &str) -> Describe {
        serde_json::from_str(&describe_json(version, r#"["describe","check","play"]"#)).unwrap()
    }

    #[test]
    fn candidates_are_newest_first_for_the_system_and_skip_drafts_and_non_versions() {
        let all = candidates(LIST, "linux").unwrap();
        let versions: Vec<&str> = all.iter().map(|c| c.version.as_str()).collect();
        assert_eq!(versions, ["0.28.0", "0.27.0"]);
        assert_eq!(all[0].kind, Kind::Dev);
        assert_eq!(all[1].kind, Kind::Release);
        assert_eq!(all[1].sums_url, "https://example.invalid/s27");
        assert_eq!(candidates(LIST, "windows").unwrap(), Vec::new());
    }

    #[test]
    fn the_manifest_notes_are_read_and_a_manifest_without_them_has_none() {
        assert_eq!(
            manifest_notes(
                r#"{"version":"0.27.0","release_notes":["Tells when the LOD is out of date"]}"#
            )
            .unwrap(),
            ["Tells when the LOD is out of date"]
        );
        assert_eq!(manifest_notes("{}").unwrap(), Vec::<String>::new());
        assert!(
            manifest_notes("[")
                .unwrap_err()
                .contains("engine release manifest")
        );
        let with = r#"[{"tag_name":"v0.27.0","draft":false,"html_url":"","assets":[
            {"name":"nv-rs-linux-x86_64.tar.gz","browser_download_url":"https://example.invalid/a"},
            {"name":"SHA256SUMS","browser_download_url":"https://example.invalid/s"},
            {"name":"release-manifest.json","browser_download_url":"https://example.invalid/m"}]}]"#;
        assert_eq!(
            candidates(with, "linux").unwrap()[0]
                .manifest_url
                .as_deref(),
            Some("https://example.invalid/m")
        );
        assert_eq!(candidates(LIST, "linux").unwrap()[0].manifest_url, None);
    }

    #[test]
    fn a_list_that_is_not_json_is_refused() {
        assert!(
            candidates("{", "linux")
                .unwrap_err()
                .contains("engine release list")
        );
    }

    #[test]
    fn stable_offers_only_a_tested_release_and_rolling_the_newest() {
        let all = candidates(LIST, "linux").unwrap();
        assert_eq!(
            offered(&all, Channel::Stable, &["0.27.0"]).unwrap().version,
            "0.27.0"
        );
        assert!(offered(&all, Channel::Stable, &[]).is_none());
        assert!(
            offered(&all, Channel::Stable, &["0.28.0"]).is_none(),
            "a dev build is never on Stable"
        );
        assert_eq!(
            offered(&all, Channel::Rolling, &[]).unwrap().version,
            "0.28.0"
        );
    }

    #[test]
    fn compatibility_needs_major_one_and_the_required_capabilities() {
        assert!(compatible(&good_describe("1.0.0")).is_ok());
        let mut no_major = good_describe("1.0.0");
        no_major.contract_majors = vec![2];
        assert!(compatible(&no_major).unwrap_err().contains("contract 1"));
        let mut other = good_describe("1.0.0");
        other.contract = "something".into();
        assert!(
            compatible(&other)
                .unwrap_err()
                .contains("not a raul engine")
        );
        let short: Describe =
            serde_json::from_str(&describe_json("1.0.0", r#"["describe"]"#)).unwrap();
        assert_eq!(
            compatible(&short).unwrap_err(),
            "this engine lacks check, play"
        );
    }

    #[test]
    fn channel_names_parse_and_print() {
        assert_eq!(Channel::parse("latest"), Some(Channel::Rolling));
        assert_eq!(Channel::parse("stable"), Some(Channel::Stable));
        assert_eq!(Channel::parse("beta"), None);
        assert_eq!(Channel::Rolling.name(), "rolling");
    }

    #[test]
    fn the_pointer_round_trips_and_a_missing_file_is_the_default() {
        let dir = TempDir::new("engine");
        assert_eq!(read_pointer(dir.path()).unwrap(), Pointer::default());
        let p = Pointer {
            channel: Channel::Rolling,
            active: Some("0.27.0".into()),
            previous: None,
        };
        write_pointer(dir.path(), &p).unwrap();
        assert_eq!(read_pointer(dir.path()).unwrap(), p);
        fs::write(dir.path().join(POINTER_FILE), "{").unwrap();
        assert!(
            read_pointer(dir.path())
                .unwrap_err()
                .contains("not readable")
        );
    }

    #[test]
    fn installed_lists_version_folders_newest_first() {
        let dir = TempDir::new("engine");
        for v in ["0.9.0", "0.10.0", "junk"] {
            fs::create_dir_all(dir.path().join(v)).unwrap();
        }
        fs::write(dir.path().join("0.11.0"), "a file, not an engine").unwrap();
        assert_eq!(installed(dir.path()), ["0.10.0", "0.9.0"]);
        assert_eq!(installed(&dir.path().join("missing")), Vec::<String>::new());
    }

    #[test]
    fn remove_keeps_the_engine_in_use_and_the_one_go_back_returns_to() {
        let dir = TempDir::new("engine");
        for v in ["0.27.0", "0.28.0", "0.26.0"] {
            fs::create_dir_all(dir.path().join(v)).unwrap();
        }
        write_pointer(
            dir.path(),
            &Pointer {
                channel: Channel::Stable,
                active: Some("0.28.0".into()),
                previous: Some("0.27.0".into()),
            },
        )
        .unwrap();
        assert!(remove(dir.path(), "0.28.0").unwrap_err().contains("kept"));
        assert!(remove(dir.path(), "0.27.0").unwrap_err().contains("kept"));
        assert!(
            remove(dir.path(), "0.1.0")
                .unwrap_err()
                .contains("not installed")
        );
        // What an earlier remove could not delete goes with the next one.
        let left = dir.path().join(".removed-0.25.0");
        fs::create_dir_all(left.join("data")).unwrap();
        let after = remove(dir.path(), "0.26.0").unwrap();
        assert_eq!(after.installed, ["0.28.0", "0.27.0"]);
        assert!(!dir.path().join("0.26.0").exists() && !left.exists());
    }

    #[test]
    fn set_channel_and_rollback_swap_the_pointers() {
        let dir = TempDir::new("engine");
        let s = set_channel(dir.path(), Channel::Rolling).unwrap();
        assert_eq!(s.channel, Channel::Rolling);
        assert_eq!(
            rollback(dir.path()).unwrap_err(),
            "there is no earlier engine to go back to"
        );
        write_pointer(
            dir.path(),
            &Pointer {
                channel: Channel::Rolling,
                active: Some("0.28.0".into()),
                previous: Some("0.27.0".into()),
            },
        )
        .unwrap();
        let why = rollback(dir.path()).unwrap_err();
        assert!(why.ends_with("is not installed any more"), "{why}");
        fs::create_dir_all(dir.path().join("0.27.0")).unwrap();
        let back = rollback(dir.path()).unwrap();
        assert_eq!(
            (back.active.as_deref(), back.previous.as_deref()),
            (Some("0.27.0"), Some("0.28.0"))
        );
        assert_eq!(status(dir.path()).unwrap().channel, Channel::Rolling);
    }

    struct FakeNet {
        files: BTreeMap<String, Vec<u8>>,
        asked: RefCell<Vec<String>>,
    }

    impl Fetcher for FakeNet {
        fn fetch(
            &self,
            request: &FetchRequest,
            into: &mut TempFile,
            progress: &mut dyn ProgressSink,
            cancel: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            let url = request.url.as_str();
            self.asked.borrow_mut().push(url.to_owned());
            let file = self.files.get(url).cloned();
            let file = file.ok_or(FetchError::Refused(404))?;
            ScriptedFetcher::new([Step::file(file)]).fetch(request, into, progress, cancel)
        }
    }

    struct FakeProbe(Result<Describe, String>, Result<(), String>);

    impl Probe for FakeProbe {
        fn describe(&self, _: &Path) -> Result<Describe, String> {
            self.0.clone()
        }
        fn check(&self, _: &Path, _: &Path) -> Result<(), String> {
            self.1.clone()
        }
    }

    /// A tar.gz that holds the program at its top.
    fn archive(program_body: &[u8]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_size(program_body.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder
            .append_data(&mut header, PROGRAM, program_body)
            .unwrap();
        let tar_bytes = builder.into_inner().unwrap();
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        std::io::Write::write_all(&mut enc, &tar_bytes).unwrap();
        enc.finish().unwrap()
    }

    fn sha(bytes: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        use std::fmt::Write;
        Sha256::digest(bytes)
            .iter()
            .fold(String::new(), |mut hex, b| {
                let _ = write!(hex, "{b:02x}");
                hex
            })
    }

    fn net_with(archive_bytes: Vec<u8>, sums_text: String) -> FakeNet {
        let files = BTreeMap::from([
            (RELEASES_URL.to_owned(), LIST.into()),
            ("https://example.invalid/a27.tgz".to_owned(), archive_bytes),
            (
                "https://example.invalid/s27".to_owned(),
                sums_text.into_bytes(),
            ),
        ]);
        FakeNet {
            files,
            asked: RefCell::new(Vec::new()),
        }
    }

    fn run_update(
        root: &Path,
        net: &FakeNet,
        probe: &FakeProbe,
        tested: &[&str],
        to: Option<&str>,
    ) -> Result<Installed, String> {
        let mut seen = Vec::new();
        let r = update(root, net, probe, SYSTEM, tested, Some(root), to, &mut |p| {
            seen.push(p.phase);
        });
        assert!(seen.contains(&"download"));
        r
    }

    #[test]
    fn update_installs_a_tested_release_checks_it_and_switches_to_it() {
        let dir = TempDir::new("engine");
        let bytes = archive(b"#!/bin/sh\n");
        let sums = format!("{}  nv-rs-linux-x86_64.tar.gz\n", sha(&bytes));
        let net = net_with(bytes, sums);
        let probe = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
        // No pointer file: Stable, and the tested 0.27.0 release is the one offered.
        let got = run_update(dir.path(), &net, &probe, &["0.27.0"], None).unwrap();
        assert_eq!(got.active, "0.27.0");
        assert_eq!(got.previous, None);
        assert!(!got.reused);
        assert_eq!(
            read_pointer(dir.path()).unwrap().active.as_deref(),
            Some("0.27.0")
        );
        assert!(dir.path().join("0.27.0").join(PROGRAM).is_file());
        assert!(
            !dir.path().join(".staging-0.27.0").exists(),
            "the staging folder is removed"
        );
        // Asking again finds it already active.
        assert!(
            run_update(dir.path(), &net, &probe, &["0.27.0"], None)
                .unwrap()
                .reused
        );
    }

    #[test]
    fn update_refuses_a_checksum_that_does_not_match_and_leaves_the_store_alone() {
        let dir = TempDir::new("engine");
        let bytes = archive(b"program");
        let net = net_with(
            bytes,
            format!("{}  nv-rs-linux-x86_64.tar.gz\n", "0".repeat(64)),
        );
        let probe = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
        let err = run_update(dir.path(), &net, &probe, &["0.27.0"], None).unwrap_err();
        assert!(err.contains("does not match its checksum"), "{err}");
        assert_eq!(installed(dir.path()), Vec::<String>::new());
        assert!(!dir.path().join(".staging-0.27.0").exists());
        assert_eq!(read_pointer(dir.path()).unwrap(), Pointer::default());
    }

    #[test]
    fn a_name_of_the_release_page_leads_no_file_out_of_the_folder() {
        let dir = TempDir::new("engine");
        let root = dir.path().join("store");
        let bytes = archive(b"program");
        let mut net = net_with(
            bytes.clone(),
            format!("{}  ../../linux.tar.gz\n", sha(&bytes)),
        );
        let list = LIST.replace("nv-rs-linux-x86_64.tar.gz", "../../linux.tar.gz");
        net.files.insert(RELEASES_URL.to_owned(), list.into());
        let probe = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
        run_update(&root, &net, &probe, &["0.27.0"], None).unwrap();
        let names = |folder: &Path| {
            let entries = fs::read_dir(folder).unwrap();
            let mut names: Vec<_> = entries.map(|e| e.unwrap().file_name()).collect();
            names.sort();
            names
        };
        assert_eq!(names(dir.path()), ["store"]);
        assert_eq!(names(&root), ["0.27.0", POINTER_FILE]);
    }

    #[test]
    fn a_channel_that_is_set_while_an_update_runs_is_kept() {
        struct Sets<'a>(&'a Path, FakeProbe);
        impl Probe for Sets<'_> {
            fn describe(&self, binary: &Path) -> Result<Describe, String> {
                self.1.describe(binary)
            }
            fn check(&self, binary: &Path, instance: &Path) -> Result<(), String> {
                set_channel(self.0, Channel::Rolling)?;
                self.1.check(binary, instance)
            }
        }
        let dir = TempDir::new("engine");
        let root = dir.path();
        let bytes = archive(b"program");
        let sums = format!("{}  nv-rs-linux-x86_64.tar.gz\n", sha(&bytes));
        let net = net_with(bytes, sums);
        let probe = Sets(root, FakeProbe(Ok(good_describe("0.27.0")), Ok(())));
        let tested = &["0.27.0"];
        update(
            root,
            &net,
            &probe,
            SYSTEM,
            tested,
            Some(root),
            None,
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(status(root).unwrap().channel, Channel::Rolling);
    }

    #[test]
    fn what_is_wanted_has_its_notes_and_an_error_has_its_kind() {
        let dir = TempDir::new("engine");
        let mut net = net_with(b"program".to_vec(), format!("{}  other\n", "0".repeat(64)));
        let manifest = r#""assets":[{"name":"release-manifest.json","browser_download_url":"https://example.invalid/m27"},"#;
        let list = LIST.replace(r#"0.27.0","assets":["#, &format!("0.27.0\",{manifest}"));
        net.files.insert(RELEASES_URL.to_owned(), list.into());
        let ask = |net: &FakeNet, tested: &[&str]| wanted(dir.path(), net, SYSTEM, tested, None);
        let chosen = ask(&net, &["0.27.0"]).unwrap();
        assert_eq!(chosen.version, "0.27.0");
        assert_eq!(notes(&net, &chosen), Vec::<String>::new(), "no manifest");
        let new = r#"{"release_notes":["Made up"]}"#;
        net.files
            .insert("https://example.invalid/m27".to_owned(), new.into());
        assert_eq!(notes(&net, &chosen), ["Made up"]);
        assert!(matches!(ask(&net, &[]), Err(UpdateError::NotOffered(_))));
        let root = dir.path();
        let probe = FakeProbe(Err("unused".into()), Ok(()));
        let get = |net: &FakeNet| {
            let tested = &["0.27.0"];
            install(
                root,
                net,
                &probe,
                SYSTEM,
                tested,
                Some(root),
                None,
                &mut |_| {},
            )
        };
        let bad = get(&net).unwrap_err();
        assert!(matches!(bad, UpdateError::Bad(_)), "{bad:?}");
        net.files.remove(RELEASES_URL);
        assert!(matches!(get(&net), Err(UpdateError::Failed(_))));
    }

    #[test]
    fn update_refuses_an_engine_that_fails_the_describe_check() {
        let dir = TempDir::new("engine");
        let bytes = archive(b"program");
        let sums = format!("{}  nv-rs-linux-x86_64.tar.gz\n", sha(&bytes));
        let net = net_with(bytes, sums);
        let probe = FakeProbe(Ok(good_describe("0.99.0")), Ok(()));
        let err = run_update(dir.path(), &net, &probe, &["0.27.0"], None).unwrap_err();
        assert!(err.contains("says 0.99.0"), "{err}");
        assert_eq!(installed(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn update_refuses_an_untested_release_on_stable_when_named_and_an_unknown_one() {
        let dir = TempDir::new("engine");
        let net = net_with(Vec::new(), String::new());
        let probe = FakeProbe(Err("unused".into()), Ok(()));
        assert!(
            run_update(dir.path(), &net, &probe, &[], Some("0.27.0"))
                .unwrap_err()
                .contains("not tested")
        );
        assert!(
            run_update(dir.path(), &net, &probe, &["0.27.0"], Some("0.1.0"))
                .unwrap_err()
                .contains("not published")
        );
        assert!(
            run_update(dir.path(), &net, &probe, &[], None)
                .unwrap_err()
                .contains("no engine is offered")
        );
    }

    #[test]
    fn an_empty_stable_channel_says_that_no_build_has_been_tested_and_that_rolling_exists() {
        assert_eq!(
            none_offered(Channel::Stable),
            "no engine is offered on the stable channel: no engine build has been tested and listed yet. The rolling channel offers the newest build"
        );
        assert_eq!(
            none_offered(Channel::Rolling),
            "no engine is offered on the rolling channel"
        );
    }

    #[test]
    fn update_reports_a_probe_that_cannot_answer_and_a_release_list_it_cannot_read() {
        let dir = TempDir::new("engine");
        let bytes = archive(b"program");
        let sums = format!("{}  nv-rs-linux-x86_64.tar.gz\n", sha(&bytes));
        let net = net_with(bytes, sums);
        let probe = FakeProbe(
            Err("the engine did not describe itself: eof".into()),
            Ok(()),
        );
        assert!(
            run_update(dir.path(), &net, &probe, &["0.27.0"], None)
                .unwrap_err()
                .contains("did not describe")
        );
        let broken = FakeNet {
            files: BTreeMap::new(),
            asked: RefCell::new(Vec::new()),
        };
        assert!(
            run_update(dir.path(), &broken, &probe, &["0.27.0"], None)
                .unwrap_err()
                .contains("HTTP 404")
        );
    }

    #[test]
    fn find_program_looks_only_at_the_top_of_the_archive() {
        let dir = TempDir::new("engine");
        assert!(find_program(dir.path()).is_none());
        fs::create_dir_all(dir.path().join("inner")).unwrap();
        fs::write(dir.path().join("inner").join(PROGRAM), "x").unwrap();
        assert!(
            find_program(dir.path()).is_none(),
            "a program one folder down is not the engine"
        );
        fs::write(dir.path().join(PROGRAM), "x").unwrap();
        assert_eq!(find_program(dir.path()), Some(dir.path().join(PROGRAM)));
    }

    const LIST_WINDOWS: &str = r#"[
      {"tag_name":"v0.28.0","draft":false,"html_url":"https://example.invalid/r/w28","assets":[
        {"name":"nv-rs-windows-x86_64-preview.zip","browser_download_url":"https://example.invalid/w28.zip"},
        {"name":"nv-rs-windows-x64-setup.exe","browser_download_url":"https://example.invalid/w28.exe"},
        {"name":"SHA256SUMS-windows","browser_download_url":"https://example.invalid/sw28"}]}
    ]"#;

    /// A zip that holds `entries` (name and body) as they are, so a test can give it a path that leaves the folder.
    fn zip_archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write as _;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, body) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(body).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn windows_net(archive_bytes: Vec<u8>, sums_text: String) -> FakeNet {
        FakeNet {
            files: BTreeMap::from([
                (RELEASES_URL.to_owned(), LIST_WINDOWS.into()),
                ("https://example.invalid/w28.zip".to_owned(), archive_bytes),
                (
                    "https://example.invalid/sw28".to_owned(),
                    sums_text.into_bytes(),
                ),
            ]),
            asked: RefCell::new(Vec::new()),
        }
    }

    #[test]
    fn a_windows_system_is_offered_its_zip_archive_with_its_kind() {
        let all = candidates(LIST_WINDOWS, "windows").unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].archive_name, "nv-rs-windows-x86_64-preview.zip");
        assert_eq!(all[0].kind, Kind::Preview);
        assert_eq!(all[0].sums_url, "https://example.invalid/sw28");
        assert_eq!(
            offered(&all, Channel::Stable, &["0.28.0"]),
            None,
            "a preview is Rolling only"
        );
    }

    #[test]
    fn update_unpacks_a_windows_zip_and_the_program_runs_from_it() {
        let dir = TempDir::new("engine");
        let bytes = zip_archive(&[("nv-rs-engine.exe", b"exe body")]);
        let sums = format!("{}  nv-rs-windows-x86_64-preview.zip\n", sha(&bytes));
        let net = windows_net(bytes, sums);
        let probe = FakeProbe(Ok(good_describe("0.28.0")), Ok(()));
        let got = update(
            dir.path(),
            &net,
            &probe,
            "windows",
            &["0.28.0"],
            Some(dir.path()),
            Some("0.28.0"),
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(got.active, "0.28.0");
        assert!(dir.path().join("0.28.0").join("nv-rs-engine.exe").is_file());
        assert!(!dir.path().join(".staging-0.28.0").exists());
    }

    #[test]
    fn a_zip_with_a_path_that_leaves_the_folder_is_refused_and_nothing_is_kept() {
        let dir = TempDir::new("engine");
        let bytes = zip_archive(&[("../escape.exe", b"x")]);
        let sums = format!("{}  nv-rs-windows-x86_64-preview.zip\n", sha(&bytes));
        let net = windows_net(bytes, sums);
        let probe = FakeProbe(Ok(good_describe("0.28.0")), Ok(()));
        let err = update(
            dir.path(),
            &net,
            &probe,
            "windows",
            &["0.28.0"],
            Some(dir.path()),
            Some("0.28.0"),
            &mut |_| {},
        )
        .unwrap_err();
        assert!(err.contains("not allowed"), "{err}");
        assert_eq!(installed(dir.path()), Vec::<String>::new());
        assert!(!dir.path().join("escape.exe").exists());
        assert_eq!(read_pointer(dir.path()).unwrap(), Pointer::default());
    }

    #[test]
    fn a_failed_engine_check_keeps_the_previous_engine_and_says_why() {
        let dir = TempDir::new("engine");
        let previous = Pointer {
            channel: Channel::Rolling,
            active: Some("0.26.0".into()),
            previous: None,
        };
        write_pointer(dir.path(), &previous).unwrap();
        let bytes = archive(b"program");
        let sums = format!("{}  nv-rs-linux-x86_64.tar.gz\n", sha(&bytes));
        let net = net_with(bytes, sums);
        let probe = FakeProbe(
            Ok(good_describe("0.27.0")),
            Err("the engine check failed: the Instance has no game data".into()),
        );
        let err = run_update(dir.path(), &net, &probe, &["0.27.0"], Some("0.27.0")).unwrap_err();
        assert!(err.contains("has no game data"), "{err}");
        assert_eq!(read_pointer(dir.path()).unwrap(), previous);
        assert_eq!(installed(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn an_engine_already_installed_is_checked_before_it_becomes_the_active_one() {
        let dir = TempDir::new("engine");
        fs::create_dir_all(dir.path().join("0.27.0")).unwrap();
        fs::write(dir.path().join("0.27.0").join(PROGRAM), "x").unwrap();
        let net = net_with(Vec::new(), String::new());
        let probe = FakeProbe(
            Ok(good_describe("0.27.0")),
            Err("the engine check failed: lod stale".into()),
        );
        let err = run_update(dir.path(), &net, &probe, &["0.27.0"], Some("0.27.0")).unwrap_err();
        assert!(err.contains("lod stale"), "{err}");
        assert_eq!(read_pointer(dir.path()).unwrap(), Pointer::default());
        let ok = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
        let got = run_update(dir.path(), &net, &ok, &["0.27.0"], Some("0.27.0")).unwrap();
        assert!(got.reused);
        assert_eq!(got.active, "0.27.0");
    }

    #[test]
    fn an_update_needs_an_instance_to_check_against_and_downloads_nothing_without_one() {
        let dir = TempDir::new("engine");
        let net = net_with(Vec::new(), String::new());
        let probe = FakeProbe(Ok(good_describe("0.27.0")), Ok(()));
        let err = update(
            dir.path(),
            &net,
            &probe,
            SYSTEM,
            &["0.27.0"],
            None,
            None,
            &mut |_| {},
        )
        .unwrap_err();
        assert!(err.contains("raul config"), "{err}");
        assert!(net.asked.borrow().is_empty(), "nothing is fetched");
    }

    #[test]
    fn the_status_names_the_engine_built_in_with_its_real_version() {
        let dir = TempDir::new("engine");
        let built_in = status(dir.path()).unwrap().built_in;
        assert_eq!(built_in, BUILT_IN_VERSION);
        assert!(
            Version::parse(&built_in).is_ok(),
            "{built_in} is a version, not a label"
        );
    }

    #[test]
    fn find_program_takes_the_windows_program_name_too() {
        let dir = TempDir::new("engine");
        fs::write(dir.path().join("nv-rs-engine.exe"), "x").unwrap();
        assert_eq!(
            find_program(dir.path()),
            Some(dir.path().join("nv-rs-engine.exe"))
        );
    }

    #[cfg(unix)]
    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let folder = dir.join(name);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join(PROGRAM);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[test]
    fn the_program_check_passes_an_engine_that_says_ok_and_names_the_reason_of_one_that_does_not() {
        let dir = TempDir::new("engine");
        let good = script(dir.path(), "good", "echo '{\"ok\":true}'");
        assert!(Program.check(&good, dir.path()).is_ok());
        let bad = script(
            dir.path(),
            "bad",
            "echo '{\"ok\":false,\"error\":\"lod is stale\"}'",
        );
        assert_eq!(
            Program.check(&bad, dir.path()).unwrap_err(),
            "the engine check failed: lod is stale"
        );
        let silent = script(dir.path(), "silent", "echo 'not json'");
        assert!(
            Program
                .check(&silent, dir.path())
                .unwrap_err()
                .contains("did not answer")
        );
        let exits = script(dir.path(), "exits", "exit 3");
        assert!(
            Program
                .check(&exits, dir.path())
                .unwrap_err()
                .contains("did not run")
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_program_describes_itself_through_the_same_call_shape() {
        let dir = TempDir::new("engine");
        let json = describe_json("0.27.0", r#"["describe","check","play"]"#);
        let path = script(dir.path(), "describe", &format!("echo '{json}'"));
        let described = Program.describe(&path).unwrap();
        assert_eq!(described.engine.version, "0.27.0");
        assert!(compatible(&described).is_ok());
    }
}
