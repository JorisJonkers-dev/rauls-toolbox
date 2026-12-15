// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask ledger`: the record of ported pieces under `ports/ledger/`.
//!
//! One file per piece: `ports/ledger/<source>/<id>.toml`. `check` enforces the limits that no
//! reviewer or agent can waive (docs/PLAN.md, section 13).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};

use crate::git;
use crate::ported;
use crate::upstream::sources::{ScanResult, Sources, Tier};
use crate::upstream::{cache_dir, changed_upstream, clone_of};

/// The folder of the ledger, relative to the repository root.
const LEDGER_DIR: &str = "ports/ledger";

/// What was done with a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Taken as it is, with its notices.
    Direct,
    /// Taken and changed to fit this repository.
    Adapted,
    /// Our own code, written after reading a clear piece.
    Reimplementation,
    /// Behaviour worth having from a source the build side may not read; nothing is taken.
    Spec,
    /// Useful to know; nothing is taken.
    Reference,
}

impl Kind {
    /// Whether code of this kind lands in the repository.
    #[must_use]
    pub fn lands_code(self) -> bool {
        matches!(self, Self::Direct | Self::Adapted | Self::Reimplementation)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Adapted => "adapted",
            Self::Reimplementation => "reimplementation",
            Self::Spec => "spec",
            Self::Reference => "reference",
        }
    }
}

/// One upstream path, or several.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum UpstreamPath {
    /// The piece is one file or folder.
    One(String),
    /// The piece spans several files or folders.
    Many(Vec<String>),
}

/// One ledger entry: one ported piece.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The file's name without `.toml`.
    pub id: String,
    /// The source's id in `ports/sources.toml`.
    pub source: String,
    /// The file or folder in the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_path: Option<UpstreamPath>,
    /// The commit the piece was read at, in full.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_commit: Option<String>,
    /// Where the piece lives in this repository.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home: Option<String>,
    /// What was done with the piece.
    pub kind: Kind,
    /// The scan result of every upstream file used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scan: Option<ScanResult>,
    /// The SPDX expression of the piece, as its source states it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    /// The notice files of the source that go with the piece.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<String>,
    /// Why the piece was taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Who checked the entry against the change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewed_by: Option<String>,
    /// For a tier B source: the reviewer's statement that nothing is derived from the game.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub derived_note: Option<String>,
}

impl Entry {
    /// The upstream paths the entry names.
    #[must_use]
    pub fn upstream_paths(&self) -> Vec<&str> {
        match &self.upstream_path {
            None => Vec::new(),
            Some(UpstreamPath::One(path)) => vec![path],
            Some(UpstreamPath::Many(paths)) => paths.iter().map(String::as_str).collect(),
        }
    }
}

fn filled(value: Option<&String>) -> bool {
    value.is_some_and(|text| !text.trim().is_empty())
}

/// Whether an id is lower-case letters, digits and hyphens, starting with a letter or digit.
#[must_use]
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Whether a path is relative and never steps out of the repository.
fn inside_repository(path: &str) -> bool {
    let path = Path::new(path);
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
}

/// Checks one entry and returns every problem.
///
/// `folder` and `stem` are the entry's folder and file name without `.toml`. `home_exists`
/// says whether a repository-relative path exists.
pub fn check_entry(
    entry: &Entry,
    folder: &str,
    stem: &str,
    sources: &Sources,
    home_exists: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    if entry.id != stem {
        problems.push(format!(
            "id `{}` does not match the file name `{stem}.toml`",
            entry.id
        ));
    }
    if !valid_id(&entry.id) {
        problems.push(format!("id `{}` is not lower case with hyphens", entry.id));
    }
    if entry.source != folder {
        problems.push(format!(
            "source `{}` does not match the folder `{folder}`",
            entry.source
        ));
    }
    let Ok(source) = sources.get(&entry.source) else {
        problems.push(format!(
            "`{}` is not a source in ports/sources.toml",
            entry.source
        ));
        return problems;
    };

    if !source.readable() && entry.kind.lands_code() {
        problems.push(format!(
            "`{}` is reference only (tier C or no licence): only the kinds spec and reference are allowed, not {}",
            source.id,
            entry.kind.as_str()
        ));
    }
    if entry.scan == Some(ScanResult::Excluded) && entry.kind != Kind::Spec {
        problems.push(format!(
            "scan is `excluded`: an excluded file is never used, so the kind cannot be {}",
            entry.kind.as_str()
        ));
    }
    if !filled(entry.reason.as_ref()) {
        problems.push("no `reason`".to_owned());
    }

    if entry.kind.lands_code() {
        if entry.upstream_paths().is_empty()
            || entry
                .upstream_paths()
                .iter()
                .any(|path| path.trim().is_empty())
        {
            problems.push("no `upstream_path`".to_owned());
        }
        let commit_ok = entry.upstream_commit.as_ref().is_some_and(|commit| {
            commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit())
        });
        if !commit_ok {
            problems.push("`upstream_commit` is not a full 40-character commit id".to_owned());
        }
        if entry.scan.is_none() {
            problems.push("no `scan` result".to_owned());
        }
        if !filled(entry.license.as_ref()) {
            problems.push("no `license`".to_owned());
        }
        match &entry.home {
            None => problems.push("no `home`".to_owned()),
            Some(home) if !inside_repository(home) => {
                problems.push(format!("home `{home}` is not a path inside the repository"));
            }
            Some(home) if !home_exists(home) => {
                problems.push(format!("home `{home}` does not exist"));
            }
            Some(_) => {}
        }
        if source.tier == Tier::B || entry.scan == Some(ScanResult::Review) {
            if !filled(entry.reviewed_by.as_ref()) {
                problems.push("a tier B or `review` piece needs `reviewed_by`".to_owned());
            }
            if source.tier == Tier::B && !filled(entry.derived_note.as_ref()) {
                problems.push(
                    "a tier B piece needs `derived_note`: the reviewer's statement that it holds nothing derived from the game"
                        .to_owned(),
                );
            }
        }
        if source.tier == Tier::B && entry.scan == Some(ScanResult::Clear) {
            problems
                .push("every file of a tier B source scans as `review`, not `clear`".to_owned());
        }
    }
    problems
}

/// Reads every entry of the ledger, with its file path relative to the repository root.
///
/// A missing ledger folder is an empty ledger.
pub fn load_entries(root: &Path) -> Result<Vec<(PathBuf, Entry)>> {
    let mut entries = Vec::new();
    for file in entry_files(root)? {
        let text = std::fs::read_to_string(root.join(&file))
            .with_context(|| format!("cannot read {}", file.display()))?;
        let entry = toml::from_str(&text)
            .with_context(|| format!("{} is not a valid entry", file.display()))?;
        entries.push((file, entry));
    }
    Ok(entries)
}

/// The entry files, relative to the repository root, sorted. Anything in the ledger folder
/// that is not `<source>/<id>.toml` or the folder's README is an error.
fn entry_files(root: &Path) -> Result<Vec<PathBuf>> {
    let ledger = root.join(LEDGER_DIR);
    let mut files = Vec::new();
    let Ok(folders) = std::fs::read_dir(&ledger) else {
        return Ok(files);
    };
    for folder in folders {
        let folder = folder?;
        if !folder.file_type()?.is_dir() {
            if folder.file_name() != "README.md" {
                bail!(
                    "{LEDGER_DIR}/{}: entries live in a folder per source",
                    folder.file_name().to_string_lossy()
                );
            }
            continue;
        }
        for file in std::fs::read_dir(folder.path())? {
            let file = file?;
            let name = file.file_name();
            let relative = Path::new(LEDGER_DIR).join(folder.file_name()).join(&name);
            if !file.file_type()?.is_file()
                || Path::new(&name).extension().is_none_or(|ext| ext != "toml")
            {
                bail!(
                    "{}: the ledger holds only `<source>/<id>.toml` files",
                    relative.display()
                );
            }
            files.push(relative);
        }
    }
    files.sort();
    Ok(files)
}

/// The folder and file stem of an entry file.
fn folder_and_stem(file: &Path) -> (String, String) {
    let name =
        |path: Option<&std::ffi::OsStr>| path.unwrap_or_default().to_string_lossy().into_owned();
    (
        name(file.parent().and_then(Path::file_name)),
        name(file.file_stem()),
    )
}

/// Arguments of `cargo xtask ledger`.
#[derive(Debug, Args)]
pub struct LedgerArgs {
    #[command(subcommand)]
    command: Action,
}

#[derive(Debug, Subcommand)]
enum Action {
    /// Check every entry against the hard limits.
    Check,
    /// Write a new entry. Refuses to overwrite one.
    Add(AddArgs),
    /// Show for each piece whether its home exists and whether its source has moved.
    Status,
}

#[derive(Debug, Args)]
struct AddArgs {
    /// The source's id in `ports/sources.toml`.
    #[arg(long)]
    source: String,
    /// A short name for the piece, lower case with hyphens. Never reused.
    #[arg(long)]
    id: String,
    /// What was done with the piece.
    #[arg(long)]
    kind: Kind,
    /// The file or folder in the source. Repeat for several.
    #[arg(long, value_name = "PATH")]
    upstream_path: Vec<String>,
    /// The commit the piece was read at, in full.
    #[arg(long, value_name = "COMMIT")]
    upstream_commit: Option<String>,
    /// Where the piece lives in this repository.
    #[arg(long, value_name = "PATH")]
    home: Option<String>,
    /// The scan result of every upstream file used.
    #[arg(long)]
    scan: Option<ScanResult>,
    /// The SPDX expression of the piece, as its source states it.
    #[arg(long)]
    license: Option<String>,
    /// Why the piece was taken, in one line.
    #[arg(long)]
    reason: Option<String>,
}

impl AddArgs {
    fn entry(&self) -> Entry {
        let mut paths = self.upstream_path.clone();
        Entry {
            id: self.id.clone(),
            source: self.source.clone(),
            upstream_path: match paths.len() {
                0 => None,
                1 => paths.pop().map(UpstreamPath::One),
                _ => Some(UpstreamPath::Many(paths)),
            },
            upstream_commit: self.upstream_commit.clone(),
            home: self.home.clone(),
            kind: self.kind,
            scan: self.scan,
            license: self.license.clone(),
            notices: Vec::new(),
            reason: self.reason.clone(),
            reviewed_by: None,
            derived_note: None,
        }
    }
}

fn run_check(root: &Path, sources: &Sources) -> Result<()> {
    let entries = load_entries(root)?;
    let mut refused = 0;
    for (file, entry) in &entries {
        let (folder, stem) = folder_and_stem(file);
        for problem in check_entry(entry, &folder, &stem, sources, |home| {
            root.join(home).exists()
        }) {
            refused += 1;
            eprintln!("refused: {}: {problem}", file.display());
        }
    }
    for problem in check_marks(root, &entries)? {
        refused += 1;
        eprintln!("refused: {problem}");
    }
    if refused > 0 {
        bail!("{refused} ledger problem(s) in {} entries", entries.len());
    }
    Ok(())
}

fn has_extension(path: &str, extension: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}

/// Compares the `Ported-From` marks in tracked files with the entries (see [`crate::ported`]).
fn check_marks(root: &Path, entries: &[(PathBuf, Entry)]) -> Result<Vec<String>> {
    let pieces: Vec<ported::Piece> = entries
        .iter()
        .map(|(_, entry)| ported::Piece {
            source: entry.source.clone(),
            id: entry.id.clone(),
            home: entry.home.clone(),
            lands_code: entry.kind.lands_code(),
        })
        .collect();
    let mut files = Vec::new();
    for path in git::tracked_paths(root)? {
        // The module that defines the mark, and documents that explain it, name it in prose. The
        // plain `SOURCE.txt` of a brought document folder (`docs/components/<name>/`) carries
        // the mark of its entry, as the notice folders do.
        let brought_folder = path.starts_with("docs/components/");
        if path.starts_with("ports/")
            || (path.starts_with("docs/") && !brought_folder)
            || has_extension(&path, "md")
        {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(root.join(&path)) else {
            continue;
        };
        let found = ported::marks(&content);
        if !found.is_empty() || pieces.iter().any(|piece| piece.home.is_some()) {
            files.push((path, found));
        }
    }
    Ok(ported::check(&files, &pieces))
}

fn run_add(root: &Path, sources: &Sources, args: &AddArgs) -> Result<()> {
    if !valid_id(&args.id) {
        bail!(
            "`{}` is not a valid id: use lower case letters, digits and hyphens",
            args.id
        );
    }
    sources.get(&args.source)?;
    let entry = args.entry();
    let relative = Path::new(LEDGER_DIR)
        .join(&args.source)
        .join(format!("{}.toml", args.id));
    let path = root.join(&relative);
    if path.exists() {
        bail!(
            "{} exists already. An id is never reused.",
            relative.display()
        );
    }
    let text = format!(
        "# SPDX-License-Identifier: GPL-3.0-only\n{}",
        toml::to_string(&entry).context("cannot write the entry")?
    );
    std::fs::create_dir_all(path.parent().context("the entry has no folder")?)?;
    std::fs::write(&path, text).with_context(|| format!("cannot write {}", relative.display()))?;
    println!("wrote {}", relative.display());
    let open = check_entry(&entry, &args.source, &args.id, sources, |home| {
        root.join(home).exists()
    });
    for problem in &open {
        println!("still to fill in: {problem}");
    }
    Ok(())
}

fn run_status(root: &Path, sources: &Sources) -> Result<()> {
    let cache = cache_dir(root, sources).ok();
    for (_, entry) in load_entries(root)? {
        let home = match &entry.home {
            None => "no home",
            Some(home) if root.join(home).exists() => "home present",
            Some(_) => "home missing",
        };
        let clone = sources
            .get(&entry.source)
            .ok()
            .and_then(|source| cache.as_deref().and_then(|cache| clone_of(cache, source)));
        let upstream = match (&clone, &entry.upstream_commit) {
            (_, None) => "no upstream commit".to_owned(),
            (None, Some(_)) => "not fetched".to_owned(),
            (Some(clone), Some(commit)) => {
                match changed_upstream(clone, commit, &entry.upstream_paths()) {
                    Ok(changed) if changed.is_empty() => "upstream unchanged".to_owned(),
                    Ok(changed) => format!("upstream moved ({} file(s))", changed.len()),
                    Err(_) => "cannot compare with upstream".to_owned(),
                }
            }
        };
        println!(
            "{}/{}: {}, {home}, {upstream}",
            entry.source,
            entry.id,
            entry.kind.as_str()
        );
    }
    Ok(())
}

/// Runs `cargo xtask ledger`.
pub fn run(args: &LedgerArgs) -> Result<()> {
    let root = git::root()?;
    let sources = Sources::load(&root)?;
    match &args.command {
        Action::Check => run_check(&root, &sources),
        Action::Add(add) => run_add(&root, &sources, add),
        Action::Status => run_status(&root, &sources),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upstream::sources::tests::sample;
    use crate::upstream::testdir::TestDir;

    const ENTRY: &str = r#"
        id = "steam-detect"
        source = "blend"
        upstream_path = "crates/launcher/src/steam.rs"
        upstream_commit = "0123456789abcdef0123456789abcdef01234567"
        home = "crates/play/made-up/src/steam.rs"
        kind = "adapted"
        scan = "clear"
        license = "GPL-3.0-or-later"
        notices = ["LICENSE"]
        reason = "made-up reason"
        reviewed_by = "a reviewer"
    "#;

    fn entry(text: &str) -> Entry {
        toml::from_str(text).unwrap()
    }

    fn problems(text: &str, folder: &str, stem: &str) -> Vec<String> {
        check_entry(&entry(text), folder, stem, &sample(), |_| true)
    }

    #[test]
    fn a_complete_entry_passes() {
        assert_eq!(
            problems(ENTRY, "blend", "steam-detect"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn folder_file_name_and_source_must_agree() {
        assert_eq!(problems(ENTRY, "owned", "steam-detect").len(), 1);
        assert_eq!(problems(ENTRY, "blend", "other-name").len(), 1);
        let unknown = ENTRY.replace("\"blend\"", "\"nowhere\"");
        assert!(problems(&unknown, "nowhere", "steam-detect")[0].contains("not a source"));
    }

    #[test]
    fn unknown_keys_and_unknown_kinds_do_not_parse() {
        assert!(toml::from_str::<Entry>(&format!("{ENTRY}\nlicence = \"MIT\"")).is_err());
        assert!(toml::from_str::<Entry>(&ENTRY.replace("adapted", "copied")).is_err());
        assert!(toml::from_str::<Entry>(&ENTRY.replace("\"clear\"", "\"fine\"")).is_err());
    }

    #[test]
    fn an_excluded_scan_a_short_commit_and_a_bad_home_are_refused() {
        assert_eq!(
            problems(
                &ENTRY.replace("\"clear\"", "\"excluded\""),
                "blend",
                "steam-detect"
            )
            .len(),
            1
        );
        assert_eq!(
            problems(
                &ENTRY.replace("0123456789abcdef0123456789abcdef01234567", "0123abc"),
                "blend",
                "steam-detect"
            )
            .len(),
            1
        );
        for home in ["../outside/a.rs", "/etc/passwd", ""] {
            let text = ENTRY.replace("crates/play/made-up/src/steam.rs", home);
            assert_eq!(problems(&text, "blend", "steam-detect").len(), 1, "{home}");
        }
        let missing = check_entry(&entry(ENTRY), "blend", "steam-detect", &sample(), |_| false);
        assert_eq!(
            missing,
            ["home `crates/play/made-up/src/steam.rs` does not exist"]
        );
    }

    #[test]
    fn a_reference_only_source_allows_spec_and_reference_only() {
        let closed = ENTRY.replace("\"blend\"", "\"closed\"");
        assert!(problems(&closed, "closed", "steam-detect")[0].contains("reference only"));
        let spec = r#"
            id = "barter-maths"
            source = "closed"
            kind = "spec"
            scan = "excluded"
            reason = "behaviour worth having"
        "#;
        assert_eq!(
            problems(spec, "closed", "barter-maths"),
            Vec::<String>::new()
        );
        let reference = spec.replace("\"spec\"", "\"reference\"");
        assert_eq!(problems(&reference, "closed", "barter-maths").len(), 1);
    }

    #[test]
    fn a_tier_b_piece_needs_a_reviewer_and_a_derived_note() {
        let careful = ENTRY
            .replace("\"blend\"", "\"careful\"")
            .replace("\"clear\"", "\"review\"");
        assert_eq!(problems(&careful, "careful", "steam-detect").len(), 1);
        let noted = format!("{careful}\nderived_note = \"holds nothing derived from the game\"");
        assert_eq!(
            problems(&noted, "careful", "steam-detect"),
            Vec::<String>::new()
        );
        let unreviewed = noted.replace("reviewed_by = \"a reviewer\"", "reviewed_by = \" \"");
        assert_eq!(problems(&unreviewed, "careful", "steam-detect").len(), 1);
        let clear = noted.replace("\"review\"", "\"clear\"");
        assert_eq!(problems(&clear, "careful", "steam-detect").len(), 1);
    }

    #[test]
    fn several_upstream_paths_are_read() {
        let many = ENTRY.replace("\"crates/launcher/src/steam.rs\"", "[\"a.rs\", \"b/\"]");
        assert_eq!(entry(&many).upstream_paths(), ["a.rs", "b/"]);
        assert_eq!(
            problems(&many, "blend", "steam-detect"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn entries_load_from_disk_and_stray_files_are_refused() {
        let dir = TestDir::new("ledger");
        assert_eq!(load_entries(dir.path()).unwrap(), Vec::new());
        dir.write("ports/ledger/README.md", "# The ledger\n");
        dir.write("ports/ledger/blend/steam-detect.toml", ENTRY);
        let entries = load_entries(dir.path()).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            folder_and_stem(&entries[0].0),
            ("blend".to_owned(), "steam-detect".to_owned())
        );
        dir.write("ports/ledger/blend/notes.txt", "stray");
        assert!(load_entries(dir.path()).is_err());
    }

    #[test]
    fn a_written_entry_reads_back_the_same() {
        let args = AddArgs {
            source: "blend".to_owned(),
            id: "steam-detect".to_owned(),
            kind: Kind::Adapted,
            upstream_path: vec!["a.rs".to_owned(), "b.rs".to_owned()],
            upstream_commit: None,
            home: Some("crates/x/src/a.rs".to_owned()),
            scan: Some(ScanResult::Clear),
            license: None,
            reason: Some("made-up reason".to_owned()),
        };
        let written = toml::to_string(&args.entry()).unwrap();
        assert_eq!(entry(&written), args.entry());
        assert!(
            valid_id("steam-detect-2") && !valid_id("Steam") && !valid_id("-x") && !valid_id("")
        );
    }
}
