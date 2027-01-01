// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist watch`: the archives that a person downloads, taken over as they come.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict as Judged};
use raul_modlist::archives::{copy_in, files_in};
use raul_modlist::matcher::NoLookup;
use raul_modlist::store::{HashCache, cache_path};
use raul_modlist::watch::{Candidate, Entry, Poller, Verdict, Wanted, browser_folders, classify};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::get::{ByHand, Got, NotGot, needs};
use super::scope::{Scope, scope_of};
use super::{PAGE, completed, names_scope, with_list};
use crate::env::Env;
use crate::instance::WITH_PATHS;
use crate::on_instance::on_instance;

/// How long the watch waits between two looks, in steps that a stop can end.
const PAUSE: (u32, Duration) = (20, Duration::from_millis(100));

/// What `modlist watch` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct WatchRequest {
    /// The name of the list, as `raul modlist list` shows it.
    pub list: Option<String>,
    /// A file with the list, in the place of its name.
    pub file: Option<PathBuf>,
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Another downloads folder than `downloads` of the Instance. The archives are copied into it.
    pub downloads: Option<PathBuf>,
    /// Look in this folder too, besides those of your browser.
    pub also: Vec<PathBuf>,
    /// Take what is there now, and stop.
    pub once: bool,
    /// Take what is there already too, not only what comes from now on.
    pub scan_existing: bool,
}

names_scope!(WatchRequest);

/// The archives that were taken over, and what is still missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListWatched {
    /// The name of the list.
    pub list: String,
    /// The words that name the list in another command.
    #[serde(skip)]
    pub called: String,
    /// The Profile.
    pub profile: String,
    /// The downloads folder that the archives were copied into.
    pub downloads: PathBuf,
    /// The folders that were watched.
    pub folders: Vec<PathBuf>,
    /// The archives that were taken over.
    pub got: Vec<Got>,
    /// Files that look like an archive of the list and were not taken, and why.
    pub refused: Vec<NotGot>,
    /// What is still missing.
    pub waiting: Vec<ByHand>,
}

/// What a watch has seen so far.
struct Watch<'a> {
    scope: &'a Scope,
    folders: &'a [PathBuf],
    wanted: Vec<Wanted>,
    cache: HashCache,
    got: Vec<Got>,
    refused: Vec<NotGot>,
}

impl Watch<'_> {
    /// Looks into the folders until all is there, the person stops it, or once. `pause` waits between two looks.
    fn run(
        &mut self,
        (once, existing): (bool, bool),
        pause: &mut dyn FnMut(),
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> std::io::Result<()> {
        let mut poller = Poller::new();
        if !once && !existing {
            for folder in self.folders {
                poller.baseline(&files_in(folder)?);
            }
        }
        while !self.wanted.is_empty() && !cancel.is_cancelled() {
            progress.report(&Event::new(
                format!(
                    "waiting for {}; Ctrl-C ends it",
                    crate::instance::plural(self.wanted.len(), "file")
                ),
                self.got.len() as u64,
                (self.got.len() + self.wanted.len()) as u64,
            ));
            for folder in self.folders {
                let files = files_in(folder)?;
                let ready = if once {
                    poller.take_all(&files)
                } else {
                    poller.poll(&files)
                };
                for file in ready {
                    self.take(&file);
                }
            }
            if once {
                break;
            }
            pause();
        }
        Ok(())
    }

    /// Copies `file` into the downloads folder when the list wants it. The file of the person stays.
    fn take(&mut self, file: &Entry) {
        let seen = Candidate {
            name: file.name(),
            size: file.size,
        };
        let mut hash = || self.cache.md5_of(&file.path).ok();
        let (id, why) = match classify(&seen, &self.wanted, &mut hash, &NoLookup) {
            Verdict::Unmatched => return,
            Verdict::Rejected { id, why } => (id, Some(why)),
            Verdict::Match { id, .. } => (id, None),
        };
        let Some(at) = self.wanted.iter().position(|want| want.id == id) else {
            return;
        };
        let want = &self.wanted[at];
        // The name of the list, so an install finds the file whatever the browser called it.
        let name = want.file_name.clone().unwrap_or_else(|| seen.name.clone());
        let taken = match why {
            Some(why) => Err(why),
            None => copy_in(&file.path, &self.scope.downloads, &name, want),
        };
        match taken {
            Ok(_) => {
                self.got.push(Got {
                    id,
                    name: want.name.clone(),
                    file: name,
                });
                self.wanted.remove(at);
            }
            Err(why) => self.refused.push(NotGot {
                id,
                name: want.name.clone(),
                why: format!("`{}` was not taken: {why}", seen.name),
            }),
        }
    }
}

/// The folders to watch. The downloads folder of the Instance is none of them: what is in it is there already.
fn folders(env: &Env, scope: &Scope, request: &WatchRequest) -> Result<Vec<PathBuf>, Failure> {
    let home = env.places.as_ref().map(|places| &places.home);
    // An empty one means that the home folder is not known.
    let home = home.filter(|home| !home.as_os_str().is_empty());
    let mut folders = home.map_or_else(Vec::new, |home| browser_folders(home));
    // One folder can have two names, through a link.
    let same = |one: &Path, other: &Path| match (one.canonicalize(), other.canonicalize()) {
        (Ok(one), Ok(other)) => one == other,
        _ => one == other,
    };
    for folder in &request.also {
        if !folders.iter().any(|known| same(known, folder)) {
            folders.push(folder.clone());
        }
    }
    folders.retain(|folder| !same(folder, &scope.downloads));
    if let Some(folder) = folders.iter().find(|folder| !folder.is_dir()) {
        return Err(Failure::refused(format!(
            "{} is no folder",
            folder.display()
        )));
    }
    if folders.is_empty() {
        return Err(Failure::refused(
            "no downloads folder of a browser was found. Name the folder with --also",
        ));
    }
    Ok(folders)
}

fn plan(env: &Env, scope: &Scope, request: &WatchRequest) -> Result<Vec<String>, Failure> {
    let wanted = needs(scope, None).wanted().len();
    if wanted == 0 {
        return Ok(Vec::new());
    }
    let folders = folders(env, scope, request)?;
    let shown = folders.iter().map(|folder| folder.display().to_string());
    let when = match (request.once, request.scan_existing) {
        (true, _) => "when they are in",
        (false, true) => "when they are in or come into",
        (false, false) => "as they come into",
    };
    let old = if request.once || request.scan_existing {
        ""
    } else {
        ". A file that is there already is left out; --scan-existing takes it too"
    };
    Ok(vec![format!(
        "copy the {} missing into {} {when} {}{old}",
        crate::instance::plural(wanted, "file"),
        scope.downloads.display(),
        shown.collect::<Vec<_>>().join(" and ")
    )])
}

fn watched(
    env: &Env,
    scope: Scope,
    request: &WatchRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<ListWatched, Failure> {
    let found = needs(&scope, None);
    let folders = if found.wanted().is_empty() {
        Vec::new()
    } else {
        folders(env, &scope, request)?
    };
    let mut watch = Watch {
        scope: &scope,
        folders: &folders,
        wanted: found.wanted(),
        cache: HashCache::load(&cache_path(&scope.root)),
        got: Vec::new(),
        refused: Vec::new(),
    };
    let mut pause = || {
        for _ in 0..PAUSE.0 {
            if cancel.is_cancelled() {
                return;
            }
            std::thread::sleep(PAUSE.1);
        }
    };
    let how = (request.once, request.scan_existing);
    let ended = watch.run(how, &mut pause, progress, cancel);
    // Without the cache the next look is slower, and nothing else.
    let _ = watch.cache.save();
    ended.map_err(|error| Failure::failed(format!("a folder cannot be read: {error}")))?;
    let Watch { got, refused, .. } = watch;
    let waiting = found.by_hand(|id| !got.iter().any(|got| got.id == id));
    Ok(ListWatched {
        list: scope.list.id,
        called: scope.called,
        profile: scope.profile,
        downloads: scope.downloads,
        folders,
        got,
        refused,
        waiting,
    })
}

fn text(done: &ListWatched) -> String {
    let mut lines = Vec::new();
    for got in &done.got {
        lines.push(format!(
            "{}: {} is in the downloads folder now",
            got.name, got.file
        ));
    }
    lines.extend(
        done.refused
            .iter()
            .map(|file| format!("{}: {}", file.name, file.why)),
    );
    if done.waiting.is_empty() {
        lines.push(format!(
            "every archive of `{}` that the Profile `{}` lacks is there",
            done.list, done.profile
        ));
    } else {
        let names: Vec<String> = done.waiting.iter().map(|need| need.name.clone()).collect();
        let verb = if names.len() == 1 { "is" } else { "are" };
        lines.push(format!(
            "{} {verb} still missing: {}. `raul modlist fetch {}` says where each one is",
            crate::instance::plural(names.len(), "file"),
            crate::packages::some_of(&names),
            done.called
        ));
    }
    lines.join("\n")
}

/// `modlist watch`.
pub(super) fn watch(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<WatchRequest, ListWatched>(
        &["modlist", "watch"],
        "Take over the archives of a Mod list as you download them.",
        "Watches the downloads folder of your browser and copies each archive that the list names and the Profile lacks \
         into the downloads folder of the Instance. An archive is known by its checksum, its name, the number of its page \
         or its size; one that differs from what the list says is not taken, and the command says why (exit code 1). Your \
         own file stays where it is. It ends when nothing is missing any more, or with Ctrl-C; --once takes what is there \
         now and ends. It shows what it would do and asks first; --yes does not ask and --dry-run only shows. It installs \
         nothing.",
        PAGE,
    ))
    .path_param("downloads")
    .path_param("also")
    .param_faces("downloads", WITH_PATHS)
    .param_faces("also", WITH_PATHS)
    .changes(true)
    .report(true)
    .finish()?;
    let (planning, watching) = (env.clone(), env.clone());
    on_instance(
        env,
        spec,
        move |instance, request: &WatchRequest, progress, cancel| {
            let folder: &Path = &instance.folder;
            let scope = completed!(scope_of(&planning, folder, request, None, progress, cancel));
            Outcome::from_result(plan(&planning, &scope, request).map(|changes| Planned {
                data: changes.clone(),
                changes,
            }))
        },
        move |instance, request: WatchRequest, _: Vec<String>, progress, cancel| {
            let folder: &Path = &instance.folder;
            let scope = completed!(scope_of(
                &watching, folder, &request, None, progress, cancel
            ));
            Outcome::from_result(watched(&watching, scope, &request, progress, cancel))
        },
        text,
        |done| {
            if done.refused.is_empty() {
                Judged::Clean
            } else {
                Judged::Problem
            }
        },
    )
}
