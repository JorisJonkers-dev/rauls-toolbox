// SPDX-License-Identifier: GPL-3.0-only

//! Measures the frames of the engine as they are played: in real time, without a limit, and without waiting for the card.
//!
//! Run it in `engine/`: `mise exec -- cargo run --release -p nvengine-app --example frame_lab -- quick --town <folder>`. [`HELP`]
//! has the words that can follow. Everything about a town or a game comes from the example `town_walk`.

#[path = "../town_walk/folder.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod folder;
#[path = "../town_walk/game.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod game;
#[path = "../town_walk/guide.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod guide;
#[path = "../town_walk/places.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod places;
#[path = "../town_walk/png.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod png;
#[path = "../town_walk/rays.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod rays;
#[path = "../town_walk/shown.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod shown;
#[path = "../town_walk/tour.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod tour;
#[path = "../town_walk/views.rs"]
#[allow(dead_code, reason = "the walking program needs more of it")]
mod views;

mod allocator;
mod compare;
mod drawing;
mod keeps;
mod memory;
mod pace;
mod passes;
mod room;
mod slow;
mod suite;
mod table;
mod trip;
mod words;

use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use nvdiag_contract::stability::Outcome;
use nvdiag_core::stability::{Limits, classify};
use nvengine_render_wgpu::adapter;

use allocator::Allocator;
use folder::Town;
use keeps::Keeps;
use memory::Grows;
use trip::{Measured, Step, Trip};
use words::Words;

const HELP: &str = "\
frame_lab quick --town <folder> [<word>...]   a written town
frame_lab quick --game <folder> [<word>...]   the folder of a game, or its data folder, which is only read
frame_lab soak ...                            the same for ten minutes: far ways one after another, and a walk
--places <file>      the places of a suite, one in each line. Without it the lab has places of its own for a town, and looks for
                     some in a game, which takes a while
--only <word>        only the places with this word in their name
--minutes <number>   the suite begins again until so much time is over
--seconds <number>   so long at each place, instead of what the suite says
--in-turn            the render world draws after the main world and not beside it, so each has its time alone
--many-threads       many threads go through the steps of the game, and not one. A run with it can be the baseline of one without
--mods <folder>      puts the folder of a mod over the game. The word can come again, and the last one wins
--size <1920x1080>   the size of the picture
--quality <step>     low, medium, high or ultra, which it is without the word
--style <name>       original or enhanced, which it is without the word
--results <folder>   where the reports of all runs stay, instead of the folder of the lab
--baseline           later runs are compared with this one, unless other programs were busy meanwhile
--set <name>=<value> changes one setting after that, such as graphics.bloom=false. The word can come again

A line of a suite: what the player does, a name, then where: --view <name> of a town, or
--at <id> <x> <y> <z> --look <degrees> --hour <0 to 24>, all as `town_walk` has them. After that --seconds <number>. The player
can stand, turn, walk (--speed <metres in a second>), menu, which opens and closes one, hours, which go by (--speed <hours in a
second>), come, which goes there from the place of the line before as through a door, load, which saves and loads the game in the
pause, begin, which goes to the first screen and begins a new game, or continue, which saves, goes to the first screen and
continues there. What follows # is a remark.";

fn main() -> ExitCode {
    let Some(words) = Words::of(std::env::args().skip(1)) else {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    };
    match run(&words) {
        Ok(is_good) if is_good => ExitCode::SUCCESS,
        Ok(_) => ExitCode::from(2),
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Whether the engine is as fast as it has to be.
fn run(words: &Words) -> Result<bool, String> {
    let begins = Instant::now();
    if words.is_soak()
        && let Some(allocator) = Allocator::of(std::env::vars_os())
    {
        return Err(allocator.refuses());
    }
    let card = adapter().ok_or("there is nothing to draw with: no graphics driver was found")?;
    let home = std::env::temp_dir().join("nvengine-frame-lab");
    std::fs::create_dir_all(&home).map_err(|error| format!("{}: {error}", home.display()))?;
    let scenario = words.scenario(&card)?;
    let keeps = Keeps::begins(&words.results(), &scenario)?;
    keeps.listens();
    plays(words, &card, &home, &keeps, &scenario, begins).inspect_err(|why| {
        keeps.is_over(Outcome::Crash, Some(why.clone()));
    })
}

/// Plays the suite, writes the report and says what came out. The report says how the run ended only when nothing can fail any
/// more, from the exit code the run will have.
fn plays(
    words: &Words,
    card: &str,
    home: &Path,
    keeps: &Keeps,
    scenario: &str,
    begins: Instant,
) -> Result<bool, String> {
    let town = if words.is_game {
        Town::of_game(&words.folder, &words.mods, home)?
    } else {
        Town::open(&words.folder, home)?
    };
    let mut trip = Trip::begins(&town, words, keeps)?;
    let steps = trip.steps(&town, words)?;
    println!(
        "{card}, {}x{}, {} with {}, {}. The game was there after {:.1} s.",
        words.size[0],
        words.size[1],
        words.style.name(),
        words.quality.name(),
        if words.is_in_turn {
            "one world after the other"
        } else {
            "the worlds beside each other, as in a window"
        },
        begins.elapsed().as_secs_f64()
    );
    println!("{}", load().unwrap_or_default());
    let allocator = Allocator::of(std::env::vars_os()).map(|set| set.says());
    if let Some(allocator) = &allocator {
        println!(
            "{allocator}, which a player does not have. It changes how long a game takes to begin, to load and to leave."
        );
    }
    let (all, grows) = measures(&mut trip, &steps, words)?;
    println!("\n{}", table::of_frames(&all));
    if let Some(room) = trip.room() {
        println!("{}\n", room.says(&all));
    }
    println!("{}\n", table::of_the_start(trip.frames_that_made_room()));
    println!("{}", table::of_parts(&all));
    println!("{}", table::of_passes(&all));
    println!("{}", table::of_stutters(&all));
    println!("{}", table::of_waiting(&all));
    let is_good = judged(
        &trip,
        &all,
        keeps,
        scenario,
        &grows,
        words,
        allocator.as_deref(),
        begins,
    )?;
    Ok(is_good)
}

/// Compares the run with its baseline, says what it measured, and tells whether it was good enough to keep.
#[expect(clippy::too_many_arguments, reason = "what a run is made of")]
fn judged(
    trip: &Trip,
    all: &[Measured],
    keeps: &Keeps,
    scenario: &str,
    grows: &Grows,
    words: &Words,
    allocator: Option<&str>,
    begins: Instant,
) -> Result<bool, String> {
    let warnings = keeps.warnings();
    if !warnings.is_empty() {
        println!("The engine warned. {warnings}\n");
    }
    let report = compare::report(&keeps.id(), scenario, all);
    // What was measured is written first, so that a comparison that fails does not lose it.
    let stability = keeps.ends(&report, &table::every_stutter(all))?;
    let baseline = keeps.baseline()?;
    let before = match &baseline {
        Some(before) => Some(compare::changes(before, &report)?),
        None => None,
    };
    let other_clocks = baseline.map_or_else(Vec::new, |before| compare::clocks(&before, &report));
    for one in &other_clocks {
        println!("{one}");
    }
    if let Some(changes) = before.as_ref().filter(|changes| !changes.is_empty()) {
        println!("Since the baseline:\n{}", compare::every(changes));
    }
    let is_slower = before.iter().flatten().any(|change| change.is_worse);
    let is_loud = table::is_loud(all);
    let is_full = trip.room().and_then(|room| room.is_full(all));
    let is_quiet = is_loud.is_none() && is_full.is_none();
    match (words.is_baseline, is_quiet) {
        (true, true) => keeps.is_baseline(&report)?,
        (true, false) => {
            println!(
                "The baseline stays as it was, because this run was not quiet, or the card had no room."
            );
        }
        _ => {}
    }
    println!("The reports are in {}", keeps.folder().display());
    let verdict = table::verdict(all);
    let loud: Vec<_> = [is_loud, is_full, Some(verdict.text.clone())]
        .into_iter()
        .flatten()
        .collect();
    println!(
        "{}; {}; {}; {}; {}; {} errors; {:.0} s",
        loud.join("; "),
        stopped(trip.stopped()),
        allocator.map_or(String::new(), |allocator| format!("{allocator}; ")),
        grows.says(),
        before.map_or("no baseline".to_owned(), |all| compare::says(
            &all,
            &other_clocks
        )),
        stability.errors,
        begins.elapsed().as_secs_f64()
    );
    // The run has measured everything and nothing can fail any more, so it will end by itself: the report is judged as one
    // that ended cleanly, and only the verdict can still make it not.
    let mut clean = stability.clone();
    clean.outcome = Outcome::CleanExit;
    let is_stable = !grows.too_much() && classify(&clean, &Limits::default()).is_pass();
    let is_good = verdict.is_good && !is_slower && is_stable;
    let mut why = Vec::new();
    if !verdict.is_good {
        why.push(verdict.text.clone());
    }
    if is_slower {
        why.push("the engine was slower than the baseline".to_owned());
    }
    if !is_stable {
        why.push(if grows.too_much() {
            format!("the memory grew: {}", grows.says())
        } else {
            format!("the run had {} errors", stability.errors)
        });
    }
    keeps.is_over(
        if is_good {
            Outcome::CleanExit
        } else {
            Outcome::Crash
        },
        (!why.is_empty()).then(|| why.join("; ")),
    );
    Ok(is_good)
}

/// That the system had stopped the whole program for so many seconds. The watch cannot tell that from a program that gets no
/// processor for a second, so nobody may miss it.
fn stopped(seconds: f64) -> String {
    if seconds > 0.0 {
        format!("STOPPED for {seconds:.1} s, and those frames do not count; ")
    } else {
        String::new()
    }
}

/// How busy the machine was in the last minute.
fn load() -> Option<String> {
    let text = std::fs::read_to_string("/proc/loadavg").ok()?;
    let load = text.split_ascii_whitespace().next()?;
    Some(format!("The load of the machine before it: {load}."))
}

/// Goes to every place, and begins again until the time is over.
fn measures(
    trip: &mut Trip,
    steps: &[Step],
    words: &Words,
) -> Result<(Vec<Measured>, Grows), String> {
    let mut all: Vec<Measured> = Vec::new();
    let mut grows = Grows::default();
    let begins = trip.now();
    let long = f64::from(words.minutes.unwrap_or_default()) * 60.0;
    loop {
        for (at, step) in steps.iter().enumerate() {
            let went = Instant::now();
            let measured = trip.measures(step)?;
            eprintln!("{} took {:.1} s.", step.name, went.elapsed().as_secs_f64());
            let [own, _] = measured.memory;
            match all.get_mut(at) {
                Some(place) => place.adds(measured),
                None => all.push(measured),
            }
            if step.does.is_anew() {
                grows.begins(&step.name, own, &all);
            }
        }
        grows.adds(&all);
        if trip.now() - begins >= long {
            break;
        }
    }
    Ok((all, grows))
}
