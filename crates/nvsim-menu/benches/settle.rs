// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of the tiles: `cargo bench -p nvsim-menu --bench settle`.
//!
//! The display that the design has its aim for, 1,000 tiles of which 10 change in each frame, and a menu of 20,000
//! elements, as large as the wrist computer of a large menu mod, with one value changed in each frame. Then what a menu costs when it is opened,
//! and a list as long as one may be, and the worst files that the limits let through. Each line gives the middle of the runs, what 99 of 100 stay below, and the longest
//! one, which is often the machine doing something else. Not run in CI (docs/testing.md); the numbers in the README
//! come from here.

use std::hint::black_box;
use std::time::{Duration, Instant};

use nvdata_menu::{Limits, MenuDoc, NoIncludes};
use nvdata_testkit::menu::{Part, display, largest, list_of};
use nvsim_menu::{Setup, TileTree, Value};

const FRAMES: usize = 2_000;
const OPENED: usize = 60;
const WORST: usize = 9;

fn read(menu: &[u8]) -> MenuDoc {
    MenuDoc::read("made up.xml", menu, &mut NoIncludes, &Limits::default()).expect("a menu")
}

fn build(doc: &MenuDoc) -> TileTree {
    TileTree::build(doc, &Setup::default()).expect("tiles")
}

fn say(what: &str, mut times: Vec<Duration>, more: &str) {
    times.sort_unstable();
    let last = times.len() - 1;
    let micros = |at: usize| times[at].as_secs_f64() * 1e6;
    println!(
        "{what:<58} {:>9.1} us {:>9.1} us {:>9.1} us   {more}",
        micros(last / 2),
        micros(last * 99 / 100),
        micros(last)
    );
}

/// Measures frames of a menu that is open: `change` sets values, and the tree settles.
fn frames(what: &str, menu: &Part, mut change: impl FnMut(&mut TileTree, usize)) {
    let mut tree = build(&read(&menu.bytes()));
    tree.settle();
    let mut times = Vec::with_capacity(FRAMES);
    let (mut steps, mut changed) = (0, 0);
    for frame in 0..FRAMES {
        let start = Instant::now();
        change(&mut tree, frame);
        let settled = black_box(tree.settle());
        times.push(start.elapsed());
        steps += settled.steps;
        changed += settled.changed.len();
    }
    let more = format!(
        "{} parts, {} steps and {} changed tiles a frame",
        tree.parts(),
        steps / FRAMES,
        changed / FRAMES
    );
    say(what, times, &more);
}

/// Files that hold as many elements as one may, all of them in one tile or in one trait.
fn worst() {
    const MOST: usize = 19_998;
    let menu = || Part::called("menu", "MadeUp");
    let from = |name: String| Part::from("copy", "me()", &name);
    let each = |names: usize, reads: &dyn Fn(usize) -> String| {
        (0..names).fold(menu(), |menu, at| {
            menu.works(&format!("_t{at}"), [from(reads(at))])
        })
    };
    let half = MOST / 2;
    let steps = (0..MOST).map(|at| from(format!("_s{at}")));
    for (what, menu) in [
        (
            "traits that read nothing",
            (0..MOST).fold(menu(), |menu, at| menu.with(&format!("_t{at}"), 1)),
        ),
        (
            "traits in one chain",
            each(half, &|at| format!("_t{}", at + 1)),
        ),
        (
            "traits in one circle",
            each(half, &|at| format!("_t{}", (at + 1) % half)),
        ),
        (
            "traits that are read in upper case",
            each(half, &|at| format!("_T{}", at / 2)),
        ),
        ("sources of one trait", menu().works("_all", steps)),
    ] {
        let bytes = menu.bytes();
        // What stands in the menu, as a script puts it into a tile.
        let first = bytes.iter().position(|byte| *byte == b'>');
        let last = bytes.iter().rposition(|byte| *byte == b'<');
        let inside = &bytes[first.expect("a tag") + 1..last.expect("a tag")];
        let piece = MenuDoc::read_piece("made up", inside, &mut NoIncludes, &Limits::default());
        let piece = piece.expect("a piece");
        let (mut opened, mut again) = (Vec::new(), Vec::new());
        for _ in 0..WORST {
            let start = Instant::now();
            let doc = read(&bytes);
            let mut tree = build(&doc);
            black_box(tree.settle());
            opened.push(start.elapsed());
            let start = Instant::now();
            for _ in 0..2 {
                tree.insert(tree.menu(), &piece).expect("room");
            }
            black_box(tree.settle());
            again.push(start.elapsed());
        }
        say(&format!("{what}, opened"), opened, "");
        say(&format!("{what}, put in twice more"), again, "");
    }
}

fn main() {
    println!(
        "{:<58} {:>12} {:>12} {:>12}",
        "", "middle", "99 of 100", "longest"
    );
    #[allow(clippy::cast_precision_loss, reason = "a small number")]
    let value = |frame: usize| Value::from((frame % 90) as f32);

    let hud = display(1_000);
    frames(
        "a display of 1,000 tiles, 10 of them set",
        &hud,
        |tree, frame| {
            for at in 0..10 {
                let group = tree.find(&format!("MadeUp/group {}", (frame + at * 9) % 100));
                tree.set(group.expect("a group"), "alpha", value(frame + at));
            }
        },
    );
    frames(
        "the same, and 9 tiles follow each of the 10",
        &hud,
        |tree, frame| {
            for at in 0..10 {
                let group = tree.find(&format!("MadeUp/group {}", (frame + at * 9) % 100));
                tree.set(group.expect("a group"), "_value", value(frame + at));
            }
        },
    );

    let most = largest(20_000);
    frames(
        "a menu of 20,000 elements, one value set",
        &most,
        |tree, frame| {
            let group = tree.find(&format!("MadeUp/group {}", frame % 200));
            tree.set(group.expect("a group"), "_value", value(frame));
        },
    );
    frames("the same, and everything moves", &most, |tree, frame| {
        tree.set(tree.menu(), "x", value(frame));
    });
    frames("the same, and nothing is set", &most, |_, _| {});

    for (what, menu) in [("1,000 tiles", &hud), ("20,000 elements", &most)] {
        let bytes = menu.bytes();
        let mut times = [Vec::new(), Vec::new(), Vec::new()];
        for _ in 0..OPENED {
            let start = Instant::now();
            let doc = read(&bytes);
            let has_read = Instant::now();
            let mut tree = build(&doc);
            let built = Instant::now();
            black_box(tree.settle());
            times[0].push(has_read - start);
            times[1].push(built - has_read);
            times[2].push(built.elapsed());
        }
        let size = format!("{} KiB", bytes.len() / 1024);
        for (time, step) in
            times
                .into_iter()
                .zip(["read", "made into tiles", "settled for the first time"])
        {
            say(&format!("{what}, {step}"), time, &size);
        }
    }

    let doc = read(&list_of().bytes());
    let (mut all, mut one) = (Vec::new(), Vec::new());
    for _ in 0..OPENED {
        let mut tree = build(&doc);
        let rows = tree.find("MadeUp/rows").expect("the list");
        tree.settle();
        let start = Instant::now();
        for _ in 0..1_999 {
            tree.row("row", rows, None).expect("a row");
        }
        tree.settle();
        all.push(start.elapsed());
        let start = Instant::now();
        tree.row("row", rows, None).expect("a row");
        black_box(tree.settle());
        one.push(start.elapsed());
    }
    say("a list, 1,999 rows made and settled", all, "");
    say("the same, one row more", one, "");

    worst();
}
