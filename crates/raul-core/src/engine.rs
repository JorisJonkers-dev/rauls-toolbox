// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The engine program (ADR-0026): the engine is a program the Toolbox starts and updates by itself, in the storage
//! folder, never inside the install. This module keeps the store (one folder per installed engine and a pointer file
//! that names the active and the previous one), chooses what the channel offers, and installs and goes back to an
//! engine. Every network and program call goes through a trait, so the tests run with no network and no engine.
//!
//! The engine's own GitHub Releases are the source (`nv-rs`). Stable offers only the engines in [`TESTED`] (the list
//! this Toolbox release was tested with, ADR-0026 decision 3); Rolling offers the newest release.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use raul_runner::{Call, NETWORK_ENV, Runner};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::selfupdate::extract::{self, Limits};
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

/// The version of the engine linked into this build (`engine/crates/nvengine`, read from the root release manifest by `build.rs`). It runs
/// when no engine package is active.
pub const BUILT_IN_VERSION: &str = env!("NV_RS_VERSION");

/// The largest archive accepted, in bytes.
pub const MAX_ARCHIVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// How long an archive may take to download.
const ASSET_TIMEOUT: Duration = Duration::from_mins(20);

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
fn none_offered(channel: Channel) -> String {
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

/// Removes the installed engine `version` from the store. The one that runs and the one Go back returns to are kept.
///
/// # Errors
/// When it is not installed, is in use, or cannot be removed.
pub fn remove(root: &Path, version: &str) -> Result<Status, String> {
    let p = read_pointer(root)?;
    if p.active.as_deref() == Some(version) || p.previous.as_deref() == Some(version) {
        return Err(format!(
            "engine {version} is in use or is the one Go back returns to, so it is kept"
        ));
    }
    if !installed(root).iter().any(|v| v == version) {
        return Err(format!("engine {version} is not installed"));
    }
    fs::remove_dir_all(root.join(version))
        .map_err(|e| format!("engine {version} cannot be removed ({})", e.kind()))?;
    status(root)
}

/// Goes back to the previous engine: the two pointers swap, so Go back again returns to this one.
///
/// # Errors
/// When there is no previous engine, or the pointer cannot be written.
pub fn rollback(root: &Path) -> Result<Status, String> {
    let mut p = read_pointer(root)?;
    let Some(previous) = p.previous.take() else {
        return Err("there is no earlier engine to go back to".to_owned());
    };
    p.previous = p.active.replace(previous);
    write_pointer(root, &p)?;
    status(root)
}

/// The network the engine calls use: a text read (the release list) and a file download.
pub trait Net {
    /// The text at `url`.
    ///
    /// # Errors
    /// The plain words of why it could not be read.
    fn text(&self, url: &str) -> Result<String, String>;

    /// Downloads `url` into the file `to`.
    ///
    /// # Errors
    /// The plain words of why it could not be downloaded.
    fn file(&self, url: &str, to: &Path) -> Result<(), String>;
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

/// The `curl` arguments that write `url` to `to`: the person's `.curlrc` ignored, HTTPS only (redirects too), a time
/// limit, and a size limit that makes `curl` stop at `limit` bytes.
fn curl_args(url: &str, to: &Path, limit: u64) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        // Must come first: ignore the person's `.curlrc`.
        "--disable",
        "--silent",
        "--show-error",
        "--fail",
        "--location",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--max-time",
        &ASSET_TIMEOUT.as_secs().to_string(),
        "--max-filesize",
        &limit.to_string(),
        "--header",
        "Accept: application/octet-stream, application/vnd.github+json",
        "--output",
    ]
    .map(OsString::from)
    .to_vec();
    // The path goes as it is: a name that is not UTF-8 stays what it is.
    args.push(to.as_os_str().to_owned());
    args.push(url.into());
    args
}

/// `curl` as a [`Net`], through the Runner (HTTPS only, nothing that identifies the person).
#[derive(Debug, Clone)]
pub struct Curl {
    /// The `curl` program.
    pub program: PathBuf,
}

impl Net for Curl {
    fn text(&self, url: &str) -> Result<String, String> {
        let args: Vec<std::ffi::OsString> = crate::update::curl_args(url)
            .into_iter()
            .map(Into::into)
            .collect();
        let out = crate::update::runner()
            .run(&Call::new("curl", &self.program, &args))
            .map_err(|e| e.to_string())?;
        String::from_utf8(out.stdout).map_err(|e| e.to_string())
    }

    fn file(&self, url: &str, to: &Path) -> Result<(), String> {
        let args = curl_args(url, to, MAX_ARCHIVE_BYTES);
        let runner = Runner {
            timeout: ASSET_TIMEOUT + Duration::from_mins(1),
            ..Runner::default()
        }
        .inherit(NETWORK_ENV);
        crate::update::run_curl(&runner, &self.program, url, &args).map(|_| ())
    }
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
pub fn update(
    root: &Path,
    net: &dyn Net,
    probe: &dyn Probe,
    system: &str,
    tested: &[&str],
    instance: Option<&Path>,
    to: Option<&str>,
    progress: &mut dyn FnMut(Progress),
) -> Result<Installed, String> {
    let instance = instance.ok_or_else(|| {
        "the engine check runs against an Instance, and none is configured (raul config sets one)"
            .to_owned()
    })?;
    let mut pointer = read_pointer(root)?;
    progress(Progress {
        phase: "download",
        message: "Looking for the engine".to_owned(),
    });
    let list = net.text(RELEASES_URL)?;
    let all = candidates(&list, system)?;
    let chosen = match to {
        Some(v) => {
            let found = all
                .iter()
                .find(|c| c.version == v)
                .cloned()
                .ok_or_else(|| format!("engine {v} is not published for this system"))?;
            if pointer.channel == Channel::Stable && !tested.contains(&v) {
                return Err(format!(
                    "engine {v} is not tested with this Toolbox yet, so Stable does not offer it"
                ));
            }
            found
        }
        None => {
            offered(&all, pointer.channel, tested).ok_or_else(|| none_offered(pointer.channel))?
        }
    };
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
        let result = install_into(&stage, root, &chosen, net, probe, instance, progress);
        let _ = fs::remove_dir_all(&stage);
        result?;
    }
    progress(Progress {
        phase: "switch",
        message: format!("Making engine {} the active one", chosen.version),
    });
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
    net: &dyn Net,
    probe: &dyn Probe,
    instance: &Path,
    progress: &mut dyn FnMut(Progress),
) -> Result<(), String> {
    fs::create_dir_all(stage)
        .map_err(|e| format!("{} cannot be made ({})", stage.display(), e.kind()))?;
    let archive = stage.join(&chosen.archive_name);
    let sums = stage.join("SHA256SUMS");
    progress(Progress {
        phase: "download",
        message: format!("Downloading engine {}", chosen.version),
    });
    net.file(&chosen.sums_url, &sums)?;
    net.file(&chosen.archive_url, &archive)?;
    progress(Progress {
        phase: "verify",
        message: "Checking the download".to_owned(),
    });
    let text = fs::read_to_string(&sums)
        .map_err(|e| format!("SHA256SUMS cannot be read ({})", e.kind()))?;
    let listed = verify::parse_sums(&text).map_err(|e| e.to_string())?;
    let want = listed
        .iter()
        .find(|(name, _)| *name == chosen.archive_name)
        .map(|(_, hash)| hash.clone())
        .ok_or_else(|| format!("{} is not listed in SHA256SUMS", chosen.archive_name))?;
    let got = verify::hash_file(&archive).map_err(|e| e.to_string())?;
    if got != want {
        return Err(format!(
            "the download of engine {} does not match its checksum",
            chosen.version
        ));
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
    .map_err(|e| e.to_string())?;
    let binary = find_program(&unpacked)
        .ok_or_else(|| format!("engine {} has no {PROGRAM} program", chosen.version))?;
    progress(Progress {
        phase: "check",
        message: "Asking the engine what it is".to_owned(),
    });
    let described = probe.describe(&binary)?;
    compatible(&described)?;
    if described.engine.version != chosen.version {
        return Err(format!(
            "the archive is engine {} but says {}",
            chosen.version, described.engine.version
        ));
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
        .map_err(|e| format!("{} cannot be put in place ({})", dest.display(), e.kind()))
}

/// The program in an unpacked archive. It sits at the top of the archive, so the engine runs from
/// `<store>/<version>/nv-rs-engine` (`nv-rs-engine.exe` in a Windows archive).
fn find_program(unpacked: &Path) -> Option<PathBuf> {
    [PROGRAM, "nv-rs-engine.exe"]
        .iter()
        .map(|name| unpacked.join(name))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn the_curl_arguments_are_https_only_ignore_curlrc_and_limit_the_size() {
        let args = curl_args("https://github.com/x", Path::new("/tmp/out"), 1234);
        assert_eq!(
            args[0], "--disable",
            "the person's .curlrc is ignored first"
        );
        for pair in [
            ["--proto", "=https"],
            ["--proto-redir", "=https"],
            ["--max-filesize", "1234"],
            ["--output", "/tmp/out"],
        ] {
            assert!(args.windows(2).any(|w| w == pair), "{pair:?}");
        }
        assert_eq!(args.last().unwrap(), "https://github.com/x");
        assert!(!args.iter().any(|a| {
            let a = a.to_string_lossy().to_lowercase();
            a.contains("cookie") || a.contains("user-agent")
        }));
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
        let after = remove(dir.path(), "0.26.0").unwrap();
        assert_eq!(after.installed, ["0.28.0", "0.27.0"]);
        assert!(!dir.path().join("0.26.0").exists());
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
        let back = rollback(dir.path()).unwrap();
        assert_eq!(
            (back.active.as_deref(), back.previous.as_deref()),
            (Some("0.27.0"), Some("0.28.0"))
        );
        assert_eq!(status(dir.path()).unwrap().channel, Channel::Rolling);
    }

    struct FakeNet {
        text: BTreeMap<String, String>,
        files: BTreeMap<String, Vec<u8>>,
        asked: RefCell<Vec<String>>,
    }

    impl Net for FakeNet {
        fn text(&self, url: &str) -> Result<String, String> {
            self.asked.borrow_mut().push(url.to_owned());
            self.text
                .get(url)
                .cloned()
                .ok_or_else(|| format!("no fake for {url}"))
        }
        fn file(&self, url: &str, to: &Path) -> Result<(), String> {
            let bytes = self
                .files
                .get(url)
                .ok_or_else(|| format!("no fake for {url}"))?;
            fs::write(to, bytes).map_err(|e| e.to_string())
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
        let text = BTreeMap::from([(RELEASES_URL.to_owned(), LIST.to_owned())]);
        let files = BTreeMap::from([
            ("https://example.invalid/a27.tgz".to_owned(), archive_bytes),
            (
                "https://example.invalid/s27".to_owned(),
                sums_text.into_bytes(),
            ),
        ]);
        FakeNet {
            text,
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
            text: BTreeMap::new(),
            files: BTreeMap::new(),
            asked: RefCell::new(Vec::new()),
        };
        assert!(
            run_update(dir.path(), &broken, &probe, &["0.27.0"], None)
                .unwrap_err()
                .contains("no fake")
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
            text: BTreeMap::from([(RELEASES_URL.to_owned(), LIST_WINDOWS.to_owned())]),
            files: BTreeMap::from([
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
