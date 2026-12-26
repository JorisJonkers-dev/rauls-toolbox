// SPDX-License-Identifier: GPL-3.0-only

//! `raul account login`, `status`, `renew` and `logout`: the store account that shows that the player owns the games.
//!
//! The work is in `raul-store`, and whether a record allows a start is for `nvplay-ownership` to say, which the engine asks
//! as well. What is here is what an Instance needs of that, and what the player reads.

use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvplay_contract::game::{Game, Played};
use nvplay_ownership::{DEFAULT_OFFLINE_SECONDS, Invalid, NOTICE_SECONDS, Ownership, Store};
use raul_job::{ChangingEntry, Entry, Face, Faces, Job, JobSpec, Planned, SpecError, Verdict};
use raul_store::{Desk, RecordFile, Records as _, StoreError, Way, name};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::PERSON;
use super::asking::{Answers, Asking, Lines, of_window};
use super::copies::{Copy, copies};
use crate::env::Env;
use crate::family::Family;
use crate::instance::clean;
use crate::packages::when;
use crate::seams::Stores;

const PAGE: &str = "store-sign-in";

/// Every store, in the order in which the player reads them.
const STORES: [Store; 2] = [Store::Steam, Store::Gog];

/// What `account login` is asked. The name, the password and the code are no parameters: a request may be kept and shown.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LoginRequest {
    /// Sign in to Steam.
    pub steam: bool,
    /// Sign in to GOG.
    pub gog: bool,
    /// With the name and the password of the account, for Steam only. Without it Steam shows a QR code.
    pub password: bool,
}

/// What `account logout` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LogoutRequest {
    /// Sign out of Steam.
    pub steam: bool,
    /// Sign out of GOG.
    pub gog: bool,
}

/// What `account status` is asked: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct AccountStatusRequest {}

/// What `account renew` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct RenewRequest {
    /// Only when the last check is more than a week old.
    pub if_due: bool,
}

/// What a store said about the account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct StoreCheck {
    /// The games that the account owns.
    pub games: Vec<Game>,
    /// When it was asked, in seconds since 1970.
    pub checked_at: u64,
    /// Until when that counts, in seconds since 1970.
    pub valid_until: u64,
}

/// Whether the engine starts an Instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct InstanceOwned {
    /// The name of the Instance.
    pub instance: String,
    /// The games that an account has to own for it. Two with Tale of Two Wastelands.
    pub needs: Vec<Game>,
    /// Until when it starts, in seconds since 1970. None when it does not.
    pub valid_until: Option<u64>,
    /// Why it does not start.
    pub why: Option<String>,
}

/// What came of `account login`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SignedIn {
    /// The store.
    pub store: Store,
    /// What it said.
    #[serde(flatten)]
    pub check: StoreCheck,
    /// What that means for each Instance.
    pub instances: Vec<InstanceOwned>,
}

/// One store in `account status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct StoreStatus {
    /// The store.
    pub store: Store,
    /// Whether Raul can ask it again without the player.
    pub signed_in: bool,
    /// The last check of it that still counts for something.
    pub check: Option<StoreCheck>,
    /// Why the last check did not work, or why nobody can say whether somebody is signed in.
    pub problem: Option<String>,
}

/// What came of `account status` and of `account renew`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct AccountStatus {
    /// The stores.
    pub stores: Vec<StoreStatus>,
    /// The Instances.
    pub instances: Vec<InstanceOwned>,
    /// Whether it is time to check again. Raul does that by itself.
    pub due: bool,
    /// A notice when the check of an Instance ends within a week.
    pub notice: Option<String>,
}

/// What `account logout` is about to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SigningOut {
    store: Store,
    signed_in: bool,
    is_checked: bool,
}

/// What came of `account logout`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SignedOut {
    /// The store.
    pub store: Store,
    /// Whether somebody was signed in.
    pub was_signed_in: bool,
    /// Whether the store ended the session as well. Raul has it no more in any case.
    pub ended_at_store: bool,
}

/// The day of `seconds` after the start of 1970, in UTC.
fn day(seconds: u64) -> String {
    let at = when(seconds.saturating_mul(1000));
    at.split(' ').next().unwrap_or(&at).to_owned()
}

/// `games` in a sentence.
fn titles(games: &[Game]) -> String {
    let titles: Vec<_> = games
        .iter()
        .map(|&game| Played::with(game, &[]).name)
        .collect();
    titles.join(" and ")
}

fn owns(games: &[Game]) -> String {
    if games.is_empty() {
        format!(
            "owns neither {}",
            titles(&Game::ALL).replace(" and ", " nor ")
        )
    } else {
        format!("owns {}", titles(games))
    }
}

/// What a player can do whose store does not name a game that they can play there.
const SHARED: &str =
    "A game that your family shares with you counts once you have started it in Steam";

impl InstanceOwned {
    fn line(&self) -> String {
        match (&self.valid_until, &self.why) {
            (Some(until), _) => format!("`{}` starts until {}", self.instance, day(*until)),
            (None, why) => format!(
                "`{}` does not start: {}",
                self.instance,
                why.as_deref().unwrap_or("nobody knows why")
            ),
        }
    }
}

fn instance_lines(instances: &[InstanceOwned]) -> Vec<String> {
    if instances.is_empty() {
        let none = "Raul knows no copy of a game yet. Make an Instance with `raul setup`, then `raul account renew`";
        return vec![none.to_owned()];
    }
    instances.iter().map(InstanceOwned::line).collect()
}

fn all_start(instances: &[InstanceOwned]) -> bool {
    instances
        .iter()
        .all(|instance| instance.valid_until.is_some())
}

impl SignedIn {
    fn text(&self) -> String {
        let store = name(self.store);
        let mut lines = vec![format!(
            "you are signed in to {store}, and this account {}",
            owns(&self.check.games)
        )];
        if self.store == Store::Steam && self.check.games.len() < Game::ALL.len() {
            lines.push(SHARED.to_owned());
        }
        lines.extend(instance_lines(&self.instances));
        lines.join("\n")
    }

    fn verdict(&self) -> Verdict {
        if self.check.games.is_empty() || !all_start(&self.instances) {
            Verdict::Problem
        } else {
            Verdict::Clean
        }
    }
}

impl AccountStatus {
    fn text(&self) -> String {
        let store = |status: &StoreStatus| {
            let signed = if status.signed_in {
                "signed in"
            } else {
                "not signed in"
            };
            let check = status.check.as_ref().map_or(String::new(), |check| {
                format!(
                    "; on {} the account {}",
                    day(check.checked_at),
                    owns(&check.games).replacen("owns", "owned", 1)
                )
            });
            let problem = status.problem.as_ref();
            let problem = problem.map_or(String::new(), |why| format!("\n  {why}"));
            format!("{}: {signed}{check}{problem}", name(status.store))
        };
        let mut lines: Vec<_> = self.stores.iter().map(store).collect();
        lines.extend(instance_lines(&self.instances));
        lines.extend(self.notice.clone());
        if self.stores.iter().all(|store| !store.signed_in) {
            lines.push("sign in with `raul account login --steam` or `--gog`".to_owned());
        }
        lines.join("\n")
    }

    fn verdict(&self) -> Verdict {
        let is_good = |store: &StoreStatus| store.problem.is_none();
        let signed_in = self.stores.iter().any(|store| store.signed_in);
        if all_start(&self.instances)
            && self.stores.iter().all(is_good)
            && (signed_in || !self.instances.is_empty())
        {
            Verdict::Clean
        } else {
            Verdict::Problem
        }
    }
}

impl SignedOut {
    fn text(&self) -> String {
        let store = name(self.store);
        if !self.was_signed_in {
            return format!(
                "nobody was signed in to {store}. An earlier check of it is gone as well"
            );
        }
        let there = if self.ended_at_store {
            String::new()
        } else {
            format!(
                ". {store} did not end the session itself: you can do that on the page of your account there"
            )
        };
        format!(
            "you are signed out of {store}, and its session is removed from this machine{there}"
        )
    }
}

/// The stores of this machine, where the record is, and what the Instances use.
struct Counter<'a> {
    stores: &'a dyn Stores,
    records: RecordFile,
    copies: Vec<Copy>,
}

impl<'a> Counter<'a> {
    fn of(env: &'a Env) -> Result<Self, Failure> {
        let data = env.data.as_ref().ok_or_else(|| {
            Failure::refused("this machine has no folder where Raul can keep the record of a check")
        })?;
        Ok(Self {
            stores: env.stores()?,
            records: RecordFile::at(data.join("ownership.json")),
            copies: copies(env),
        })
    }

    fn now(&self) -> u64 {
        u64::try_from(self.stores.clock().now_secs()).unwrap_or(0)
    }

    fn at_the_desk<T>(&self, store: Store, work: impl FnOnce(&Desk<'_, RecordFile>) -> T) -> T {
        let mut folders: Vec<_> = self
            .copies
            .iter()
            .filter_map(|copy| copy.folder.clone().ok())
            .collect();
        folders.sort_unstable();
        folders.dedup();
        work(&Desk {
            store: self.stores.game_store(store),
            session: self.stores.session(store),
            salt: self.stores.salt(),
            records: &self.records,
            folders: &folders,
            clock: self.stores.clock(),
        })
    }

    /// What the rule of the engine says to each Instance.
    fn instances(&self, ownership: &Ownership) -> Vec<InstanceOwned> {
        let now = self.now();
        let of = |copy: &Copy| {
            let allowed = copy.folder.clone().and_then(|folder| {
                let allowed = ownership.allows(now, &folder, &copy.needs);
                allowed.map_err(|why| match why {
                    Invalid::GameNotOwned => format!("{why} ({})", missing(ownership, copy)),
                    why => why.to_string(),
                })
            });
            InstanceOwned {
                instance: copy.instance.clone(),
                needs: copy.needs.clone(),
                valid_until: allowed.as_ref().ok().copied(),
                why: allowed.err(),
            }
        };
        self.copies.iter().map(of).collect()
    }

    fn status(&self) -> AccountStatus {
        let (ownership, unread) = match self.records.read() {
            Ok(ownership) => (ownership, None),
            Err(error) => (Ownership::default(), Some(error)),
        };
        let store = |store: Store| {
            let kept = self.stores.session(store).get();
            let mut records = ownership.records.iter();
            let record = records.find(|record| record.store == store);
            let failed = kept.as_ref().err().map(ToString::to_string);
            StoreStatus {
                store,
                signed_in: matches!(kept, Ok(Some(_))),
                check: record.map(|record| StoreCheck {
                    games: record.games.clone(),
                    checked_at: record.checked_at,
                    valid_until: record.ends(),
                }),
                problem: failed.or_else(|| unread.as_ref().map(|error| error.text(store))),
            }
        };
        let instances = self.instances(&ownership);
        AccountStatus {
            stores: STORES.map(store).to_vec(),
            due: ownership.is_due(self.now()),
            notice: self.notice(&ownership),
            instances,
        }
    }

    /// What the player reads in the last week of a check.
    fn notice(&self, ownership: &Ownership) -> Option<String> {
        let now = self.now();
        let end = |copy: &Copy| {
            let folder = copy.folder.as_ref().ok()?;
            ownership.allows(now, folder, &copy.needs).ok()
        };
        let first = self.copies.iter().filter_map(end).min()?;
        (first.saturating_sub(now) <= NOTICE_SECONDS).then(|| {
            format!(
                "Raul could not check for a while that you own the game. The engine starts it until {}. Go online and \
                 run `raul account renew` before that day",
                day(first)
            )
        })
    }
}

/// Which games of `copy` no account owns that was checked.
fn missing(ownership: &Ownership, copy: &Copy) -> String {
    let is_owned = |game: &Game| {
        ownership
            .records
            .iter()
            .any(|record| record.games.contains(game))
    };
    let missing: Vec<_> = copy
        .needs
        .iter()
        .copied()
        .filter(|game| !is_owned(game))
        .collect();
    titles(&missing)
}

/// The one store that is asked for.
fn one(steam: bool, gog: bool) -> Result<Store, Failure> {
    match (steam, gog) {
        (true, false) => Ok(Store::Steam),
        (false, true) => Ok(Store::Gog),
        _ => Err(Failure::invalid("name one store: --steam or --gog")),
    }
}

/// How a job ends that `store` ended with `error`.
fn ended<T>(error: &StoreError, store: Store) -> Outcome<T, Failure> {
    let text = error.text(store);
    match error {
        StoreError::Stopped => Outcome::Cancelled,
        StoreError::NoPassword => Outcome::Failed(Failure::invalid(text)),
        StoreError::NoConnection(_) | StoreError::Unexpected(_) | StoreError::NotKept(_) => {
            Outcome::Failed(Failure::failed(text))
        }
        _ => Outcome::Failed(Failure::refused(text)),
    }
}

fn login(
    env: &Env,
    request: &LoginRequest,
    lines: Lines,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<SignedIn, Failure> {
    let ready = one(request.steam, request.gog).and_then(|store| Ok((store, Counter::of(env)?)));
    let (store, counter) = match ready {
        Ok(ready) => ready,
        Err(failure) => return Outcome::Failed(failure),
    };
    let way = if request.password {
        Way::Password
    } else {
        Way::Usual
    };
    let mut player = Asking {
        store,
        lines,
        progress,
        cancel,
        hidden: false,
    };
    let checked = counter.at_the_desk(store, |desk| desk.sign_in(way, &mut player, cancel));
    let ownership = counter.records.read().unwrap_or_default();
    match checked {
        Ok(checked) => Outcome::Completed(SignedIn {
            store,
            check: StoreCheck {
                games: checked.games,
                checked_at: checked.checked_at,
                valid_until: checked.checked_at + DEFAULT_OFFLINE_SECONDS,
            },
            instances: counter.instances(&ownership),
        }),
        Err(_) if cancel.is_cancelled() => Outcome::Cancelled,
        Err(error @ (StoreError::NoConnection(_) | StoreError::Unexpected(_)))
            if matches!(counter.stores.session(store).get(), Ok(Some(_))) =>
        {
            Outcome::Failed(Failure::failed(format!(
                "{}. You are signed in to it all the same, and `raul account renew` asks again which games you own",
                error.text(store)
            )))
        }
        Err(error) => ended(&error, store),
    }
}

/// Checks again at every store that somebody is signed in to, and says why it did not work where it did not.
fn renew_all(counter: &Counter<'_>, cancel: &CancelToken) -> Vec<(Store, Result<(), StoreError>)> {
    let is_signed_in = |store: &Store| !matches!(counter.stores.session(*store).get(), Ok(None));
    let signed_in = STORES.into_iter().filter(is_signed_in);
    signed_in
        .map(|store| {
            let renewed = counter.at_the_desk(store, |desk| desk.renew(cancel));
            (store, renewed.map(|_| ()))
        })
        .collect()
}

fn renew(
    env: &Env,
    request: &RenewRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<AccountStatus, Failure> {
    let counter = match Counter::of(env) {
        Ok(counter) => counter,
        Err(failure) => return Outcome::Failed(failure),
    };
    let now = counter.status();
    let has_new_copy = now
        .instances
        .iter()
        .any(|instance| instance.valid_until.is_none());
    if request.if_due && !now.due && !has_new_copy {
        return Outcome::Completed(now);
    }
    if now.stores.iter().all(|store| !store.signed_in) {
        if request.if_due {
            return Outcome::Completed(now);
        }
        return Outcome::Failed(Failure::refused(
            "nobody is signed in to a store. Sign in with `raul account login --steam` or `--gog`",
        ));
    }
    progress.report(&Event::new("asking the store which games you own", 0, 0));
    let renewed = renew_all(&counter, cancel);
    if cancel.is_cancelled() {
        return Outcome::Cancelled;
    }
    let mut status = counter.status();
    for (store, result) in renewed {
        let own = status.stores.iter_mut().find(|own| own.store == store);
        if let (Some(own), Err(error)) = (own, result) {
            own.problem = Some(error.text(store));
        }
    }
    Outcome::Completed(status)
}

/// What a sign-out would do.
fn signing_out(env: &Env, request: &LogoutRequest) -> Result<Planned<SigningOut>, Failure> {
    let store = one(request.steam, request.gog)?;
    let counter = Counter::of(env)?;
    let shown = name(store);
    // What cannot be read is removed as well.
    let signed_in = !matches!(counter.stores.session(store).get(), Ok(None));
    let is_checked = counter.records.read().map_or(true, |ownership| {
        ownership.records.iter().any(|record| record.store == store)
    });
    let mut changes = Vec::new();
    if signed_in {
        changes.push(format!(
            "sign out of {shown}, and remove its session from this machine"
        ));
    }
    if is_checked {
        changes.push(format!(
            "forget what {shown} said about your games. The engine starts them again after the next sign-in"
        ));
    }
    Ok(Planned {
        changes,
        data: SigningOut {
            store,
            signed_in,
            is_checked,
        },
    })
}

fn logout(env: &Env, store: Store, cancel: &CancelToken) -> Outcome<SignedOut, Failure> {
    let counter = match Counter::of(env) {
        Ok(counter) => counter,
        Err(failure) => return Outcome::Failed(failure),
    };
    match counter.at_the_desk(store, |desk| desk.sign_out(cancel)) {
        Ok(out) => Outcome::Completed(SignedOut {
            store,
            was_signed_in: out.was_signed_in,
            ended_at_store: out.told,
        }),
        Err(error) => ended(&error, store),
    }
}

/// A check that goes on while the game runs. It is asked to stop when this is dropped, which waits for it: it may be
/// keeping a new session, and the store takes the earlier one no more.
#[derive(Debug, Default)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "`play` calls this in the next change")
)]
pub(crate) struct Beside {
    cancel: CancelToken,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Beside {
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What `play` does about the check before the engine starts `instance`: it remembers the time, and checks again when that
/// is due. A start waits for the store only when it would not be allowed without it. Whether the engine starts is for the
/// engine to say. Gives the notice for the player, and the check that goes on beside the game.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "`play` calls this in the next change")
)]
pub(crate) fn before_start(
    env: &Env,
    instance: &str,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> (Option<String>, Beside) {
    let mut beside = Beside::default();
    let Ok(counter) = Counter::of(env) else {
        return (None, beside);
    };
    // Whoever cannot write it now does so at the next start.
    let _ = counter.records.saw(counter.now());
    let starts = |counter: &Counter<'_>| {
        let ownership = counter.records.read().unwrap_or_default();
        let instances = counter.instances(&ownership);
        let mut mine = instances.iter().filter(|own| own.instance == instance);
        (mine.all(|own| own.valid_until.is_some()), ownership)
    };
    let (allowed, ownership) = starts(&counter);
    if !allowed {
        progress.report(&Event::new(
            "asking the store whether you own the game",
            0,
            0,
        ));
        renew_all(&counter, cancel);
    } else if ownership.is_due(counter.now()) {
        let (env, stop) = (env.clone(), beside.cancel.clone());
        beside.thread = Some(std::thread::spawn(move || {
            if let Ok(counter) = Counter::of(&env) {
                renew_all(&counter, &stop);
            }
        }));
    }
    let ownership = counter.records.read().unwrap_or_default();
    (counter.notice(&ownership), beside)
}

const LOGIN_HELP: &str = "Signs in to the store that sold you the game, and asks it whether your account owns Fallout: New \
Vegas and Fallout 3. The engine starts only for somebody who owns the game. Name one store: --steam shows a QR code for the \
Steam app on your phone, and with --password asks for your name and password on standard input. --gog shows an address for \
your browser, and reads the address of the page that comes after it. A password and a code are used once and never kept. \
The session is kept in the keyring of macOS or Windows, and on Linux in a file beside the settings that only you can read. \
The check counts for 30 days, and Raul repeats it by itself after a week. Exit code 1 when the account does not own what an \
Instance needs.";

const STATUS_HELP: &str = "Says to which store you are signed in, which games your account owned at the last check, and \
until when the engine starts each Instance. It asks no store. Exit code 1 when an Instance would not start.";

const RENEW_HELP: &str = "Asks every store that you are signed in to again which games you own, without asking you. Raul \
does this by itself after a week, so it is only needed after you bought a game or made an Instance. With --if-due it does \
nothing when the last check is young enough. Exit code 1 when an Instance would not start or a store gave no answer.";

const LOGOUT_HELP: &str = "Signs out of one store: --steam or --gog. The session is removed from this machine, and Steam \
is told to end it. What the store said about your games is forgotten as well, so the engine does not start them before the \
next sign-in. Saves and settings stay. The command asks first; --yes does not ask and --dry-run only shows.";

/// The command that signs in.
const LOGIN: &[&str] = &["account", "login"];

/// `account login` for `faces`, with the lines that `lines` gives. It has no plan: a question needs the same input that the
/// answers for the store come from.
fn login_job(
    env: &Env,
    faces: Faces,
    lines: impl Fn(&Env) -> Lines + Send + Sync + 'static,
) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<LoginRequest, SignedIn>(
        LOGIN,
        "Sign in to Steam or GOG, to show that you own the game.",
        LOGIN_HELP,
        PAGE,
    )
    .faces(faces)
    .changes(true)
    .no_plan("the store asks, and the answers come from where a question would be answered")
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: LoginRequest, progress, cancel| {
            login(&env, &request, lines(&env), progress, cancel)
        },
        SignedIn::text,
        SignedIn::verdict,
    )))
}

/// `account login` for the window, and where its answers go in. The job is in no registry, so no face finds it and asks for
/// it with a request that has an answer in it.
pub(crate) fn login_for_window(env: &Env) -> Result<(Arc<dyn Job>, Answers), SpecError> {
    let (answers, lines) = of_window();
    let lines = Mutex::new(Some(lines));
    let job = login_job(env, Faces::only(Face::Window), move |_| {
        let mut lines = lines.lock().unwrap_or_else(PoisonError::into_inner);
        lines.take().unwrap_or(Lines::Nobody)
    })?;
    Ok((job, answers))
}

/// The jobs of this file.
pub(super) fn jobs(env: &Env, family: Family) -> Result<Family, SpecError> {
    let status_spec = JobSpec::of::<AccountStatusRequest, AccountStatus>(
        &["account", "status"],
        "Show the store accounts and until when the games start.",
        STATUS_HELP,
        PAGE,
    )
    .faces(PERSON)
    .report(true)
    .finish()?;
    let renew_spec = JobSpec::of::<RenewRequest, AccountStatus>(
        &["account", "renew"],
        "Ask the store again which games you own.",
        RENEW_HELP,
        PAGE,
    )
    .faces(PERSON)
    .changes(true)
    .no_plan("it changes only what Raul itself keeps about the last check")
    .report(true)
    .finish()?;
    let logout_spec = JobSpec::of::<LogoutRequest, SignedOut>(
        &["account", "logout"],
        "Sign out of Steam or GOG.",
        LOGOUT_HELP,
        PAGE,
    )
    .faces(PERSON)
    .changes(true)
    .finish()?;
    let (for_status, for_renew) = (env.clone(), env.clone());
    let (for_plan, for_logout) = (env.clone(), env.clone());
    let terminal = |env: &Env| {
        let typing = env.typing.clone();
        typing.map_or(Lines::Nobody, |typing| Lines::Terminal(typing, None))
    };
    Ok(family
        .job(login_job(env, Faces::only(Face::Cli), terminal)?)
        .job(Arc::new(Entry::new(
            status_spec,
            move |_request: AccountStatusRequest, _progress, _cancel| {
                Outcome::from_result(Counter::of(&for_status).map(|counter| counter.status()))
            },
            AccountStatus::text,
            AccountStatus::verdict,
        )))
        .job(Arc::new(Entry::new(
            renew_spec,
            move |request: RenewRequest, progress, cancel| {
                renew(&for_renew, &request, progress, cancel)
            },
            AccountStatus::text,
            AccountStatus::verdict,
        )))
        .job(Arc::new(ChangingEntry::new(
            logout_spec,
            move |request: &LogoutRequest, _progress, _cancel| {
                Outcome::from_result(signing_out(&for_plan, request))
            },
            move |_request: LogoutRequest, planned: SigningOut, _progress, cancel| {
                logout(&for_logout, planned.store, cancel)
            },
            SignedOut::text,
            clean,
        ))))
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
