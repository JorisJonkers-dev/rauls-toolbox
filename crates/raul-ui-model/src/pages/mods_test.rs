// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of the "Test your setup" tab of the Mods page (F-TEST-01, F-TEST-06): the stability test
//! card with its states, and the log under it.
//!
//! The tab is built from states, not from runs: no command of `raul` or the engine runs a stability test with live
//! progress yet, so nothing here starts one by itself. The model takes a run's progress and its end from whoever
//! drives it, and keeps the rules: which line shows, what "passed" and "crashed" say, and what the log shows.
//! The Known stable record lives in `raul_core::stability::Stability`; the window calls `record_pass` with the label
//! [`State::finish_passed`] returns.

pub mod chart;

/// Places the Mojave sweep loads.
pub const MOJAVE_PLACES: u32 = 80;
/// Places the Capital Wasteland sweep adds when Tale of Two Wastelands is in.
pub const CAPITAL_PLACES: u32 = 42;

/// Places the Rapid test loads: the ten load zones most likely to crash a modded game (nv-rs `sweep-rapid.toml`).
pub const RAPID_PLACES: u32 = 10;

/// Which stability test a run is. Only an Extended pass makes a setup tested; Rapid shows its own result.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Suite {
    /// The ten most crash-prone load zones: a quick look.
    Rapid,
    /// Every place of the sweep (the Mojave places, and the Capital Wasteland ones with TTW). Runs before this field
    /// existed were all of this kind.
    #[default]
    Extended,
}

impl Suite {
    /// Both, in the order the page offers them.
    pub const ALL: [Suite; 2] = [Suite::Rapid, Suite::Extended];

    /// The word the page, the run picker and the log use.
    pub fn label(self) -> &'static str {
        match self {
            Suite::Rapid => "Rapid",
            Suite::Extended => "Extended",
        }
    }

    /// How many places it loads.
    pub fn places(self, ttw: bool) -> u32 {
        match self {
            Suite::Rapid => RAPID_PLACES,
            Suite::Extended => place_count(ttw),
        }
    }

    /// Its estimated time in minutes.
    pub fn minutes(self, ttw: bool) -> u32 {
        estimate_minutes(self.places(ttw))
    }

    /// The label of its choice: "Rapid · about 2 min".
    pub fn choice_label(self, ttw: bool) -> String {
        format!("{} · about {} min", self.label(), self.minutes(ttw))
    }

    /// Whether a pass makes the setup tested (the Known stable record, Home, the play check and the badge).
    pub fn counts_as_tested(self) -> bool {
        self == Suite::Extended
    }
}

/// How many places an Extended stability run loads: the Mojave sweep, and the Capital Wasteland sweep with TTW.
pub fn place_count(ttw: bool) -> u32 {
    if ttw {
        MOJAVE_PLACES + CAPITAL_PLACES
    } else {
        MOJAVE_PLACES
    }
}

/// Places a stability run gets through in a minute: the engine loads a place, turns the camera once around, takes a few
/// steps and goes on, about ten seconds a place (the walk is 60 frames; the load is what takes the time). The old run held
/// each place for 420 frames and quoted two a minute.
pub const PLACES_PER_MINUTE: u32 = 6;

/// The estimate of a run over `places` places, in minutes, at the default pace.
pub fn estimate_minutes(places: u32) -> u32 {
    places.div_ceil(PLACES_PER_MINUTE)
}

/// Seconds a load cell takes when no run of the profile has been measured.
pub const DEFAULT_SECS_PER_CELL: f64 = 60.0 / PLACES_PER_MINUTE as f64;

/// How many cells of the running run weigh as much as the past runs: after this many, the run's own pace and the
/// measured one count the same; the more cells are done, the more the run's own pace counts.
pub const BLEND_CELLS: f64 = 5.0;

/// The seconds a load cell takes, as the finished runs that passed measured it (their time over their cells); the
/// default when none passed or none says how many cells it had.
#[allow(clippy::cast_precision_loss)]
pub fn measured_secs_per_cell<'a>(runs: impl Iterator<Item = &'a RunMeta>) -> f64 {
    let (secs, cells) = runs
        .filter(|r| r.result == Some(RunResult::Passed) && r.places > 0 && r.secs > 0)
        .fold((0u64, 0u64), |(s, c), r| {
            (s + r.secs, c + u64::from(r.places))
        });
    if cells == 0 {
        DEFAULT_SECS_PER_CELL
    } else {
        secs as f64 / cells as f64
    }
}

/// The pace to use after `done` cells in `elapsed` seconds: the measured pace `prior`, moved toward the run's own pace
/// by how many cells are done.
pub fn blended_secs_per_cell(prior: f64, done: u32, elapsed: f64) -> f64 {
    if done == 0 || elapsed <= 0.0 {
        return prior;
    }
    let own = elapsed / f64::from(done);
    let weight = f64::from(done) / (f64::from(done) + BLEND_CELLS);
    prior * (1.0 - weight) + own * weight
}

/// Seconds a run of `of` cells still needs after `done` of them in `elapsed` seconds: the cells left at the blended
/// pace.
pub fn left_secs(prior: f64, done: u32, of: u32, elapsed: f64) -> f64 {
    f64::from(of.saturating_sub(done)) * blended_secs_per_cell(prior, done, elapsed)
}

/// The estimate before a run, in minutes: `places` cells at the pace `prior`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn estimate_minutes_at(prior: f64, places: u32) -> u32 {
    (f64::from(places) * prior / 60.0).ceil() as u32
}

/// How far a running stability test is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// The place being loaded, 1 based.
    pub place: u32,
    /// How many places the run loads.
    pub total: u32,
    /// Minutes since the run started.
    pub minutes: u32,
    /// Hitches so far, `None` until the run counted one: the facts line says nothing about them then, rather than
    /// claiming there were none.
    pub hitches: Option<u32>,
}

impl Progress {
    /// The part done, 0 to 1.
    #[allow(clippy::cast_precision_loss)]
    pub fn fraction(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        (self.place.saturating_sub(1).min(self.total) as f32 / self.total as f32).clamp(0.0, 1.0)
    }

    /// The stage line: "Loading cells · 23 of 122".
    pub fn stage_line(&self) -> String {
        format!("Loading cells · {} of {}", self.place, self.total)
    }

    /// The part done as a whole percentage, 0 to 100.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn percent(&self) -> u8 {
        (self.fraction() * 100.0).round().clamp(0.0, 100.0) as u8
    }

    /// The step line of the shared progress bar: "Loading cells · 23 of 122 · crashes 0 · hitches 2". The hitches are left
    /// out while the run has not counted any, rather than claiming there were none. The elapsed time, the time left and
    /// the percentage are the bar's own.
    pub fn step_line(&self) -> String {
        let mut line = format!("{} · crashes 0", self.stage_line());
        if let Some(h) = self.hitches {
            line.push_str(" · hitches ");
            line.push_str(&h.to_string());
        }
        line
    }
}

/// How a finished stability test ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Every place loaded.
    Passed {
        /// Places loaded.
        places: u32,
        /// Minutes it took.
        minutes: u32,
        /// Hitches seen.
        hitches: u32,
    },
    /// The game stopped.
    Crashed {
        /// The place it stopped in.
        place: String,
        /// Minutes into the run.
        minutes: u32,
    },
}

/// A finished stability test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// Unix seconds when it ended.
    pub at_secs: u64,
    /// How it ended.
    pub outcome: Outcome,
    /// Which test it was.
    pub suite: Suite,
}

impl Finished {
    /// The result line: "Extended · 27 Nov · in Freeside after 11 min", or "Rapid · 26 Nov · 10 cells, 2 min, 2 hitches".
    pub fn line(&self) -> String {
        let date = format!("{} · {}", self.suite.label(), short_date(self.at_secs));
        match &self.outcome {
            Outcome::Passed {
                places,
                minutes,
                hitches,
            } => format!("{date} · {}", passed_label(*places, *minutes, *hitches)),
            Outcome::Crashed { place, minutes } => {
                format!("{date} · in {place} after {minutes} min")
            }
        }
    }

    /// Whether it passed.
    pub fn passed(&self) -> bool {
        matches!(self.outcome, Outcome::Passed { .. })
    }
}

/// "80 cells, 40 min, 2 hitches": the label a passed test is recorded with.
pub fn passed_label(places: u32, minutes: u32, hitches: u32) -> String {
    let hitch = if hitches == 1 { "hitch" } else { "hitches" };
    format!("{places} cells, {minutes} min, {hitches} {hitch}")
}

/// Unix seconds as "27 Nov" (UTC).
pub fn short_date(secs: u64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    // Days since 1970-01-01 to a civil date (Hinnant's algorithm).
    let z = i64::try_from(secs / 86_400).unwrap_or(0) + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!(
        "{day} {}",
        MONTHS[usize::try_from(month - 1).unwrap_or(0) % 12]
    )
}

/// The tag in the card's header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// This exact setup passed a test.
    TestedStable,
    /// It did not.
    NotTested,
}

impl Chip {
    /// The chip for a setup: `None` when no mod is on, so there is nothing to test.
    pub fn of(any_mod_on: bool, known_stable: bool) -> Option<Chip> {
        any_mod_on.then_some(if known_stable {
            Chip::TestedStable
        } else {
            Chip::NotTested
        })
    }

    /// Its text.
    pub fn label(self) -> &'static str {
        match self {
            Chip::TestedStable => "Tested stable",
            Chip::NotTested => "Not tested yet",
        }
    }
}

/// How serious a log line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Level {
    /// Plain progress.
    Info,
    /// Something odd that did not stop the run.
    Warning,
    /// Something that stopped it.
    Error,
}

/// One line of the log of the last runs.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LogLine {
    /// Its level.
    pub level: Level,
    /// When the line was written, as the local time of day, "14:03:12". Lines saved by older versions hold minutes and
    /// seconds into the run, "03:12".
    pub time: String,
    /// The line.
    pub text: String,
    /// More about it, shown when the line is opened.
    pub detail: String,
}

impl LogLine {
    /// A line.
    pub fn new(level: Level, time: &str, text: &str, detail: &str) -> LogLine {
        LogLine {
            level,
            time: time.to_owned(),
            text: text.to_owned(),
            detail: detail.to_owned(),
        }
    }
}

/// Which log lines show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogFilter {
    /// Every line.
    #[default]
    All,
    /// Warnings only.
    Warnings,
    /// Errors only.
    Errors,
}

impl LogFilter {
    /// Every filter, in the order the control shows them.
    pub const ALL: [LogFilter; 3] = [LogFilter::All, LogFilter::Warnings, LogFilter::Errors];

    /// Its label.
    pub fn label(self) -> &'static str {
        match self {
            LogFilter::All => "All",
            LogFilter::Warnings => "Warnings",
            LogFilter::Errors => "Errors",
        }
    }

    fn lets(self, level: Level) -> bool {
        match self {
            LogFilter::All => true,
            LogFilter::Warnings => level == Level::Warning,
            LogFilter::Errors => level == Level::Error,
        }
    }
}

/// The most lines the log keeps; the oldest go first.
pub const LOG_MAX: usize = 5000;

/// What a line shows whose time is not known.
pub const NO_TIME: &str = "--:--:--";

/// The time of day, "21:28:32", of `unix_secs` (seconds since 1970-01-01 00:00 UTC) in a zone `utc_offset_secs` east of
/// UTC. Every line of the log gets its time here, from the instant it was written, so the Toolbox's own lines and the
/// engine's (stamped in UTC) agree. 0 is no time: [`NO_TIME`].
pub fn clock_at(unix_secs: u64, utc_offset_secs: i32) -> String {
    if unix_secs == 0 {
        return NO_TIME.to_owned();
    }
    let local = i64::try_from(unix_secs)
        .unwrap_or(i64::MAX / 2)
        .saturating_add(i64::from(utc_offset_secs));
    let day = local.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", day / 3600, day / 60 % 60, day % 60)
}

/// "03:12" for 192 seconds; minutes go past 59 for a long run.
pub fn clock(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// How a run ended, for the run picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RunResult {
    /// Every place loaded.
    Passed,
    /// The game stopped in a place.
    Crashed,
    /// Cancelled.
    Cancelled,
    /// The test could not start or go on.
    CouldNotRun,
    /// The window closed while it ran.
    Interrupted,
}

impl RunResult {
    /// The word the picker shows.
    pub fn label(self) -> &'static str {
        match self {
            RunResult::Passed => "Passed",
            RunResult::Crashed => "Crashed",
            RunResult::Cancelled => "Cancelled",
            RunResult::CouldNotRun => "Could not run",
            RunResult::Interrupted => "Interrupted",
        }
    }
}

/// What a run is, apart from its lines: when it began, how it ended, how long it took and where the engine kept its logs.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RunMeta {
    /// Unix seconds it began; 0 when not known.
    pub started: u64,
    /// Seconds it took; 0 until it ends.
    pub secs: u64,
    /// How it ended; `None` while it runs.
    pub result: Option<RunResult>,
    /// The folders of its sweeps, with the engine's logs of every start.
    pub out_dirs: Vec<String>,
    /// How many load cells it covered; 0 when not known (a run from before this was kept).
    pub places: u32,
    /// Which test it was; runs kept before there were two are Extended.
    pub suite: Suite,
}

/// A finished run kept for the run picker: its facts and its lines.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RunLog {
    /// What the run was.
    pub meta: RunMeta,
    /// Its lines, oldest first.
    pub lines: Vec<LogLine>,
}

/// How many finished runs are kept at least, and how many days back every run is kept: whichever keeps more wins.
pub const RUNS_KEPT: usize = 10;
/// See [`RUNS_KEPT`].
pub const RUN_DAYS_KEPT: u64 = 30;

/// "8 Dec 21:32": the date and the time of day of `unix_secs` in a zone `utc_offset_secs` east of UTC.
pub fn stamp_at(unix_secs: u64, utc_offset_secs: i32) -> String {
    if unix_secs == 0 {
        return "Earlier".to_owned();
    }
    let local = u64::try_from(i64::try_from(unix_secs).unwrap_or(0) + i64::from(utc_offset_secs))
        .unwrap_or(0);
    format!(
        "{} {}",
        short_date(local),
        &clock_at(unix_secs, utc_offset_secs)[..5]
    )
}

/// "35 s", "4 min".
pub fn duration_label(secs: u64) -> String {
    if secs < 60 {
        format!("{secs} s")
    } else {
        format!("{} min", (secs + 30) / 60)
    }
}

impl RunMeta {
    /// The line of the run picker: "8 Dec 21:32 · Extended · Passed · 4 min".
    pub fn label(&self, utc_offset_secs: i32) -> String {
        let mut parts = vec![stamp_at(self.started, utc_offset_secs)];
        parts.push(self.suite.label().to_owned());
        parts.push(self.result.map_or("Running", RunResult::label).to_owned());
        if self.result.is_some() && self.secs > 0 {
            parts.push(duration_label(self.secs));
        }
        parts.join(" · ")
    }
}

/// The state of the tab.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    /// The run the log shows besides this one's: older runs, oldest first. The log shows the current run only unless one of
    /// these is picked ([`State::view`]).
    pub runs: Vec<RunLog>,
    /// The facts of the current run (the one `log` holds); `None` before the first.
    pub run: Option<RunMeta>,
    /// The older run the log shows, by index in `runs`; `None`: the current run.
    pub viewing: Option<usize>,
    /// The running test, if one runs.
    pub running: Option<Progress>,
    /// The last test that ended.
    pub last: Option<Finished>,
    /// The log of the last runs.
    pub log: Vec<LogLine>,
    /// The test the Run button starts: what the page's choice says. Extended unless the person picked Rapid.
    pub suite: Suite,
    /// The log filter.
    pub filter: LogFilter,
    /// The log search text.
    pub query: String,
    /// Whether the full log is open.
    pub full_log_open: bool,
    /// The line opened in the full log, by index in `log`.
    pub opened: Option<usize>,
    /// Counts every change of the log through [`State::push_log`], so what is worked out from the log is worked out again
    /// only when it changed.
    pub revision: u64,
}

impl State {
    /// Adds a line to the log; the oldest line goes when the log is full, and the line opened stays the same line.
    pub fn push_log(&mut self, line: LogLine) {
        self.log.push(line);
        self.revision += 1;
        if self.log.len() > LOG_MAX {
            let over = self.log.len() - LOG_MAX;
            self.log.drain(..over);
            self.opened = self.opened.and_then(|i| i.checked_sub(over));
        }
    }

    /// Starts a run over `total` places. Refused (and `false`) while one runs.
    pub fn start(&mut self, total: u32) -> bool {
        if self.running.is_some() {
            return false;
        }
        self.running = Some(Progress {
            place: 1,
            total,
            minutes: 0,
            hitches: None,
        });
        true
    }

    /// Moves the running test on, with the hitches it has counted so far.
    pub fn advance(&mut self, place: u32, minutes: u32, hitches: u32) {
        if let Some(p) = &mut self.running {
            p.place = place.min(p.total);
            p.minutes = minutes;
            p.hitches = Some(hitches);
        }
    }

    /// Moves the running test on where the run reports its place and the time but no hitch count: what was counted
    /// before stays, and a run that counted none keeps saying nothing about them.
    pub fn advance_place(&mut self, place: u32, minutes: u32) {
        if let Some(p) = &mut self.running {
            p.place = place.min(p.total);
            p.minutes = minutes;
        }
    }

    /// Ends the run without a result: the last result stays.
    pub fn cancel(&mut self) {
        self.running = None;
    }

    /// Ends the run as passed at `now`; returns the label to record the pass with, `None` when nothing ran.
    pub fn finish_passed(&mut self, now: u64, minutes: u32, hitches: u32) -> Option<String> {
        let p = self.running.take()?;
        let label = passed_label(p.total, minutes, hitches);
        self.last = Some(Finished {
            at_secs: now,
            outcome: Outcome::Passed {
                places: p.total,
                minutes,
                hitches,
            },
            suite: self.run_suite(),
        });
        Some(label)
    }

    /// The test of the current run; the chosen one when no run has begun.
    pub fn run_suite(&self) -> Suite {
        self.run.as_ref().map_or(self.suite, |r| r.suite)
    }

    /// Ends the run as crashed in `place` at `now`.
    pub fn finish_crashed(&mut self, now: u64, place: &str, minutes: u32) {
        if self.running.take().is_some() {
            self.last = Some(Finished {
                at_secs: now,
                outcome: Outcome::Crashed {
                    place: place.to_owned(),
                    minutes,
                },
                suite: self.run_suite(),
            });
        }
    }

    /// "Show in log" on a crashed result: the full log opens on the errors.
    pub fn show_crash_in_log(&mut self) {
        self.filter = LogFilter::Errors;
        self.query.clear();
        self.full_log_open = true;
    }

    /// Warnings in the log.
    pub fn warnings(&self) -> usize {
        self.count(Level::Warning)
    }

    /// Errors in the log.
    pub fn errors(&self) -> usize {
        self.count(Level::Error)
    }

    /// The lines the log shows: the current run's, or the older run that was picked.
    pub fn lines(&self) -> &[LogLine] {
        self.viewing
            .and_then(|i| self.runs.get(i))
            .map_or(self.log.as_slice(), |r| r.lines.as_slice())
    }

    /// The facts of the run the log shows.
    pub fn shown_run(&self) -> Option<&RunMeta> {
        match self.viewing.and_then(|i| self.runs.get(i)) {
            Some(r) => Some(&r.meta),
            None => self.run.as_ref(),
        }
    }

    /// Shows the older run `index` (or the current run for `None`); the filter and the search stay.
    pub fn view(&mut self, index: Option<usize>) {
        self.viewing = index.filter(|i| *i < self.runs.len());
        self.opened = None;
        self.revision += 1;
    }

    /// A run begins at `now`: the run before it moves to the older runs (the log shows the current run only), the ones
    /// past [`RUNS_KEPT`] and [`RUN_DAYS_KEPT`] go, and the log starts empty.
    pub fn begin_run(&mut self, now: u64) {
        self.viewing = None;
        if !self.log.is_empty() {
            let mut meta = self.run.take().unwrap_or_default();
            if meta.result.is_none() {
                meta.result = Some(RunResult::Interrupted);
            }
            self.runs.push(RunLog {
                meta,
                lines: std::mem::take(&mut self.log),
            });
        }
        let over = self.runs.len().saturating_sub(RUNS_KEPT);
        let cutoff = now.saturating_sub(RUN_DAYS_KEPT * 86_400);
        let mut index = 0;
        self.runs.retain(|r| {
            let keep = index >= over || r.meta.started >= cutoff;
            index += 1;
            keep
        });
        self.run = Some(RunMeta {
            started: now,
            suite: self.suite,
            ..RunMeta::default()
        });
        self.opened = None;
        self.revision += 1;
    }

    /// The current run ended at `now` as `result`.
    pub fn end_run(&mut self, now: u64, result: RunResult) {
        if let Some(run) = &mut self.run
            && run.result.is_none()
        {
            run.secs = now.saturating_sub(run.started);
            run.result = Some(result);
        }
    }

    /// The run that began covers `places` load cells.
    pub fn set_run_places(&mut self, places: u32) {
        if let Some(run) = &mut self.run {
            run.places = places;
        }
    }

    /// A window that opens on a run that never ended: it was interrupted.
    pub fn close_unfinished_run(&mut self) {
        if let Some(run) = &mut self.run
            && run.result.is_none()
        {
            run.result = Some(RunResult::Interrupted);
        }
    }

    fn count(&self, level: Level) -> usize {
        self.lines().iter().filter(|l| l.level == level).count()
    }

    /// The last three lines that are not plain progress, oldest first.
    pub fn preview(&self) -> Vec<&LogLine> {
        let mut last: Vec<&LogLine> = self
            .log
            .iter()
            .rev()
            .filter(|l| l.level != Level::Info)
            .take(3)
            .collect();
        last.reverse();
        last
    }

    /// The indexes of the lines the filter and the search let through.
    pub fn shown(&self) -> Vec<usize> {
        let q = self.query.trim().to_lowercase();
        self.lines()
            .iter()
            .enumerate()
            .filter(|(_, l)| {
                self.filter.lets(l.level)
                    && (q.is_empty()
                        || l.text.to_lowercase().contains(&q)
                        || l.detail.to_lowercase().contains(&q))
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Opens a line of the full log, or closes it when it is open.
    pub fn toggle_line(&mut self, index: usize) {
        self.opened = if self.opened == Some(index) {
            None
        } else {
            Some(index)
        };
    }

    /// The header line of the tab's state: what the card says about the run.
    pub fn note(&self, ttw: bool) -> String {
        let n = self
            .running
            .map_or_else(|| self.suite.places(ttw), |p| p.total);
        format!(
            "Loads {n} places, a short look at each · about {} min",
            estimate_minutes_at(self.secs_per_cell(), n)
        )
    }

    /// The seconds a load cell takes in this profile, as its finished runs measured it.
    pub fn secs_per_cell(&self) -> f64 {
        measured_secs_per_cell(self.runs.iter().map(|r| &r.meta).chain(self.run.iter()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log() -> Vec<LogLine> {
        vec![
            LogLine::new(Level::Info, "00:00", "Stability test started", "5 mods"),
            LogLine::new(
                Level::Warning,
                "03:12",
                "Missing texture in WFO.esp",
                "grey shrub",
            ),
            LogLine::new(
                Level::Warning,
                "06:40",
                "Slow place load: Freeside (2.1 s)",
                "",
            ),
            LogLine::new(Level::Warning, "09:05", "Face tint mismatch", ""),
            LogLine::new(
                Level::Error,
                "11:00",
                "Crashed in Freeside",
                "access violation",
            ),
        ]
    }

    fn finished_run(state: &mut State, started: u64, text: &str) {
        state.begin_run(started);
        state.push_log(LogLine::new(Level::Info, "10:00:00", text, ""));
        state.end_run(started + 240, RunResult::Passed);
    }

    #[test]
    fn the_log_holds_the_current_run_only_and_older_runs_wait_in_the_picker() {
        let mut s = State::default();
        let day = 86_400;
        let now = 100 * day;
        finished_run(&mut s, now, "first");
        assert_eq!(s.lines().len(), 1);
        assert!(s.runs.is_empty());
        finished_run(&mut s, now + 600, "second");
        assert_eq!(
            s.lines().len(),
            1,
            "the first run is not stacked under the second"
        );
        assert_eq!(s.lines()[0].text, "second");
        assert_eq!(s.runs.len(), 1);
        assert_eq!(s.runs[0].meta.result, Some(RunResult::Passed));
        assert_eq!(s.runs[0].meta.secs, 240);
        s.view(Some(0));
        assert_eq!(s.lines()[0].text, "first");
        assert_eq!(s.shown_run().unwrap().started, now);
        assert_eq!(s.shown(), [0]);
        s.begin_run(now + 1200);
        assert_eq!(s.viewing, None, "a new run shows itself");
        s.view(Some(9));
        assert_eq!(s.viewing, None, "no such run");
    }

    #[test]
    fn old_runs_are_pruned_keeping_the_last_ten_or_thirty_days_whichever_is_more() {
        let day = 86_400;
        // Twelve runs a day apart: the ten newest stay, and so does anything under thirty days old, which here is all
        // of them when they are a day apart, so make them 40 days apart to see the count rule.
        let mut s = State::default();
        for i in 0..14 {
            finished_run(&mut s, 1000 * day + i * 40 * day, &format!("run {i}"));
        }
        s.begin_run(1000 * day + 14 * 40 * day);
        assert_eq!(s.runs.len(), RUNS_KEPT, "the count keeps ten");
        assert_eq!(s.runs.last().unwrap().lines[0].text, "run 13");
        assert_eq!(s.runs[0].lines[0].text, "run 4");
        // Close together, the days keep them all.
        let mut s = State::default();
        for i in 0..14 {
            finished_run(&mut s, 1000 * day + i * day, &format!("run {i}"));
        }
        s.begin_run(1000 * day + 14 * day);
        assert_eq!(s.runs.len(), 14, "thirty days keep more than ten runs");
        // Only the old ones past ten go.
        s.begin_run(1000 * day + 14 * day + 40 * day);
        assert_eq!(s.runs.len(), RUNS_KEPT);
    }

    #[test]
    fn a_run_that_never_ended_is_interrupted_and_the_picker_labels_say_when_how_and_how_long() {
        let mut s = State::default();
        s.begin_run(1_796_761_712);
        s.push_log(LogLine::new(
            Level::Info,
            "21:28:32",
            "Stability test started",
            "",
        ));
        assert_eq!(
            s.shown_run().unwrap().label(3600),
            "8 Dec 21:28 · Extended · Running"
        );
        s.close_unfinished_run();
        assert_eq!(s.run.as_ref().unwrap().result, Some(RunResult::Interrupted));
        s.begin_run(1_796_761_712 + 600);
        assert_eq!(s.runs[0].meta.result, Some(RunResult::Interrupted));
        s.end_run(1_796_761_712 + 600 + 35, RunResult::Cancelled);
        s.end_run(1_796_761_712 + 9999, RunResult::Passed);
        assert_eq!(
            s.run.as_ref().unwrap().label(3600),
            "8 Dec 21:38 · Extended · Cancelled · 35 s"
        );
        assert_eq!(duration_label(240), "4 min");
        assert_eq!(stamp_at(0, 0), "Earlier");
        assert_eq!(RunResult::CouldNotRun.label(), "Could not run");
    }

    /// Issue 986: the times of the log were minutes into the run, counted from a different start for each source. A time is
    /// the instant the line was written, in the local zone.
    #[test]
    fn a_line_shows_the_local_time_of_day_it_was_written_at() {
        // 2026-12-08T20:28:32Z, the first line of a real run's log.jsonl.
        let at = 1_796_761_712;
        assert_eq!(clock_at(at, 0), "20:28:32");
        assert_eq!(clock_at(at, 3600), "21:28:32");
        assert_eq!(clock_at(at, -5 * 3600), "15:28:32");
        assert_eq!(clock_at(at, 5 * 3600 + 1800), "01:58:32");
        assert_eq!(clock_at(at + 59 * 60 + 28, 3600), "22:28:00");
        assert_eq!(clock_at(0, 3600), NO_TIME);
        assert_eq!(clock_at(u64::MAX, 3600).len(), 8);
    }

    #[test]
    fn the_run_covers_the_full_sweeps() {
        assert_eq!(place_count(false), 80);
        assert_eq!(place_count(true), 122);
        assert_eq!(estimate_minutes(80), 14);
        assert_eq!(estimate_minutes(122), 21);
        assert_eq!(estimate_minutes(1), 1);
        assert_eq!(estimate_minutes(0), 0);
    }

    #[test]
    fn a_running_test_says_the_place_and_the_progress() {
        let mut s = State::default();
        assert!(s.start(122));
        assert!(!s.start(80), "one run at a time");
        s.advance(23, 6, 0);
        let p = s.running.unwrap();
        assert_eq!(p.stage_line(), "Loading cells · 23 of 122");
        assert_eq!(
            p.step_line(),
            "Loading cells · 23 of 122 · crashes 0 · hitches 0"
        );
        assert!((p.fraction() - 22.0 / 122.0).abs() < 1e-6);
        s.advance(500, 7, 1);
        assert_eq!(s.running.unwrap().place, 122);
    }

    #[test]
    fn a_run_that_counted_no_hitches_says_nothing_about_them() {
        // The engine reports the place and the time of a run, not its hitches: the facts line must not claim there
        // were none.
        let mut s = State::default();
        s.start(80);
        s.advance_place(21, 12);
        assert_eq!(
            s.running.unwrap().step_line(),
            "Loading cells · 21 of 80 · crashes 0",
            "no hitch count, so no claim"
        );
        // What a run counted stays when a later report carries no count.
        s.advance(24, 13, 2);
        s.advance_place(25, 13);
        let p = s.running.unwrap();
        assert_eq!(
            p.step_line(),
            "Loading cells · 25 of 80 · crashes 0 · hitches 2"
        );
        assert_eq!(p.place, 25);
    }

    #[test]
    fn a_pass_gives_the_label_to_record_and_ends_the_run() {
        let mut s = State::default();
        assert_eq!(s.finish_passed(1, 1, 1), None);
        s.start(80);
        let label = s.finish_passed(1_700_000_000, 40, 1).unwrap();
        assert_eq!(label, "80 cells, 40 min, 1 hitch");
        assert!(s.running.is_none());
        let last = s.last.as_ref().unwrap();
        assert!(last.passed());
        assert_eq!(last.line(), "Extended · 14 Nov · 80 cells, 40 min, 1 hitch");
    }

    #[test]
    fn rapid_is_ten_places_and_two_minutes_and_extended_is_every_place() {
        assert_eq!(Suite::ALL, [Suite::Rapid, Suite::Extended]);
        assert_eq!(
            Suite::default(),
            Suite::Extended,
            "a run kept before there were two is Extended"
        );
        assert_eq!(
            (Suite::Rapid.places(false), Suite::Rapid.places(true)),
            (10, 10)
        );
        assert_eq!(
            (Suite::Extended.places(false), Suite::Extended.places(true)),
            (80, 122)
        );
        assert_eq!(Suite::Rapid.choice_label(false), "Rapid · about 2 min");
        assert_eq!(
            Suite::Extended.choice_label(false),
            "Extended · about 14 min"
        );
        assert_eq!(
            Suite::Extended.choice_label(true),
            "Extended · about 21 min"
        );
        assert!(Suite::Extended.counts_as_tested() && !Suite::Rapid.counts_as_tested());
    }

    #[test]
    fn the_choice_sets_the_note_the_run_and_the_result() {
        let mut s = State::default();
        assert_eq!(s.suite, Suite::Extended);
        assert_eq!(
            s.note(false),
            "Loads 80 places, a short look at each · about 14 min"
        );
        s.suite = Suite::Rapid;
        assert_eq!(
            s.note(true),
            "Loads 10 places, a short look at each · about 2 min"
        );
        s.start(Suite::Rapid.places(false));
        s.begin_run(1_700_000_000);
        assert_eq!(s.run.as_ref().unwrap().suite, Suite::Rapid);
        s.finish_passed(1_700_000_100, 2, 0).unwrap();
        s.end_run(1_700_000_100, RunResult::Passed);
        let last = s.last.as_ref().unwrap();
        assert_eq!(last.suite, Suite::Rapid);
        assert_eq!(last.line(), "Rapid · 14 Nov · 10 cells, 2 min, 0 hitches");
        assert_eq!(
            s.run.as_ref().unwrap().label(0),
            "14 Nov 22:13 · Rapid · Passed · 2 min"
        );
    }

    #[test]
    fn a_run_saved_without_a_suite_reads_as_extended() {
        let meta: RunMeta =
            serde_json::from_str(r#"{"started":1,"secs":2,"result":"Passed"}"#).unwrap();
        assert_eq!(meta.suite, Suite::Extended);
        let saved = serde_json::to_string(&RunMeta {
            suite: Suite::Rapid,
            ..meta
        })
        .unwrap();
        assert!(saved.contains("rapid"), "{saved}");
        assert_eq!(
            serde_json::from_str::<RunMeta>(&saved).unwrap().suite,
            Suite::Rapid
        );
    }

    #[test]
    fn a_crash_names_the_place_and_keeps_no_pass() {
        let mut s = State::default();
        s.start(80);
        s.finish_crashed(1_700_000_000, "Freeside", 11);
        let last = s.last.as_ref().unwrap();
        assert!(!last.passed());
        assert_eq!(last.line(), "Extended · 14 Nov · in Freeside after 11 min");
    }

    #[test]
    fn cancelling_keeps_the_last_result() {
        let mut s = State::default();
        s.start(80);
        s.finish_crashed(0, "Primm", 3);
        s.start(80);
        s.cancel();
        assert!(s.running.is_none() && s.last.is_some());
    }

    #[test]
    fn the_chip_needs_a_mod_that_is_on() {
        assert_eq!(Chip::of(false, false), None);
        assert_eq!(Chip::of(true, false), Some(Chip::NotTested));
        assert_eq!(Chip::of(true, true), Some(Chip::TestedStable));
    }

    #[test]
    fn dates_are_utc_days_and_short_months() {
        assert_eq!(short_date(0), "1 Jan");
        assert_eq!(short_date(1_709_164_800), "29 Feb");
        assert_eq!(short_date(1_732_752_000), "28 Nov");
    }

    #[test]
    fn the_preview_is_the_last_three_lines_that_are_not_progress() {
        let s = State {
            log: log(),
            ..State::default()
        };
        let texts: Vec<&str> = s.preview().iter().map(|l| l.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Slow place load: Freeside (2.1 s)",
                "Face tint mismatch",
                "Crashed in Freeside"
            ]
        );
        assert_eq!((s.warnings(), s.errors()), (3, 1));
    }

    #[test]
    fn show_in_log_opens_the_full_log_on_the_errors() {
        let mut s = State {
            log: log(),
            query: "texture".to_owned(),
            ..State::default()
        };
        s.show_crash_in_log();
        assert!(s.full_log_open);
        assert_eq!(s.filter, LogFilter::Errors);
        assert_eq!(s.shown(), vec![4]);
    }

    #[test]
    fn the_filter_and_the_search_narrow_the_log() {
        let mut s = State {
            log: log(),
            ..State::default()
        };
        assert_eq!(s.shown().len(), 5);
        s.filter = LogFilter::Warnings;
        assert_eq!(s.shown(), vec![1, 2, 3]);
        s.query = "  GREY ".to_owned();
        assert_eq!(
            s.shown(),
            vec![1],
            "the search reads the detail, in any case"
        );
        s.query = "zzz".to_owned();
        assert!(s.shown().is_empty());
    }

    #[test]
    fn a_line_opens_and_closes() {
        let mut s = State::default();
        s.toggle_line(2);
        assert_eq!(s.opened, Some(2));
        s.toggle_line(2);
        assert_eq!(s.opened, None);
    }

    #[test]
    fn the_note_follows_the_sweep() {
        let s = State::default();
        assert_eq!(
            s.note(false),
            "Loads 80 places, a short look at each · about 14 min"
        );
        assert_eq!(
            s.note(true),
            "Loads 122 places, a short look at each · about 21 min"
        );
    }

    #[test]
    fn the_log_keeps_the_newest_lines_and_the_opened_line_stays_the_same_line() {
        let mut s = State::default();
        for i in 0..LOG_MAX {
            s.push_log(LogLine::new(Level::Info, "00:00", &format!("line {i}"), ""));
        }
        s.toggle_line(LOG_MAX - 1);
        s.push_log(LogLine::new(Level::Warning, "00:01", "newest", ""));
        assert_eq!(s.log.len(), LOG_MAX);
        assert_eq!(s.log[0].text, "line 1");
        assert_eq!(s.log[LOG_MAX - 1].text, "newest");
        assert_eq!(s.opened, Some(LOG_MAX - 2));
        assert_eq!(s.revision, u64::try_from(LOG_MAX).unwrap() + 1);
        assert_eq!(s.log[LOG_MAX - 2].text, "line 4999");
        s.toggle_line(0);
        s.push_log(LogLine::new(Level::Info, "00:02", "x", ""));
        assert_eq!(s.opened, None, "the opened line went with the oldest");
    }

    #[test]
    fn a_clock_reads_minutes_and_seconds() {
        assert_eq!(clock(0), "00:00");
        assert_eq!(clock(192), "03:12");
        assert_eq!(clock(7_325), "122:05");
    }

    #[test]
    fn a_log_line_is_saved_and_read_back() {
        let line = LogLine::new(Level::Error, "11:02", "Stopped", "why");
        let text = serde_json::to_string(&line).unwrap();
        assert_eq!(serde_json::from_str::<LogLine>(&text).unwrap(), line);
    }

    fn passed(places: u32, secs: u64) -> RunLog {
        RunLog {
            meta: RunMeta {
                places,
                secs,
                result: Some(RunResult::Passed),
                ..RunMeta::default()
            },
            lines: Vec::new(),
        }
    }

    #[test]
    fn the_estimate_before_a_run_is_the_measured_pace_times_the_cells() {
        let mut s = State::default();
        assert_eq!(
            s.secs_per_cell(),
            DEFAULT_SECS_PER_CELL,
            "no history: the default"
        );
        assert_eq!(estimate_minutes_at(s.secs_per_cell(), 80), 14);
        // Two passed runs: 80 cells in 480 s and 122 cells in 1_220 s: 1_700 s over 202 cells.
        s.runs = vec![passed(80, 480), passed(122, 1_220)];
        let pace = 1_700.0 / 202.0;
        assert!((s.secs_per_cell() - pace).abs() < 1e-9);
        assert_eq!(estimate_minutes_at(s.secs_per_cell(), 80), 12);
        // A run that crashed or whose cells are not known says nothing about the pace.
        let mut crashed = passed(80, 9_000);
        crashed.meta.result = Some(RunResult::Crashed);
        s.runs.push(crashed);
        s.runs.push(passed(0, 9_000));
        assert!((s.secs_per_cell() - pace).abs() < 1e-9);
        assert!(s.note(false).ends_with("about 12 min"), "{}", s.note(false));
    }

    #[test]
    fn mid_run_the_time_left_is_the_cells_left_at_the_pace_of_the_run() {
        // At the run's own pace of 8 s a cell after many cells, the left time is (N - k) * 8.
        let (n, k, t) = (122, 100, 8.0);
        let left = left_secs(10.0, k, n, f64::from(k) * t);
        assert!((left - f64::from(n - k) * t).abs() < 3.0, "{left}");
        // With no cell done, it is the measured pace.
        assert!((left_secs(10.0, 0, n, 0.0) - 1_220.0).abs() < 1e-9);
        // The weight moves to the run's own pace as the cells are done.
        let early = blended_secs_per_cell(10.0, 5, 20.0);
        let later = blended_secs_per_cell(10.0, 50, 200.0);
        assert!(
            (early - 7.0).abs() < 1e-9 && (later - 4.5454).abs() < 1e-3,
            "{early} {later}"
        );
        assert!(later < early);
        // Nothing is left after the last cell.
        assert_eq!(left_secs(10.0, 122, 122, 900.0), 0.0);
    }
}
