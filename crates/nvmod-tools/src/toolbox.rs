// SPDX-License-Identifier: GPL-3.0-only

//! The pinned tools of one lock file, with the store they are kept in and the confirmations of one Instance: where
//! each tool stands, and what may be done with it.

use crate::{
    Acquire, AcquireError, Acquired, Asset, Kind, Lock, Pin, Store, StoreState, ToolEntry, Trust,
    builtin_lock, check_sha256, pin_of, platform,
};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Where a tool stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum ToolState {
    /// It is part of this program, built from this tag.
    Linked {
        /// The tag of its source.
        tag: String,
    },
    /// The lock file names no file of it for this kind of machine.
    NoAsset {
        /// This kind of machine.
        platform: String,
    },
    /// It has no pinned checksum and nobody confirmed one, so it is not used.
    NeedsTrust,
    /// It is not in the store.
    NotFetched {
        /// The checksum it must have.
        sha256: String,
    },
    /// It is in the store, and its checksum is right.
    Verified {
        /// Its checksum.
        sha256: String,
    },
    /// It is in the store with another checksum, and is not used.
    Corrupt {
        /// The checksum it must have.
        sha256: String,
        /// The checksum it has.
        found: String,
    },
}

/// The pinned tools of one lock file.
#[derive(Debug, Clone)]
pub struct Toolbox {
    lock: Lock,
    store: Store,
    /// The Instance and its confirmations.
    trust: Option<(PathBuf, Trust)>,
}

fn refused(why: String) -> AcquireError {
    AcquireError::Refused(why)
}

impl Toolbox {
    /// The tools of the lock file `lock`, or without one of the lock that is built in; kept in `store`; with the
    /// confirmations of the Instance in the folder `instance`.
    ///
    /// # Errors
    /// `Refused` when one of the files cannot be read or is not valid.
    pub fn open(
        lock: Option<&Path>,
        store: Store,
        instance: Option<&Path>,
    ) -> Result<Toolbox, AcquireError> {
        let lock = match lock {
            None => builtin_lock(),
            Some(path) => {
                let place = path.display();
                let text = std::fs::read_to_string(path)
                    .map_err(|e| refused(format!("the lock file {place} cannot be read: {e}")))?;
                Lock::parse(&text)
                    .map_err(|e| refused(format!("the lock file {place} is not valid: {e}")))?
            }
        };
        let trust = match instance {
            None => None,
            Some(root) => Some((root.to_owned(), Trust::load(root).map_err(refused)?)),
        };
        Ok(Toolbox { lock, store, trust })
    }

    /// The tools, in the order of the lock file.
    #[must_use]
    pub fn tools(&self) -> &[ToolEntry] {
        &self.lock.tools
    }

    /// The tool called `name`.
    ///
    /// # Errors
    /// `Refused` when the lock file has none.
    pub fn tool(&self, name: &str) -> Result<&ToolEntry, AcquireError> {
        self.lock.tool(name).ok_or_else(|| {
            let known: Vec<&str> = self.tools().iter().map(|t| t.name.as_str()).collect();
            refused(format!(
                "the lock file pins no tool called `{name}` (it pins: {})",
                known.join(", ")
            ))
        })
    }

    fn trust(&self) -> Option<&Trust> {
        self.trust.as_ref().map(|(_, trust)| trust)
    }

    /// Where `entry` stands. A file in the store is read whole for its checksum.
    #[must_use]
    pub fn state(&self, entry: &ToolEntry) -> ToolState {
        if entry.kind == Kind::Linked {
            let source = entry.source.as_ref();
            let tag = source.map_or_else(String::new, |s| s.tag.clone());
            return ToolState::Linked { tag };
        }
        let Some(asset) = entry.asset_here() else {
            return ToolState::NoAsset {
                platform: platform(),
            };
        };
        let (Pin::Lock(hash) | Pin::Trusted(hash)) = pin_of(entry, asset, self.trust()) else {
            return ToolState::NeedsTrust;
        };
        let sha256 = hash.to_ascii_lowercase();
        match self.store.state(hash, &entry.name) {
            StoreState::Missing => ToolState::NotFetched { sha256 },
            StoreState::Verified => ToolState::Verified { sha256 },
            StoreState::Corrupt(found) => ToolState::Corrupt { sha256, found },
        }
    }

    /// Whether `entry` can be fetched, with the checksum that its file must have.
    ///
    /// # Errors
    /// `Refused` with the reason when it cannot.
    pub fn may_fetch(&self, entry: &ToolEntry) -> Result<String, AcquireError> {
        let ToolEntry { name, version, .. } = entry;
        match self.state(entry) {
            ToolState::Linked { .. } => Err(refused(format!(
                "{name} is part of this program and is not downloaded"
            ))),
            ToolState::NoAsset { platform } => Err(refused(format!(
                "{name} {version} has no file for this machine ({platform})"
            ))),
            ToolState::NeedsTrust => Err(refused(format!(
                "{name} {version} has no pinned checksum, and nobody confirmed one"
            ))),
            ToolState::NotFetched { sha256 }
            | ToolState::Verified { sha256 }
            | ToolState::Corrupt { sha256, .. } => Ok(sha256),
        }
    }

    /// Fetches `entry` with `with`, whose store and confirmations are put aside for those of this toolbox.
    ///
    /// # Errors
    /// As [`Toolbox::may_fetch`] and [`Acquire::fetch`]. Nothing is stored then.
    pub fn fetch(&self, entry: &ToolEntry, with: &Acquire) -> Result<Acquired, AcquireError> {
        self.may_fetch(entry)?;
        self.with(with).fetch(entry)
    }

    fn with<'a>(&'a self, with: &Acquire<'a>) -> Acquire<'a> {
        Acquire {
            fetcher: with.fetcher,
            gh: with.gh,
            retry_delay: with.retry_delay,
            store: &self.store,
            trust: self.trust(),
        }
    }

    /// The file of the tool `name` at `version`, when a checksum can be confirmed for it: it has a file for this
    /// machine and no pinned checksum.
    fn confirmable(&self, name: &str, version: &str) -> Result<(&ToolEntry, &Asset), AcquireError> {
        let entry = self.tool(name)?;
        if entry.version != version {
            return Err(refused(format!(
                "the lock file pins {name} {}, not {version}",
                entry.version
            )));
        }
        let asset = entry.asset_here().ok_or_else(|| {
            refused(format!(
                "{name} {version} has no file for this machine ({})",
                platform()
            ))
        })?;
        if asset.sha256.is_some() {
            return Err(refused(format!(
                "{name} {version} has a checksum in the lock file; only a tool without one can be confirmed"
            )));
        }
        Ok((entry, asset))
    }

    /// Fetches the tool `name` at `version` only to say which checksum it has, and compares it with `confirmed` when
    /// that is given. Nothing is kept.
    ///
    /// # Errors
    /// `Refused` when the tool is not there or has a pinned checksum, `Verification` when `confirmed` is another
    /// checksum, and as [`Acquire::digest`].
    pub fn seen(
        &self,
        name: &str,
        version: &str,
        confirmed: Option<&str>,
        with: &Acquire,
    ) -> Result<String, AcquireError> {
        let (entry, asset) = self.confirmable(name, version)?;
        let seen = self.with(with).digest(entry, asset)?;
        if let Some(confirmed) = confirmed {
            check_sha256(name, "the checksum you gave", &seen, confirmed)?;
        }
        Ok(seen.to_hex())
    }

    /// Records in the Instance that the tool `name` at `version` must have the checksum `sha256`, which a person has
    /// compared with what the publisher says. Returns the file with the confirmations.
    ///
    /// # Errors
    /// `Refused` when the tool cannot be confirmed or the toolbox was opened without an Instance; `Failed` when the
    /// file cannot be written.
    pub fn confirm(
        &mut self,
        name: &str,
        version: &str,
        sha256: &str,
    ) -> Result<PathBuf, AcquireError> {
        self.confirmable(name, version)?;
        let Some((root, trust)) = &mut self.trust else {
            return Err(refused("a checksum is confirmed for an Instance".into()));
        };
        trust
            .record(root, name, version, sha256)
            .map_err(AcquireError::Failed)?;
        Ok(Trust::path(root))
    }

    /// The stored file of the tool `name` and the checksum it must have, to start it.
    ///
    /// # Errors
    /// `Refused` when it cannot be fetched or is not, `Verification` when the stored file is another one.
    pub fn program(&self, name: &str) -> Result<(PathBuf, String), AcquireError> {
        let entry = self.tool(name)?;
        let version = &entry.version;
        self.may_fetch(entry)?;
        match self.state(entry) {
            ToolState::Verified { sha256 } => Ok((self.store.path(&sha256, name), sha256)),
            ToolState::Corrupt { sha256, found } => Err(AcquireError::Verification(format!(
                "the stored file of {name} {version} has SHA-256 {found}, expected {sha256}"
            ))),
            _ => Err(refused(format!("{name} {version} is not downloaded yet"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_digest::Sha256;
    use nvbase_fetch::{ScriptedFetcher, Step};
    use nvdata_testkit::TempDir;
    use std::time::Duration;

    const BODY: &[u8] = b"a made-up tool";

    fn sha(bytes: &[u8]) -> String {
        Sha256::of(bytes).to_hex()
    }

    fn lock(dir: &TempDir) -> PathBuf {
        let file = dir.path().join("lock.toml");
        let text = format!(
            "schema_version = 1\n\
             [[tool]]\nname = \"part\"\nversion = \"1\"\nkind = \"linked\"\n\
             [tool.source]\ngit = \"https://example.test/part\"\ntag = \"v1\"\n\
             [[tool]]\nname = \"pinned\"\nversion = \"2\"\nkind = \"third-party\"\n\
             [tool.assets.any]\nurl = \"https://example.test/pinned\"\nsha256 = \"{}\"\n\
             [[tool]]\nname = \"loose\"\nversion = \"3\"\nkind = \"third-party\"\n\
             [tool.assets.any]\nurl = \"https://example.test/loose\"\n\
             [[tool]]\nname = \"far\"\nversion = \"4\"\nkind = \"third-party\"\n\
             [tool.assets.other-machine]\nurl = \"https://example.test/far\"\n",
            sha(BODY)
        );
        std::fs::write(&file, text).unwrap();
        file
    }

    fn open(dir: &TempDir) -> Toolbox {
        let store = Store::new(dir.path().join("store"));
        Toolbox::open(Some(&lock(dir)), store, Some(dir.path())).unwrap()
    }

    fn words(toolbox: &Toolbox) -> Vec<ToolState> {
        let tools = toolbox.tools().iter();
        tools.map(|tool| toolbox.state(tool)).collect()
    }

    /// Calls `run` with what fetches [`BODY`] once.
    fn fetching<T>(run: impl FnOnce(&Acquire) -> T) -> T {
        let fetcher = ScriptedFetcher::new([Step::file(BODY)]);
        run(&Acquire {
            fetcher: &fetcher,
            gh: Path::new("gh"),
            retry_delay: Duration::ZERO,
            store: &Store::new(PathBuf::new()),
            trust: None,
        })
    }

    #[test]
    fn each_tool_says_where_it_stands_and_why_it_cannot_be_fetched() {
        let dir = TempDir::new("toolbox-states");
        let toolbox = open(&dir);
        let sha256 = sha(BODY);
        assert_eq!(
            words(&toolbox),
            [
                ToolState::Linked { tag: "v1".into() },
                ToolState::NotFetched { sha256 },
                ToolState::NeedsTrust,
                ToolState::NoAsset {
                    platform: platform()
                },
            ]
        );
        for (name, part) in [
            ("part", "part of this program"),
            ("loose", "no pinned checksum"),
            ("far", "no file for this machine"),
            ("pinned", "not downloaded yet"),
            ("none", "it pins: part, pinned, loose, far"),
        ] {
            let error = toolbox.program(name).unwrap_err();
            assert!(matches!(error, AcquireError::Refused(_)), "{name}");
            assert!(error.to_string().contains(part), "{name}: {error}");
        }
    }

    #[test]
    fn a_fetched_tool_can_be_started_until_its_file_changes() {
        let dir = TempDir::new("toolbox-fetch");
        let toolbox = open(&dir);
        let entry = toolbox.tool("pinned").unwrap();
        let done = fetching(|with| toolbox.fetch(entry, with)).unwrap();
        assert!(done.fetched);
        assert_eq!(
            toolbox.program("pinned").unwrap(),
            (done.path.clone(), sha(BODY))
        );
        std::fs::remove_file(&done.path).unwrap();
        std::fs::write(&done.path, b"something else").unwrap();
        let error = toolbox.program("pinned").unwrap_err();
        assert!(matches!(error, AcquireError::Verification(_)), "{error}");
        assert!(matches!(
            toolbox.state(entry),
            ToolState::Corrupt { found, .. } if found == sha(b"something else")
        ));
    }

    #[test]
    fn a_checksum_is_confirmed_for_a_tool_without_one_and_for_that_version_only() {
        let dir = TempDir::new("toolbox-trust");
        let mut toolbox = open(&dir);
        let seen = |toolbox: &Toolbox, name, version, confirmed: Option<&str>| {
            fetching(|with| toolbox.seen(name, version, confirmed, with))
        };
        let sha256 = sha(BODY);
        assert_eq!(seen(&toolbox, "loose", "3", None).unwrap(), sha256);
        let wrong = "00".repeat(32);
        assert!(matches!(
            seen(&toolbox, "loose", "3", Some(&wrong)),
            Err(AcquireError::Verification(_))
        ));
        for (name, version) in [("loose", "4"), ("pinned", "2"), ("far", "4"), ("none", "1")] {
            let error = seen(&toolbox, name, version, None).unwrap_err();
            assert!(matches!(error, AcquireError::Refused(_)), "{name}: {error}");
        }
        let file = toolbox.confirm("loose", "3", &sha256).unwrap();
        assert!(file.is_file());
        assert_eq!(words(&open(&dir))[2], ToolState::NotFetched { sha256 });
        let store = Store::new(dir.path().join("store"));
        let mut without = Toolbox::open(None, store, None).unwrap();
        assert!(without.confirm("loot-rs", "0", &wrong).is_err());
    }

    #[test]
    fn a_lock_file_that_is_not_one_is_refused_by_its_name() {
        let dir = TempDir::new("toolbox-lock");
        let store = || Store::new(dir.path().join("store"));
        let file = dir.path().join("lock.toml");
        let open = || Toolbox::open(Some(&file), store(), None).unwrap_err();
        assert!(open().to_string().contains("cannot be read"));
        std::fs::write(&file, "schema_version = 99\n").unwrap();
        assert!(open().to_string().contains("is not valid"));
    }

    /// A lock file that pins the tool `built` with a checksum and the workflow that built it.
    fn attested(dir: &TempDir, sha256: &str) -> Toolbox {
        let file = dir.path().join("lock.toml");
        let text = format!(
            "schema_version = 1\n[[tool]]\nname = \"built\"\nversion = \"5\"\n[tool.attestation]\nrepository = \"o/built\"\n\
             workflow = \".github/workflows/release.yml\"\n[tool.assets.{}]\nurl = \"https://example.test/built\"\n\
             sha256 = \"{sha256}\"\n",
            platform()
        );
        std::fs::write(&file, text).unwrap();
        Toolbox::open(Some(&file), Store::new(dir.path().join("store")), None).unwrap()
    }

    /// Fetches the only tool of `toolbox`, whose attestation `gh` checks.
    fn fetch_with(toolbox: &Toolbox, gh: &Path) -> Result<Acquired, AcquireError> {
        let entry = &toolbox.tools()[0];
        fetching(|with| toolbox.fetch(entry, &Acquire { gh, ..*with }))
    }

    fn kept(dir: &TempDir) -> usize {
        std::fs::read_dir(dir.path().join("store")).unwrap().count()
    }

    #[test]
    fn a_file_with_another_checksum_or_without_a_proof_of_its_origin_is_not_kept() {
        let dir = TempDir::new("toolbox-refused");
        let toolbox = attested(&dir, &sha(b"another file"));
        let gh = dir.path().join("no-gh");
        let why = fetch_with(&toolbox, &gh).unwrap_err();
        assert!(
            matches!(&why, AcquireError::Verification(why) if why.contains("checksum mismatch"))
        );
        assert_eq!(kept(&dir), 0);
        let toolbox = attested(&dir, &sha(BODY));
        let why = fetch_with(&toolbox, &gh).unwrap_err();
        assert!(matches!(&why, AcquireError::Verification(why) if why.contains("GitHub CLI")));
        assert_eq!(kept(&dir), 0);
    }

    #[cfg(unix)]
    #[test]
    fn the_origin_of_a_file_is_checked_against_the_pinned_workflow() {
        let dir = TempDir::new("toolbox-attested");
        let toolbox = attested(&dir, &sha(BODY));
        let gh = |name: &str, body: &str| nvmod_testkit::write_script(dir.path(), name, body);
        let refuses = gh("refuses", "echo 'made-up refusal' >&2; exit 1");
        let why = fetch_with(&toolbox, &refuses).unwrap_err();
        assert!(matches!(&why, AcquireError::Verification(why) if why.contains("made-up refusal")));
        assert_eq!(kept(&dir), 0);
        let asked = dir.path().join("asked");
        let accepts = gh("accepts", &format!("echo \"$@\" > '{}'", asked.display()));
        let done = fetch_with(&toolbox, &accepts).unwrap();
        assert!(done.fetched && done.path.is_file());
        let asked = std::fs::read_to_string(asked).unwrap();
        assert!(asked.starts_with("attestation verify "), "{asked}");
        assert!(
            asked.ends_with(
                "--repo o/built --signer-workflow o/built/.github/workflows/release.yml\n"
            ),
            "{asked}"
        );
    }
}
