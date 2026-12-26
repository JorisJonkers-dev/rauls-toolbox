// SPDX-License-Identifier: GPL-3.0-only

//! What `raul lod generate` says of a run: each block, the time that is left, what was built and where the time and the
//! memory went.

use std::fmt::Write as _;

use lodwright_contract::{BlockKind, Event as BlockLine, ResultDoc, StepProfile};
use nvbase_jobs::Part;

use super::mib;

/// `text` without control characters: the name of a world comes out of a plugin.
fn plain(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// The line for a warning of a run. It can name a world or a file, so it is cleaned as an error is.
pub(super) fn warning(text: &str) -> String {
    format!("warning: {}", plain(&lodwright_api::without_home(text)))
}

/// The label of a step in progress, with the time that is left once the run can tell it.
pub(super) fn step_label(phase: &str, minutes_left: Option<u64>) -> String {
    match minutes_left {
        Some(minutes) => format!("lod.{phase}, about {minutes} min left"),
        None => format!("lod.{phase}"),
    }
}

/// Hands the line of a finished block on: a sentence for a person, and for a program the event line of lodwright.
pub(super) fn block(progress: &mut dyn nvbase_jobs::ProgressSink, line: &BlockLine) {
    let BlockLine::Block {
        kind,
        world,
        level,
        done,
        of,
        up_to_date,
        minutes_left,
        ..
    } = line;
    let what = match kind {
        Some(BlockKind::Objects) => "objects",
        Some(BlockKind::Trees) => "trees",
        _ => "terrain",
    };
    let mut text = format!(
        "{what} of {}, level {level}: block {done} of {of}",
        plain(world)
    );
    if *up_to_date {
        text.push_str(", kept from the run before");
    }
    if let Some(minutes) = minutes_left {
        let _ = write!(text, ", about {minutes} min left");
    }
    progress.part(Part {
        text: &text,
        json: &line.to_line(),
    });
}

/// A time in words: a fraction of a second only while that is worth reading.
fn time(ms: u64) -> String {
    match ms {
        0..10_000 => format!("{}.{} s", ms / 1000, ms % 1000 / 100),
        10_000..60_000 => format!("{} s", ms / 1000),
        _ => format!("{} min {} s", ms / 60_000, ms % 60_000 / 1000),
    }
}

/// A kind of file in words, for one file and for more.
fn kind_words(kind: &str, files: u64) -> &str {
    let (one, more) = match kind {
        "terrain_mesh" => ("terrain mesh", "terrain meshes"),
        "terrain_texture" => ("terrain texture", "terrain textures"),
        "settings" => ("settings file", "settings files"),
        "object_lod" => ("object file", "object files"),
        "tree_lod" => ("tree file", "tree files"),
        other => (other, other),
    };
    if files == 1 { one } else { more }
}

/// A step in words.
fn step_words(step: &str) -> &str {
    match step {
        "read_plugins" => "reading the plugins",
        "setup" => "looking at the output folder",
        "assets_index" => "listing the files",
        "memory" => "counting the memory that it needs",
        "pack" => "packing the files",
        "manifest" => "writing the manifest",
        other => other,
    }
}

/// The lines of what the run built, how long it took and how much memory it used. The worlds are taken together, so
/// that a Load order with many of them has few lines; the JSON has each.
pub(super) fn facts(run: &ResultDoc) -> Vec<String> {
    let mut lines = Vec::new();
    let mut kinds: Vec<(&str, u64)> = Vec::new();
    for written in &run.written {
        match kinds.iter_mut().find(|(kind, _)| *kind == written.kind) {
            Some((_, files)) => *files += written.files,
            None => kinds.push((&written.kind, written.files)),
        }
    }
    if !kinds.is_empty() {
        let counts: Vec<String> = kinds
            .iter()
            .map(|(kind, files)| format!("{files} {}", kind_words(kind, *files)))
            .collect();
        lines.push(format!("  built {}", counts.join(", ")));
    }
    if let Some(blocks) = run.blocks {
        lines.push(format!(
            "  blocks of terrain: {} built, {} kept from the run before",
            blocks.generated, blocks.up_to_date
        ));
    }
    // The parts of a step, such as `objects.models`, come one after the other and are one step here. The search for land
    // that nobody sees is named, because it is there only when somebody asks for it.
    let mut steps: Vec<StepProfile> = Vec::new();
    let mut unseen = 0;
    for step in &run.steps {
        if step.step == "terrain.places" {
            unseen += step.wall_ms;
        }
        let name = step.step.split('.').next().unwrap_or_default();
        match steps.iter_mut().find(|known| known.step == name) {
            Some(known) => {
                known.wall_ms += step.wall_ms;
                known.files += step.files;
                known.bytes += step.bytes;
                known.peak_memory_mib = known.peak_memory_mib.max(step.peak_memory_mib);
            }
            None => steps.push(StepProfile {
                step: name.to_owned(),
                ..step.clone()
            }),
        }
    }
    if steps.is_empty() {
        return lines;
    }
    let mut total = format!("  took {}", time(steps.iter().map(|s| s.wall_ms).sum()));
    if let Some(peak) = run.peak_memory_mib {
        let _ = write!(total, ", with at most {peak} MiB of memory");
    }
    lines.push(total);
    lines.extend(steps.iter().map(|step| {
        let mut line = format!("    {}: {}", step_words(&step.step), time(step.wall_ms));
        if step.files > 0 {
            let files = if step.files == 1 { "file" } else { "files" };
            let _ = write!(line, ", {} {files}, {} MiB", step.files, mib(step.bytes));
        }
        if let Some(peak) = step.peak_memory_mib {
            let _ = write!(line, ", {peak} MiB of memory");
        }
        if step.step == "terrain" && unseen > 0 {
            let _ = write!(
                line,
                "; {} of it to find the land that nobody sees",
                time(unseen)
            );
        }
        line
    }));
    lines
}

/// `text` with the fixed code of the error behind it, and without the name of the home folder: it can be copied into a
/// report as it is.
pub(super) fn with_code(text: &str, code: &str) -> String {
    format!("{} (error {code})", lodwright_api::without_home(text))
}

#[cfg(test)]
mod tests {
    use lodwright_contract::{BlockCounts, Status, Written};
    use nvbase_jobs::{Event, ProgressSink};

    use super::*;

    fn step(name: &str, world: Option<&str>, wall_ms: u64, files: u64) -> StepProfile {
        StepProfile {
            step: name.to_owned(),
            world: world.map(str::to_owned),
            wall_ms,
            cpu_ms: None,
            peak_memory_mib: Some(wall_ms / 100),
            files,
            bytes: files * 1024 * 1024,
        }
    }

    #[test]
    fn a_warning_brings_no_control_characters_and_no_home_folder_to_the_screen() {
        let shown = warning("no plugin has the world `Reef\u{1b}[2J`\u{7}");
        assert_eq!(shown, "warning: no plugin has the world `Reef[2J`");
        let Some(home) = std::env::home_dir().filter(|home| home.components().count() > 1) else {
            return;
        };
        let shown = warning(&format!("{} is empty", home.join("Data").display()));
        assert!(!shown.contains(&*home.to_string_lossy()), "{shown}");
    }

    #[test]
    fn a_finished_run_says_what_it_built_and_where_the_time_and_the_memory_went() {
        let mut run = ResultDoc::new("0", Status::Ok, "generated", "done");
        assert_eq!(facts(&run), Vec::<String>::new(), "a run that says nothing");
        for world in ["Island", "Reef"] {
            for (kind, files) in [("terrain_mesh", 4), ("settings", 1), ("water", 1)] {
                run.written.push(Written {
                    world: world.to_owned(),
                    kind: kind.to_owned(),
                    files,
                    bytes: 1,
                });
            }
        }
        run.blocks = Some(BlockCounts {
            generated: 5,
            up_to_date: 3,
        });
        run.peak_memory_mib = Some(700);
        run.steps = vec![
            step("read_plugins", None, 900, 0),
            step("memory", None, 1_200, 0),
            step("terrain.land_tiles", Some("Island"), 6_000, 0),
            step("terrain.places", Some("Island"), 4_000, 0),
            step("terrain.blocks", Some("Island"), 50_000, 5),
            step("terrain.blocks", Some("Reef"), 11_000, 5),
            step("manifest", None, 1_000, 1),
        ];
        insta::assert_snapshot!(facts(&run).join("\n"), @r"
          built 8 terrain meshes, 2 settings files, 2 water
          blocks of terrain: 5 built, 3 kept from the run before
          took 1 min 14 s, with at most 700 MiB of memory
            reading the plugins: 0.9 s, 9 MiB of memory
            counting the memory that it needs: 1.2 s, 12 MiB of memory
            terrain: 1 min 11 s, 10 files, 10 MiB, 500 MiB of memory; 4.0 s of it to find the land that nobody sees
            writing the manifest: 1.0 s, 1 file, 1 MiB, 10 MiB of memory
        ");
    }

    #[test]
    fn a_block_is_a_sentence_for_a_person_and_a_line_for_a_program() {
        #[derive(Default)]
        struct Shown(Vec<(String, String)>);
        impl ProgressSink for Shown {
            fn report(&mut self, _: &Event) {}
            fn part(&mut self, part: Part<'_>) {
                self.0.push((part.text.to_owned(), part.json.to_owned()));
            }
        }
        let line = |kind, up_to_date, minutes_left| BlockLine::Block {
            kind,
            world: "Is\u{1b}land".to_owned(),
            level: 8,
            done: 2,
            of: 9,
            up_to_date,
            phase: None,
            phase_index: None,
            phase_count: None,
            phase_done: None,
            phase_total: None,
            run_done: None,
            run_total: None,
            seconds_left: None,
            minutes_left,
        };
        let mut shown = Shown::default();
        block(&mut shown, &line(Some(BlockKind::Terrain), false, Some(7)));
        block(&mut shown, &line(Some(BlockKind::Objects), true, None));
        block(&mut shown, &line(Some(BlockKind::Trees), false, None));
        let texts: Vec<&str> = shown.0.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "terrain of Island, level 8: block 2 of 9, about 7 min left",
                "objects of Island, level 8: block 2 of 9, kept from the run before",
                "trees of Island, level 8: block 2 of 9",
            ]
        );
        let json: serde_json::Value = serde_json::from_str(&shown.0[0].1).unwrap();
        assert_eq!(json["event"], "block");
        assert_eq!(json["minutes_left"], 7);
        assert!(!shown.0[0].1.contains('\n'), "one line");
    }

    #[test]
    fn the_time_that_is_left_is_beside_the_step_once_it_is_known() {
        assert_eq!(step_label("terrain", None), "lod.terrain");
        assert_eq!(
            step_label("objects", Some(3)),
            "lod.objects, about 3 min left"
        );
    }
}
