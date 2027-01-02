// SPDX-License-Identifier: GPL-3.0-only

//! The numbers of a run as somebody reads them.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use nvengine_app::frames::{Cause, Frame, Happens, Part, Stutter};

use crate::trip::Measured;

/// What the engine has to reach, in milliseconds: half of all frames, 99 of 100, and every one.
pub const HALF: f64 = 2.0;
pub const MOST: f64 = 3.0;
pub const EVERY: f64 = 8.0;
/// What a tick of the game may take, in milliseconds: the one in the middle, and 99 of 100. Above them the ticks get a
/// thread of their own (#765).
pub const TICK_HALF: f64 = 1.0;
pub const TICK_MOST: f64 = 3.0;
/// The longest time for which nothing may move on the loading screen, in milliseconds. Then it looks as if the program hangs.
pub const STILL: f64 = 100.0;
/// So many threads of the processor other programs may have in a run that counts.
const QUIET: f64 = 2.0;
/// So many passes are in the table.
const LISTED: usize = 16;
/// A thread that waited so long for a processor counts, in milliseconds. It takes a little each time that one wakes up.
const WAITED: f64 = 0.5;
/// So many stutters of a place have a line of their own.
const WORST: usize = 5;

/// The one in the middle: the smallest time that half of all does not pass.
pub fn middle(times: &mut [f64]) -> f64 {
    part_of(times, 0.5)
}

/// The smallest time that at least this share of all does not pass.
fn part_of(times: &mut [f64], share: f64) -> f64 {
    if times.is_empty() {
        return 0.0;
    }
    times.sort_by(f64::total_cmp);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a run has some ten thousand frames"
    )]
    let rank = (times.len() as f64 * share).ceil() as usize;
    times[rank.saturating_sub(1).min(times.len() - 1)]
}

/// How long the frames of a place were.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Took {
    pub per_second: f64,
    pub half: f64,
    pub most: f64,
    pub worst: f64,
}

impl Took {
    pub fn of(frames: &[Frame]) -> Self {
        let mut took: Vec<_> = frames.iter().map(|frame| frame.took).collect();
        let sum: f64 = took.iter().sum();
        #[expect(
            clippy::cast_precision_loss,
            reason = "a run has some ten thousand frames"
        )]
        let per_second = if sum > 0.0 {
            took.len() as f64 * 1000.0 / sum
        } else {
            0.0
        };
        Self {
            per_second,
            half: part_of(&mut took, 0.5),
            most: part_of(&mut took, 0.99),
            worst: part_of(&mut took, 1.0),
        }
    }

    /// The value of the frame in the middle.
    pub fn half(frames: &[Frame], what: impl Fn(&Frame) -> f64) -> f64 {
        middle(&mut frames.iter().map(what).collect::<Vec<_>>())
    }

    /// What the card worked on the frame in the middle, if it says so.
    pub fn card(frames: &[Frame]) -> Option<f64> {
        let mut card: Vec<_> = frames.iter().filter_map(|frame| frame.card).collect();
        (!card.is_empty()).then(|| middle(&mut card))
    }

    /// The frame in the middle among those with a tick or without one, and what the main world takes of it. How many frames have
    /// a tick depends on how fast they are, so the middle of all of them jumps when they get faster.
    pub fn by_ticks(frames: &[Frame], with: bool) -> Option<[f64; 2]> {
        let is_one = |frame: &&Frame| (frame.happened(Happens::Tick) > 0) == with;
        let of: Vec<_> = frames.iter().filter(is_one).copied().collect();
        let half = || {
            [
                Self::half(&of, |frame| frame.took),
                Self::half(&of, Frame::main),
            ]
        };
        (!of.is_empty()).then(half)
    }

    fn is_good(&self) -> bool {
        self.half <= HALF && self.most <= MOST && self.worst <= EVERY
    }
}

/// The value that 99 of 100 frames do not pass.
fn most(frames: &[Frame], what: impl Fn(&Frame) -> f64) -> f64 {
    part_of(&mut frames.iter().map(what).collect::<Vec<_>>(), 0.99)
}

fn over(frames: &[Frame], limit: f64) -> usize {
    frames.iter().filter(|frame| frame.took > limit).count()
}

/// The frames that are over the limit for every one.
fn late(frames: &[Frame]) -> impl Iterator<Item = &Frame> {
    frames.iter().filter(|frame| frame.took > EVERY)
}

/// How many of these late frames waited for a processor, and for how long. They stay late: this only says that the reason is not
/// in the engine alone.
fn waited<'a>(late: impl Iterator<Item = &'a Frame>) -> String {
    let all: Vec<_> = late.map(|frame| (frame.took, frame.waited)).collect();
    if all.is_empty() {
        return String::new();
    }
    let known = all
        .iter()
        .filter_map(|(took, waited)| Some((took, waited.as_ref()?.most())));
    let known: Vec<_> = known.collect();
    if known.is_empty() {
        return " (nobody knows here whether one waited for a processor)".to_owned();
    }
    let long: Vec<_> = known
        .iter()
        .filter(|(_, waited)| *waited >= WAITED)
        .collect();
    let waited = long.iter().map(|(_, waited)| *waited);
    let shortest = waited.clone().fold(f64::INFINITY, f64::min);
    let longest = waited.fold(0.0, f64::max);
    let only = long
        .iter()
        .filter(|(took, waited)| *took - waited <= EVERY)
        .count();
    match long.len() {
        0 => " (none of them waited for a processor)".to_owned(),
        count => format!(
            " ({count} of them waited {shortest:.1} to {longest:.1} ms for a processor, and {only} would not be late without that)"
        ),
    }
}

/// The late frames of each place that waited for a processor, the longest first, and which thread it was.
pub fn of_waiting(all: &[Measured]) -> String {
    let mut text = String::new();
    for place in all {
        let waits = late(&place.frames).filter_map(|frame| Some((frame, frame.waited?)));
        let mut waits: Vec<_> = waits
            .filter(|(_, waited)| waited.most() >= WAITED)
            .collect();
        if waits.is_empty() {
            continue;
        }
        let _ = writeln!(
            text,
            "{}: {} over {EVERY} ms{}",
            place.name,
            over(&place.frames, EVERY),
            waited(late(&place.frames))
        );
        waits.sort_by(|one, other| other.0.took.total_cmp(&one.0.took));
        for (frame, waited) in waits.iter().take(WORST) {
            let _ = writeln!(
                text,
                "  frame {} took {:.1} ms; for a processor waited the main world {:.1}, the render world {:.1}, one of the pool {:.1}",
                frame.number, frame.took, waited.main, waited.render, waited.pool
            );
        }
    }
    text
}

/// The table of all places. All times are in milliseconds.
pub fn of_frames(all: &[Measured]) -> String {
    let mut text = format!(
        "| Place | Frames in a second | Half within, ms | 99 of 100 | The worst | Main world | Render world | The card | Without a tick: frame, main world | With one | A tick | Frames | Over {MOST} ms | Over {EVERY} ms | Stutters | Cells | All there, ms | Behind the loading screen: frames, the worst | Others, threads |\n| --- | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: |\n",
    );
    for place in all {
        let frames = &place.frames;
        let took = Took::of(frames);
        let ticks: Vec<_> = frames.iter().map(|frame| frame.part(Part::Ticks)).collect();
        #[expect(clippy::cast_precision_loss, reason = "a run has some thousand ticks")]
        let tick = ticks.iter().sum::<f64>() / place.ticks.max(1) as f64;
        let by_ticks = |with| {
            let of = Took::by_ticks(frames, with);
            of.map_or(String::new(), |[took, main]| {
                format!("{took:.2}, {main:.2}")
            })
        };
        let _ = writeln!(
            text,
            "| {} | {:.0} | {:.2} | {:.2} | {:.1} | {:.2} | {:.2} | {} | {} | {} | {tick:.2} | {} | {} | {} | {} | {} | {} | {} | {} |",
            place.name,
            took.per_second,
            took.half,
            took.most,
            took.worst,
            Took::half(frames, Frame::main),
            Took::half(frames, Frame::render),
            card(place),
            by_ticks(false),
            by_ticks(true),
            frames.len(),
            over(frames, MOST),
            over(frames, EVERY),
            place.stutters.len(),
            cells(frames),
            there(place),
            hidden(place),
            place
                .others
                .map_or("?".to_owned(), |others| format!("{others:.1}")),
        );
    }
    text
}

/// What the card worked on the frame in the middle, and how fast it ran.
fn card(place: &Measured) -> String {
    let Some(card) = Took::card(&place.frames) else {
        return "?".to_owned();
    };
    place.clock.map_or_else(
        || format!("{card:.2}"),
        |clock| format!("{card:.2} at {clock:.0} MHz"),
    )
}

/// How many cells came near or were left.
fn cells(frames: &[Frame]) -> u32 {
    let cells = frames.iter().map(|frame| frame.happened(Happens::Cell));
    cells.sum()
}

/// How long somebody who came had to wait for everything.
fn there(place: &Measured) -> String {
    match (place.comes, place.there) {
        (false, _) => String::new(),
        (true, Some(there)) => format!("{there:.0}"),
        (true, None) => "NEVER".to_owned(),
    }
}

/// How many frames nobody saw behind the loading screen, and how long the worst of them was.
fn hidden(place: &Measured) -> String {
    let still = still(place).map(|worst| format!("{}, {worst:.0}", place.hidden.len()));
    still.unwrap_or_default()
}

/// For how long nothing moved on the loading screen, when there was one.
fn still(place: &Measured) -> Option<f64> {
    (!place.hidden.is_empty()).then(|| Took::of(&place.hidden).worst)
}

/// The names of the places as the head of a table whose first column is this.
fn head(first: &str, all: &[Measured]) -> String {
    let mut text = format!("| {first} |");
    let mut line = String::from("| --- |");
    for place in all {
        let _ = write!(text, " {} |", place.name);
        line.push_str(" --: |");
    }
    format!("{text}\n{line}\n")
}

/// What each part of a frame takes at each place: the frame in the middle, and what 99 of 100 do not pass.
pub fn of_parts(all: &[Measured]) -> String {
    let mut text = head("Part, ms: half, 99 of 100", all);
    for part in Part::ALL {
        let cells = all.iter().map(|place| {
            let of = |frame: &Frame| frame.part(part);
            [Took::half(&place.frames, of), most(&place.frames, of)]
        });
        let cells: Vec<_> = cells.collect();
        if cells.iter().all(|[_, most]| *most < 0.005) {
            continue;
        }
        let _ = write!(text, "| {} |", part.says());
        for [half, most] in cells {
            let _ = write!(text, " {half:.2}, {most:.2} |");
        }
        text.push('\n');
    }
    let of = |frame: &Frame| frame.waited.map_or(0.0, |waited| waited.most());
    if all
        .iter()
        .flat_map(|place| &place.frames)
        .any(|frame| frame.waited.is_some())
    {
        text.push_str("| *waited for a processor* |");
        for place in all {
            let [half, most] = [Took::half(&place.frames, of), most(&place.frames, of)];
            let _ = write!(text, " {half:.2}, {most:.2} |");
        }
        text.push('\n');
    }
    if all.iter().any(|place| place.work.is_some()) {
        text.push_str("| draw calls |");
        for place in all {
            let calls = place.work.map_or(0, |work| work.all());
            let _ = write!(text, " {calls} |");
        }
        text.push('\n');
    }
    text
}

/// Whether the late frames of this run can be compared with those of another one.
pub fn of_the_start(frames_that_made_room: usize) -> String {
    match frames_that_made_room {
        0 => "No room for the commands of a frame was made, so the first frames with something new are late.".to_owned(),
        frames => format!("Room for the commands of a frame was made in the first {frames} frames."),
    }
}

/// What each pass of the card takes at each place, the longest first.
pub fn of_passes(all: &[Measured]) -> String {
    let mut most: BTreeMap<&str, f64> = BTreeMap::new();
    for pass in all.iter().flat_map(|place| &place.passes) {
        let time = most.entry(&pass.name).or_default();
        *time = time.max(pass.took);
    }
    let mut names: Vec<_> = most.into_iter().collect();
    names.sort_by(|one, other| other.1.total_cmp(&one.1));
    let mut text = head("Pass of the card, ms", all);
    let took = |place: &Measured, name: &str| {
        let pass = place.passes.iter().find(|pass| pass.name == name);
        pass.map(|pass| pass.took)
    };
    for (name, _) in names.iter().take(LISTED) {
        let _ = write!(text, "| {name} |");
        for place in all {
            match took(place, name) {
                Some(time) => {
                    let _ = write!(text, " {time:.2} |");
                }
                None => text.push_str(" |"),
            }
        }
        text.push('\n');
    }
    text.push_str("| *all that has no name* |");
    for place in all {
        let known = place.passes.iter().filter(|pass| !pass.is_inside());
        let known: f64 = known.map(|pass| pass.took).sum();
        let rest = Took::card(&place.frames).unwrap_or_default() - known;
        let _ = write!(text, " {rest:.2} |");
    }
    text.push('\n');
    text
}

/// The systems that were slow in a stutter, when somebody knows them.
fn systems(place: &Measured, stutter: &Stutter) -> String {
    let systems = place.slow.get(&stutter.frame.number);
    systems.map_or(String::new(), |systems| {
        format!("; slow systems: {systems}")
    })
}

/// The worst stutters of each place in a line each, and how much of the time each cause took.
pub fn of_stutters(all: &[Measured]) -> String {
    let mut text = String::new();
    for place in all {
        for stutter in place.still.iter().take(WORST) {
            let _ = writeln!(
                text,
                "{}, behind the loading screen: {stutter}{}",
                place.name,
                systems(place, stutter)
            );
        }
    }
    for place in all.iter().filter(|place| !place.stutters.is_empty()) {
        let _ = writeln!(text, "{}: {} stutters", place.name, place.stutters.len());
        for cause in Cause::ALL {
            let of_this = place.stutters.iter().filter(|one| one.cause == cause);
            let (count, time) =
                of_this.fold((0, 0.0), |(count, time), one| (count + 1, time + one.above));
            if count > 0 {
                let _ = writeln!(text, "  {count} by {}, {time:.0} ms in all", cause.says());
            }
        }
        let mut worst: Vec<_> = place.stutters.iter().collect();
        worst.sort_by(|one, other| other.above.total_cmp(&one.above));
        for stutter in worst.iter().take(WORST) {
            let _ = writeln!(text, "  {stutter}{}", systems(place, stutter));
        }
    }
    text
}

/// Every stutter with what each part of its frame took, for the folder of the run.
pub fn every_stutter(all: &[Measured]) -> String {
    let mut text = String::new();
    for place in all {
        for stutter in place.stutters.iter().chain(&place.still) {
            let _ = write!(text, "{}: {stutter}; of it", place.name);
            for part in Part::ALL {
                let took = stutter.part(part);
                if took >= 0.1 {
                    let _ = write!(text, " {} {took:.1},", part.says());
                }
            }
            let card = stutter.drawn.card.unwrap_or_default();
            let _ = writeln!(text, " the card {card:.1}{}", systems(place, stutter));
        }
    }
    text
}

/// Whether other programs had so much of the processor that the numbers say little, and where they had most.
pub fn is_loud(all: &[Measured]) -> Option<String> {
    let others = all
        .iter()
        .filter_map(|place| Some((place.others?, &place.name)));
    let (most, place) = others.max_by(|one, other| one.0.total_cmp(&other.0))?;
    (most > QUIET).then(|| format!("NOT QUIET: other programs had {most:.1} threads at {place}"))
}

/// The times of the ticks of a place, each the share that the ticks of one frame took of it. A frame with several ticks
/// gives their middle, because the lab cannot see them one by one.
fn tick_times(place: &Measured) -> Vec<f64> {
    place
        .frames
        .iter()
        .filter_map(|frame| {
            let ticks = frame.happened(Happens::Tick);
            (ticks > 0).then(|| frame.part(Part::Ticks) / f64::from(ticks))
        })
        .collect()
}

/// Whether these tick times are within what they may take, and the numbers: the one in the middle, and 99 of 100. None
/// when there are none.
fn ticks_judged(times: &mut [f64]) -> Option<(bool, f64, f64)> {
    if times.is_empty() {
        return None;
    }
    let half = middle(times);
    let most = part_of(times, 0.99);
    Some((half <= TICK_HALF && most <= TICK_MOST, half, most))
}

/// Whether the ticks of each place are within what they may take, as the frames of a place are judged for themselves,
/// and the numbers of the worst place with its name. None when no place had a tick.
fn ticks_of<'a>(places: impl IntoIterator<Item = (&'a str, Vec<f64>)>) -> Option<(bool, String)> {
    let mut worst: Option<(&str, bool, f64, f64)> = None;
    for (name, mut times) in places {
        let Some((good, half, most)) = ticks_judged(&mut times) else {
            continue;
        };
        // A place that is too slow is worse than one that is not; then the most, then the half.
        let is_worse = worst.is_none_or(|(_, w_good, w_half, w_most)| {
            (!good, most, half) > (!w_good, w_most, w_half)
        });
        if is_worse {
            worst = Some((name, good, half, most));
        }
    }
    let (name, good, half, most) = worst?;
    let word = if good { "OK" } else { "TOO SLOW" };
    let text = format!(
        "ticks {word} at {name}: half within {half:.2} ms ({TICK_HALF}), 99 of 100 within {most:.2} ({TICK_MOST})"
    );
    Some((good, text))
}

/// Whether the ticks of a run are within what they may take, judged for each place as its frames are, and the numbers
/// of the worst place with its name. None when no frame had a tick.
pub fn ticks_within(all: &[Measured]) -> Option<(bool, String)> {
    ticks_of(
        all.iter()
            .map(|place| (place.name.as_str(), tick_times(place))),
    )
}

/// What is said of a run in one line.
pub struct Verdict {
    pub is_good: bool,
    pub text: String,
}

/// Whether all places are as fast as they have to be, and the slowest of them.
pub fn verdict(all: &[Measured]) -> Verdict {
    let of_all = all.iter().map(|place| (place, Took::of(&place.frames)));
    let slowest = of_all
        .clone()
        .max_by(|one, other| one.1.half.total_cmp(&other.1.half));
    let stood = all
        .iter()
        .filter_map(|place| Some((still(place)?, &place.name)));
    let stood = stood.max_by(|one, other| one.0.total_cmp(&other.0));
    let ticks = ticks_within(all);
    let is_good = of_all.clone().all(|(_, took)| took.is_good())
        && stood.is_none_or(|(still, _)| still <= STILL)
        && ticks.as_ref().is_some_and(|(good, _)| *good);
    let stood = stood.map_or(String::new(), |(still, name)| {
        format!("; the loading screen stood still for {still:.0} ms at {name} ({STILL})")
    });
    // A run without a tick says so and does not pass: nothing says whether its ticks were within what they may take.
    let ticks = ticks.map_or_else(
        || "; no tick was measured".to_owned(),
        |(_, text)| format!("; {text}"),
    );
    let worst = of_all.max_by(|one, other| one.1.worst.total_cmp(&other.1.worst));
    let (Some((slow, half)), Some((bad, worst))) = (slowest, worst) else {
        return Verdict {
            is_good: false,
            text: "NOTHING was measured".to_owned(),
        };
    };
    let frames: usize = all.iter().map(|place| place.frames.len()).sum();
    let late = || all.iter().flat_map(|place| late(&place.frames));
    let (count, waited) = (late().count(), waited(late()));
    let stutters: usize = all.iter().map(|place| place.stutters.len()).sum();
    let word = if is_good { "OK" } else { "TOO SLOW" };
    Verdict {
        is_good,
        text: format!(
            "{word}: {:.0} frames in a second at {}, half within {:.2} ms ({HALF}), 99 of 100 within {:.2} ({MOST}), the worst {:.1} at {} ({EVERY}); {count} of {frames} over {EVERY} ms{waited}; {stutters} stutters{stood}{ticks}",
            half.per_second, slow.name, half.half, half.most, worst.worst, bad.name
        ),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use nvengine_app::frames::Waited;

    use crate::passes::Pass;

    use super::*;

    /// A place with frames that took so long.
    pub fn place(name: &str, took: &[f64]) -> Measured {
        let mut begins = 0.0;
        let frames = took.iter().map(|took| {
            let frame = Frame::new(0, begins, *took);
            begins += took;
            frame
        });
        Measured {
            name: name.to_owned(),
            frames: frames.collect(),
            rounds: vec![0],
            hidden: Vec::new(),
            passes: vec![Pass {
                name: "bloom".to_owned(),
                took: 0.25,
            }],
            stutters: Vec::new(),
            still: Vec::new(),
            slow: BTreeMap::new(),
            ticks: 1,
            work: None,
            comes: true,
            there: None,
            others: None,
            clock: None,
            seen: None,
            memory: [0; 2],
        }
    }

    #[test]
    fn a_run_without_a_tick_says_so_and_does_not_pass() {
        // The frames are within the aim, but no frame had a tick, so the run says so and does not pass.
        let fast = place("hill", &[1.5; 200]);
        let good = verdict(std::slice::from_ref(&fast));
        assert!(!good.is_good);
        assert!(
            good.text
                .starts_with("TOO SLOW: 667 frames in a second at hill"),
            "{}",
            good.text
        );
        assert!(
            good.text.ends_with("; no tick was measured"),
            "{}",
            good.text
        );

        // One frame of 200 that is too long is enough.
        let mut took = [1.5; 200];
        took[70] = 12.0;
        let bad = verdict(&[fast.clone(), place("door", &took)]);
        assert!(!bad.is_good);
        let text = "the worst 12.0 at door (8); 1 of 400 over 8 ms (nobody knows here whether one waited for a processor); 0";
        assert!(bad.text.contains(text), "{}", bad.text);
        assert!(!verdict(&[place("slow", &[2.5; 200])]).is_good);
        assert!(!verdict(&[]).is_good);
    }

    #[test]
    fn a_late_frame_that_waited_for_a_processor_is_named_and_stays_late() {
        let waits = |pool| {
            Some(Waited {
                main: 0.25,
                render: 0.125,
                pool,
            })
        };
        let mut took = [1.5; 200];
        [took[20], took[70], took[90]] = [9.0, 30.0, 12.0];
        let mut lake = place("lake", &took);
        for frame in &mut lake.frames {
            frame.waited = waits(0.0);
        }
        let said = |place: &Measured| verdict(std::slice::from_ref(place));
        let none = "3 of 200 over 8 ms (none of them waited for a processor); 0 stutters";
        assert!(said(&lake).text.contains(none), "{}", said(&lake).text);
        assert_eq!(of_waiting(std::slice::from_ref(&lake)), "");

        lake.frames[20].waited = waits(2.0);
        lake.frames[70].waited = waits(4.25);
        // One that was in time does not count, however long it waited.
        lake.frames[71].waited = waits(1.25);
        let run = said(&lake);
        let two = "3 of 200 over 8 ms (2 of them waited 2.0 to 4.2 ms for a processor, and 1 would not be late without that); 0";
        assert!(!run.is_good && run.text.contains(two), "{}", run.text);
        let lines = of_waiting(&[place("hill", &[1.5; 9]), lake.clone()]);
        let lines: Vec<_> = lines.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("lake: 3 over 8 ms (2 of them waited"));
        assert!(lines[1].contains("took 30.0 ms") && lines[1].ends_with("one of the pool 4.2"));
        let parts = of_parts(&[lake]);
        // 99 of 100 within is the smallest time that at least 99 of 100 do not pass: 1.25, not 2.0.
        assert!(
            parts.contains("| *waited for a processor* | 0.25, 1.25 |"),
            "{parts}"
        );
    }

    #[test]
    fn a_run_is_bad_when_the_loading_screen_stands_still() {
        let mut door = place("door", &[1.5; 200]);
        let text = |all: &[Measured]| {
            let verdict = verdict(all);
            (verdict.is_good, verdict.text)
        };
        assert!(!text(&[door.clone()]).1.contains("loading screen"));
        door.hidden = place("door", &[30.0, 90.0]).frames;
        let (is_good, said) = text(&[door.clone()]);
        let stood = "0 stutters; the loading screen stood still for 90 ms at door (100)";
        // The stand is within the aim, but no frame had a tick, so the run says so and does not pass.
        assert!(!is_good && said.contains(stood), "{said}");
        assert!(said.ends_with("; no tick was measured"), "{said}");
        door.hidden = place("door", &[30.0, 2100.0]).frames;
        assert!(!text(&[place("hill", &[1.5; 200]), door]).0);
    }

    #[test]
    fn a_run_beside_busy_programs_is_said_to_be_one() {
        let mut all = [place("hill", &[1.5; 9]), place("door", &[2.0; 9])];
        assert_eq!(is_loud(&all), None);
        all[0].others = Some(1.9);
        assert_eq!(is_loud(&all), None);
        all[1].others = Some(12.25);
        let text = "NOT QUIET: other programs had 12.2 threads at door";
        assert_eq!(is_loud(&all).as_deref(), Some(text));
    }

    #[expect(
        clippy::float_cmp,
        reason = "the times are planted as small exact numbers, and the rule names exactly the one that has to come out"
    )]
    #[test]
    fn ticks_are_judged_for_each_place_on_both_sides_of_each_limit() {
        // No place had a tick: nothing is judged.
        assert_eq!(ticks_of(Vec::<(&str, Vec<f64>)>::new()), None);
        assert_eq!(ticks_judged(&mut []), None);
        // Half of them within 1 ms and 99 of 100 within 3 ms: good, and the place is named.
        let (good, text) = ticks_of([("hill", vec![0.5; 200])]).unwrap();
        assert!(good, "{text}");
        assert_eq!(
            text,
            "ticks OK at hill: half within 0.50 ms (1), 99 of 100 within 0.50 (3)"
        );
        // One slow place among fast ones does not pass, and the last line names it.
        let (good, text) = ticks_of([("hill", vec![0.5; 397]), ("door", vec![4.0; 3])]).unwrap();
        assert!(!good, "{text}");
        assert!(text.starts_with("ticks TOO SLOW at door:"), "{text}");
        // The one in the middle over 1 ms: too slow, however fast 99 of 100 are.
        let mut slow_middle = vec![0.5; 200];
        slow_middle[99..].fill(1.5);
        let (good, half, _) = ticks_judged(&mut slow_middle).unwrap();
        assert!(!good && half == 1.5, "{half}");
        // Two slow of 200 are exactly 99 of 100 within: they do not fail.
        let mut two_slow = vec![0.5; 200];
        two_slow[198..].fill(4.0);
        let (good, _, most) = ticks_judged(&mut two_slow).unwrap();
        assert!(good && most == 0.5, "{most}");
        // Three slow of 200 are not 99 of 100 within: too slow, however fast the one in the middle is.
        let mut three_slow = vec![0.5; 200];
        three_slow[197..].fill(4.0);
        let (good, _, most) = ticks_judged(&mut three_slow).unwrap();
        assert!(!good && most == 4.0, "{most}");
        // Exactly on the limit is within it.
        let (good, _, _) = ticks_judged(&mut [1.0; 200]).unwrap();
        assert!(good);
        let mut on_the_limit = vec![0.5; 200];
        on_the_limit[197..].fill(3.0);
        let (good, _, most) = ticks_judged(&mut on_the_limit).unwrap();
        assert!(good && most == 3.0, "{most}");
    }

    #[test]
    fn the_tables_have_a_column_or_a_row_for_each_place() {
        let mut all = [place("hill", &[1.5; 9]), place("door", &[2.0; 9])];
        all[1].clock = Some(1550.0);
        for frame in &mut all[1].frames {
            frame.card = Some(1.25);
        }
        let frames = of_frames(&all);
        assert!(frames.contains("| 1.25 at 1550 MHz |"), "{frames}");
        let width = |line: &str| line.matches('|').count();
        let mut widths = frames.lines().map(width);
        let head = widths.next();
        assert_eq!(frames.lines().count(), 4);
        assert!(widths.all(|width| Some(width) == head), "{frames}");
        // Not everything was loaded when the time was over.
        assert!(frames.contains("| NEVER |"), "{frames}");
        assert!(of_passes(&all).contains("| bloom | 0.25 | 0.25 |"));
    }
}
