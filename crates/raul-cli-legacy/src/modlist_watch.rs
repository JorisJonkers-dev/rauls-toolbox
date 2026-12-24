// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist fetch` and `raul modlist watch` (ADR-0023, #680): open the download page of each missing Mod, and
//! import the archives a person downloads by hand. The matching is `raul_modlist::watch` (pure); this file reads
//! folders, copies files and calls nvmod's own install job.
//!
//! Where an import goes: the file is copied into the Instance's downloads folder (`<Instance>/downloads`), which is
//! where `nvmod downloads` already looks. With `--install` the Mod is then installed as `raul modlist install --only`
//! installs it: with the list's FOMOD choices (ADR-0034), at its place, under the list's name and into its group.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};

use std::time::Duration;

use nvbase_fetch::{Expected, FetchRequest, Fetcher};
use nvbase_fetch_curl::CurlFetcher;
use nvbase_jobs::{CancelToken, NoProgress};
use nvmod_api::downloads::downloads_dir;
use raul_core::context::Context;
use raul_core::nexus::download::{LARGEST, part_of};
use raul_modlist::ModList;
use raul_modlist::plan::{self, Acquire, NoResolver};
use raul_modlist::store::{HashCache, cache_path};
use raul_modlist::watch::{
    Candidate, Entry, Md5Lookup, NoLookup, Poller, Verdict, Wanted, classify, download_dirs,
    is_direct, looks_whole, md5_file, name_of_url,
};
use serde_json::json;
use std::cell::{Cell, RefCell};

use crate::modlist::{Flags, instance_root, present_in_instance};

/// How often the folders are read.
const POLL: Duration = Duration::from_secs(2);
/// Pages opened by `fetch --open` unless `--limit` says otherwise.
const DEFAULT_LIMIT: usize = 10;
/// Names a program to open addresses with instead of the system's (`xdg-open`, `open`, `rundll32`).
const OPENER_ENV: &str = "RAUL_URL_OPENER";

fn present(ctx: &Context, flags: &Flags) -> Result<Vec<String>, String> {
    if flags.all {
        Ok(Vec::new())
    } else {
        present_in_instance(ctx, flags)
    }
}

/// `raul modlist fetch`.
pub(crate) fn fetch(
    ctx: &Context,
    list: &ModList,
    flags: &Flags,
    out: &mut dyn Write,
) -> Result<u8, String> {
    let plan = plan::plan(list, &present(ctx, flags)?, &NoResolver);
    let mut pages: Vec<(usize, &str, String)> = Vec::new();
    let mut by_hand = Vec::new();
    for item in plan.missing() {
        match &item.acquire {
            Some(Acquire::Nexus { page, .. }) => {
                pages.push((item.position, &item.name, page.clone()));
            }
            Some(Acquire::Link { url, .. }) => pages.push((item.position, &item.name, url.clone())),
            Some(Acquire::Manual { note, .. }) => by_hand.push((&item.name, note.clone())),
            _ => {}
        }
    }
    let mut text = String::new();
    for (pos, name, url) in &pages {
        let _ = write!(text, "{pos:>4}. {name}\n      {url}\n");
    }
    for (name, note) in &by_hand {
        let _ = writeln!(
            text,
            "      {name}: by hand, {}",
            note.as_deref().unwrap_or("no download is recorded")
        );
    }
    if pages.is_empty() && by_hand.is_empty() {
        text.push_str("Nothing to download.\n");
    }
    let _ = out.write_all(text.as_bytes());
    if !flags.open {
        return Ok(crate::OK);
    }
    let limit = flags.limit.unwrap_or(DEFAULT_LIMIT);
    let mut failed = 0;
    for (_, name, url) in pages.iter().take(limit) {
        match open_url(url) {
            Ok(()) => {}
            Err(why) => {
                failed += 1;
                let _ = writeln!(out, "could not open the page of {name}: {why}");
            }
        }
    }
    let opened = pages.len().min(limit) - failed;
    let rest = pages.len().saturating_sub(limit);
    let _ = writeln!(out, "Opened {opened} page(s).");
    if rest > 0 {
        let _ = writeln!(
            out,
            "{rest} more are listed above; run it again with a higher --limit to open them."
        );
    }
    Ok(if failed == 0 {
        crate::OK
    } else {
        crate::REFUSED
    })
}

/// Open an address in the person's browser through the system's opener, started by the runner (ADR-0007).
fn open_url(url: &str) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("only http and https addresses are opened".to_owned());
    }
    let program = std::env::var(OPENER_ENV).unwrap_or_else(|_| {
        if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(windows) {
            "rundll32"
        } else {
            "xdg-open"
        }
        .to_owned()
    });
    let args: Vec<String> = if program == "rundll32" {
        vec!["url.dll,FileProtocolHandler".to_owned(), url.to_owned()]
    } else {
        vec![url.to_owned()]
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let started = raul_runner::start_program(&program, &args, &BTreeMap::new(), &cwd, false, None)?;
    match started.wait()? {
        0 => Ok(()),
        code => Err(format!("{program} exited with {code}")),
    }
}

fn read_dir(dir: &Path) -> Vec<Entry> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    rd.filter_map(Result::ok)
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            meta.is_file().then(|| Entry {
                path: e.path(),
                size: meta.len(),
            })
        })
        .collect()
}

/// How long a file is given to show it is still being written: its size is read twice this far apart.
const SETTLE: Duration = Duration::from_millis(150);

/// What `dir` holds that is not growing: a browser writes a file in place (`Name.7z`) for a moment before it is
/// finished, so a file whose size changed between two looks is left for the next look.
fn read_settled(dir: &Path) -> Vec<Entry> {
    let first = read_dir(dir);
    if first.is_empty() {
        return first;
    }
    std::thread::sleep(SETTLE);
    let second: BTreeMap<PathBuf, u64> = read_dir(dir)
        .into_iter()
        .map(|e| (e.path, e.size))
        .collect();
    first
        .into_iter()
        .filter(|e| second.get(&e.path) == Some(&e.size))
        .collect()
}

fn env_var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// `raul modlist watch`.
#[allow(clippy::too_many_lines)] // the phases of one watch, in order
pub(crate) fn watch(
    ctx: &Context,
    list: &ModList,
    flags: &Flags,
    out: &mut dyn Write,
) -> Result<u8, String> {
    // With --json the lines are not printed: one document says the same at the end.
    let mut quiet = std::io::sink();
    let said: &mut dyn Write = if flags.json { &mut quiet } else { &mut *out };
    let mut report = Report::default();
    let root = instance_root(ctx, flags)?;
    let plan = plan::plan(list, &present_in_instance(ctx, flags)?, &NoResolver);
    let missing: BTreeSet<String> = plan.missing().map(|i| i.id.clone()).collect();
    let mut wanted = raul_modlist::watch::wanted(list, &missing);
    let (staging, _) = downloads_dir(&root, None);
    let dirs = if let Some(d) = &flags.downloads {
        vec![d.clone()]
    } else {
        let user_dirs = env_var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env_var("HOME").map(|h| PathBuf::from(h).join(".config")))
            .and_then(|base| std::fs::read_to_string(base.join("user-dirs.dirs")).ok());
        download_dirs(&env_var, user_dirs.as_deref(), Some(staging.clone()))
    };
    let mut dirs = dirs;
    for d in &flags.also {
        if !dirs.contains(d) {
            dirs.push(d.clone());
        }
    }
    if dirs.is_empty() {
        return Err("no download folder is known: pass --downloads <dir>".to_owned());
    }
    if wanted.is_empty() {
        let _ = writeln!(
            said,
            "Nothing to wait for: no missing Mod has a file to download."
        );
        if flags.json {
            let doc = json!({ "found": [], "refused": [], "imported": 0, "wanted": 0 });
            let _ = writeln!(
                out,
                "{}",
                serde_json::to_string_pretty(&doc).unwrap_or_default()
            );
        }
        return Ok(crate::OK);
    }
    let _ = writeln!(
        said,
        "Watching {} for {} file(s). Ctrl+C stops.",
        dirs.iter()
            .map(|d| d.display().to_string())
            .collect::<Vec<_>>()
            .join(", "),
        wanted.len()
    );
    let _ = ctrlc::set_handler(nvbase_jobs::cancel::request);
    let mut poller = Poller::new();
    if !flags.once && !flags.scan_existing {
        for d in &dirs {
            poller.baseline(&read_dir(d));
        }
    }
    let mut imported = 0_usize;
    let mut problems = 0_usize;
    let cache = RefCell::new(HashCache::load(&cache_path(&root)));
    let game = wanted
        .iter()
        .find_map(|w| w.nexus.as_ref().map(|(g, _, _)| g.clone()))
        .unwrap_or_else(|| "newvegas".to_owned());
    let client = crate::modlist_fill::stored_key(ctx).map(|secret| {
        raul_core::nexus::NexusClient::new(
            raul_core::nexus::curl::CurlTransport::default(),
            secret,
            env!("CARGO_PKG_VERSION"),
        )
    });
    let nexus_lookup = client.as_ref().map(|c| NexusLookup::new(c, &cache, game));
    let lookup: &dyn Md5Lookup = match &nexus_lookup {
        Some(l) => l,
        None => &NoLookup,
    };
    loop {
        for d in &dirs {
            let listing = if flags.once {
                read_settled(d)
            } else {
                read_dir(d)
            };
            let ready = if flags.once {
                poller.take_all(&listing)
            } else {
                poller.poll(&listing)
            };
            for entry in ready {
                if d == &staging {
                    // Our own staging folder: a file there is already imported.
                    continue;
                }
                match handle(
                    ctx,
                    &entry,
                    &cache,
                    lookup,
                    &mut wanted,
                    &root,
                    &staging,
                    flags,
                    &mut *said,
                    &mut report,
                ) {
                    Handled::Imported => imported += 1,
                    Handled::Problem => problems += 1,
                    Handled::Ignored => {}
                }
            }
        }
        if wanted.is_empty() || flags.once || nvbase_jobs::cancel::requested() {
            break;
        }
        std::thread::sleep(POLL);
    }
    if flags.fetch && !wanted.is_empty() {
        let (got, failed) = fetch_direct(&mut wanted, &staging, &mut *said, &mut report);
        imported += got;
        problems += failed;
    }
    let _ = cache.borrow_mut().save();
    let _ = writeln!(said, "Imported {imported}; {} still wanted.", wanted.len());
    if flags.json {
        let waiting: Vec<serde_json::Value> = wanted
            .iter()
            .map(|w| json!({ "id": w.id, "name": w.name, "file": w.file_name, "page": page_of(w) }))
            .collect();
        let doc = json!({ "found": report.found, "refused": report.refused, "imported": imported,
            "wanted": wanted.len(), "fetched": report.fetched, "failed": report.failed,
            "waiting": waiting });
        let _ = writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&doc).unwrap_or_default()
        );
    }
    Ok(if problems == 0 {
        crate::OK
    } else {
        crate::REFUSED
    })
}

/// What a watch took in and refused, for `--json`.
#[derive(Default)]
struct Report {
    found: Vec<serde_json::Value>,
    refused: Vec<serde_json::Value>,
    /// Files downloaded from a direct link (they are in `found` too).
    fetched: Vec<serde_json::Value>,
    /// Direct downloads that did not come through.
    failed: Vec<serde_json::Value>,
}

/// The page a person gets the file of `w` from: the list's address, or the Nexus files tab of the mod.
fn page_of(w: &Wanted) -> Option<String> {
    w.url.clone().or_else(|| {
        w.nexus
            .as_ref()
            .map(|(game, mod_id, file)| plan::nexus_page(game, *mod_id, *file))
    })
}

/// Downloads the files whose entry gives a direct address (a GitHub release asset, or an address that ends in an
/// archive name) with curl into the staging folder, checks each (the list's SHA-256 when it has one, else that it is an
/// archive and not a page) and takes it off `wanted`. Returns how many came in and how many failed.
fn fetch_direct(
    wanted: &mut Vec<Wanted>,
    staging: &Path,
    out: &mut dyn Write,
    report: &mut Report,
) -> (usize, usize) {
    let curl = CurlFetcher::default();
    let (mut got, mut failed) = (0, 0);
    let mut left = Vec::new();
    for w in std::mem::take(wanted) {
        let direct = w.url.as_deref().filter(|u| is_direct(u)).map(str::to_owned);
        let name = direct
            .as_deref()
            .and_then(|u| w.file_name.clone().or_else(|| name_of_url(u)));
        let (Some(url), Some(name)) = (direct, name) else {
            left.push(w);
            continue;
        };
        if nvbase_jobs::cancel::requested() {
            left.push(w);
            continue;
        }
        let _ = writeln!(out, "Downloading {} from {url}.", w.name);
        match download(&curl, &url, staging, &name, w.sha256.as_deref()) {
            Ok(()) => {
                let _ = writeln!(
                    out,
                    "{name} is {} (downloaded); staged in {}.",
                    w.name,
                    staging.display()
                );
                report.found.push(json!({ "file": name, "name": w.name }));
                report.fetched.push(json!({ "file": name, "name": w.name }));
                got += 1;
            }
            Err(why) => {
                let _ = writeln!(out, "Could not download {}: {why}", w.name);
                report
                    .failed
                    .push(json!({ "id": w.id, "name": w.name, "why": why }));
                failed += 1;
                left.push(w);
            }
        }
    }
    *wanted = left;
    (got, failed)
}

/// Fetches `url` into `staging/name` (through a `.raul-part` file, so a half download is never taken for the file) and
/// checks it. A file of that name that is already there is taken as downloaded.
fn download(
    fetcher: &dyn Fetcher,
    url: &str,
    staging: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    if name.contains(['/', '\\']) || name.starts_with('.') {
        return Err("the file name is not safe to save under".into());
    }
    std::fs::create_dir_all(staging).map_err(|e| e.to_string())?;
    let dest = staging.join(name);
    if dest.is_file() && looks_whole(&dest) {
        return Ok(());
    }
    let address = url
        .parse()
        .map_err(|e: nvbase_fetch::BadUrl| e.to_string())?;
    let mut into = part_of(&dest).map_err(|e| e.to_string())?;
    let request = FetchRequest::new(address, LARGEST);
    fetcher
        .fetch(
            &request,
            &mut into,
            &mut NoProgress,
            &CancelToken::current(),
        )
        .map_err(|e| e.to_string())?;
    verify_whole(into.path(), sha256)?;
    into.accept(Expected::NotPinned, &dest)
        .map_err(|e| e.to_string())
}

/// Whether the file at `path` is an intact archive: it has the SHA-256 the list names, when the list names one, and
/// is an archive by its first bytes.
fn verify_whole(path: &Path, sha256: Option<&str>) -> Result<(), String> {
    if !looks_whole(path) {
        return Err("what came is not an archive (a page, or a damaged file)".into());
    }
    if let Some(want) = sha256 {
        let got = raul_core::selfupdate::verify::hash_file(path).map_err(|e| e.to_string())?;
        if !got.eq_ignore_ascii_case(want) {
            return Err(format!("its SHA-256 is {got}, the list says {want}"));
        }
    }
    Ok(())
}

enum Handled {
    Imported,
    Problem,
    Ignored,
}

#[allow(clippy::too_many_arguments)] // the look's state, threaded through each file it finds
fn handle(
    ctx: &Context,
    entry: &Entry,
    cache: &RefCell<HashCache>,
    lookup: &dyn Md5Lookup,
    wanted: &mut Vec<Wanted>,
    root: &Path,
    staging: &Path,
    flags: &Flags,
    out: &mut dyn Write,
    report: &mut Report,
) -> Handled {
    let candidate = Candidate {
        name: entry.name(),
        size: entry.size,
    };
    let verdict = classify(
        &candidate,
        wanted,
        &mut || cache.borrow_mut().md5_of(&entry.path).ok(),
        lookup,
    );
    let (id, by) = match verdict {
        Verdict::Unmatched => return Handled::Ignored,
        Verdict::Rejected { id, why } => {
            let _ = writeln!(
                out,
                "Not importing {}: for `{id}`, but {why}.",
                candidate.name
            );
            report
                .refused
                .push(json!({ "id": id, "file": candidate.name, "why": why }));
            return Handled::Problem;
        }
        Verdict::Match { id, by } => (id, by),
    };
    let Some(pos) = wanted.iter().position(|w| w.id == id) else {
        return Handled::Ignored;
    };
    let name = wanted[pos].name.clone();
    let mod_id = wanted[pos].id.clone();
    // The file is kept under the name the list gives, so the install finds it whatever the browser called it.
    let kept = wanted[pos]
        .file_name
        .clone()
        .unwrap_or_else(|| candidate.name.clone());
    let copied = match stage(&entry.path, staging, &kept, wanted[pos].md5.as_deref()) {
        Ok(copied) => copied,
        Err(why) => {
            let _ = writeln!(out, "Could not stage {}: {why}", candidate.name);
            report
                .refused
                .push(json!({ "id": id, "file": candidate.name, "why": why }));
            return Handled::Problem;
        }
    };
    if !copied && !flags.install {
        // The file was taken in by an earlier look: it is not picked up, or told of, a second time.
        wanted.remove(pos);
        return Handled::Ignored;
    }
    let _ = writeln!(
        out,
        "{} is {name} (by {}); staged in {}.",
        candidate.name,
        by.as_str(),
        staging.display()
    );
    wanted.remove(pos);
    report
        .found
        .push(json!({ "file": candidate.name, "name": name }));
    if flags.install {
        match install(ctx, root, flags, &mod_id) {
            Ok(Some(report)) => {
                let _ = writeln!(out, "  installed {report}.");
            }
            Ok(None) => {
                let _ = writeln!(
                    out,
                    "  left staged: its installer waits for your choices (the list's own do not cover it)."
                );
            }
            Err(why) => {
                let _ = writeln!(out, "  not installed: {why}");
                return Handled::Problem;
            }
        }
    }
    Handled::Imported
}

/// Copy `src` into the staging folder as `name`; a file of that name that is the same size is taken as already there.
/// The copy is checked before it is kept: as big as the original, an archive by its first bytes, and with the md5 the
/// list names when it names one.
fn stage(src: &Path, staging: &Path, name: &str, md5: Option<&str>) -> Result<bool, String> {
    std::fs::create_dir_all(staging).map_err(|e| e.to_string())?;
    let dest = staging.join(name);
    if src == dest {
        return Ok(false);
    }
    if let Ok(meta) = std::fs::metadata(&dest) {
        let same = std::fs::metadata(src).is_ok_and(|m| m.len() == meta.len());
        return if same {
            Ok(false)
        } else {
            Err(format!("a different file named {name} is already staged"))
        };
    }
    let partial = staging.join(format!("{name}.raul-part"));
    let copied = std::fs::copy(src, &partial)
        .map_err(|e| e.to_string())
        .and_then(|n| {
            let want = std::fs::metadata(src).map_err(|e| e.to_string())?.len();
            if n != want {
                return Err(format!("the copy has {n} bytes of {want}"));
            }
            if !looks_whole(&partial) {
                return Err("the file is not a whole archive".to_owned());
            }
            match md5 {
                Some(want) if !md5_file(&partial).is_ok_and(|got| got == want) => {
                    Err("the copy does not have the md5 of the list".to_owned())
                }
                _ => Ok(()),
            }
        });
    if let Err(why) = copied {
        let _ = std::fs::remove_file(&partial);
        return Err(why);
    }
    std::fs::rename(&partial, &dest)
        .map(|()| true)
        .map_err(|e| e.to_string())
}

/// Installs the Mod `id` of the list as `raul modlist install <list> --only <id>` does: with the list's FOMOD choices
/// (ADR-0034), at its place, under its name and into its group on the Installed page. `None` when its installer waits
/// for the person's choices.
fn install(ctx: &Context, root: &Path, flags: &Flags, id: &str) -> Result<Option<String>, String> {
    let mut args = vec![
        flags.list.clone().unwrap_or_default(),
        "--instance".to_owned(),
        root.display().to_string(),
        "--only".to_owned(),
        id.to_owned(),
        "--no-sort".to_owned(),
        "--json".to_owned(),
    ];
    if let Some(p) = &flags.profile {
        args.extend(["--profile".to_owned(), p.clone()]);
    }
    let mut said = Vec::new();
    let mut err = Vec::new();
    crate::modlist_install::run(ctx, &args, &mut said, &mut err);
    let doc: serde_json::Value = serde_json::from_slice(&said)
        .map_err(|_| String::from_utf8_lossy(&err).trim().to_owned())?;
    let step = doc["steps"]
        .as_array()
        .and_then(|s| s.first())
        .ok_or("the list has no archive ready for it")?;
    match step["result"].as_str() {
        Some("installed") => Ok(Some(step["name"].as_str().unwrap_or(id).to_owned())),
        Some("needs-answers") => Ok(None),
        _ => Err(step["why"]
            .as_str()
            .unwrap_or("it did not go in")
            .to_owned()),
    }
}

/// How many files a run asks Nexus about at most (the rest is left for the next run; an answer is kept).
const LOOKUPS_PER_RUN: usize = 25;

/// The Nexus md5 search, behind the matcher's seam: asked only for files nothing else placed, kept in the hash cache.
pub(crate) struct NexusLookup<'a> {
    api: &'a dyn raul_core::nexus::client::NexusApi,
    cache: &'a RefCell<HashCache>,
    game: String,
    left: Cell<usize>,
}

impl<'a> NexusLookup<'a> {
    pub(crate) fn new(
        api: &'a dyn raul_core::nexus::client::NexusApi,
        cache: &'a RefCell<HashCache>,
        game: String,
    ) -> Self {
        NexusLookup {
            api,
            cache,
            game,
            left: Cell::new(LOOKUPS_PER_RUN),
        }
    }
}

impl Md5Lookup for NexusLookup<'_> {
    fn budget_left(&self) -> bool {
        self.left.get() > 0
    }

    fn by_md5(&self, md5: &str) -> Option<raul_modlist::watch::NexusRef> {
        if let Some(known) = self.cache.borrow().answer(md5) {
            return known;
        }
        self.left.set(self.left.get().saturating_sub(1));
        match self.api.md5_lookup(&self.game, md5) {
            Ok(hits) => {
                let found = hits.first().map(|h| raul_modlist::watch::NexusRef {
                    game: self.game.clone(),
                    mod_id: h.mod_info.mod_id,
                    file_id: h.file.file_id,
                });
                self.cache.borrow_mut().remember(md5, found.as_ref());
                found
            }
            Err(raul_core::nexus::client::NexusError::NotFound) => {
                self.cache.borrow_mut().remember(md5, None);
                None
            }
            Err(_) => None,
        }
    }
}
