// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
// Seeded-Long-File: 2026-12-14
//! `raul modlist fill <list> [--instance <dir>] [--profile <name>] [--downloads <dir>] [--no-install]` (docs/adr/0023,
//! docs/adr/0027): gets the files a Mod list wants and the Profile lacks from Nexus Mods, then installs them in list
//! order with `raul modlist install`.
//!
//! With a Nexus key the files are fetched by `raul_core::nexus::download` (a Premium account gets them directly; any
//! other answer names the file's page, and that page is printed for a hand download). Without a key nothing is
//! fetched and every page is printed. A run is safe to repeat: finished files are not fetched again and installed Mods
//! are left alone.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use nvbase_fetch::Fetcher;
use nvbase_fetch_curl::CurlFetcher;
use nvmod_api::downloads::downloads_dir;
use raul_core::context::Context;
use raul_core::nexus::NexusClient;
use raul_core::nexus::client::NexusApi;
use raul_core::nexus::curl::CurlTransport;
use raul_core::nexus::download::{self, Event, Stop, Summary, Wanted};
use raul_core::nexus::key::{self, FileStore, KeyringStore};
use raul_core::nexus::resolve::{self, Ask, Miss, Seen};
use raul_modlist::plan::{self, NoResolver};
use raul_modlist::{ModList, Source};

const USAGE_LINE: &str = "modlist fill takes `<list> [--instance <dir>] [--profile <name>] [--downloads <dir>] \
     [--only <mod id>] [--no-install] [--json] [--dry-run]`";

#[derive(Default)]
struct Flags {
    list: Option<String>,
    instance: Option<PathBuf>,
    profile: Option<String>,
    downloads: Option<PathBuf>,
    no_install: bool,
    /// Fetch only this Mod of the list (its id), not everything that is missing.
    only: Option<String>,
    json: bool,
    dry_run: bool,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "--instance" => f.instance = Some(PathBuf::from(value()?)),
            "--profile" => f.profile = Some(value()?),
            "--downloads" => f.downloads = Some(PathBuf::from(value()?)),
            "--no-install" => f.no_install = true,
            "--only" => f.only = Some(value()?),
            "--json" => f.json = true,
            "--dry-run" => f.dry_run = true,
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other if f.list.is_none() => f.list = Some(other.to_owned()),
            other => return Err(format!("unexpected {other}")),
        }
    }
    Ok(f)
}

/// The Nexus address of a list entry's file, when the list names everything a fetch needs.
fn wanted_of(list: &ModList, id: &str) -> Option<Wanted> {
    let entry = list.mods.iter().find(|m| m.id == id)?;
    match &entry.source {
        Source::Nexus {
            game,
            mod_id,
            file: Some(file_id),
            file_name: Some(name),
            size: Some(size),
            md5,
            ..
        } => Some(Wanted {
            game: game.clone(),
            mod_id: *mod_id,
            file_id: *file_id,
            name: name.clone(),
            size: *size,
            size_approx: false,
            md5: md5.clone(),
        }),
        _ => None,
    }
}

/// A mod a person gets by hand: the page to get it from (when there is one) and why raul does not fetch it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hand {
    name: String,
    page: Option<String>,
    why: String,
}

/// What a Nexus entry of the list records about its file, for [`resolve::resolve`].
fn ask_of(list: &ModList, id: &str) -> Option<Ask> {
    let entry = list.mods.iter().find(|m| m.id == id)?;
    match &entry.source {
        Source::Nexus {
            game,
            mod_id,
            file,
            file_name,
            size,
            md5,
            uploaded,
            ..
        } => Some(Ask {
            game: game.clone(),
            mod_id: *mod_id,
            name: entry.name.clone(),
            file_id: *file,
            file_name: file_name.clone(),
            version: entry.version.clone(),
            uploaded: *uploaded,
            size: *size,
            md5: md5.clone(),
        }),
        // A hand entry that points at a Nexus Mod page and names its file is a Nexus file: the API finds it by name.
        Source::Manual {
            url: Some(url),
            file_name: Some(file_name),
            ..
        } => {
            let (game, mod_id) = plan::nexus_mod_of_url(url)?;
            Some(Ask {
                game,
                mod_id,
                name: entry.name.clone(),
                file_id: None,
                file_name: Some(nexus_title(file_name, mod_id)),
                version: entry.version.clone(),
                uploaded: None,
                size: None,
                md5: None,
            })
        }
        _ => None,
    }
}

/// The name of a file on its Nexus page, from the name of the archive a download made of it
/// (`<name> -<mod id>-<version>.7z` becomes `<name>`).
fn nexus_title(archive: &str, mod_id: u64) -> String {
    let stem = archive.rsplit_once('.').map_or(archive, |(s, _)| s);
    match stem.find(&format!("-{mod_id}-")) {
        Some(at) => stem[..at].trim().to_owned(),
        None => archive.to_owned(),
    }
}

/// One report line for a queue event, in text.
fn event_line(event: &Event, files: &[Wanted]) -> Option<String> {
    Some(match event {
        Event::Started(i) => format!("  fetching {}", files[*i].name),
        Event::Verified(_) => return None,
        Event::Retry(i, attempt, why) => {
            format!("  retry {attempt}: {}: {why}", files[*i].name)
        }
        Event::Done(i) => format!("  in place: {}", files[*i].name),
        Event::ByHand(i, _) => format!("  by hand: {}", files[*i].name),
        Event::Failed(i, why) => format!("  failed: {}: {why}", files[*i].name),
    })
}

/// Writes the fill's report: text lines, or with `--json` one JSON object per line as each event happens (ADR-0027):
/// `start` once, then `progress`, `verified`, `retry`, `by_hand`, `failed`, `paused` or `stopped`, and `done` last.
struct Report<'a> {
    out: &'a mut dyn Write,
    json: bool,
    files: Vec<Wanted>,
    /// The Mod each file is for, in the order of `files` (so a window can say which Mod came in).
    mods: Vec<String>,
    seq: u64,
    finished: usize,
    /// Files fetched and checked in this run.
    downloaded: usize,
    /// Files that were there already: left out before the queue, or found intact by it.
    skipped: usize,
    /// Of those, the ones left out before the queue began.
    pre_skipped: usize,
    /// Files that failed.
    failed: usize,
    /// Files left for a hand download.
    by_hand: usize,
    /// The files the queue checked after fetching (so `Done` after them is no skip).
    fetched: std::collections::BTreeSet<usize>,
}

impl<'a> Report<'a> {
    fn new(out: &'a mut dyn Write, json: bool, files: Vec<Wanted>) -> Report<'a> {
        Report {
            out,
            json,
            files,
            mods: Vec::new(),
            seq: 0,
            finished: 0,
            downloaded: 0,
            skipped: 0,
            pre_skipped: 0,
            failed: 0,
            by_hand: 0,
            fetched: std::collections::BTreeSet::new(),
        }
    }

    /// One line of the stream: the event's name, its fields, and the order it came in.
    fn json_line(&mut self, event: &str, fields: serde_json::Value) {
        self.seq += 1;
        let mut doc = fields;
        doc["stream"] = "modlist-fill".into();
        doc["seq"] = self.seq.into();
        doc["event"] = event.into();
        let _ = writeln!(self.out, "{doc}");
    }

    /// The mod whose file was in the downloads folder already, left out of the queue.
    fn in_place(&mut self, name: &str) {
        self.skipped += 1;
        self.pre_skipped += 1;
        if self.json {
            self.json_line("in_place", serde_json::json!({ "mod": name }));
        }
    }

    /// Where the run stands: done (fetched and checked), skipped (there already), failed, by hand, and the total
    /// (the queue's files and those left out). A window draws its progress bar from it.
    fn tally(&mut self) {
        if self.json {
            let total = self.files.len() + self.pre_skipped;
            self.json_line(
                "tally",
                serde_json::json!({
                    "done": self.downloaded, "skipped": self.skipped, "failed": self.failed,
                    "by_hand": self.by_hand, "total": total,
                }),
            );
        }
    }

    /// A text line; nothing for `--json`, which prints only events.
    fn text(&mut self, line: &str) {
        if !self.json {
            let _ = writeln!(self.out, "{line}");
        }
    }

    fn start(&mut self, list: &str, profile: &str, to_fetch: usize, by_hand: usize) {
        if self.json {
            self.json_line(
                "start",
                serde_json::json!({ "list": list, "profile": profile, "to_fetch": to_fetch, "by_hand": by_hand }),
            );
        } else {
            self.text(&format!(
                "{list}: {to_fetch} to fetch, {by_hand} to fill by hand, into {profile}"
            ));
        }
    }

    /// The file chosen for a mod the list names without a file, and why it was chosen.
    fn resolved(&mut self, name: &str, r: &resolve::Resolved) {
        if self.json {
            self.json_line(
                "resolved",
                serde_json::json!({
                    "mod": name, "file": r.wanted.name, "file_id": r.wanted.file_id,
                    "version": r.version, "why": r.why,
                }),
            );
        } else {
            self.text(&format!(
                "  {name}: chose {} (version {}): {}",
                r.wanted.name, r.version, r.why
            ));
        }
    }

    /// The lookup of the next mod's file begins: `index` of `of` (from 1), so a window can say where it is while
    /// it asks Nexus.
    fn lookup(&mut self, index: usize, of: usize, name: &str) {
        if self.json {
            self.json_line(
                "lookup",
                serde_json::json!({ "mod": name, "index": index, "of": of }),
            );
        }
    }

    /// A mod whose file could not be chosen, and why.
    fn unresolved(&mut self, name: &str, why: &str, page: &str) {
        if self.json {
            self.json_line(
                "unresolved",
                serde_json::json!({ "mod": name, "why": why, "page": page }),
            );
        } else {
            self.text(&format!("  {name}: {why}"));
        }
    }

    fn progress(&mut self, index: usize, phase: &str) {
        let of = self.files.len();
        if self.json {
            let name = self.files[index].name.clone();
            let size = self.files[index].size;
            let who = self.mods.get(index).cloned().unwrap_or_default();
            let finished = self.finished;
            self.json_line(
                "progress",
                serde_json::json!({ "phase": phase, "file": name, "index": index + 1, "finished": finished, "of": of, "size": size, "mod": who }),
            );
        }
    }

    /// One queue event, in the order the queue reports it.
    fn event(&mut self, event: &Event) {
        let index = match event {
            Event::Started(i)
            | Event::Done(i)
            | Event::Verified(i)
            | Event::Retry(i, _, _)
            | Event::ByHand(i, _)
            | Event::Failed(i, _) => *i,
        };
        if !self.json {
            if let Some(line) = event_line(event, &self.files) {
                self.text(&line);
            }
            return;
        }
        let name = self.files[index].name.clone();
        match event {
            Event::Started(_) => self.progress(index, "fetching"),
            Event::Verified(_) => {
                self.downloaded += 1;
                self.fetched.insert(index);
                self.json_line("verified", serde_json::json!({ "file": name }));
            }
            Event::Retry(_, attempt, why) => self.json_line(
                "retry",
                serde_json::json!({ "file": name, "attempt": attempt, "why": why }),
            ),
            Event::Done(_) => {
                self.finished += 1;
                if !self.fetched.contains(&index) {
                    self.skipped += 1;
                }
                self.progress(index, "finished");
                self.tally();
            }
            Event::ByHand(_, page) => {
                self.finished += 1;
                self.by_hand += 1;
                self.json_line("by_hand", serde_json::json!({ "file": name, "page": page }));
                self.progress(index, "finished");
                self.tally();
            }
            Event::Failed(_, why) => {
                self.finished += 1;
                self.failed += 1;
                self.json_line("failed", serde_json::json!({ "file": name, "why": why }));
                self.progress(index, "finished");
                self.tally();
            }
        }
    }

    /// Why a fetch stopped early: `paused` for Nexus's rate limit (run again later), `stopped` for the rest.
    fn stopped(&mut self, summary: &Summary) {
        let Some(stop) = &summary.stopped else {
            return;
        };
        if self.json {
            match stop {
                Stop::RateLimited(limit) => {
                    self.json_line(
                        "paused",
                        serde_json::json!({ "why": format!("Nexus asked to slow down ({limit})") }),
                    );
                }
                _ => self.json_line("stopped", serde_json::json!({ "why": stop.to_string() })),
            }
        } else {
            self.text(&format!("stopped: {stop}"));
            if *stop == Stop::PremiumEnded {
                self.text("the Nexus key no longer gets downloads; the rest is by hand");
            }
        }
    }
}

/// Fetches `files` into `dir` through `api` and `fetcher`, reporting each event as it happens (the tests' form: nothing stops it).
#[cfg(test)]
fn fetch_all(
    api: &dyn NexusApi,
    fetcher: &dyn Fetcher,
    files: &[Wanted],
    dir: &Path,
    report: &mut Report<'_>,
) -> Summary {
    fetch_all_until(api, fetcher, files, dir, report, &AtomicBool::new(false))
}

/// [`fetch_all`] that ends before the next file once a stop is asked for: `stop` set by the caller, or a stop request
/// ([`nvbase_jobs::cancel::requested`], which Ctrl+C and the window's Cancel make), read after every event of the queue.
fn fetch_all_until(
    api: &dyn NexusApi,
    fetcher: &dyn Fetcher,
    files: &[Wanted],
    dir: &Path,
    report: &mut Report<'_>,
    stop: &AtomicBool,
) -> Summary {
    if nvbase_jobs::cancel::requested() {
        stop.store(true, Ordering::SeqCst);
    }
    download::run(api, fetcher, files, dir, stop, |event| {
        report.event(&event);
        if nvbase_jobs::cancel::requested() {
            stop.store(true, Ordering::SeqCst);
        }
    })
}

/// The Nexus key: the environment variable when it is set, else the keyring, else the key file.
pub(crate) fn stored_key(ctx: &Context) -> Option<key::Secret> {
    ctx.config_folder()
        .and_then(|folder| {
            key::resolve(
                std::env::var(key::ENV_VAR).ok().as_deref(),
                &KeyringStore,
                &FileStore::in_folder(&folder),
            )
            .ok()
            .flatten()
        })
        .map(|(secret, _)| secret)
}

/// What the Profile lacks, sorted by how it is got.
struct Missing {
    /// Files whose address the list gives completely.
    wanted: Vec<(String, Wanted)>,
    /// Nexus mods whose file is found through the API: the list names the mod, not (all of) the file.
    ask: Vec<(String, Ask)>,
    /// Mods with no Nexus source, which a person gets by hand.
    hand: Vec<Hand>,
}

/// Sorts what the Profile lacks.
fn split_missing(list: &ModList, plan: &plan::Plan, only: Option<&str>) -> Missing {
    let mut missing = Missing {
        wanted: Vec::new(),
        ask: Vec::new(),
        hand: Vec::new(),
    };
    for item in plan.missing().filter(|i| only.is_none_or(|o| i.id == o)) {
        match (wanted_of(list, &item.id), ask_of(list, &item.id)) {
            (Some(w), _) => missing.wanted.push((item.name.clone(), w)),
            (None, Some(ask)) => missing.ask.push((item.name.clone(), ask)),
            (None, None) => missing.hand.push(Hand {
                name: item.name.clone(),
                page: None,
                why: NO_SOURCE.into(),
            }),
        }
    }
    missing
}

/// Leaves out the mods whose file is in the downloads folder already, recognised by the one matcher (the md5 the list
/// gives, the file name, the file pattern, the Nexus mod id in a name like `<name>-<mod id>-<version>-<time>`): they
/// are not asked about, fetched or checked again. A file's md5 is read once and kept by path, size and time, so a
/// second run reads nothing. Returns the names left out.
fn drop_downloaded(missing: &mut Missing, list: &ModList, dir: &Path, root: &Path) -> Vec<String> {
    use raul_modlist::matcher::{NoLookup, assign};
    use raul_modlist::store::{HashCache, cache_path};
    use raul_modlist::watch::{Candidate, want_of};
    let names = crate::modlist_install::archives_in(dir);
    let files: Vec<Candidate> = names
        .iter()
        .map(|n| Candidate {
            name: n.clone(),
            size: std::fs::metadata(dir.join(n)).map_or(0, |m| m.len()),
        })
        .collect();
    let who: Vec<&str> = missing
        .wanted
        .iter()
        .map(|(n, _)| n.as_str())
        .chain(missing.ask.iter().map(|(n, _)| n.as_str()))
        .collect();
    // Every entry takes part, the ones in place too: a file an entry names is its own and goes to no other entry.
    let wants: Vec<raul_modlist::watch::Wanted> = list.mods.iter().filter_map(want_of).collect();
    let mut cache = HashCache::load(&cache_path(root));
    let outcome = assign(
        &wants,
        &files,
        &mut |i| cache.md5_of(&dir.join(&files[i].name)).ok(),
        &NoLookup,
    );
    let _ = cache.save();
    let here: std::collections::BTreeSet<&str> = outcome
        .matches
        .iter()
        .filter_map(|m| wants.iter().find(|w| w.id == m.id))
        .map(|w| w.name.as_str())
        .filter(|n| who.contains(n))
        .collect();
    let left_out: Vec<String> = here.iter().map(|s| (*s).to_owned()).collect();
    missing
        .wanted
        .retain(|(who, _)| !here.contains(who.as_str()));
    missing.ask.retain(|(who, _)| !here.contains(who.as_str()));
    left_out
}

/// Why a mod with no Nexus source is not fetched.
const NO_SOURCE: &str = "no Nexus file is named for it";
/// Why a file Nexus gives no direct link for is not fetched.
const NOT_PREMIUM: &str = "Nexus gives this account no direct link (a Premium account is needed)";

/// The mods whose file Nexus gave no direct link for, left for a hand download.
fn premium_hands(summary: &Summary, wanted: &[(String, Wanted)]) -> Vec<Hand> {
    summary
        .by_hand
        .iter()
        .map(|(i, _)| {
            let (name, file) = &wanted[*i];
            Hand {
                name: name.clone(),
                page: Some(plan::nexus_page(
                    &file.game,
                    file.mod_id,
                    Some(file.file_id),
                )),
                why: NOT_PREMIUM.into(),
            }
        })
        .collect()
}

/// What looking the files up through the API came to.
struct Looked {
    /// The files found, with the mod's name.
    found: Vec<(String, Wanted)>,
    /// What stopped the run before every mod was looked up.
    stopped: Option<Stop>,
}

/// Finds the file of each mod in `ask` through the API: the choice is reported, and a mod without a file to take goes
/// to `hand`. Ends before the next mod when a stop is asked for or Nexus's request limit is used up; the mods not
/// looked up then go to `hand` too, with the reason, and the next run picks them up.
fn look_up(
    api: &dyn NexusApi,
    ask: &[(String, Ask)],
    hand: &mut Vec<Hand>,
    report: &mut Report<'_>,
) -> Looked {
    let mut found = Vec::new();
    let mut seen = Seen::new();
    let mut stopped = None;
    for (n, (name, want)) in ask.iter().enumerate() {
        report.lookup(n + 1, ask.len(), name);
        if nvbase_jobs::cancel::requested() {
            stopped = Some(Stop::Cancelled);
        }
        if stopped.is_none() {
            match resolve::resolve(api, want, &mut seen) {
                Ok(r) => {
                    report.resolved(name, &r);
                    found.push((name.clone(), r.wanted));
                    continue;
                }
                Err(Miss::ByHand(why)) => {
                    let page = plan::nexus_page(&want.game, want.mod_id, None);
                    report.unresolved(name, &why, &page);
                    hand.push(Hand {
                        name: name.clone(),
                        page: Some(page),
                        why,
                    });
                    continue;
                }
                Err(Miss::Stop(stop)) => stopped = Some(stop),
            }
        }
        let why = match &stopped {
            Some(Stop::Cancelled) => "not looked up: the run was stopped".to_owned(),
            Some(Stop::PremiumEnded) => "not looked up: Nexus no longer accepts the key".to_owned(),
            Some(Stop::RateLimited(limit)) => {
                format!("not looked up yet: Nexus asked to slow down ({limit}); run again later")
            }
            None => String::new(),
        };
        hand.push(Hand {
            name: name.clone(),
            page: Some(plan::nexus_page(&want.game, want.mod_id, None)),
            why,
        });
    }
    Looked { found, stopped }
}

/// The words `modlist install` runs with for the install at the end of a fill.
fn install_words(list: &str, root: &Path, profile: &str, dir: &Path, dry_run: bool) -> Vec<String> {
    let mut words = vec![
        list.to_owned(),
        "--instance".into(),
        root.display().to_string(),
        "--profile".into(),
        profile.to_owned(),
        "--downloads".into(),
        dir.display().to_string(),
    ];
    if dry_run {
        words.push("--dry-run".into());
    }
    words
}

/// What a fetch adds to: the files wanted (with their mods' names), and the mods left for a hand download.
struct Fetch<'a> {
    wanted: &'a mut Vec<(String, Wanted)>,
    files: &'a mut Vec<Wanted>,
    hands: &'a mut Vec<Hand>,
}

/// Looks up the files the list names without a file, then fetches every file wanted, with the Nexus key.
fn fetch_phase(
    secret: key::Secret,
    ask: &[(String, Ask)],
    to: &mut Fetch<'_>,
    dir: &Path,
    report: &mut Report<'_>,
) -> Summary {
    let client = NexusClient::new(CurlTransport::default(), secret, env!("CARGO_PKG_VERSION"));
    let curl = CurlFetcher::default();
    crate::modlist_install::listen_for_stop();
    let looked = look_up(&client, ask, to.hands, report);
    for (name, w) in looked.found {
        to.files.push(w.clone());
        to.wanted.push((name, w));
    }
    report.files.clone_from(to.files);
    report.mods = to.wanted.iter().map(|(n, _)| n.clone()).collect();
    let halted = matches!(looked.stopped, Some(Stop::Cancelled | Stop::PremiumEnded));
    let stop = AtomicBool::new(halted);
    let mut summary = fetch_all_until(&client, &curl, to.files, dir, report, &stop);
    summary.stopped = if halted {
        looked.stopped
    } else {
        summary.stopped.or(looked.stopped)
    };
    report.stopped(&summary);
    to.hands.extend(premium_hands(&summary, to.wanted));
    summary
}

/// Leaves every missing Nexus file for a hand download, when nothing is fetched (a dry run, or no key).
fn unfetched(
    dry_run: bool,
    wanted: &[(String, Wanted)],
    ask: &[(String, Ask)],
    hands: &mut Vec<Hand>,
    report: &mut Report<'_>,
) {
    let why = if dry_run {
        "dry run: nothing is fetched"
    } else {
        "no Nexus key: the files are downloaded by hand"
    };
    if !wanted.is_empty() || !ask.is_empty() {
        report.text(why);
    }
    for (name, file) in wanted {
        hands.push(Hand {
            name: name.clone(),
            page: Some(plan::nexus_page(
                &file.game,
                file.mod_id,
                Some(file.file_id),
            )),
            why: why.into(),
        });
    }
    for (name, want) in ask {
        hands.push(Hand {
            name: name.clone(),
            page: Some(plan::nexus_page(&want.game, want.mod_id, want.file_id)),
            why: why.into(),
        });
    }
}

/// Runs `raul modlist fill`.
#[allow(clippy::too_many_lines)] // the phases of one fill, in order
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let Some(name) = flags.list.clone() else {
        return crate::usage(err, &format!("modlist fill needs a list\n{USAGE_LINE}"));
    };
    let refuse = |err: &mut dyn Write, why: String| {
        let _ = writeln!(err, "raul modlist fill: refused: {why}");
        crate::REFUSED
    };
    let list = match crate::modlist::load(&name) {
        Ok(l) => l,
        Err(why) => return refuse(err, why),
    };
    let Some(root) = flags
        .instance
        .clone()
        .or_else(|| crate::lod::configured_instance(ctx))
    else {
        return refuse(
            err,
            "no Instance: pass --instance <dir> or run `raul config set storage.root <dir>`".into(),
        );
    };
    let (profile, present) =
        match crate::modlist_install::present_mods(&root, flags.profile.as_deref(), &list, false) {
            Ok(x) => x,
            Err(why) => return refuse(err, why),
        };
    let plan = plan::plan(&list, &present, &NoResolver);
    let (dir, _) = downloads_dir(&root, flags.downloads.as_deref());

    if let Some(only) = flags.only.as_deref()
        && !list.mods.iter().any(|m| m.id == only)
    {
        return refuse(err, format!("`{only}` is not a Mod of the list"));
    }
    let mut missing = split_missing(&list, &plan, flags.only.as_deref());
    let in_place = drop_downloaded(&mut missing, &list, &dir, &root);
    let mut wanted = missing.wanted;
    let mut hands = missing.hand;
    let secret = stored_key(ctx);
    let fetching =
        !flags.dry_run && secret.is_some() && !(wanted.is_empty() && missing.ask.is_empty());
    let mut files: Vec<Wanted> = wanted.iter().map(|(_, w)| w.clone()).collect();
    let (to_fetch, by_hand) = if fetching {
        (files.len() + missing.ask.len(), hands.len())
    } else {
        (0, hands.len() + files.len() + missing.ask.len())
    };
    let mut report = Report::new(out, flags.json, files.clone());
    report.mods = wanted.iter().map(|(n, _)| n.clone()).collect();
    report.start(&plan.name, &profile, to_fetch, by_hand);
    for who in &in_place {
        report.in_place(who);
    }
    report.tally();
    if !in_place.is_empty() {
        report.text(&format!(
            "{} file(s) are in the downloads folder already and are not fetched again",
            in_place.len()
        ));
    }

    let mut outcome: Option<Summary> = None;
    match secret {
        Some(secret) if fetching => {
            let mut to = Fetch {
                wanted: &mut wanted,
                files: &mut files,
                hands: &mut hands,
            };
            outcome = Some(fetch_phase(
                secret,
                &missing.ask,
                &mut to,
                &dir,
                &mut report,
            ));
        }
        _ => unfetched(
            flags.dry_run,
            &wanted,
            &missing.ask,
            &mut hands,
            &mut report,
        ),
    }
    for hand in &hands {
        match &hand.page {
            Some(page) => report.text(&format!("  {}: {} ({page})", hand.name, hand.why)),
            None => report.text(&format!("  {}: {}", hand.name, hand.why)),
        }
    }
    let mut install_args = install_words(&name, &root, &profile, &dir, flags.dry_run);
    if flags.json {
        let doc = fill_document(&name, &profile, &files, outcome.as_ref(), &hands);
        return finish_json(
            ctx,
            doc,
            &mut install_args,
            flags
                .no_install
                .then(|| fetched_code(outcome.as_ref(), err)),
            &mut report,
            err,
        );
    }
    if flags.no_install {
        return fetched_code(outcome.as_ref(), err);
    }
    crate::modlist_install::run(ctx, &install_args, out, err)
}

/// The exit code of a fill that does not install (`--no-install`): success when the fetch reached its end without a
/// failed file, so a caller that only looks at the code does not take files left for a hand download for a failure.
/// A failed file or a stop other than the person's own is named on standard error and ends in [`crate::FOUND`].
fn fetched_code(outcome: Option<&Summary>, err: &mut dyn Write) -> u8 {
    let Some(summary) = outcome else {
        return crate::OK;
    };
    if let Some((_, why)) = summary.failed.first() {
        let _ = writeln!(
            err,
            "raul modlist fill: {} file(s) were not downloaded: {why}",
            summary.failed.len()
        );
        return crate::FOUND;
    }
    match &summary.stopped {
        Some(Stop::Cancelled) | None => crate::OK,
        Some(stop) => {
            let _ = writeln!(err, "raul modlist fill: stopped: {stop}");
            crate::FOUND
        }
    }
}

/// Runs the install for a `--json` fill (unless asked not to) and ends the stream with the `done` line, which has the
/// install's own document in it.
fn finish_json(
    ctx: &Context,
    mut doc: serde_json::Value,
    install_args: &mut Vec<String>,
    fetch_only: Option<u8>,
    report: &mut Report<'_>,
    err: &mut dyn Write,
) -> u8 {
    let code = if let Some(code) = fetch_only {
        code
    } else {
        install_args.push("--json".into());
        let mut install_out = Vec::new();
        let code = crate::modlist_install::run(ctx, install_args, &mut install_out, err);
        doc["install"] = serde_json::from_slice(&install_out).unwrap_or(serde_json::Value::Null);
        code
    };
    report.json_line("done", doc);
    code
}

/// The `--json` document of a fill: what was fetched, what a person fetches by hand, what failed and why the run
/// stopped. `install` is set by the caller once the install has run.
fn fill_document(
    list: &str,
    profile: &str,
    files: &[Wanted],
    outcome: Option<&Summary>,
    hands: &[Hand],
) -> serde_json::Value {
    let in_place: Vec<&str> = outcome.map_or_else(Vec::new, |s| {
        s.done.iter().map(|i| files[*i].name.as_str()).collect()
    });
    let failed: Vec<serde_json::Value> = outcome.map_or_else(Vec::new, |s| {
        s.failed
            .iter()
            .map(|(i, why)| serde_json::json!({ "name": files[*i].name, "reason": why }))
            .collect()
    });
    serde_json::json!({
        "list": list,
        "profile": profile,
        "in_place": in_place,
        "by_hand": hands
            .iter()
            .map(|h| serde_json::json!({ "name": h.name, "page": h.page, "why": h.why }))
            .collect::<Vec<_>>(),
        "failed": failed,
        "stopped": outcome.and_then(|s| s.stopped.as_ref()).map(ToString::to_string),
        "install": serde_json::Value::Null,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_fetch::{FetchDone, FetchError, FetchRequest, ScriptedFetcher, Step, TempFile};
    use nvbase_jobs::{CancelToken, ProgressSink};
    use raul_core::nexus::client::{
        DownloadLink, DownloadUri, FileEntry, Md5Match, ModInfo, NexusError, NxmGrant, RateLimit,
        Validated,
    };
    use std::cell::RefCell;

    /// `abc`: size 3, md5 900150983cd24fb0d6963f7d28e17f72.
    const GOOD_MD5: &str = "900150983cd24fb0d6963f7d28e17f72";

    fn file(name: &str, id: u64) -> Wanted {
        Wanted {
            game: "newvegas".into(),
            mod_id: 42,
            file_id: id,
            name: name.into(),
            size: 3,
            size_approx: false,
            md5: Some(GOOD_MD5.into()),
        }
    }

    /// A Nexus API that answers each download request with the next scripted answer.
    struct Api {
        answers: RefCell<Vec<Result<DownloadLink, NexusError>>>,
    }

    impl Api {
        fn new(answers: Vec<Result<DownloadLink, NexusError>>) -> Api {
            Api {
                answers: RefCell::new(answers),
            }
        }
    }

    fn link() -> DownloadLink {
        DownloadLink::Links(vec![DownloadUri {
            name: "cdn".into(),
            short_name: "cdn".into(),
            uri: "https://cdn.example/file.7z".into(),
        }])
    }

    impl NexusApi for Api {
        fn validate(&self) -> Result<Validated, NexusError> {
            unreachable!()
        }
        fn mod_info(&self, _: &str, _: u64) -> Result<ModInfo, NexusError> {
            unreachable!()
        }
        fn file_list(&self, _: &str, _: u64) -> Result<Vec<FileEntry>, NexusError> {
            unreachable!()
        }
        fn md5_lookup(&self, _: &str, _: &str) -> Result<Vec<Md5Match>, NexusError> {
            unreachable!()
        }
        fn download_link(
            &self,
            _: &str,
            _: u64,
            _: u64,
            _: Option<&NxmGrant>,
        ) -> Result<DownloadLink, NexusError> {
            self.answers.borrow_mut().remove(0)
        }
        fn rate_limit(&self) -> Option<RateLimit> {
            None
        }
    }

    /// Sends `abc` for every fetch, or a file that is gone when `silent`, or fails when `fail` is set.
    struct Cdn {
        silent: bool,
        fail: bool,
    }

    impl Fetcher for Cdn {
        fn fetch(
            &self,
            request: &FetchRequest,
            into: &mut TempFile,
            progress: &mut dyn ProgressSink,
            cancel: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            let step = if self.fail {
                Step::Fails(FetchError::Offline("connection reset".into()))
            } else {
                Step::file("abc")
            };
            let done = ScriptedFetcher::new([step]).fetch(request, into, progress, cancel);
            if self.silent {
                let _ = std::fs::remove_file(into.path());
            }
            done
        }
    }

    fn fill_dir(label: &str) -> nvdata_testkit::TempDir {
        nvdata_testkit::TempDir::new(label)
    }

    fn nexus_entry(id: &str, md5: Option<&str>) -> String {
        let md5 = md5.map_or_else(String::new, |m| format!(", md5 = \"{m}\""));
        format!(
            "[[mods]]\nid = \"{id}\"\nname = \"{id}\"\nsource = {{ type = \"nexus\", game = \"newvegas\", mod = 42, \
             file = 7, file_name = \"{id}.7z\", size = 3{md5} }}\n"
        )
    }

    fn list_of(mods: &str) -> ModList {
        let text = format!(
            "schema = \"raul-modlist/1\"\nid = \"t\"\nname = \"T\"\ngame = \"fnv\"\ntarget = \"vanilla\"\nplugins = \"loot\"\n{mods}"
        );
        toml::from_str(&text).expect("the synthetic list parses")
    }

    #[test]
    fn a_fetch_only_fill_succeeds_unless_a_file_failed_or_it_was_stopped_by_more_than_the_person() {
        let summary = |failed: Vec<(usize, String)>, stopped| Summary {
            done: vec![],
            by_hand: vec![(0, "page".into())],
            failed,
            stopped,
        };
        let code = |s: Option<&Summary>| {
            let mut err = Vec::new();
            (
                fetched_code(s, &mut err),
                String::from_utf8(err).expect("utf-8"),
            )
        };
        assert_eq!(code(None), (crate::OK, String::new()));
        assert_eq!(code(Some(&summary(vec![], None))).0, crate::OK);
        assert_eq!(
            code(Some(&summary(vec![], Some(Stop::Cancelled)))).0,
            crate::OK
        );
        let (c, err) = code(Some(&summary(vec![(0, "md5 differs".into())], None)));
        assert_eq!(c, crate::FOUND);
        assert!(
            err.contains("1 file(s) were not downloaded: md5 differs"),
            "{err}"
        );
        let (c, err) = code(Some(&summary(vec![], Some(Stop::PremiumEnded))));
        assert_eq!(c, crate::FOUND);
        assert!(err.contains("stopped:"), "{err}");
    }

    #[test]
    fn flags_take_a_list_and_their_values() {
        let args: Vec<String> = [
            "tiny",
            "--instance",
            "/i",
            "--profile",
            "P",
            "--downloads",
            "/d",
            "--no-install",
        ]
        .map(String::from)
        .to_vec();
        let f = parse(&args).expect("the flags parse");
        assert_eq!(f.list.as_deref(), Some("tiny"));
        assert_eq!(f.instance, Some(PathBuf::from("/i")));
        assert_eq!(f.profile.as_deref(), Some("P"));
        assert_eq!(f.downloads, Some(PathBuf::from("/d")));
        assert!(f.no_install);
    }

    #[test]
    fn json_is_a_flag_of_its_own() {
        let args = vec!["tiny".to_owned(), "--json".to_owned()];
        assert!(parse(&args).expect("parses").json);
    }

    #[test]
    fn the_document_names_each_file_by_its_state() {
        let files = vec![file("one.7z", 1), file("two.7z", 2)];
        let summary = Summary {
            done: vec![0],
            by_hand: Vec::new(),
            failed: vec![(1, "the file is damaged".into())],
            stopped: Some(Stop::PremiumEnded),
        };
        let pages = vec![Hand {
            name: "Gamma".to_owned(),
            page: Some("https://example/page".to_owned()),
            why: NO_SOURCE.to_owned(),
        }];
        let doc = fill_document("tiny", "Default", &files, Some(&summary), &pages);
        assert_eq!(doc["in_place"], serde_json::json!(["one.7z"]));
        assert_eq!(doc["failed"][0]["name"], "two.7z");
        assert_eq!(doc["by_hand"][0]["name"], "Gamma");
        assert_eq!(
            doc["stopped"],
            "Nexus no longer gives downloads to this account"
        );
        assert!(doc["install"].is_null());
    }

    #[test]
    fn a_flag_without_its_value_is_refused_by_name() {
        let args = vec!["tiny".to_owned(), "--profile".to_owned()];
        let Err(why) = parse(&args) else {
            panic!("refused")
        };
        assert_eq!(why, "--profile needs a value");
    }

    #[test]
    fn an_unknown_option_and_a_second_list_are_refused() {
        let unknown = vec!["tiny".to_owned(), "--fast".to_owned()];
        assert_eq!(
            parse(&unknown).err().as_deref(),
            Some("unknown option --fast")
        );
        let second = vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(parse(&second).err().as_deref(), Some("unexpected b"));
    }

    #[test]
    fn a_nexus_entry_with_its_size_and_md5_is_wanted() {
        let list = list_of(&nexus_entry("alpha", Some(GOOD_MD5)));
        let w = wanted_of(&list, "alpha").expect("wanted");
        assert_eq!((w.file_id, w.size, w.name.as_str()), (7, 3, "alpha.7z"));
    }

    #[test]
    fn an_entry_without_its_md5_is_wanted_by_its_size_and_a_missing_id_is_not() {
        let list = list_of(&nexus_entry("alpha", None));
        let w = wanted_of(&list, "alpha").expect("wanted by size");
        assert_eq!(w.md5, None);
        assert!(wanted_of(&list, "nope").is_none());
    }

    #[test]
    fn a_file_with_only_its_size_is_intact_when_the_size_is_right() {
        let dir = fill_dir("fill-size-only");
        let path = dir.path().join("x.7z");
        std::fs::write(&path, "abc").unwrap();
        let mut w = file("x.7z", 1);
        w.md5 = None;
        assert!(download::is_intact(&path, &w).unwrap());
        w.size = 9;
        assert!(!download::is_intact(&path, &w).unwrap());
    }

    #[test]
    fn a_manual_entry_is_not_wanted() {
        let list = list_of(
            "[[mods]]\nid = \"gamma\"\nname = \"G\"\nsource = { type = \"manual\", note = \"ask\" }\n",
        );
        assert!(wanted_of(&list, "gamma").is_none());
    }

    #[test]
    fn a_premium_queue_reports_each_file_in_place() {
        let dir = fill_dir("fill-premium");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let summary = fetch_all(
            &Api::new(vec![Ok(link())]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
        );
        assert_eq!(summary.done, vec![0]);
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "  fetching one.7z\n  in place: one.7z\n"
        );
    }

    #[test]
    fn a_free_account_queue_reports_the_page_by_hand() {
        let dir = fill_dir("fill-free");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let page = DownloadLink::NeedsPremiumOrManual {
            page: "https://www.nexusmods.com/newvegas/mods/42".into(),
        };
        let summary = fetch_all(
            &Api::new(vec![Ok(page)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
        );
        assert_eq!(summary.by_hand.len(), 1);
        assert!(
            String::from_utf8(out)
                .unwrap()
                .contains("  by hand: one.7z")
        );
    }

    #[test]
    fn a_failed_file_is_reported_with_its_reason() {
        let dir = fill_dir("fill-failed");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let summary = fetch_all(
            &Api::new(vec![Ok(link()), Ok(link()), Ok(link())]),
            &Cdn {
                silent: true,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
        );
        assert_eq!(summary.failed.len(), 1);
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains("  failed: one.7z: the file could not be checked"),
            "{text}"
        );
    }

    #[test]
    fn a_stop_is_reported_with_its_reason() {
        let dir = fill_dir("fill-stop");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, false, files.clone());
        let summary = fetch_all(
            &Api::new(vec![Err(NexusError::Unauthorized)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        report.stopped(&summary);
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains("stopped: Nexus no longer gives downloads to this account"),
            "{text}"
        );
        assert!(
            text.contains("the Nexus key no longer gets downloads; the rest is by hand"),
            "{text}"
        );
    }

    #[test]
    fn a_rate_limit_stop_is_reported_without_the_by_hand_note() {
        let summary = Summary {
            done: Vec::new(),
            by_hand: Vec::new(),
            failed: Vec::new(),
            stopped: Some(Stop::RateLimited("0 this hour".into())),
        };
        let mut out = Vec::new();
        Report::new(&mut out, false, Vec::new()).stopped(&summary);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text, "stopped: Nexus asked to slow down (0 this hour)\n");
    }

    #[test]
    fn an_event_names_its_file_in_every_state() {
        let files = vec![file("one.7z", 1)];
        assert_eq!(
            event_line(&Event::Started(0), &files).as_deref(),
            Some("  fetching one.7z")
        );
        assert_eq!(
            event_line(&Event::Done(0), &files).as_deref(),
            Some("  in place: one.7z")
        );
        assert_eq!(
            event_line(&Event::ByHand(0, "page".into()), &files).as_deref(),
            Some("  by hand: one.7z")
        );
        assert_eq!(
            event_line(&Event::Failed(0, "why".into()), &files).as_deref(),
            Some("  failed: one.7z: why")
        );
        assert_eq!(event_line(&Event::Verified(0), &files), None);
        assert_eq!(
            event_line(&Event::Retry(0, 1, "reset".into()), &files).as_deref(),
            Some("  retry 1: one.7z: reset")
        );
    }

    /// The JSON lines a report wrote, parsed.
    fn lines_of(out: &[u8]) -> Vec<serde_json::Value> {
        String::from_utf8(out.to_vec())
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).expect("each line is one JSON object"))
            .collect()
    }

    #[test]
    fn a_json_run_streams_one_event_per_line_with_its_file_and_order() {
        let dir = fill_dir("fill-stream");
        let files = vec![file("one.7z", 1), file("two.7z", 2)];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, true, files.clone());
        report.start("tiny", "Default", 2, 0);
        let summary = fetch_all(
            &Api::new(vec![Ok(link()), Err(NexusError::Unauthorized)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        report.stopped(&summary);
        let lines = lines_of(&out);
        let names: Vec<&str> = lines.iter().map(|l| l["event"].as_str().unwrap()).collect();
        assert_eq!(names[0], "start");
        assert!(names.contains(&"progress"), "{names:?}");
        assert!(names.contains(&"verified"), "{names:?}");
        assert!(names.contains(&"tally"), "{names:?}");
        let tally = lines
            .iter()
            .rev()
            .find(|l| l["event"] == "tally")
            .expect("a tally");
        assert!(tally["done"].as_u64().unwrap() >= 1, "{tally}");
        assert_eq!(tally["total"], 2);
        assert!(names.contains(&"stopped"), "{names:?}");
        assert!(lines.iter().all(|l| l["stream"] == "modlist-fill"));
        let seqs: Vec<u64> = lines.iter().map(|l| l["seq"].as_u64().unwrap()).collect();
        assert!(seqs.windows(2).all(|w| w[0] < w[1]), "{seqs:?}");
        let fetching = lines
            .iter()
            .find(|l| l["event"] == "progress" && l["phase"] == "fetching")
            .expect("a fetching progress line");
        assert_eq!(fetching["file"], "one.7z");
        assert_eq!(fetching["of"], 2);
    }

    #[test]
    fn a_rate_limit_is_a_paused_line_and_a_failed_file_names_its_reason() {
        let dir = fill_dir("fill-paused");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, true, files.clone());
        let summary = fetch_all(
            &Api::new(vec![Err(NexusError::RateLimited(RateLimit {
                hourly_remaining: Some(0),
                daily_remaining: Some(5),
            }))]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        report.stopped(&summary);
        let lines = lines_of(&out);
        assert!(lines.iter().any(|l| l["event"] == "paused"), "{lines:?}");
    }

    #[test]
    fn a_failed_file_streams_its_reason_and_a_retry_before_it() {
        let dir = fill_dir("fill-retry");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, true, files.clone());
        fetch_all(
            &Api::new(vec![Ok(link()), Ok(link()), Ok(link())]),
            &Cdn {
                silent: true,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        let lines = lines_of(&out);
        assert!(
            lines
                .iter()
                .any(|l| l["event"] == "retry" && l["attempt"] == 1)
        );
        let failed = lines
            .iter()
            .find(|l| l["event"] == "failed")
            .expect("a failed line");
        assert_eq!(failed["file"], "one.7z");
        assert!(
            failed["why"]
                .as_str()
                .unwrap()
                .contains("could not be checked")
        );
    }

    #[test]
    fn the_done_line_ends_the_stream_with_the_install() {
        let mut out = Vec::new();
        let files = vec![file("one.7z", 1)];
        let mut report = Report::new(&mut out, true, files.clone());
        let mut doc = fill_document("tiny", "Default", &files, None, &[]);
        report.json_line("done", std::mem::take(&mut doc));
        let lines = lines_of(&out);
        assert_eq!(lines.last().unwrap()["event"], "done");
    }

    #[test]
    fn a_rate_limited_answer_is_reported_as_a_stop() {
        let dir = fill_dir("fill-limit");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let limit = NexusError::RateLimited(RateLimit {
            hourly_remaining: Some(0),
            daily_remaining: Some(5),
        });
        let summary = fetch_all(
            &Api::new(vec![Err(limit)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
        );
        assert!(matches!(summary.stopped, Some(Stop::RateLimited(_))));
    }

    /// A CDN that asks the run to stop while it serves its first file, as Cancel in the window does mid-download.
    struct CancelOnFirst {
        fetched: std::sync::atomic::AtomicUsize,
        /// The stop flag the run reads ([`nvbase_jobs::cancel::enter`]), standing in for the window's request.
        stop: std::sync::Arc<AtomicBool>,
    }

    impl Fetcher for CancelOnFirst {
        fn fetch(
            &self,
            request: &FetchRequest,
            into: &mut TempFile,
            progress: &mut dyn ProgressSink,
            cancel: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            self.fetched.fetch_add(1, Ordering::SeqCst);
            self.stop.store(true, Ordering::SeqCst);
            ScriptedFetcher::new([Step::file("abc")]).fetch(request, into, progress, cancel)
        }
    }

    /// The window's Cancel asks with [`nvbase_jobs::cancel::request`] and sends no signal: the queue must read that
    /// request and start no further file (#906).
    #[test]
    fn a_cancel_during_the_first_download_starts_no_second_one() {
        // This thread's own stop flag, so the request does not reach the other tests that run beside this one.
        let flag = std::sync::Arc::new(AtomicBool::new(false));
        let _scope = nvbase_jobs::cancel::enter(flag.clone());
        let dir = fill_dir("fill-cancel-mid");
        let files = vec![file("one.7z", 1), file("two.7z", 2), file("three.7z", 3)];
        let cdn = CancelOnFirst {
            fetched: std::sync::atomic::AtomicUsize::new(0),
            stop: flag.clone(),
        };
        let mut out = Vec::new();
        let summary = fetch_all_until(
            &Api::new(vec![Ok(link()), Ok(link()), Ok(link())]),
            &cdn,
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
            &AtomicBool::new(false),
        );
        assert_eq!(
            cdn.fetched.load(Ordering::SeqCst),
            1,
            "no second file was started"
        );
        assert_eq!(summary.stopped, Some(Stop::Cancelled));
    }

    #[test]
    fn a_stop_ends_the_download_queue_before_the_next_file() {
        let dir = fill_dir("fill-cancel");
        let files = vec![file("one.7z", 1), file("two.7z", 2)];
        let mut out = Vec::new();
        let stop = AtomicBool::new(true);
        let summary = fetch_all_until(
            &Api::new(vec![]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
            &stop,
        );
        assert_eq!(summary.stopped, Some(Stop::Cancelled));
        assert_eq!(summary.done.len(), 0, "no file was fetched");
    }

    /// A Nexus API with the files of mod 7 (`files`), no mod 99, and a scripted answer for each download link.
    struct Lists {
        links: RefCell<Vec<DownloadLink>>,
        asked: std::cell::Cell<u32>,
    }

    fn entry(id: u64, name: &str, version: &str, category: &str, at: u64) -> FileEntry {
        FileEntry {
            file_id: id,
            name: name.into(),
            file_name: format!("{name}.7z"),
            version: version.into(),
            category_name: Some(category.into()),
            size_kb: Some(0),
            uploaded_timestamp: Some(at),
            md5: Some(GOOD_MD5.into()),
        }
    }

    impl NexusApi for Lists {
        fn validate(&self) -> Result<Validated, NexusError> {
            unreachable!()
        }
        fn mod_info(&self, _: &str, _: u64) -> Result<ModInfo, NexusError> {
            unreachable!()
        }
        fn file_list(&self, _: &str, mod_id: u64) -> Result<Vec<FileEntry>, NexusError> {
            self.asked.set(self.asked.get() + 1);
            if mod_id == 99 {
                return Err(NexusError::NotFound);
            }
            Ok(vec![
                entry(1, "Alpha", "1.0", "MAIN", 10),
                entry(2, "Beta", "2.0", "MAIN", 20),
                entry(3, "Gamma", "3.0", "MAIN", 30),
                entry(4, "Gamma Old", "2.9", "OLD_VERSION", 5),
            ])
        }
        fn md5_lookup(&self, _: &str, _: &str) -> Result<Vec<Md5Match>, NexusError> {
            unreachable!()
        }
        fn download_link(
            &self,
            _: &str,
            _: u64,
            _: u64,
            _: Option<&NxmGrant>,
        ) -> Result<DownloadLink, NexusError> {
            Ok(self.links.borrow_mut().remove(0))
        }
        fn rate_limit(&self) -> Option<RateLimit> {
            None
        }
    }

    fn ask_for(
        name: &str,
        mod_id: u64,
        version: Option<&str>,
        file_name: Option<&str>,
    ) -> (String, Ask) {
        (
            name.to_owned(),
            Ask {
                game: "newvegas".into(),
                mod_id,
                name: name.to_owned(),
                version: version.map(str::to_owned),
                file_name: file_name.map(str::to_owned),
                ..Ask::default()
            },
        )
    }

    #[test]
    fn three_entries_of_one_mod_each_get_their_own_file() {
        let api = Lists {
            links: RefCell::new(Vec::new()),
            asked: std::cell::Cell::new(0),
        };
        let asks = vec![
            ask_for("Pt1", 7, None, Some(&nexus_title("Alpha -7-1-0.7z", 7))),
            ask_for("Pt2", 7, None, Some(&nexus_title("Beta -7-1-0.7z", 7))),
            ask_for("Pt3", 7, None, Some(&nexus_title("Gamma -7-1-0.7z", 7))),
        ];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, false, Vec::new());
        let mut hands = Vec::new();
        let looked = look_up(&api, &asks, &mut hands, &mut report);
        let ids: Vec<u64> = looked.found.iter().map(|(_, w)| w.file_id).collect();
        assert_eq!(ids, [1, 2, 3], "{hands:?}");
        // A name no file has is said on its row, not answered with the mod's newest file.
        let lost = vec![ask_for("Pt4", 7, None, Some("Nothing"))];
        let mut hands = Vec::new();
        let looked = look_up(&api, &lost, &mut hands, &mut report);
        assert_eq!(
            looked.found,
            [] as [(String, raul_core::nexus::download::Wanted); 0]
        );
        assert!(hands[0].why.contains("no file named"), "{}", hands[0].why);
    }

    #[test]
    fn what_the_page_counts_as_to_download_is_what_the_fill_goes_to_fetch() {
        use raul_modlist::install::plan_install;
        let list = list_of(
            r#"
[[mods]]
id = "a"
name = "A"
source = { type = "nexus", game = "newvegas", mod = 83902, file_name = "Simple Maps - TTW-83902-1-0-1702026178.zip" }
[[mods]]
id = "b"
name = "B"
source = { type = "nexus", game = "newvegas", mod = 83902, file_name = "Simple Maps - TTW.zip" }
[[mods]]
id = "c"
name = "C"
source = { type = "nexus", game = "newvegas", mod = 1240, file_name = "Conelrad 640-1240-35061-1-4.zip" }
[[mods]]
id = "d"
name = "D"
source = { type = "nexus", game = "newvegas", mod = 55, file_name = "D-55-1-0.7z" }
"#,
        );
        let archives = vec![
            "Simple Maps - TTW-83902-1-0-1702026178.zip".to_owned(),
            "D-55-2-0-1700000000.7z".to_owned(),
        ];
        let shown = plan_install(&list, &[], &archives).missing.len();
        let plan = plan::plan(&list, &[], &NoResolver);
        let mut missing = split_missing(&list, &plan, None);
        let dir = fill_dir("fill-count");
        for a in &archives {
            std::fs::write(dir.path().join(a), b"abc").expect("a file");
        }
        let there = drop_downloaded(&mut missing, &list, dir.path(), dir.path());
        // one file never counts as to download and as there: the page's count is the fill's, less the files the
        // queue finds in place under their own name
        let in_place_by_name = missing
            .wanted
            .iter()
            .filter(|(_, w)| archives.iter().any(|a| a.eq_ignore_ascii_case(&w.name)))
            .count();
        let fetch = missing.wanted.len() + missing.ask.len() - in_place_by_name;
        assert_eq!(shown, fetch, "page {shown}, fill {fetch}, there {there:?}");
        assert!(!there.iter().any(|w| w == "B" || w == "C"), "{there:?}");
    }

    #[test]
    fn the_title_of_a_file_is_its_archive_name_without_the_id_version_and_extension() {
        assert_eq!(
            nexus_title("NMCs Pack Part 2 of 3 FOR NMM -43135-1-0.7z", 43135),
            "NMCs Pack Part 2 of 3 FOR NMM"
        );
        assert_eq!(nexus_title("Plain.7z", 5), "Plain.7z");
    }

    #[test]
    fn mods_with_no_file_id_are_found_through_the_api_and_downloaded_and_the_choice_is_reported() {
        let dir = fill_dir("fill-resolve");
        let api = Lists {
            links: RefCell::new(vec![link(), link(), link()]),
            asked: std::cell::Cell::new(0),
        };
        let asks = vec![
            ask_for("Alpha", 7, Some("1.0"), None),
            ask_for("Beta", 7, Some("9.9"), Some("beta.7z")),
            ask_for("Gamma", 7, None, None),
            ask_for("Lost", 99, Some("1"), None),
        ];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, false, Vec::new());
        let mut hands = Vec::new();
        let looked = look_up(&api, &asks, &mut hands, &mut report);
        assert_eq!(looked.stopped, None);
        let names: Vec<&str> = looked.found.iter().map(|(_, w)| w.name.as_str()).collect();
        assert_eq!(
            names,
            ["Alpha.7z", "Beta.7z", "Gamma.7z"],
            "by version, by name, by main file"
        );
        assert_eq!(api.asked.get(), 2, "the files of a mod are asked once");
        assert_eq!(hands.len(), 1);
        assert_eq!(hands[0].name, "Lost");
        assert!(hands[0].why.contains("no such mod"), "{}", hands[0].why);
        assert!(hands[0].page.as_deref().unwrap().contains("mods/99"));

        let files: Vec<Wanted> = looked.found.iter().map(|(_, w)| w.clone()).collect();
        report.files = files.clone();
        let summary = fetch_all(
            &api,
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        assert_eq!(summary.done.len(), 3);
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains("Alpha: chose Alpha.7z (version 1.0): it is version 1.0"),
            "{text}"
        );
        assert!(
            text.contains("Beta: chose Beta.7z (version 2.0): its file name"),
            "{text}"
        );
        assert!(
            text.contains("Gamma: chose Gamma.7z (version 3.0): took the main file"),
            "{text}"
        );
        assert!(text.contains("Lost: Nexus has no such mod"), "{text}");
    }

    #[test]
    fn a_resolved_mod_without_premium_is_left_by_hand_with_the_reason() {
        let dir = fill_dir("fill-resolve-free");
        let api = Lists {
            links: RefCell::new(vec![DownloadLink::NeedsPremiumOrManual {
                page: "https://www.nexusmods.com/newvegas/mods/7".into(),
            }]),
            asked: std::cell::Cell::new(0),
        };
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, true, Vec::new());
        let mut hands = Vec::new();
        let asks = vec![ask_for("Alpha", 7, Some("1.0"), None)];
        let looked = look_up(&api, &asks, &mut hands, &mut report);
        let files: Vec<Wanted> = looked.found.iter().map(|(_, w)| w.clone()).collect();
        report.files = files.clone();
        let summary = fetch_all(
            &api,
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        let left = premium_hands(&summary, &looked.found);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].why, NOT_PREMIUM);
        let doc = fill_document("tiny", "Default", &files, Some(&summary), &left);
        assert_eq!(doc["by_hand"][0]["why"], NOT_PREMIUM);
        let lines = lines_of(&out);
        assert!(
            lines
                .iter()
                .any(|l| l["event"] == "resolved" && l["file"] == "Alpha.7z"),
            "{lines:?}"
        );
    }

    #[test]
    fn a_used_up_request_limit_ends_the_lookup_and_leaves_the_rest_for_the_next_run() {
        struct Spent;
        impl NexusApi for Spent {
            fn validate(&self) -> Result<Validated, NexusError> {
                unreachable!()
            }
            fn mod_info(&self, _: &str, _: u64) -> Result<ModInfo, NexusError> {
                unreachable!()
            }
            fn file_list(&self, _: &str, _: u64) -> Result<Vec<FileEntry>, NexusError> {
                unreachable!("no request is made once the budget is used up")
            }
            fn md5_lookup(&self, _: &str, _: &str) -> Result<Vec<Md5Match>, NexusError> {
                unreachable!()
            }
            fn download_link(
                &self,
                _: &str,
                _: u64,
                _: u64,
                _: Option<&NxmGrant>,
            ) -> Result<DownloadLink, NexusError> {
                unreachable!()
            }
            fn rate_limit(&self) -> Option<RateLimit> {
                Some(RateLimit {
                    hourly_remaining: Some(0),
                    daily_remaining: Some(50),
                })
            }
        }
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, false, Vec::new());
        let mut hands = Vec::new();
        let asks = vec![
            ask_for("Alpha", 7, None, None),
            ask_for("Beta", 8, None, None),
        ];
        let looked = look_up(&Spent, &asks, &mut hands, &mut report);
        assert!(matches!(looked.stopped, Some(Stop::RateLimited(_))));
        assert_eq!(looked.found.len(), 0);
        assert_eq!(hands.len(), 2);
        assert!(hands[1].why.contains("run again later"), "{}", hands[1].why);
    }
}
