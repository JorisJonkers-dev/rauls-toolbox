// SPDX-License-Identifier: GPL-3.0-only

//! Getting the archives of a list: `raul modlist fetch`, and the first half of `raul modlist fill`.
//!
//! Raul downloads a file from an address that the list names together with a checksum, and from Nexus Mods with the key
//! of an account that has Premium. For every other file it names the page, and a person downloads it.

use std::path::PathBuf;

use nvbase_fetch::{Expected, FetchRequest, Url};
use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvplay_install::Platform;
use raul_core::nexus::client::{NexusApi, NexusClient, NexusError};
use raul_core::nexus::download::{self, LARGEST, Stop, part_of};
use raul_core::nexus::fetched::FetchedTransport;
use raul_core::nexus::resolve::{Ask, Miss, Seen, resolve};
use raul_modlist::archives::{Unfit, place_for, remember};
use raul_modlist::plan::{Acquire, NoResolver, State, plan as compare};
use raul_modlist::watch::{Wanted, looks_whole, want_of};
use raul_modlist::way::{Way, may_be_saved_as, page_of, way_of};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::scope::{Scope, nexus_key};
use crate::env::Env;
use crate::seams::{Fetches, Program};

/// How many pages are opened at once when the person names no number.
const PAGES: usize = 10;

const NO_KEY: &str =
    "Nexus Mods gives files only to an account with Premium, and no API key is saved";
const NO_PREMIUM: &str = "Nexus Mods gives files only to an account with Premium";

/// A file that a person gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ByHand {
    /// The name of the mod in the list.
    pub id: String,
    /// The name of its folder in an Instance.
    pub name: String,
    /// The page to open.
    pub page: Option<String>,
    /// The name of the file there.
    pub file: Option<String>,
    /// What the list says about getting it.
    pub how: Option<String>,
    /// Why Raul does not download it.
    pub why: String,
}

/// A file that Raul downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Got {
    /// The name of the mod in the list.
    pub id: String,
    /// The name of its folder in an Instance.
    pub name: String,
    /// The name of the file in the downloads folder.
    pub file: String,
}

/// A file that did not come.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NotGot {
    /// The name of the mod in the list.
    pub id: String,
    /// The name of its folder in an Instance.
    pub name: String,
    /// Why it did not.
    pub why: String,
}

/// What came of getting the archives of a list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Fetched {
    /// The downloads folder.
    pub downloads: PathBuf,
    /// The mods of the list that the Profile lacks and whose archive was there already.
    pub there: Vec<String>,
    /// What Raul downloaded. Each file was checked before it got its name.
    pub got: Vec<Got>,
    /// What a person gets.
    pub by_hand: Vec<ByHand>,
    /// What did not come.
    pub failed: Vec<NotGot>,
    /// How many pages were opened in the browser.
    pub opened: usize,
    /// Why the rest was left for a later run, when it was.
    pub paused: Option<String>,
}

/// A Mod whose archive is not there.
struct Need {
    want: Wanted,
    way: Way,
    version: Option<String>,
    how: Option<String>,
    /// A file in the downloads folder that has its name and is not it, and what differs.
    unfit: Option<String>,
}

impl Need {
    fn by_hand(&self, why: &str) -> ByHand {
        ByHand {
            id: self.want.id.clone(),
            name: self.want.name.clone(),
            page: page_of(&self.want),
            file: self.want.file_name.clone(),
            how: self.how.clone(),
            why: self.unfit.clone().unwrap_or_else(|| why.to_owned()),
        }
    }

    fn failed(&self, why: impl Into<String>) -> NotGot {
        NotGot {
            id: self.want.id.clone(),
            name: self.want.name.clone(),
            why: why.into(),
        }
    }

    fn got(&self, file: &str) -> Got {
        Got {
            id: self.want.id.clone(),
            name: self.want.name.clone(),
            file: file.to_owned(),
        }
    }
}

/// What is to be got for a list, and how.
pub(super) struct Needs {
    open: Vec<Need>,
    there: Vec<String>,
    no_file: Vec<ByHand>,
}

impl Needs {
    /// The files, as the matcher wants them.
    pub fn wanted(&self) -> Vec<Wanted> {
        self.open.iter().map(|need| need.want.clone()).collect()
    }

    /// Those of the Mods that `still` says are missing, for a person.
    pub fn by_hand(self, still: impl Fn(&str) -> bool) -> Vec<ByHand> {
        let missing = self.open.iter().filter(|need| still(&need.want.id));
        let missing = missing.map(|need| need.by_hand("it is not there yet"));
        missing.chain(self.no_file).collect()
    }
}

/// The Mods that the Profile lacks and whose archive is not in the downloads folder; only the one called `only`, when
/// one is named. A Mod that a tool makes is none of them.
pub(super) fn needs(scope: &Scope, only: Option<&str>) -> Needs {
    let compared = compare(&scope.list, &scope.present, &NoResolver);
    let mut found = Needs {
        open: Vec::new(),
        there: Vec::new(),
        no_file: Vec::new(),
    };
    for (item, entry) in compared.items.iter().zip(&scope.list.mods) {
        let made = matches!(
            item.acquire,
            Some(Acquire::Tool { .. } | Acquire::Generated { .. } | Acquire::Addon { .. })
        );
        let asked = only.is_none_or(|only| only == entry.id);
        if item.state != State::Missing || made || !asked {
            continue;
        }
        if scope.staged.chosen.contains_key(&entry.id) {
            found.there.push(entry.name.clone());
        } else if let Some(want) = want_of(entry) {
            let unfit = scope.staged.unfit.iter().find(|file| file.id == entry.id);
            found.open.push(Need {
                way: way_of(&want),
                version: entry.version.clone(),
                how: entry.how.clone(),
                unfit: unfit.map(|file| {
                    let Unfit { archive, why, .. } = file;
                    format!("`{archive}` in the downloads folder is another file: {why}")
                }),
                want,
            });
        } else {
            found.no_file.push(ByHand {
                id: entry.id.clone(),
                name: entry.name.clone(),
                page: None,
                file: None,
                how: entry.how.clone(),
                why: "the list does not say where it comes from".to_owned(),
            });
        }
    }
    found
}

/// Whether pages are opened in the browser, and how many at most.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Open(pub Option<usize>);

impl Open {
    /// What the options of a person say.
    pub fn of(open: bool, limit: Option<usize>) -> Self {
        Self(open.then(|| limit.unwrap_or(PAGES)))
    }
}

/// What Raul would do about `found`, for a plan. It asks no server.
pub(super) fn lines(
    env: &Env,
    scope: &Scope,
    found: &Needs,
    open: Open,
) -> Result<Vec<String>, Failure> {
    let key = key_of(env)?.is_some();
    let names = |wanted: fn(&Way) -> bool| {
        let needs = found.open.iter().filter(|need| wanted(&need.way));
        needs.map(|need| need.want.name.clone()).collect::<Vec<_>>()
    };
    let folder = scope.downloads.display();
    let some_of = crate::packages::some_of;
    let mut lines = Vec::new();
    let direct = names(|way| matches!(way, Way::Address { .. }));
    if !direct.is_empty() {
        lines.push(format!(
            "download {} from the addresses in the list into {folder}: {}",
            crate::instance::plural(direct.len(), "file"),
            some_of(&direct)
        ));
    }
    let nexus = names(|way| matches!(way, Way::Nexus { .. }));
    if key && !nexus.is_empty() {
        lines.push(format!(
            "download {} from Nexus Mods into {folder}, when your account has Premium: {}",
            crate::instance::plural(nexus.len(), "file"),
            some_of(&nexus)
        ));
    }
    let by_hand = found.open.len() - direct.len() > 0;
    if let (Some(limit), true) = (open.0, by_hand) {
        lines.push(format!(
            "open the pages of the files that you get yourself in the browser, {limit} at most"
        ));
    }
    Ok(lines)
}

fn key_of(env: &Env) -> Result<Option<raul_core::nexus::Secret>, Failure> {
    nexus_key(env).map_err(|error| nvmod_api::uniform::failure_of(&error))
}

/// Gets what `found` names. What is got stays when the run is stopped; the token then says so.
pub(super) fn get(
    env: &Env,
    scope: &Scope,
    found: Needs,
    open: Open,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<Fetched, Failure> {
    // The parts of `raul-core` obey the token of the run that this thread works for.
    let _scope = cancel.scope();
    let mut done = Fetched {
        downloads: scope.downloads.clone(),
        there: found.there,
        by_hand: found.no_file,
        ..Fetched::default()
    };
    let mut nexus = Vec::new();
    let total = found.open.len() as u64;
    let mut at = 0;
    for need in found.open {
        match &need.way {
            Way::Person => done
                .by_hand
                .push(need.by_hand("Raul may not download it from there")),
            Way::Nexus { .. } => nexus.push(need),
            Way::Address { url, name, sha256 } => {
                if cancel.is_cancelled() {
                    return Ok(done);
                }
                progress.report(&Event::new(
                    format!("getting {}", need.want.name),
                    at,
                    total,
                ));
                at += 1;
                match address(env.fetcher()?, scope, (url, name, sha256), progress, cancel) {
                    Ok(()) => done.got.push(need.got(name)),
                    Err(_) if cancel.is_cancelled() => return Ok(done),
                    Err(why) => done.failed.push(need.failed(why)),
                }
            }
        }
    }
    match key_of(env)? {
        _ if nexus.is_empty() => {}
        None => done
            .by_hand
            .extend(nexus.iter().map(|need| need.by_hand(NO_KEY))),
        Some(key) => {
            let fetcher = env.fetcher()?;
            let transport = FetchedTransport::new(fetcher);
            let api = NexusClient::new(transport, key, env!("CARGO_PKG_VERSION"));
            from_nexus(&api, fetcher, scope, &nexus, &mut done, (progress, cancel));
        }
    }
    // In the order of the list, so a person goes through it from the top.
    let place = |id: &str| scope.list.mods.iter().position(|entry| entry.id == id);
    done.by_hand.sort_by_key(|need| place(&need.id));
    if let (Some(limit), false) = (open.0, cancel.is_cancelled()) {
        done.opened = open_pages(env, &done.by_hand, limit, cancel)?;
    }
    Ok(done)
}

/// Downloads a file from an address of the list. It gets its name only with the checksum that the list says.
fn address(
    fetcher: &dyn Fetches,
    scope: &Scope,
    (url, name, sha256): (&str, &str, &str),
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<(), String> {
    let url: Url = url.parse().map_err(|error| format!("{error}"))?;
    let sha256 = sha256.parse().map_err(|error| format!("{error}"))?;
    let place = place_for(&scope.downloads, name)?;
    let mut into = part_of(&place).map_err(|error| error.to_string())?;
    let request = FetchRequest::new(url, LARGEST);
    fetcher
        .fetch(&request, &mut into, progress, cancel)
        .map_err(|error| error.to_string())?;
    if !looks_whole(into.path()) {
        return Err("what came is no archive, so it was not kept".to_owned());
    }
    into.accept(Expected::Sha256(sha256), &place)
        .map_err(|error| format!("{error}. The list means another file, so it was not kept"))
}

/// Downloads the files of `needs` from Nexus Mods. Those that it does not give are for the person.
fn from_nexus(
    api: &dyn NexusApi,
    fetcher: &dyn Fetches,
    scope: &Scope,
    needs: &[Need],
    done: &mut Fetched,
    (progress, cancel): (&mut dyn ProgressSink, &CancelToken),
) {
    let all_by_hand = |done: &mut Fetched, why: &str| {
        done.by_hand
            .extend(needs.iter().map(|need| need.by_hand(why)));
    };
    progress.report(&Event::new("asking Nexus Mods about your account", 0, 0));
    match api.validate() {
        Ok(account) if account.is_premium => {}
        Ok(_) => return all_by_hand(done, NO_PREMIUM),
        Err(NexusError::Unauthorized) => {
            return all_by_hand(
                done,
                "Nexus Mods does not accept your API key; `raul account nexus-key set` saves another",
            );
        }
        Err(error) => {
            done.paused = Some(error.to_string());
            return all_by_hand(done, "Nexus Mods could not be asked");
        }
    }
    let mut seen = Seen::new();
    let (mut asked, mut files) = (Vec::new(), Vec::new());
    for (at, need) in needs.iter().enumerate() {
        if cancel.is_cancelled() {
            return;
        }
        progress.report(&Event::new(
            format!("finding the file of {}", need.want.name),
            at as u64,
            needs.len() as u64,
        ));
        match file_of(api, need, &mut seen) {
            Ok(file) if !may_be_saved_as(&file.name) => {
                done.failed.push(need.failed(format!(
                    "Nexus Mods calls its file `{}`, which is no name of an archive",
                    file.name.escape_debug()
                )));
            }
            Ok(file) => match place_for(&scope.downloads, &file.name) {
                Ok(_) => {
                    asked.push(need);
                    files.push(file);
                }
                Err(why) => done.failed.push(need.failed(why)),
            },
            Err(Miss::ByHand(why)) => done.by_hand.push(need.by_hand(&why)),
            Err(Miss::Stop(why)) => {
                done.paused = Some(why.to_string());
                break;
            }
        }
    }
    let total = files.len() as u64;
    let summary = download::run(
        api,
        fetcher,
        &files,
        &scope.downloads,
        &cancel.flag(),
        |event| {
            if let download::Event::Started(at) = event {
                let label = format!("getting {}", asked[at].want.name);
                progress.report(&Event::new(label, at as u64, total));
            }
        },
    );
    for at in summary.done {
        let (need, file) = (asked[at], &files[at]);
        // The list cannot name this file. Without the note a later run may not know it, and gets it again.
        let unnamed = need.want.file_name.is_none() && need.want.md5.is_none();
        if unnamed && let Some(place) = download::place(&scope.downloads, file) {
            let _ = remember(&scope.root, &scope.list.id, &need.want.id, &place);
        }
        done.got.push(need.got(&file.name));
    }
    let by_hand = summary.by_hand.iter();
    done.by_hand
        .extend(by_hand.map(|(at, _)| asked[*at].by_hand(NO_PREMIUM)));
    let failed = summary.failed.into_iter();
    done.failed
        .extend(failed.map(|(at, why)| asked[at].failed(why)));
    match summary.stopped {
        None | Some(Stop::Cancelled) => {}
        Some(why) => done.paused = Some(why.to_string()),
    }
}

/// The file on Nexus Mods that `need` means. Nexus is asked only when the list does not say it all.
fn file_of(api: &dyn NexusApi, need: &Need, seen: &mut Seen) -> Result<download::Wanted, Miss> {
    let Way::Nexus {
        game,
        mod_id,
        file_id,
        file_name,
    } = &need.way
    else {
        return Err(Miss::ByHand("it is not on Nexus Mods".to_owned()));
    };
    let want = &need.want;
    if let (Some(file_id), Some(name), Some(size)) = (*file_id, file_name, want.size) {
        return Ok(download::Wanted {
            game: game.clone(),
            mod_id: *mod_id,
            file_id,
            name: name.clone(),
            size,
            size_approx: false,
            md5: want.md5.clone(),
        });
    }
    let ask = Ask {
        game: game.clone(),
        mod_id: *mod_id,
        name: want.name.clone(),
        file_id: *file_id,
        file_name: file_name.clone(),
        version: need.version.clone(),
        uploaded: want.uploaded,
        size: want.size,
        md5: want.md5.clone(),
    };
    resolve(api, &ask, seen).map(|found| found.wanted)
}

/// Opens the first `limit` pages in the browser of the person, and returns how many.
fn open_pages(
    env: &Env,
    by_hand: &[ByHand],
    limit: usize,
    cancel: &CancelToken,
) -> Result<usize, Failure> {
    let platform = env.places.as_ref().map(|places| places.platform);
    let (file, first) = match platform {
        Some(Platform::Windows) => ("rundll32", Some("url.dll,FileProtocolHandler")),
        Some(Platform::MacOs) => ("open", None),
        Some(Platform::Linux) => ("xdg-open", None),
        None => return Err(Failure::refused("this program opens no pages")),
    };
    let programs = env.programs()?;
    let mut opened = 0;
    for page in by_hand
        .iter()
        .filter_map(|need| need.page.as_deref())
        .take(limit)
    {
        let program = Program {
            name: "the browser".to_owned(),
            file: file.into(),
            args: first.into_iter().chain([page]).map(Into::into).collect(),
            whole_env: true,
            ..Program::default()
        };
        match programs.run(&program, &mut |_| {}, cancel) {
            Outcome::Completed(0) => opened += 1,
            Outcome::Cancelled => break,
            // The pages are in the answer, so a browser that does not open costs nothing.
            Outcome::Completed(_) | Outcome::Failed(_) => {}
        }
    }
    Ok(opened)
}

/// What came of it, for a person. `list` is the list, as the commands name it.
pub(super) fn text(done: &Fetched, list: &str) -> String {
    let mut lines = Vec::new();
    let folder = done.downloads.display();
    if !done.got.is_empty() {
        lines.push(format!(
            "{} came into {folder}:",
            crate::instance::plural(done.got.len(), "file")
        ));
        lines.extend(
            done.got
                .iter()
                .map(|got| format!("  {}: {}", got.name, got.file)),
        );
    }
    if !done.there.is_empty() {
        let verb = if done.there.len() == 1 { "was" } else { "were" };
        lines.push(format!(
            "{} {verb} in {folder} already",
            crate::instance::plural(done.there.len(), "file")
        ));
    }
    if !done.failed.is_empty() {
        lines.push(format!(
            "{} did not come:",
            crate::instance::plural(done.failed.len(), "file")
        ));
        lines.extend(
            done.failed
                .iter()
                .map(|need| format!("  {}: {}", need.name, need.why)),
        );
    }
    if let Some(why) = &done.paused {
        lines.push(format!(
            "stopped before the end: {why}. What came stays; run the command again later and it goes on"
        ));
    }
    if !done.by_hand.is_empty() {
        let verb = if done.by_hand.len() == 1 { "is" } else { "are" };
        lines.push(format!(
            "{} {verb} for you to get. `raul modlist watch {list}` takes {} over when {} in your downloads:",
            crate::instance::plural(done.by_hand.len(), "file"),
            if done.by_hand.len() == 1 { "it" } else { "them" },
            if done.by_hand.len() == 1 {
                "it is"
            } else {
                "they are"
            }
        ));
        for need in &done.by_hand {
            let page = need.page.as_deref().unwrap_or("no page is known");
            let file = need.file.as_ref().map(|file| format!(", the file {file}"));
            lines.push(format!(
                "  {}: {page}{} ({})",
                need.name,
                file.unwrap_or_default(),
                need.why
            ));
            lines.extend(need.how.iter().map(|how| format!("      {how}")));
        }
    }
    if done.opened > 0 {
        let verb = if done.opened == 1 { "is" } else { "are" };
        lines.push(format!(
            "{} {verb} open in the browser",
            crate::instance::plural(done.opened, "page")
        ));
    }
    if lines.is_empty() {
        lines.push("nothing is missing".to_owned());
    }
    lines.join("\n")
}
