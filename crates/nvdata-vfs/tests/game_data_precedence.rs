// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: file precedence on the player's own data folders (`docs/testing.md`, "The game-data lane").
//!
//! For each game data folder it builds a `Vfs` from the loose files and the archives in the documented order and
//! checks invariants only: every winner exists, folding is consistent, and the lodwright resolver and the `Vfs`
//! agree on the winner of every path. Differences are counted by kind. Only counts and kinds are printed. A new
//! resolver of precedence joins by adding one function that records its verdict next to
//! `compare_with_the_resolver`.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::time::Instant;

use nvdata_bsa::lod_reader::Archive;
use nvdata_testkit::game_data::{self, Findings, RootKind, Roots, Source, guarded, walk};
use nvdata_vfs::lod_resolve::{
    ArchiveListing as LodArchive, ConflictRule, Listing, Location, Resolver, vfs_order,
};
use nvdata_vfs::{ArchiveListing, ArchiveTier, Problem, SourceKind, Vfs, VfsBuilder};

/// Floor: the game data folder must have given a `Vfs` of at least this many paths.
const FLOOR_PATHS: usize = 1_000;

struct Named(String, Vec<String>);

impl ArchiveListing for Named {
    fn name(&self) -> &str {
        &self.0
    }
    fn files(&self) -> Vec<String> {
        self.1.clone()
    }
}

/// The loose files of a folder as paths relative to it, with `/`, and how many of them are native plugins (which a
/// `Vfs` does not mount).
fn loose_files(root: &Path) -> (Vec<String>, usize) {
    let mut found = Vec::new();
    let mut dlls = 0;
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() {
                if path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("dll"))
                {
                    dlls += 1;
                    continue;
                }
                if let Ok(relative) = path.strip_prefix(root) {
                    found.push(
                        relative
                            .components()
                            .map(|part| part.as_os_str().to_string_lossy().into_owned())
                            .collect::<Vec<_>>()
                            .join("/"),
                    );
                }
            }
        }
    }
    found.sort();
    (found, dlls)
}

fn problem_kind(problem: &Problem) -> &'static str {
    match problem {
        Problem::CaseCollision { .. } => "case_collision",
        Problem::Refused { .. } => "refused",
        Problem::SymlinkEscape { .. } => "symlink_escape",
        Problem::SymlinkFolderSkipped { .. } => "symlink_folder_skipped",
        Problem::NativePluginIgnored { .. } => "native_plugin_ignored",
        Problem::NotUnicode { .. } => "not_unicode",
        Problem::Unreadable { .. } => "unreadable",
    }
}

/// Every winner exists, and folding is consistent: the path is its own folded form, and looking it up in another
/// case or with the other separator finds the same winner.
fn check_invariants(findings: &mut Findings, source: &Source, vfs: &Vfs, archives: &[LodArchive]) {
    let archive_files: Vec<BTreeSet<&str>> = archives
        .iter()
        .map(|archive| archive.paths.iter().map(String::as_str).collect())
        .collect();
    let (mut missing, mut unfolded, mut inconsistent) = (0_u64, 0_u64, 0_u64);
    for (path, winner) in vfs.winners() {
        let exists = match (&winner.kind, &winner.disk_path) {
            (SourceKind::Archive(_), _) => archives
                .iter()
                .position(|archive| archive.name == winner.source)
                .is_some_and(|at| archive_files[at].contains(winner.spelling.as_str())),
            (_, Some(disk)) => disk.is_file(),
            (_, None) => false,
        };
        if !exists {
            missing += 1;
        }
        let text = path.as_str();
        if text != text.to_lowercase() || text.contains('\\') {
            unfolded += 1;
        }
        let shouted = text.to_uppercase();
        let backslashed = text.replace('/', "\\");
        let same = |other: Option<&nvdata_vfs::Provider>| other == Some(winner);
        if !same(vfs.winner(text)) || !same(vfs.winner(&shouted)) || !same(vfs.winner(&backslashed))
        {
            inconsistent += 1;
        }
    }
    if missing > 0 {
        findings.fail(
            "vfs.winner.does_not_exist",
            source,
            format!("{missing} paths"),
        );
    }
    if unfolded > 0 {
        findings.fail(
            "vfs.folding.path_not_folded",
            source,
            format!("{unfolded} paths"),
        );
    }
    if inconsistent > 0 {
        findings.fail(
            "vfs.folding.lookup_inconsistent",
            source,
            format!("{inconsistent} paths"),
        );
    }
    findings.count("vfs.paths", vfs.len() as u64);
    findings.count("vfs.paths_with_conflicts", vfs.conflicts().count() as u64);
}

/// The lodwright resolver and the `Vfs` on the same sources: who supplies every path, with differences by kind.
fn compare_with_the_resolver(
    findings: &mut Findings,
    source: &Source,
    vfs: &Vfs,
    listing: &Listing,
    resolver: &Resolver,
) {
    let (mut agree, mut other_source, mut other_spelling, mut only_vfs, mut only_resolver) =
        (0_u64, 0_u64, 0_u64, 0_u64, 0_u64);
    for (path, winner) in vfs.winners() {
        let Some(location) = resolver.resolve(path.as_str()) else {
            only_vfs += 1;
            continue;
        };
        let (name, spelling) = match location {
            Location::Loose(spelling) => ("loose".to_owned(), spelling.clone()),
            Location::Archive { archive, path } => {
                (listing.archives[*archive].name.clone(), path.clone())
            }
        };
        let vfs_name = if winner.kind == SourceKind::Loose {
            "loose"
        } else {
            winner.source.as_str()
        };
        if name != vfs_name {
            other_source += 1;
        } else if !spelling
            .replace('/', "\\")
            .eq_ignore_ascii_case(&winner.spelling.replace('/', "\\"))
        {
            other_spelling += 1;
        } else {
            agree += 1;
        }
    }
    let known: u64 = vfs.len() as u64;
    let resolver_paths: BTreeSet<String> = listing
        .archives
        .iter()
        .flat_map(|archive| archive.paths.iter())
        .chain(listing.loose.iter())
        .map(|path| path.to_lowercase().replace('/', "\\"))
        .collect();
    for path in &resolver_paths {
        if vfs.winner(path).is_none() {
            only_resolver += 1;
        }
    }
    findings.count("agree.winner", agree);
    findings.count("agree.paths_known_to_vfs", known);
    for (kind, count) in [
        ("disagree.winner.source", other_source),
        ("disagree.winner.spelling", other_spelling),
        ("disagree.winner.only_vfs_has_it", only_vfs),
        ("disagree.winner.only_resolver_has_it", only_resolver),
    ] {
        if count > 0 {
            findings.fail(kind, source, format!("{count} paths"));
        }
    }
}

fn precedence_of(root: RootKind, data: &Path) -> Findings {
    let mut findings = Findings::new();
    let source = Source {
        root,
        path: data.to_path_buf(),
    };
    guarded(&mut findings, "vfs", &source, |findings| {
        precedence_inner(findings, &source);
    });
    findings
}

fn precedence_inner(findings: &mut Findings, source: &Source) {
    findings.checked(source.root);
    let data = &source.path;
    let started = Instant::now();
    // The archives, read with the kernel's reader, and the plugins that decide their order (masters first).
    let archive_files = walk(data, source.root, &["bsa"], None, 0, 10_000).files;
    let mut plugins: Vec<String> = walk(data, source.root, &["esm", "esp"], None, 0, 10_000)
        .files
        .iter()
        .map(Source::name)
        .collect();
    plugins.sort_by_key(|name| (!name.to_lowercase().ends_with(".esm"), name.to_lowercase()));
    let mut archives = Vec::new();
    for file in &archive_files {
        let opened = File::open(&file.path)
            .map_err(|_| ())
            .and_then(|handle| Archive::open(&mut BufReader::new(handle)).map_err(|_| ()));
        match opened {
            Ok(archive) => archives.push(LodArchive::from_archive(&file.name(), &archive, false)),
            Err(()) => findings.fail("vfs.archive.not_opened", file, ""),
        }
    }
    let (loose, dlls) = loose_files(data);
    findings.count("loose.native_plugins_not_mounted", dlls as u64);
    let listing = Listing { loose, archives };
    let order = vfs_order(&listing.archives, &plugins, ConflictRule::LaterWins);
    let mut builder = VfsBuilder::new();
    for index in order {
        let archive = &listing.archives[index];
        builder = builder.archive(
            ArchiveTier::Plugin,
            &Named(archive.name.clone(), archive.paths.clone()),
        );
    }
    let vfs = builder.loose_folder("data", data).build();
    findings.time("vfs.build", source, started.elapsed(), vfs.len() as u64);
    if vfs.len() < FLOOR_PATHS {
        findings.fail("vfs.too_few_paths", source, format!("{} paths", vfs.len()));
    }
    for problem in vfs.problems() {
        findings.count(&format!("problems.{}", problem_kind(problem)), 1);
    }
    check_invariants(findings, source, &vfs, &listing.archives);
    let resolver = Resolver::new(&listing, &plugins, ConflictRule::LaterWins);
    compare_with_the_resolver(findings, source, &vfs, &listing, &resolver);
}

fn data_roots(roots: &Roots) -> Vec<(RootKind, std::path::PathBuf)> {
    roots
        .all()
        .into_iter()
        .filter(|(kind, _)| *kind != RootKind::Mods)
        .map(|(kind, folder)| (kind, folder.to_path_buf()))
        .collect()
}

#[test]
fn game_data_precedence_keeps_its_invariants_and_agrees_with_the_lodwright_resolver() {
    let Some(roots) = game_data::start(
        "game_data_precedence_keeps_its_invariants_and_agrees_with_the_lodwright_resolver",
    ) else {
        return;
    };
    let mut findings = Findings::new();
    for (kind, folder) in data_roots(&roots) {
        findings.merge(precedence_of(kind, &folder));
    }
    findings.finish(
        "game_data_precedence_keeps_its_invariants_and_agrees_with_the_lodwright_resolver",
        &roots,
        1,
    );
}
