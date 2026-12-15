// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask upstream`: fetch, scan and diff sources (docs/PLAN.md, section 13).
//!
//! Sources are read from clones in a cache outside the repository. Nothing from the cache is
//! ever committed. The scan classifies every file before anyone reads it, and `scan-diff`
//! keeps marker strings out of every change.

pub mod sources;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};

use crate::{git, ledger};
use sources::{CACHE_ENV, ScanResult, Source, Sources, Tier, classify, contains};

/// The only files that may hold marker strings: the list itself and the two rules documents.
const MARKER_EXEMPT: [&str; 3] = ["ports/sources.toml", "LEGAL.md", "docs/PLAN.md"];

/// Arguments of `cargo xtask upstream`.
#[derive(Debug, Args)]
pub struct UpstreamArgs {
    #[command(subcommand)]
    command: Action,
}

#[derive(Debug, Subcommand)]
enum Action {
    /// Clone or update a source in the cache outside the repository.
    Fetch(Target),
    /// Say for every file of a fetched source: clear, review or excluded.
    Scan(ScanArgs),
    /// List the upstream files named by ledger entries that changed since the entry's commit.
    Diff {
        /// The source's id in `ports/sources.toml`.
        source: String,
    },
    /// Refuse a change that holds a marker string of any source.
    ScanDiff {
        /// Look at the files changed since this revision.
        #[arg(long, value_name = "REV")]
        base: String,
    },
}

/// One source, or all of them.
#[derive(Debug, Args)]
struct Target {
    /// The source's id in `ports/sources.toml`.
    #[arg(required_unless_present = "all", conflicts_with = "all")]
    source: Option<String>,
    /// Every source that may be fetched.
    #[arg(long)]
    all: bool,
}

#[derive(Debug, Args)]
struct ScanArgs {
    #[command(flatten)]
    target: Target,
    /// Scan only this file or folder of the source.
    #[arg(conflicts_with = "all")]
    path: Option<String>,
    /// Also print the paths with this result.
    #[arg(long, value_name = "RESULT")]
    list: Option<ScanResult>,
}

/// Runs `git` with fixed arguments and returns its trimmed output.
pub fn git_in(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .context("cannot run git")?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The cache folder for this machine.
pub fn cache_dir(root: &Path, sources: &Sources) -> Result<PathBuf> {
    let override_dir = std::env::var(CACHE_ENV).ok();
    let home = std::env::home_dir();
    sources.cache_dir(root, override_dir.as_deref(), home.as_deref())
}

/// The clone of `source` in the cache, when it has been fetched.
#[must_use]
pub fn clone_of(cache: &Path, source: &Source) -> Option<PathBuf> {
    let dir = cache.join(&source.id);
    dir.join(".git").exists().then_some(dir)
}

/// Clones or updates one source and returns the commit it is at.
///
/// # Errors
///
/// Refuses a source the build side may not read, and fails when git does.
pub fn fetch(cache: &Path, source: &Source) -> Result<String> {
    if !source.readable() {
        bail!(
            "`{}` is reference only (tier C or no licence): it is never fetched",
            source.id
        );
    }
    let dir = cache.join(&source.id);
    if dir.join(".git").exists() {
        let mut args = vec!["fetch", "--quiet", "--depth", "1", "origin"];
        args.push(source.branch.as_deref().unwrap_or("HEAD"));
        git_in(&dir, &args)?;
        git_in(&dir, &["reset", "--quiet", "--hard", "FETCH_HEAD"])?;
    } else {
        std::fs::create_dir_all(cache)
            .with_context(|| format!("cannot create {}", cache.display()))?;
        let target = dir.to_string_lossy();
        let mut args = vec!["clone", "--quiet", "--depth", "1"];
        if let Some(branch) = &source.branch {
            args.extend(["--branch", branch]);
        }
        args.extend(["--", &source.url, &target]);
        git_in(cache, &args)?;
    }
    git_in(&dir, &["rev-parse", "HEAD"])
}

/// Every file below `dir`, relative to it, with `/` between parts. Skips `.git` and links.
fn files_below(dir: &Path) -> Result<Vec<String>> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) -> Result<()> {
        let entries =
            std::fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))?;
        for entry in entries {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                if entry.file_name() != ".git" {
                    walk(base, &path, out)?;
                }
            } else if kind.is_file() {
                let relative = path.strip_prefix(base).unwrap_or(&path);
                let parts: Vec<_> = relative
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy())
                    .collect();
                out.push(parts.join("/"));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out)?;
    out.sort();
    Ok(out)
}

/// Scans a fetched clone: every file's path and result.
///
/// `only` limits the scan to one file or folder of the source.
pub fn scan(
    clone: &Path,
    source: &Source,
    only: Option<&str>,
) -> Result<Vec<(String, ScanResult)>> {
    let only = only.map(|path| path.trim_matches('/'));
    let mut results = Vec::new();
    for path in files_below(clone)? {
        let wanted = only.is_none_or(|prefix| {
            path == prefix
                || path
                    .strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with('/'))
        });
        if !wanted {
            continue;
        }
        // Only a mixed source is split by content; the other tiers never need the bytes.
        let content = if source.tier == Tier::Mixed && source.readable() {
            std::fs::read(clone.join(&path)).unwrap_or_default()
        } else {
            Vec::new()
        };
        results.push((path.clone(), classify(source, &path, &content)));
    }
    Ok(results)
}

/// The marker strings a file holds, unless the file is one of the exempt documents.
#[must_use]
pub fn marker_hits<'a>(
    path: &str,
    content: &[u8],
    markers: impl IntoIterator<Item = &'a str>,
) -> Vec<&'a str> {
    if MARKER_EXEMPT.contains(&path) {
        return Vec::new();
    }
    markers
        .into_iter()
        .filter(|marker| contains(content, marker))
        .collect()
}

fn run_fetch(root: &Path, sources: &Sources, target: &Target) -> Result<()> {
    let cache = cache_dir(root, sources)?;
    if let Some(id) = &target.source {
        let commit = fetch(&cache, sources.get(id)?)?;
        println!("{id} {commit}");
        return Ok(());
    }
    let mut failed = 0;
    for source in sources.iter().filter(|source| source.readable()) {
        match fetch(&cache, source) {
            Ok(commit) => println!("{} {commit}", source.id),
            Err(error) => {
                failed += 1;
                eprintln!("failed: {}: {error:#}", source.id);
            }
        }
    }
    if failed > 0 {
        bail!("{failed} source(s) could not be fetched");
    }
    Ok(())
}

fn run_scan(root: &Path, sources: &Sources, args: &ScanArgs) -> Result<()> {
    let cache = cache_dir(root, sources)?;
    let chosen: Vec<&Source> = match &args.target.source {
        Some(id) => vec![sources.get(id)?],
        None => sources.iter().filter(|source| source.readable()).collect(),
    };
    for source in chosen {
        let Some(clone) = clone_of(&cache, source) else {
            if args.target.all {
                println!("{}: not fetched", source.id);
                continue;
            }
            bail!(
                "`{0}` is not fetched. Run `cargo xtask upstream fetch {0}`.",
                source.id
            );
        };
        let results = scan(&clone, source, args.path.as_deref())?;
        let mut counts: BTreeMap<ScanResult, usize> = BTreeMap::new();
        for (path, result) in &results {
            *counts.entry(*result).or_default() += 1;
            // An excluded path is named, never shown: the listing prints paths only.
            if args.list == Some(*result) {
                println!("{result} {path}");
            }
        }
        let count = |result| counts.get(&result).copied().unwrap_or_default();
        println!(
            "{}: {} clear, {} review, {} excluded",
            source.id,
            count(ScanResult::Clear),
            count(ScanResult::Review),
            count(ScanResult::Excluded)
        );
    }
    Ok(())
}

fn run_diff(root: &Path, sources: &Sources, id: &str) -> Result<()> {
    let source = sources.get(id)?;
    let cache = cache_dir(root, sources)?;
    let clone = clone_of(&cache, source).with_context(|| {
        format!("`{id}` is not fetched. Run `cargo xtask upstream fetch {id}`.")
    })?;
    for (file, entry) in ledger::load_entries(root)? {
        if entry.source != id {
            continue;
        }
        let Some(commit) = &entry.upstream_commit else {
            continue;
        };
        match changed_upstream(&clone, commit, &entry.upstream_paths()) {
            Ok(changed) if changed.is_empty() => println!("{}: unchanged", entry.id),
            Ok(changed) => {
                for path in changed {
                    println!("{}: changed {path}", entry.id);
                }
            }
            Err(error) => println!(
                "{}: cannot compare ({error:#}); entry {}",
                entry.id,
                file.display()
            ),
        }
    }
    Ok(())
}

/// The upstream paths of a piece that differ between `commit` and the clone's checkout.
///
/// The clone is shallow, so the old commit is fetched first when it is missing.
pub fn changed_upstream(clone: &Path, commit: &str, paths: &[&str]) -> Result<Vec<String>> {
    if !commit.chars().all(|c| c.is_ascii_hexdigit()) || commit.is_empty() {
        bail!("`{commit}` is not a commit id");
    }
    let object = format!("{commit}^{{commit}}");
    if git_in(clone, &["cat-file", "-e", &object]).is_err() {
        git_in(
            clone,
            &["fetch", "--quiet", "--depth", "1", "origin", commit],
        )
        .context("the entry's commit is not in the clone and could not be fetched")?;
    }
    let mut args = vec!["diff", "--name-only", commit, "HEAD", "--"];
    args.extend(paths);
    let output = git_in(clone, &args)?;
    Ok(output.lines().map(str::to_owned).collect())
}

fn run_scan_diff(root: &Path, sources: &Sources, base: &str) -> Result<()> {
    let markers = sources.all_markers();
    let mut refused = 0;
    for path in git::changed_paths(root, base)? {
        let Ok(content) = std::fs::read(root.join(&path)) else {
            continue;
        };
        for marker in marker_hits(&path, &content, markers.iter().copied()) {
            if sources.marker_exempt(&path, marker) {
                continue;
            }
            refused += 1;
            eprintln!("refused: {path}: holds the marker string `{marker}`");
        }
    }
    for exemption in sources.marker_exemptions() {
        let held = std::fs::read(root.join(&exemption.path)).is_ok_and(|content| {
            contains(&content, &exemption.marker) && contains(&content, "Ported-From: ")
        });
        if !held {
            refused += 1;
            eprintln!(
                "refused: marker exemption `{}`: the file is gone, no longer holds `{}`, or has \
                 no `Ported-From:` line; remove the exemption",
                exemption.path, exemption.marker
            );
        }
    }
    if refused > 0 {
        bail!(
            "{refused} marker string(s) in the change. Translated code never enters this \
             repository (copyright rule 3 in LEGAL.md)."
        );
    }
    Ok(())
}

/// Runs `cargo xtask upstream`.
pub fn run(args: &UpstreamArgs) -> Result<()> {
    let root = git::root()?;
    let sources = Sources::load(&root)?;
    match &args.command {
        Action::Fetch(target) => run_fetch(&root, &sources, target),
        Action::Scan(scan_args) => run_scan(&root, &sources, scan_args),
        Action::Diff { source } => run_diff(&root, &sources, source),
        Action::ScanDiff { base } => run_scan_diff(&root, &sources, base),
    }
}

#[cfg(test)]
pub mod testdir {
    //! Temporary folders for tests.

    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};

    /// `path` without the verbatim prefix `\\?\` that `canonicalize` adds on Windows, when the rest is a
    /// plain drive path (`C:\...`). Git cannot take the verbatim form as a work tree, and the plain path
    /// names the same folder. Other paths, and UNC paths, are returned unchanged.
    pub fn plain(path: &Path) -> PathBuf {
        let text = path.to_string_lossy();
        match text.strip_prefix(r"\\?\") {
            Some(rest)
                if rest.len() >= 3
                    && rest.as_bytes()[0].is_ascii_alphabetic()
                    && rest[1..].starts_with(r":\") =>
            {
                PathBuf::from(rest)
            }
            _ => path.to_path_buf(),
        }
    }

    /// A `file://` URL for a local folder that git accepts on every system: `file:///C:/...` on Windows,
    /// `file:///tmp/...` on Unix. A Windows path cannot follow `file://` directly.
    pub fn file_url(path: &Path) -> String {
        let text = path.to_string_lossy().replace('\\', "/");
        if text.starts_with('/') {
            format!("file://{text}")
        } else {
            format!("file:///{text}")
        }
    }

    /// A folder in the system's temporary folder, removed when dropped.
    pub struct TestDir(PathBuf);

    impl TestDir {
        pub fn new(name: &str) -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let unique = format!(
                "xtask-{name}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let dir = std::env::temp_dir().join(unique);
            std::fs::create_dir_all(&dir).unwrap();
            Self(plain(&dir.canonicalize().unwrap()))
        }

        pub fn path(&self) -> &Path {
            &self.0
        }

        pub fn write(&self, relative: &str, content: &str) {
            let path = self.0.join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sources::tests::sample;
    use super::testdir::{TestDir, file_url};
    use super::*;

    /// Runs git with settings that keep the developer's own configuration and hooks out.
    fn git_test(dir: &Path, args: &[&str]) -> String {
        let mut all = vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ];
        all.extend(args);
        git_in(dir, &all).unwrap()
    }

    fn commit_all(dir: &Path, message: &str) -> String {
        git_test(dir, &["add", "-A"]);
        git_test(dir, &["commit", "--quiet", "-m", message]);
        git_test(dir, &["rev-parse", "HEAD"])
    }

    #[test]
    fn scan_classifies_a_synthetic_clone_and_can_be_limited_to_a_folder() {
        let dir = TestDir::new("scan");
        dir.write("crates/launcher/src/steam.rs", "fn find() {}\n");
        dir.write(
            "crates/launcher/src/old.rs",
            "// MADE-UP MARKER\nfn old() {}\n",
        );
        dir.write("crates/engine-made-up/src/a.rs", "fn a() {}\n");
        dir.write("crates/extender-x/src/c.rs", "fn c() {}\n");
        dir.write(".git/config", "MADE-UP MARKER\n");
        let sources = sample();
        let blend = sources.get("blend").unwrap();

        let results = scan(dir.path(), blend, None).unwrap();
        assert_eq!(
            results,
            [
                (
                    "crates/engine-made-up/src/a.rs".to_owned(),
                    ScanResult::Excluded
                ),
                ("crates/extender-x/src/c.rs".to_owned(), ScanResult::Review),
                (
                    "crates/launcher/src/old.rs".to_owned(),
                    ScanResult::Excluded
                ),
                ("crates/launcher/src/steam.rs".to_owned(), ScanResult::Clear),
            ]
        );
        let limited = scan(dir.path(), blend, Some("crates/launcher/")).unwrap();
        assert_eq!(limited.len(), 2);
        // A tier B source is review throughout, whatever the files hold.
        let careful = scan(dir.path(), sources.get("careful").unwrap(), None).unwrap();
        assert!(
            careful
                .iter()
                .all(|(_, result)| *result == ScanResult::Review)
        );
    }

    #[test]
    fn a_marker_is_refused_everywhere_but_in_the_three_exempt_files() {
        let markers = ["MADE-UP MARKER", "OTHER MADE-UP"];
        let content = b"// MADE-UP MARKER from somewhere\n";
        assert_eq!(
            marker_hits("crates/a/src/lib.rs", content, markers),
            ["MADE-UP MARKER"]
        );
        assert_eq!(
            marker_hits("docs/notes.md", content, markers),
            ["MADE-UP MARKER"]
        );
        for exempt in MARKER_EXEMPT {
            assert_eq!(marker_hits(exempt, content, markers), Vec::<&str>::new());
        }
        assert_eq!(marker_hits("docs/sub/LEGAL.md", content, markers).len(), 1);
        assert_eq!(
            marker_hits("a.rs", b"fn clean() {}", markers),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn fetch_clones_updates_and_reports_changed_upstream_files() {
        let upstream = TestDir::new("upstream");
        let cache = TestDir::new("cache");
        git_test(
            upstream.path(),
            &["init", "--quiet", "--initial-branch", "main"],
        );
        upstream.write("src/kept.rs", "fn kept() {}\n");
        upstream.write("src/moved.rs", "fn moved() {}\n");
        let first = commit_all(upstream.path(), "first");

        let source = Source::for_test("owned", &file_url(upstream.path()));
        assert_eq!(fetch(cache.path(), &source).unwrap(), first);
        let clone = clone_of(cache.path(), &source).unwrap();
        assert_eq!(
            changed_upstream(&clone, &first, &["src"]).unwrap(),
            Vec::<String>::new()
        );

        upstream.write("src/moved.rs", "fn moved_on() {}\n");
        let second = commit_all(upstream.path(), "second");
        assert_eq!(fetch(cache.path(), &source).unwrap(), second);
        assert_eq!(
            changed_upstream(&clone, &first, &["src"]).unwrap(),
            ["src/moved.rs"]
        );
        assert_eq!(
            changed_upstream(&clone, &first, &["src/kept.rs"]).unwrap(),
            Vec::<String>::new()
        );
        assert!(changed_upstream(&clone, "--output=x", &["src"]).is_err());
    }

    #[test]
    fn local_paths_reach_git_as_plain_paths_and_file_urls() {
        use super::testdir::plain;
        assert_eq!(
            plain(Path::new(r"\\?\C:\Users\a")),
            PathBuf::from(r"C:\Users\a")
        );
        assert_eq!(
            plain(Path::new(r"\\?\UNC\server\share")),
            PathBuf::from(r"\\?\UNC\server\share")
        );
        assert_eq!(plain(Path::new("/tmp/a")), PathBuf::from("/tmp/a"));
        assert_eq!(file_url(Path::new(r"C:\a\b")), "file:///C:/a/b");
        assert_eq!(file_url(Path::new("/tmp/a")), "file:///tmp/a");
    }

    #[test]
    fn a_reference_only_source_is_never_fetched() {
        let cache = TestDir::new("refuse");
        let sources = sample();
        assert!(fetch(cache.path(), sources.get("closed").unwrap()).is_err());
        assert!(fetch(cache.path(), sources.get("unlicensed").unwrap()).is_err());
        assert!(clone_of(cache.path(), sources.get("closed").unwrap()).is_none());
    }
}
