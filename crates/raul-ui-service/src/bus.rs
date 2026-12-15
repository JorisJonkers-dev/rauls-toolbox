// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! App-wide change events (ADR-0032): one channel that says what changed in the Instance, so every page that shows it
//! can follow without being reopened.
//!
//! * [`Change`]: one typed event, a [`Topic`] and the Profile it is about (`None` for every Profile).
//! * [`Bus`]: the channel. Anything may publish, from any thread: the job runner when a job that changed the Instance
//!   ends ([`changes_of`]), the job runner for each file a download run checked ([`changes_of_event`]), and the folder
//!   watch ([`crate::watch`]) for changes made outside the app. It keeps the last [`KEPT`] events.
//! * [`Subscription`]: what one page reads. It names the topics the page shows, keeps its own place in the channel,
//!   and coalesces a burst ([`Coalescer`]) so a page refreshes at most once per [`GAP`] seconds.
//!
//! No GUI toolkit is used here: a page asks for the frame its next refresh is due in with [`Subscription::wait`].

use crate::jobs::JobSpec;
use crate::registry::Action;
use raul_ui_model::job::JobEvent;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

/// How many events the channel keeps. A subscriber that falls further behind is told that all of its topics changed.
pub const KEPT: usize = 256;

/// The shortest time between two refreshes of one page, in seconds: four a second at most.
pub const GAP: f64 = 0.25;

/// What changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Topic {
    /// Mods were added, removed, enabled or disabled, or moved (between groups too).
    Mods,
    /// Plugins were added, removed, switched or moved: the load order.
    Plugins,
    /// Archives came into the store: a download finished, or a file was picked up by hand.
    Archives,
    /// A LOD build ended, or the LOD settings changed.
    Lod,
    /// A benchmark ended.
    Bench,
    /// A stability test ended.
    Stability,
    /// A round of location pictures ended.
    Pictures,
    /// The settings changed: the configuration, the game's or the display's.
    Settings,
    /// The saved versions of a Profile changed.
    Versions,
}

impl Topic {
    /// Every topic.
    pub const ALL: [Topic; 9] = [
        Topic::Mods,
        Topic::Plugins,
        Topic::Archives,
        Topic::Lod,
        Topic::Bench,
        Topic::Stability,
        Topic::Pictures,
        Topic::Settings,
        Topic::Versions,
    ];

    fn bit(self) -> u16 {
        1 << (self as u16)
    }
}

/// A set of topics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Topics(u16);

impl Topics {
    /// No topic.
    pub const NONE: Topics = Topics(0);

    /// The set of `topics`.
    pub fn of(topics: &[Topic]) -> Topics {
        topics
            .iter()
            .fold(Topics::NONE, |set, t| Topics(set.0 | t.bit()))
    }

    /// Whether `topic` is in the set.
    pub fn has(self, topic: Topic) -> bool {
        self.0 & topic.bit() != 0
    }

    /// Whether the set is empty.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The topics in both sets.
    #[must_use]
    pub fn and(self, other: Topics) -> Topics {
        Topics(self.0 & other.0)
    }

    /// The topics in either set.
    #[must_use]
    pub fn or(self, other: Topics) -> Topics {
        Topics(self.0 | other.0)
    }

    /// The set with `topic` added.
    #[must_use]
    pub fn with(self, topic: Topic) -> Topics {
        Topics(self.0 | topic.bit())
    }

    /// The topics of the set, in the order of [`Topic::ALL`].
    pub fn iter(self) -> impl Iterator<Item = Topic> {
        Topic::ALL.into_iter().filter(move |t| self.has(*t))
    }
}

/// One change of the Instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Change {
    /// What changed.
    pub topic: Topic,
    /// The Profile it changed in; `None` when it is not one Profile's (the archives, the settings) or not known.
    pub profile: Option<String>,
}

impl Change {
    /// A change of `topic` in `profile`.
    pub fn new(topic: Topic, profile: Option<&str>) -> Change {
        Change {
            topic,
            profile: profile.map(str::to_owned),
        }
    }

    /// Whether a page that shows `profile` should follow the change: one of another Profile is not its business.
    pub fn concerns(&self, profile: &str) -> bool {
        match &self.profile {
            Some(p) => profile.is_empty() || p == profile,
            None => true,
        }
    }
}

type Wake = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Inner {
    /// The number the next event gets; the first is 1.
    next: u64,
    log: VecDeque<(u64, Change)>,
    wake: Option<Wake>,
}

/// The channel of change events. Cloning gives another handle to the same channel.
#[derive(Clone, Default)]
pub struct Bus {
    inner: Arc<Mutex<Inner>>,
}

impl std::fmt::Debug for Bus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bus")
            .field("head", &self.head())
            .finish_non_exhaustive()
    }
}

impl Bus {
    /// A channel nobody has published to.
    pub fn new() -> Bus {
        Bus::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Calls `wake` after every publish, from the thread that published: how the window is asked for a frame.
    pub fn on_publish(&self, wake: impl Fn() + Send + Sync + 'static) {
        self.lock().wake = Some(Arc::new(wake));
    }

    /// Publishes one change.
    pub fn publish(&self, change: Change) {
        self.publish_all([change]);
    }

    /// Publishes changes in order; nothing happens for none.
    pub fn publish_all(&self, changes: impl IntoIterator<Item = Change>) {
        let wake = {
            let mut inner = self.lock();
            let mut any = false;
            for change in changes {
                inner.next += 1;
                let seq = inner.next;
                inner.log.push_back((seq, change));
                any = true;
            }
            while inner.log.len() > KEPT {
                inner.log.pop_front();
            }
            any.then(|| inner.wake.clone()).flatten()
        };
        if let Some(wake) = wake {
            wake();
        }
    }

    /// The number of the last event published, 0 before the first.
    pub fn head(&self) -> u64 {
        self.lock().next
    }

    /// The events after `cursor`, and whether some were dropped before they could be read.
    fn since(&self, cursor: u64) -> (Vec<Change>, bool, u64) {
        let inner = self.lock();
        let oldest = inner.log.front().map_or(inner.next + 1, |(seq, _)| *seq);
        let lagged = cursor + 1 < oldest && cursor < inner.next;
        let changes = inner
            .log
            .iter()
            .filter(|(seq, _)| *seq > cursor)
            .map(|(_, c)| c.clone())
            .collect();
        (changes, lagged, inner.next)
    }
}

/// Holds a burst of changes back so that they are let out at most once per gap.
///
/// The first change after a quiet gap is let out at once; what comes within the gap after it waits for the gap to end
/// and is then let out as one. A page that is busy (its own read still runs) lets nothing out and keeps what waits.
#[derive(Debug, Clone, PartialEq)]
pub struct Coalescer {
    gap: f64,
    last: Option<f64>,
    pending: Topics,
}

impl Default for Coalescer {
    fn default() -> Self {
        Coalescer::new(GAP)
    }
}

impl Coalescer {
    /// A coalescer that lets out at most once per `gap` seconds.
    pub fn new(gap: f64) -> Coalescer {
        Coalescer {
            gap,
            last: None,
            pending: Topics::NONE,
        }
    }

    /// Adds topics that changed.
    pub fn push(&mut self, topics: Topics) {
        self.pending = self.pending.or(topics);
    }

    /// What waits.
    pub fn pending(&self) -> Topics {
        self.pending
    }

    /// Drops what waits.
    pub fn clear(&mut self) {
        self.pending = Topics::NONE;
    }

    /// Lets out what waits when the gap since the last let-out has passed at `now` and the page is `ready`.
    pub fn due(&mut self, now: f64, ready: bool) -> Option<Topics> {
        if self.pending.is_empty() || !ready || self.wait(now).is_some() {
            return None;
        }
        self.last = Some(now);
        Some(std::mem::take(&mut self.pending))
    }

    /// How long what waits still has to wait at `now`, in seconds; `None` when nothing waits or it may go now.
    pub fn wait(&self, now: f64) -> Option<f64> {
        if self.pending.is_empty() {
            return None;
        }
        let left = self.last.map_or(0.0, |last| last + self.gap - now);
        (left > 0.0).then_some(left)
    }
}

/// What one page reads of the channel: the topics it shows, from where it last read, coalesced.
#[derive(Debug, Clone, PartialEq)]
pub struct Subscription {
    topics: Topics,
    /// The last event read; `None` before the first read, which starts at the head (what happened before the page
    /// was made is what its first read shows).
    cursor: Option<u64>,
    coalescer: Coalescer,
}

impl Subscription {
    /// A subscription to `topics`.
    pub fn new(topics: &[Topic]) -> Subscription {
        Subscription {
            topics: Topics::of(topics),
            cursor: None,
            coalescer: Coalescer::default(),
        }
    }

    /// Skips everything published so far and drops what waits: the page just started a full read of its own, which
    /// shows it.
    pub fn catch_up(&mut self, bus: &Bus) {
        self.cursor = Some(bus.head());
        self.coalescer.clear();
    }

    /// Reads what was published since the last call, for the page that shows `profile`, and lets it out when the
    /// gap has passed at `now` and the page is `ready`.
    pub fn poll(&mut self, bus: &Bus, profile: &str, now: f64, ready: bool) -> Option<Topics> {
        let Some(cursor) = self.cursor else {
            self.cursor = Some(bus.head());
            return None;
        };
        let (changes, lagged, head) = bus.since(cursor);
        self.cursor = Some(head);
        if lagged {
            self.coalescer.push(self.topics);
        }
        let seen = changes
            .iter()
            .filter(|c| c.concerns(profile))
            .fold(Topics::NONE, |set, c| set.with(c.topic));
        self.coalescer.push(seen.and(self.topics));
        self.coalescer.due(now, ready)
    }

    /// How long until what waits may go, in seconds; `None` when nothing waits or it may go now.
    pub fn wait(&self, now: f64) -> Option<f64> {
        self.coalescer.wait(now)
    }
}

/// The value of `--profile` in `args`.
fn profile_of(args: &[String]) -> Option<&str> {
    args.iter()
        .position(|a| a == "--profile")
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

/// The changes a job makes once it has ended, from what it runs: its command, its words and whether it writes. A run
/// that only plans (`--dry-run`) changes nothing; a game run (a benchmark, a stability test, a picture round) has a
/// result whether or not it writes to the Instance, and so has the look for files picked up by hand.
pub fn changes_of(spec: &JobSpec) -> Vec<Change> {
    let args = &spec.args;
    let profile = profile_of(args);
    let word = |w: &str| args.iter().any(|a| a == w);
    let all = |topics: &[Topic]| {
        topics
            .iter()
            .map(|t| Change::new(*t, profile))
            .collect::<Vec<_>>()
    };
    match spec.action {
        Action::Bench => return all(&[Topic::Bench]),
        Action::Stability => return all(&[Topic::Stability]),
        Action::Scene => return all(&[Topic::Pictures]),
        // The look for files picked up by hand reads as a read, but it takes what it finds into the store.
        Action::Modlist if word("watch") => return all(&[Topic::Archives]),
        _ => {}
    }
    if !spec.writes || spec.dry_run || word("--dry-run") {
        return Vec::new();
    }
    match spec.action {
        Action::Setup
        | Action::ImportMo2
        | Action::InstallMod
        | Action::Rollback
        | Action::Ttw
        | Action::Mods
        | Action::Init
        | Action::Profile
        | Action::Stable => all(&[Topic::Mods, Topic::Plugins]),
        Action::Plugins | Action::Sort => all(&[Topic::Plugins]),
        Action::Modlist if word("fill") && word("--no-install") => all(&[Topic::Archives]),
        Action::Modlist if word("fill") => all(&[Topic::Archives, Topic::Mods, Topic::Plugins]),
        Action::Modlist if word("install") || word("--reinstall") => {
            all(&[Topic::Mods, Topic::Plugins])
        }
        Action::Lod if word("generate") => all(&[Topic::Lod, Topic::Mods, Topic::Plugins]),
        Action::Lod => all(&[Topic::Lod]),
        Action::Versions if word("revert") || word("discard") => {
            all(&[Topic::Versions, Topic::Mods, Topic::Plugins])
        }
        Action::Versions => all(&[Topic::Versions]),
        Action::Config | Action::Game | Action::Display | Action::Target | Action::Update => {
            all(&[Topic::Settings])
        }
        _ => Vec::new(),
    }
}

/// The change one event of a running job makes on its own: each file a download run has fetched and checked is in
/// the store from then on, before the run ends.
pub fn changes_of_event(spec: &JobSpec, event: &JobEvent) -> Vec<Change> {
    match event {
        JobEvent::Log { line, .. }
            if spec.action == Action::Modlist && line.starts_with("verified: ") =>
        {
            vec![Change::new(Topic::Archives, profile_of(&spec.args))]
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_ui_model::job::JobId;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| (*s).to_owned()).collect()
    }

    fn topics(changes: &[Change]) -> Vec<Topic> {
        changes.iter().map(|c| c.topic).collect()
    }

    #[test]
    fn the_first_change_after_a_quiet_gap_goes_at_once() {
        let mut c = Coalescer::new(0.25);
        c.push(Topics::of(&[Topic::Mods]));
        assert_eq!(c.due(10.0, true), Some(Topics::of(&[Topic::Mods])));
        assert_eq!(c.due(10.0, true), None, "nothing waits after it went");
    }

    #[test]
    fn a_burst_within_the_gap_goes_as_one_when_the_gap_ends() {
        let mut c = Coalescer::new(0.25);
        c.push(Topics::of(&[Topic::Mods]));
        assert!(c.due(1.0, true).is_some());
        for (i, t) in [Topic::Mods, Topic::Plugins, Topic::Mods]
            .iter()
            .enumerate()
        {
            c.push(Topics::of(&[*t]));
            #[allow(clippy::cast_precision_loss)]
            let now = 1.05 + 0.05 * i as f64;
            assert_eq!(c.due(now, true), None, "held back inside the gap");
        }
        let left = c.wait(1.15).unwrap();
        assert!((left - 0.10).abs() < 1e-9, "{left}");
        assert_eq!(
            c.due(1.25, true),
            Some(Topics::of(&[Topic::Mods, Topic::Plugins]))
        );
        assert_eq!(c.wait(1.3), None);
    }

    #[test]
    fn at_most_four_refreshes_a_second_however_many_changes() {
        let mut c = Coalescer::default();
        let mut fired = 0;
        // One change every 10 ms for two seconds, polled at the same rate.
        for step in 0..200 {
            c.push(Topics::of(&[Topic::Mods]));
            if c.due(f64::from(step) * 0.01, true).is_some() {
                fired += 1;
            }
        }
        assert!((7..=9).contains(&fired), "{fired} refreshes in two seconds");
    }

    #[test]
    fn a_busy_page_keeps_what_waits_until_it_is_ready() {
        let mut c = Coalescer::new(0.25);
        c.push(Topics::of(&[Topic::Archives]));
        assert_eq!(c.due(0.0, false), None);
        assert_eq!(c.pending(), Topics::of(&[Topic::Archives]));
        assert_eq!(c.due(5.0, true), Some(Topics::of(&[Topic::Archives])));
    }

    #[test]
    fn a_subscription_reads_its_topics_of_its_profile_from_where_it_started() {
        let bus = Bus::new();
        bus.publish(Change::new(Topic::Mods, Some("Default")));
        let mut sub = Subscription::new(&[Topic::Mods, Topic::Plugins]);
        assert_eq!(
            sub.poll(&bus, "Default", 0.0, true),
            None,
            "what came before it is not news"
        );
        bus.publish(Change::new(Topic::Mods, Some("Other")));
        bus.publish(Change::new(Topic::Bench, None));
        assert_eq!(sub.poll(&bus, "Default", 1.0, true), None);
        bus.publish(Change::new(Topic::Plugins, Some("Default")));
        bus.publish(Change::new(Topic::Mods, None));
        assert_eq!(
            sub.poll(&bus, "Default", 2.0, true),
            Some(Topics::of(&[Topic::Mods, Topic::Plugins]))
        );
    }

    #[test]
    fn a_subscription_that_caught_up_skips_what_its_own_read_shows() {
        let bus = Bus::new();
        let mut sub = Subscription::new(&[Topic::Mods]);
        sub.catch_up(&bus);
        bus.publish(Change::new(Topic::Mods, None));
        sub.catch_up(&bus);
        assert_eq!(sub.poll(&bus, "", 0.0, true), None);
    }

    #[test]
    fn a_subscription_that_fell_behind_hears_all_of_its_topics() {
        let bus = Bus::new();
        let mut sub = Subscription::new(&[Topic::Mods, Topic::Lod]);
        sub.catch_up(&bus);
        for _ in 0..=KEPT {
            bus.publish(Change::new(Topic::Bench, None));
        }
        assert_eq!(
            sub.poll(&bus, "", 0.0, true),
            Some(Topics::of(&[Topic::Mods, Topic::Lod]))
        );
    }

    #[test]
    fn a_publish_wakes_the_window_once_per_call() {
        let bus = Bus::new();
        let woken = Arc::new(AtomicUsize::new(0));
        let w = Arc::clone(&woken);
        bus.on_publish(move || {
            w.fetch_add(1, Ordering::SeqCst);
        });
        bus.publish_all([
            Change::new(Topic::Mods, None),
            Change::new(Topic::Plugins, None),
        ]);
        bus.publish_all(Vec::new());
        assert_eq!(woken.load(Ordering::SeqCst), 1);
        assert_eq!(bus.head(), 2);
    }

    #[test]
    fn an_install_changes_the_mods_and_plugins_of_its_profile() {
        let entry = crate::registry::command("install").unwrap();
        let rest = words(&["/d/Alpha.7z", "--instance", "/i", "--profile", "Hardcore"]);
        let spec = JobSpec::new(JobId(1), entry.action, entry.args(rest.clone())).writing();
        let changes = changes_of(&spec);
        assert_eq!(topics(&changes), [Topic::Mods, Topic::Plugins]);
        assert!(
            changes
                .iter()
                .all(|c| c.profile.as_deref() == Some("Hardcore"))
        );
        let mut planned = rest;
        planned.push("--dry-run".to_owned());
        let spec = JobSpec::new(JobId(2), entry.action, entry.args(planned)).writing();
        assert!(changes_of(&spec).is_empty(), "a plan changes nothing");
    }

    #[test]
    fn each_command_says_what_it_changed() {
        use Topic::*;
        let of = |action, w: &[&str], writes| {
            let mut spec = JobSpec::new(JobId(1), action, words(w));
            if writes {
                spec = spec.writing();
            }
            topics(&changes_of(&spec))
        };
        assert_eq!(of(Action::Mods, &["list"], false), []);
        assert_eq!(of(Action::Mods, &["enable", "A"], true), [Mods, Plugins]);
        assert_eq!(of(Action::Sort, &[], true), [Plugins]);
        assert_eq!(
            of(Action::Modlist, &["fill", "l", "--no-install"], true),
            [Archives]
        );
        assert_eq!(
            of(Action::Modlist, &["fill", "l"], true),
            [Archives, Mods, Plugins]
        );
        assert_eq!(
            of(Action::Modlist, &["install", "l", "--dry-run"], true),
            []
        );
        assert_eq!(of(Action::Lod, &["generate"], true), [Lod, Mods, Plugins]);
        assert_eq!(of(Action::Lod, &["settings", "set"], true), [Lod]);
        assert_eq!(of(Action::Config, &["set", "k", "v"], true), [Settings]);
        assert_eq!(of(Action::Versions, &["save"], true), [Versions]);
        assert_eq!(
            of(Action::Versions, &["revert"], true),
            [Versions, Mods, Plugins]
        );
        assert_eq!(of(Action::Bench, &[], false), [Bench]);
        assert_eq!(of(Action::Stability, &[], false), [Stability]);
        assert_eq!(of(Action::Scene, &[], false), [Pictures]);
        assert_eq!(of(Action::Run, &[], true), []);
        assert_eq!(
            of(Action::Modlist, &["watch", "l", "--once"], false),
            [Archives]
        );
    }

    #[test]
    fn each_checked_download_is_in_the_store_before_the_run_ends() {
        let spec = JobSpec::new(
            JobId(4),
            Action::Modlist,
            words(&["fill", "l", "--profile", "P"]),
        )
        .writing();
        let line = |text: &str| JobEvent::Log {
            id: JobId(4),
            seq: 1,
            line: text.to_owned(),
        };
        assert_eq!(
            changes_of_event(&spec, &line("verified: Alpha.7z")),
            [Change::new(Topic::Archives, Some("P"))]
        );
        assert!(changes_of_event(&spec, &line("retry 1: Alpha.7z: timeout")).is_empty());
    }

    #[test]
    fn a_change_of_no_profile_concerns_every_page() {
        assert!(Change::new(Topic::Archives, None).concerns("Default"));
        assert!(Change::new(Topic::Mods, Some("A")).concerns(""));
        assert!(!Change::new(Topic::Mods, Some("A")).concerns("B"));
    }
}
