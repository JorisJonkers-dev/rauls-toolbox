// SPDX-License-Identifier: GPL-3.0-only

//! Compares a run with an earlier one of the same suite on the same machine.
//!
//! The time at a place is cut into slices, and each slice is one measurement. The same slice of two runs has the same work in it,
//! so how much the differences of the slices differ from each other says how much of a difference is chance.

use std::collections::BTreeMap;
use std::fmt;

use nvdiag_contract::benchmark::{BenchmarkReport, Sample};
use nvdiag_core::benchmark::{Budget, Verdict, compare};
use nvengine_app::frames::{Frame, Stutter};

use crate::pace;
use crate::table::Took;
use crate::trip::Measured;

/// Into so many slices the time at a place is cut.
const SLICES: usize = 6;
/// A mean of so many slices is within so many standard errors in 999 of 1000 cases (Student's t with one slice less). A run has
/// some sixty numbers, so with 95 of 100 two runs of one build would differ in some of them each time.
const SURE: f64 = 6.87;
/// No change is smaller than this share, however alike the slices are: two runs of one build, one right after the other, differ
/// by less.
const LEAST: f64 = 0.05;
/// The name that counts stutters. They are few, so chance is the root of their number.
const STUTTERS: &str = "stutters";
/// The name of what the card worked, and of the clock it had.
const CARD: &str = "card";
const CLOCK: &str = "clock of the card";
/// The frames with a tick of the game, and those without one. A place where every frame has one has none of the others.
const TICKS: [(&str, bool); 2] = [("without a tick", false), ("with a tick", true)];
/// So many stutters more than none are chance.
const FEW: f64 = 3.0;

/// What a run measured.
pub fn report(id: &str, scenario: &str, all: &[Measured]) -> BenchmarkReport {
    let version = include_str!("../../../nvengine/version.txt").trim_ascii();
    let mut report = BenchmarkReport::new(id, scenario, "nvengine", version);
    report.samples = all.iter().flat_map(of_place).collect();
    report
}

/// The numbers of one place, each once for every slice of every round: a run that begins again measures it again.
fn of_place(place: &Measured) -> Vec<Sample> {
    place
        .rounds()
        .flat_map(|frames| of_round(&place.name, place.clock, frames, &place.stutters))
        .collect()
}

/// The numbers of one round at a place, each once for every slice. A round has its own span, so that no slice holds the time
/// between two rounds, where the place was not measured at all.
fn of_round(
    place: &str,
    clock: Option<f64>,
    frames: &[Frame],
    stutters: &[Stutter],
) -> Vec<Sample> {
    let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
        return Vec::new();
    };
    #[expect(clippy::cast_precision_loss, reason = "a few slices")]
    let long = ((last.begins - first.begins) / SLICES as f64).max(f64::MIN_POSITIVE);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few slices"
    )]
    let slice = |frame: &Frame| (((frame.begins - first.begins) / long) as usize).min(SLICES - 1);
    let mut slices = vec![Vec::new(); SLICES];
    for frame in frames {
        slices[slice(frame)].push(*frame);
    }
    let is_of_this =
        |stutter: &&Stutter| (first.begins..=last.begins).contains(&stutter.frame.begins);
    let mut counted = [0_u32; SLICES];
    for stutter in stutters.iter().filter(is_of_this) {
        counted[slice(&stutter.frame)] += 1;
    }
    let mut samples = Vec::new();
    for (at, (frames, stutters)) in (0_u32..).zip(slices.iter().zip(counted)) {
        let took = Took::of(frames);
        let mut numbers = vec![
            ("half", "ms", took.half),
            ("99 of 100", "ms", took.most),
            ("main world", "ms", Took::half(frames, Frame::main)),
            ("render world", "ms", Took::half(frames, Frame::render)),
            (STUTTERS, "stutters", f64::from(stutters)),
        ];
        if let Some(card) = Took::card(frames) {
            numbers.push((CARD, "ms", card));
        }
        if let Some(clock) = clock {
            numbers.push((CLOCK, "MHz", clock));
        }
        for (ticks, with) in TICKS {
            if let Some([took, _]) = Took::by_ticks(frames, with) {
                numbers.push((ticks, "ms", took));
            }
        }
        for (name, unit, value) in numbers {
            samples.push(Sample {
                metric: format!("{place}: {name}"),
                unit: unit.to_owned(),
                value,
                started: format!(
                    "{:.0} ms after the start",
                    first.begins + long * f64::from(at)
                ),
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "some seconds"
                )]
                duration_ms: long as u64,
            });
        }
    }
    samples
}

/// The values of each number of a report.
type Values<'a> = BTreeMap<&'a str, Vec<f64>>;

/// All of them, in the order of the slices.
fn values(report: &BenchmarkReport) -> Values<'_> {
    let mut all = Values::new();
    for sample in &report.samples {
        all.entry(&sample.metric).or_default().push(sample.value);
    }
    all
}

#[expect(clippy::cast_precision_loss, reason = "a few slices")]
fn mean(of: &[f64]) -> f64 {
    of.iter().sum::<f64>() / of.len().max(1) as f64
}

/// How much of the first can be chance in the difference of the two, as a share.
fn chance(name: &str, before: &[f64], now: &[f64]) -> f64 {
    if name.ends_with(STUTTERS) {
        let (before, now): (f64, f64) = (before.iter().sum(), now.iter().sum());
        return if before > 0.0 {
            2.0 * (before + now).sqrt() / before
        } else if now <= FEW {
            f64::INFINITY
        } else {
            0.0
        };
    }
    let differences: Vec<_> = now
        .iter()
        .zip(before)
        .map(|(now, before)| now - before)
        .collect();
    if differences.len() < 2 || before.len() != now.len() {
        // Nobody knows how much is chance.
        return 1.0;
    }
    let middle = mean(&differences);
    let squares: f64 = differences.iter().map(|one| (one - middle).powi(2)).sum();
    #[expect(clippy::cast_precision_loss, reason = "a few slices")]
    let count = differences.len() as f64;
    let error = (squares / (count - 1.0) / count).sqrt();
    (SURE * error / mean(before).abs().max(f64::MIN_POSITIVE)).max(LEAST)
}

/// A number that is not what it was, beyond chance.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub name: String,
    pub before: f64,
    pub now: f64,
    pub is_worse: bool,
}

/// The clock of the card at a place, if both runs know it and it is not the same clock.
fn other_clock(place: &str, before: &Values<'_>, now: &Values<'_>) -> Option<[f64; 2]> {
    let name = format!("{place}: {CLOCK}");
    let [before, now] = [before, now].map(|all| all.get(name.as_str()).map(|clock| mean(clock)));
    let both = [before?, now?];
    pace::is_another(both[0], both[1]).then_some(both)
}

/// The place of a time of the card.
fn place_of_card(name: &str) -> Option<&str> {
    name.strip_suffix(CARD)?.strip_suffix(": ")
}

/// Where the card had another clock than in the run before, in words. Its times are not compared there: a card that has more to
/// do runs faster, and then the same work takes it less time.
pub fn clocks(before: &BenchmarkReport, now: &BenchmarkReport) -> Vec<String> {
    let (before, now) = (values(before), values(now));
    let places = before.keys().filter_map(|name| place_of_card(name));
    let others = places.filter_map(|place| Some((place, other_clock(place, &before, &now)?)));
    let words = others.map(|(place, [before, now])| {
        format!(
            "{place}: the card ran at {now:.0} MHz and at {before:.0} before, so its times are not compared"
        )
    });
    words.collect()
}

/// Everything that changed, the worst first. The error names what one of the two did not measure.
pub fn changes(before: &BenchmarkReport, now: &BenchmarkReport) -> Result<Vec<Change>, String> {
    let (of_before, of_now) = (values(before), values(now));
    let mut budget = Budget::new();
    let mut chances = BTreeMap::new();
    for (name, before) in &of_before {
        let has_other_clock = |place| other_clock(place, &of_before, &of_now).is_some();
        if name.ends_with(CLOCK) || place_of_card(name).is_some_and(has_other_clock) {
            continue;
        }
        let Some(now) = of_now.get(name) else {
            if TICKS.iter().any(|(ticks, _)| name.ends_with(ticks)) {
                continue;
            }
            // The card says no times on some machines.
            return Err(format!("only the baseline has \"{name}\""));
        };
        let chance = chance(name, before, now);
        chances.insert(*name, chance);
        budget = budget.lower_is_better(name, chance);
    }
    let mut all = Vec::new();
    for metric in compare(before, now, &budget) {
        // A baseline of another engine version can have another unit, and no change can be said of it. Silence here would
        // count a run that cannot be compared as one that was as fast as the baseline.
        if metric.verdict == Verdict::UnitMismatch {
            return Err(format!(
                "the baseline has \"{}\" in another unit",
                metric.metric
            ));
        }
        let (Some(before), Some(now)) = (metric.baseline, metric.candidate) else {
            continue;
        };
        let is_worse = metric.verdict == Verdict::Regressed;
        let change = metric.regression.unwrap_or_default();
        let is_better = change < -chances[metric.metric.as_str()];
        if is_worse || is_better {
            all.push((
                change,
                Change {
                    name: metric.metric,
                    before,
                    now,
                    is_worse,
                },
            ));
        }
    }
    all.sort_by(|one, other| other.0.total_cmp(&one.0));
    Ok(all.into_iter().map(|(_, change)| change).collect())
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            name, before, now, ..
        } = self;
        write!(f, "{name} {now:.2} instead of {before:.2}")
    }
}

/// What is said of the changes in a few words: how many there are, and the one that changed most of each kind. After it stands
/// at how many places the card had [another clock](clocks).
pub fn says(changes: &[Change], other_clocks: &[String]) -> String {
    let clocks = match other_clocks.len() {
        0 => String::new(),
        count => format!("; the card not compared at {count}, it had another clock"),
    };
    if changes.is_empty() {
        return format!("as fast as the baseline{clocks}");
    }
    // The worst comes first and the best last.
    let worse = changes.iter().filter(|change| change.is_worse);
    let better = changes.iter().rev().filter(|change| !change.is_worse);
    let says = |word: &str, mut all: Vec<&Change>| {
        let count = all.len();
        all.truncate(1);
        let most = all.pop()?;
        Some(match count {
            1 => format!("{word}: {most}"),
            _ => format!("{count} {word}, most {most}"),
        })
    };
    let both = [
        says("WORSE", worse.collect()),
        says("better", better.collect()),
    ];
    both.into_iter().flatten().collect::<Vec<_>>().join("; ") + &clocks
}

/// All of them, the worst first, each in a line of its own.
pub fn every(changes: &[Change]) -> String {
    let lines = changes.iter().map(|change| {
        let word = if change.is_worse { "WORSE" } else { "better" };
        format!("{word}: {change}\n")
    });
    lines.collect()
}

#[cfg(test)]
mod tests {
    use nvengine_app::frames::Cause;

    use super::*;

    /// Numbers that jump about like the frames of a real run, the same for each seed.
    fn jumps(seed: u32) -> impl Iterator<Item = f64> {
        let mut state = u64::from(seed) * 2 + 1;
        std::iter::repeat_with(move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            #[expect(clippy::cast_precision_loss, reason = "a number between 0 and 1")]
            let jump = (state >> 40) as f64 / f64::from(1 << 24);
            jump
        })
    }

    /// Seven seconds at a place with frames of about two milliseconds, which are longer by this share. In the middle of the way
    /// they take more in each run.
    fn run(seed: u32, longer: f64) -> BenchmarkReport {
        let mut begins = 0.0;
        let frames = jumps(seed).map(|jump| {
            let way = if (2000.0..4000.0).contains(&begins) {
                0.6
            } else {
                0.0
            };
            let took = (1.8 + way + jump * 0.4) * longer;
            let frame = Frame::new(0, begins, took);
            begins += took;
            frame
        });
        let frames = frames.take_while(|frame| frame.begins < 7000.0);
        let place = Measured {
            name: "walk".to_owned(),
            frames: frames.collect(),
            rounds: vec![0],
            hidden: Vec::new(),
            passes: Vec::new(),
            stutters: Vec::new(),
            still: Vec::new(),
            slow: BTreeMap::new(),
            ticks: 0,
            work: None,
            comes: false,
            there: None,
            others: None,
            seen: None,
            clock: None,
            memory: [0; 2],
        };
        report("r", "s", &[place])
    }

    #[test]
    fn the_same_twice_is_no_change_and_a_tenth_is_one() {
        for seed in 0..20 {
            let (before, now) = (run(seed, 1.0), run(seed + 100, 1.0));
            assert_eq!(changes(&before, &now), Ok(Vec::new()), "{seed}");
            let slower = changes(&before, &run(seed + 200, 1.1)).unwrap();
            let half = slower.iter().find(|change| change.name == "walk: half");
            assert!(
                half.is_some_and(|change| change.is_worse),
                "{seed}: {slower:?}"
            );
            let faster = changes(&before, &run(seed + 300, 0.85)).unwrap();
            assert!(!faster.is_empty() && faster.iter().all(|change| !change.is_worse));
        }
        assert_eq!(says(&[], &[]), "as fast as the baseline");
    }

    /// The same run with a card that took so long at this clock.
    fn with_card(took: f64, clock: Option<f64>) -> BenchmarkReport {
        let mut report = run(1, 1.0);
        let slices = report.samples.clone();
        let slices = slices.iter().filter(|sample| sample.metric == "walk: half");
        for slice in slices {
            let mut adds = |name: &str, unit: &str, value| {
                report.samples.push(Sample {
                    metric: format!("walk: {name}"),
                    unit: unit.to_owned(),
                    value,
                    ..slice.clone()
                });
            };
            adds(CARD, "ms", took);
            if let Some(clock) = clock {
                adds(CLOCK, "MHz", clock);
            }
        }
        report
    }

    #[test]
    fn the_times_of_a_card_with_another_clock_are_not_compared() {
        let before = with_card(2.0, Some(1550.0));
        // The same work at a third more of the clock is no gain, and a slower card is no loss.
        for (took, clock) in [(1.5, 2050.0), (2.6, 1200.0)] {
            let now = with_card(took, Some(clock));
            assert_eq!(changes(&before, &now), Ok(Vec::new()));
            let clocks = clocks(&before, &now);
            let text = format!(
                "walk: the card ran at {clock:.0} MHz and at 1550 before, so its times are not compared"
            );
            assert_eq!(clocks, [text]);
            assert_eq!(
                says(&[], &clocks),
                "as fast as the baseline; the card not compared at 1, it had another clock"
            );
        }
        // At the same clock it is one, and a machine that does not say its clock is compared as before.
        for clock in [Some(1500.0), None] {
            let now = with_card(1.5, clock);
            assert_eq!(clocks(&before, &now), Vec::<String>::new());
            let changes = changes(&before, &now).unwrap();
            assert_eq!(changes.len(), 1, "{changes:?}");
            assert!(changes[0].name == "walk: card" && !changes[0].is_worse);
        }
    }

    #[test]
    fn many_changes_are_said_in_few_words() {
        let change = |name: &str, now, is_worse| Change {
            name: name.to_owned(),
            before: 2.0,
            now,
            is_worse,
        };
        let all = [
            change("door: half", 4.0, true),
            change("hill: half", 1.5, false),
            change("walk: half", 1.0, false),
        ];
        assert_eq!(
            says(&all, &[]),
            "WORSE: door: half 4.00 instead of 2.00; 2 better, most walk: half 1.00 instead of 2.00"
        );
        assert_eq!(every(&all).lines().count(), 3);
        assert!(every(&all).starts_with("WORSE: door: half 4.00"));
    }

    #[test]
    fn a_few_stutters_are_chance_and_many_are_not() {
        assert!(chance(STUTTERS, &[0.0], &[3.0]).is_infinite());
        assert!(chance(STUTTERS, &[0.0], &[4.0]) < 0.1);
        // 10 and 18 can be the same, 10 and 40 cannot.
        assert!(0.8 <= chance(STUTTERS, &[10.0], &[18.0]));
        assert!(3.0 > chance(STUTTERS, &[10.0], &[40.0]));
        // With one slice nobody knows.
        assert!((chance("half", &[2.0], &[3.0]) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn what_is_gone_is_named() {
        let before = run(1, 1.0);
        let mut now = run(2, 1.0);
        now.samples.retain(|sample| sample.metric != "walk: half");
        let why = changes(&before, &now).unwrap_err();
        assert_eq!(why, "only the baseline has \"walk: half\"");
        // A faster engine can have frames without a tick where there were none before, and the other way round.
        let mut now = run(2, 1.0);
        let has_no_tick = |sample: &Sample| sample.metric.ends_with("without a tick");
        assert!(now.samples.iter().any(has_no_tick));
        now.samples.retain(|sample| !has_no_tick(sample));
        assert_eq!(changes(&before, &now), Ok(Vec::new()));
    }

    #[test]
    fn the_rounds_of_a_soak_are_sliced_one_by_one() {
        // Two rounds of fifty frames of two milliseconds, a minute apart: the time between them is no slice.
        let round = |begins: f64| {
            (0..50)
                .map(|at| Frame::new(0, begins + f64::from(at) * 2.0, 2.0))
                .collect::<Vec<_>>()
        };
        let mut frames = round(0.0);
        frames.extend(round(60_000.0));
        let place = Measured {
            name: "walk".to_owned(),
            frames,
            rounds: vec![0, 50],
            hidden: Vec::new(),
            passes: Vec::new(),
            stutters: vec![Stutter {
                frame: Frame::new(0, 40.0, 20.0),
                drawn: Frame::new(0, 40.0, 20.0),
                usual: 2.0,
                cause: Cause::Taken,
                above: 10.0,
                shares: Vec::new(),
                read: 0,
                before: Vec::new(),
                last: Vec::new(),
            }],
            still: Vec::new(),
            slow: BTreeMap::new(),
            ticks: 0,
            work: None,
            comes: false,
            there: None,
            others: None,
            seen: None,
            clock: None,
            memory: [0; 2],
        };
        let report = report("r", "s", &[place]);
        let half = |report: &BenchmarkReport| {
            report
                .samples
                .iter()
                .filter(|sample| sample.metric == "walk: half")
                .map(|sample| (sample.value, sample.duration_ms))
                .collect::<Vec<_>>()
        };
        let half = half(&report);
        assert_eq!(half.len(), 2 * SLICES);
        assert!(
            half.iter()
                .all(|(value, long)| *value > 0.0 && *long < 1000),
            "{half:?}"
        );
        // A stutter belongs to the round it happened in, and no other.
        let stutters: f64 = report
            .samples
            .iter()
            .filter(|sample| sample.metric == "walk: stutters")
            .map(|sample| sample.value)
            .sum();
        assert_eq!(stutters, 1.0);
    }

    #[test]
    fn a_number_of_the_baseline_in_another_unit_is_not_unchanged() {
        let mut before = run(1, 1.0);
        for sample in &mut before.samples {
            if sample.metric == "walk: half" {
                // A baseline of an older engine can have the time in seconds.
                sample.unit = "s".to_owned();
                sample.value /= 1000.0;
            }
        }
        let why = changes(&before, &run(2, 1.0)).unwrap_err();
        assert_eq!(why, "the baseline has \"walk: half\" in another unit");
    }
}
