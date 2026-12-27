// SPDX-License-Identifier: GPL-3.0-only
//! Counts which script functions the plugins and text files of the roots call, and pairs their names with their numbers
//! (`nvdata_script::pairing`, which says how).
//!
//! Four places are read: the compiled scripts, the texts beside them, the conditions of records, and the text files of the
//! script runner and of user functions. What is written are names of functions and numbers. No name of a file, a mod or a
//! script and no line of one gets there, and a test here holds that. `game_data_table_called_functions.rs` runs it on the
//! player's files.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use nvdata_esm::Plugin;
use nvdata_esm::container::visit_records;
use nvdata_esm::script_units::{ReadIssues, visit_units};
use nvdata_esm::scripts::{ScanLimits, command_calls};
use nvdata_script::pairing::{Calls, Count, Game, Known, Script, Tally};
use nvdata_script::{Catalogue, Names};
use nvdata_testkit::game_data::{
    self, Findings, MAX_WALK_DEPTH, MAX_WALK_FILES, RootKind, Roots, Source, guarded, mod_folders,
    par_map, walk,
};

const TEST: &str = "game_data_called_functions";
/// A plugin larger than this is read with no other big one at the same time.
const BIG_PLUGIN: u64 = 64 * 1024 * 1024;
static BIG_ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
/// No script that somebody wrote is as long as this.
const LONGEST_TEXT: u64 = 4 * 1024 * 1024;

/// Where the number of the function stands in a condition, after the byte with the marks, three unused ones and the value
/// that the result is compared with: `[documented]`,
/// `https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html`.
const FUNCTION_OF_A_CONDITION: usize = 8;

/// The folder of the script runner, and with what the names of its files begin: `[documented]`, claim C1 of
/// `specs/script/jip-script-runner.md`.
const RUNNER: [&str; 3] = ["nvse", "plugins", "scripts"];
const RUNNER_FILES: [&str; 7] = ["gr_", "gl_", "gs_", "gx_", "xm_", "gn_", "ln_"];
/// The folder of functions in text files, also in folders below it: `[documented]`, claim C21 of
/// `specs/script/xnvse-scripts-and-variables.md`. No page says which extensions they have, and these two are known to be
/// used: `[hypothesis]`.
const USER_FUNCTIONS: [&str; 2] = ["nvse", "user_defined_functions"];
const TEXTS: [&str; 2] = ["txt", "gek"];

/// A game with its own files and those of its mods.
struct Files {
    game: Game,
    /// Of the game, or of one mod.
    parts: Vec<(RootKind, PathBuf)>,
}

fn games(roots: &Roots) -> Vec<(&'static str, Files)> {
    let mods = roots.mods.as_deref().map_or_default(mod_folders);
    let mods = mods.into_iter().map(|folder| (RootKind::Mods, folder));
    let game = std::iter::once((RootKind::Game, roots.game.clone()));
    let new_vegas = Files {
        game: Game::NewVegas,
        parts: game.chain(mods).collect(),
    };
    let fallout3 = roots.fallout3.iter().map(|folder| Files {
        game: Game::Fallout3,
        parts: vec![(RootKind::Fallout3, folder.clone())],
    });
    let new_vegas = std::iter::once(("new_vegas", new_vegas));
    new_vegas
        .chain(fallout3.map(|files| ("fallout3", files)))
        .collect()
}

/// Whether a text file is a script, by the folder that it lies in.
fn is_script(folder: &Path, file: &Path) -> bool {
    let below = file.strip_prefix(folder).unwrap_or(file);
    let words: Vec<String> = below
        .iter()
        .map(|word| word.to_string_lossy().to_lowercase())
        .collect();
    if let [first, second, third, name] = &*words
        && [&**first, &**second, &**third] == RUNNER
    {
        return RUNNER_FILES.iter().any(|begins| name.starts_with(begins));
    }
    words.len() > USER_FUNCTIONS.len() && words.iter().zip(USER_FUNCTIONS).all(|(a, b)| a == b)
}

/// The numbers of the calls in the arguments of a call. The scan of `nvdata-esm` reads whole statements, so it gets one.
fn inside(arguments: &[u8]) -> Vec<u16> {
    let Ok(length) = u16::try_from(arguments.len()) else {
        return Vec::new();
    };
    let statement = [0x1000_u16.to_le_bytes(), length.to_le_bytes()].concat();
    let mut calls = command_calls(&[&statement, arguments].concat());
    // The first one is the statement.
    calls.drain(..1);
    calls
}

fn plugin(bytes: &[u8], known: &Known, findings: &mut Findings) -> Calls {
    let mut calls = Calls::default();
    let Ok(plugin) = Plugin::parse(bytes) else {
        findings.count("plugins.refused", 1);
        return calls;
    };
    let mut issues = ReadIssues::default();
    visit_units(plugin.nodes(), &ScanLimits::DEFAULT, &mut issues, |unit| {
        if unit.has_compiled {
            let script = Script {
                bytes: &unit.bytes,
                text: unit.source.as_deref(),
                variables: &unit.variables,
            };
            calls.script(&script, known, inside);
        }
    });
    for (kind, count) in issues.iter() {
        findings.count(&format!("scripts.{}", kind.name()), count);
    }
    visit_records(plugin.nodes(), &mut |record, _| {
        let read = record.visit_subrecords(|name, data| {
            let number = data.get(FUNCTION_OF_A_CONDITION..FUNCTION_OF_A_CONDITION + 2);
            if let (b"CTDA", Some(number)) = (name, number) {
                calls.condition(u16::from_le_bytes([number[0], number[1]]));
            }
        });
        if read.is_err() {
            findings.count("records.unreadable", 1);
        }
    });
    calls
}

fn read(source: &Source, known: &Known) -> (Findings, Calls) {
    let mut findings = Findings::new();
    let mut calls = Calls::default();
    findings.checked(source.root);
    guarded(&mut findings, "called", source, |findings| {
        let _big = (source.len() > BIG_PLUGIN).then(|| {
            BIG_ONE_AT_A_TIME
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        });
        let is_text = TEXTS.contains(&&*source.extension());
        if is_text && source.len() > LONGEST_TEXT {
            findings.count("texts.too_long", 1);
            return;
        }
        let Ok(bytes) = std::fs::read(&source.path) else {
            findings.count("files.unreadable", 1);
            return;
        };
        if is_text {
            calls.text(&String::from_utf8_lossy(&bytes), known);
        } else {
            calls = plugin(&bytes, known, findings);
        }
    });
    (findings, calls)
}

/// Reads the plugins and scripts of a game and its mods.
fn count(files: &Files, known: &Known) -> (Findings, Count) {
    let mut findings = Findings::new();
    let mut sources = Vec::new();
    for (at, (root, folder)) in files.parts.iter().enumerate() {
        let wanted = ["esm", "esp", TEXTS[0], TEXTS[1]];
        let found = walk(folder, *root, &wanted, None, MAX_WALK_DEPTH, MAX_WALK_FILES);
        if let Some(any) = found.files.first() {
            game_data::note_caps(&mut findings, &found, any);
        }
        let is_read =
            |file: &Source| !TEXTS.contains(&&*file.extension()) || is_script(folder, &file.path);
        let of_the_part = found.files.into_iter().filter(is_read);
        sources.extend(of_the_part.map(|file| (at, file)));
    }
    let read = par_map(&sources, |(_, source)| read(source, known));
    let mut parts: BTreeMap<usize, Calls> = BTreeMap::new();
    for ((at, _), (found, calls)) in sources.iter().zip(read) {
        findings.merge(found);
        parts.entry(*at).or_default().merge(calls);
    }
    let mut tally = Tally::default();
    for (at, calls) in parts {
        if files.parts[at].0 == RootKind::Mods {
            tally.add_mod(calls);
        } else {
            tally.add_game(calls);
        }
    }
    (findings, tally.count(known))
}

fn known(game: Game) -> Known {
    let names = Names::builtin().expect("the lists of names read");
    let catalogue = Catalogue::builtin().expect("the rows read");
    Known::new(&names, &catalogue, game).expect("no number is there twice")
}

/// Writes the page and the lines of each game to the folder of the report. The next run of the lane removes them, because
/// their names begin with that of the test.
pub fn count_the_calls() {
    let Some(roots) = game_data::start(TEST) else {
        return;
    };
    let mut findings = Findings::new();
    for (name, files) in games(&roots) {
        let known = known(files.game);
        let (found, count) = count(&files, &known);
        findings.merge(found);
        findings.count(&format!("{name}.functions"), count.functions.len() as u64);
        let dir = game_data::report_dir();
        std::fs::create_dir_all(&dir).expect("a folder for the report");
        for (what, text) in [("page", count.page(&known)), ("lines", count.lines())] {
            let file = dir.join(format!("{TEST}.{name}.{what}.txt"));
            std::fs::write(file, text).expect("the report folder takes the numbers");
        }
    }
    findings.finish(TEST, &roots, 1);
}

mod made_up {
    use nvdata_script::names::{State, state};
    use nvdata_script::pairing::{Called, Misfit};
    use nvdata_testkit::plugin_builder::ScdaBuilder;
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvdata_testkit::{TempDir, write_file};

    use super::*;

    /// Functions of the game by how far they are, so that no change of a row breaks a test.
    fn of_the_game(far: impl Fn(State) -> bool) -> impl Iterator<Item = String> {
        let names = Names::builtin().unwrap();
        let catalogue = Catalogue::builtin().unwrap();
        let functions = names.functions.into_iter();
        functions
            .filter(move |one| one.origins == ["vanilla"] && far(state(&one.name, &catalogue)))
            .map(|one| one.name)
    }

    /// The number of a function in its row, or this one.
    fn number(name: &str, otherwise: u16) -> u16 {
        let catalogue = Catalogue::builtin().unwrap();
        let number = catalogue.by_name(name).and_then(|row| row.opcode);
        number.map_or(otherwise, |number| u16::try_from(number).unwrap())
    }

    /// A plugin with these scripts and conditions.
    fn plugin(scripts: &[(Vec<u8>, String)], conditions: &[u16]) -> Vec<u8> {
        let mut group = GroupSpec::top(b"SCPT");
        for (id, (bytes, text)) in (1..).zip(scripts) {
            let record = RecordSpec::new(b"SCPT", id)
                .sub(b"SCHR", &[0; 20])
                .sub(b"SCDA", bytes)
                .sub(b"SCTX", text.as_bytes());
            group = group.record(record);
        }
        let mut perk = RecordSpec::new(b"PERK", 0x900);
        for number in conditions {
            let mut condition = vec![0; FUNCTION_OF_A_CONDITION];
            condition.extend(number.to_le_bytes());
            condition.resize(28, 0);
            perk = perk.sub(b"CTDA", &condition);
        }
        let perks = GroupSpec::top(b"PERK").record(perk);
        PluginFile::new().group(group).group(perks).build()
    }

    fn counted(world: &Path) -> (Findings, Count) {
        let roots = Roots {
            game: world.join("Data"),
            fallout3: None,
            mods: Some(world.join("mods")),
        };
        let games = games(&roots);
        assert_eq!(games.len(), 1);
        count(&games[0].1, &known(Game::NewVegas))
    }

    fn uses(count: &Count, name: &str) -> [u64; 3] {
        let its = count
            .functions
            .iter()
            .find(|one: &&Called| one.name == name);
        its.map_or([0; 3], |one| {
            [one.uses.mods, one.uses.calls, one.uses.in_the_game]
        })
    }

    #[test]
    fn the_four_places_of_a_made_up_instance_are_counted() {
        let world = TempDir::new("called-functions");
        let bodies: Vec<String> = of_the_game(|far| far == State::Body).take(2).collect();
        let [first, second] = &*bodies else {
            panic!("the game has two functions with a body");
        };
        let without = of_the_game(|far| far != State::Body).next().unwrap();
        let numbers = [first, second, &without].map(|name| number(name, 0x1300));
        let three = numbers
            .iter()
            .fold(ScdaBuilder::new(), |script, number| script.call(*number));
        let three = three.build();
        let text = format!("scn ScriptOfTheOwner\n{first} ; of the owner\n{second}\n{without}\n");
        // Its text was changed after it was compiled.
        let changed = text
            .replace(&*without, first)
            .replace("scn", "short x\nscn")
            + "return";
        let one = plugin(&[(three.clone(), text.clone())], &[1, 1]);
        write_file(
            world.path(),
            "mods/ModOfTheOwner/PluginOfTheOwner.esp",
            &one,
        );
        let two = plugin(
            &[(three.clone(), changed), (vec![1; 9], text.clone())],
            &[1],
        );
        write_file(world.path(), "mods/Another/Two.esp", &two);
        write_file(
            world.path(),
            "mods/Another/Damaged.esp",
            &one[..one.len() / 2],
        );
        write_file(
            world.path(),
            "Data/Game.esm",
            &plugin(&[(three, text)], &[]),
        );
        let runs = format!("if {first}\nPrint \"line of the owner\"\nendif");
        write_file(
            world.path(),
            "mods/Third/NVSE/Plugins/Scripts/gr_made.txt",
            runs.as_bytes(),
        );
        write_file(
            world.path(),
            "mods/Third/nvse/user_defined_functions/a/b.gek",
            first.as_bytes(),
        );
        for other in [
            "Third/readme.txt",
            "Third/nvse/plugins/scripts/notes.txt",
            "Fourth/a.txt",
        ] {
            write_file(world.path(), &format!("mods/{other}"), first.as_bytes());
        }

        let (findings, count) = counted(world.path());
        assert_eq!(findings.failures(), []);
        assert_eq!(findings.counted("plugins.refused"), 1);
        assert_eq!(count.mods, 3);
        // By the text, by the number where the text does not fit, and by the two text files.
        assert_eq!(uses(&count, first), [3, 4, 1]);
        assert_eq!(uses(&count, second), [2, 2, 1]);
        assert_eq!(uses(&count, &without), [2, 2, 1]);
        assert_eq!(uses(&count, "Print"), [1, 1, 0]);
        assert_eq!(uses(&count, "GetDistance"), [2, 3, 0]);
        for (name, number) in [first, second, &without].into_iter().zip(numbers) {
            let mut same = count.functions.iter().filter(|one| one.name == *name);
            assert_eq!(same.next().unwrap().number, Some(number));
        }
        let far = |name: &str| {
            count
                .functions
                .iter()
                .find(|one| one.name == name)
                .unwrap()
                .state
        };
        assert_eq!(far(first), State::Body);
        assert_ne!(far(&without), State::Body);
        assert_eq!(count.of_the_mods.misfits, [(Misfit::Statements, 1)].into());
        assert_eq!(
            (count.of_the_mods.damaged, count.of_the_game.fitting),
            (1, 1)
        );

        let known = known(Game::NewVegas);
        let written = count.page(&known) + &count.lines() + &format!("{findings:?}");
        assert!(written.contains(&*without));
        for word in [
            "OfTheOwner",
            "of the owner",
            "Another",
            "gr_made",
            "Data",
            "Two.esp",
        ] {
            assert!(!written.contains(word), "`{word}` is in\n{written}");
        }
    }

    #[test]
    fn the_calls_in_the_arguments_of_a_call_are_found_in_the_bytes() {
        let world = TempDir::new("called-inside");
        // The numbers are made up, inside the range of the extender.
        let script = ScdaBuilder::new().call_with_expressions(0x1500, &[&[0x1501], &[0x1502]]);
        let text = "scn Some\nLet some := Print Eval\n".to_owned();
        // Two scripts that are not the same have to agree.
        let twice = [
            (script.build(), text.clone()),
            (script.call(0x1500).build(), text + "Let"),
        ];
        write_file(world.path(), "mods/A/a.esp", &plugin(&twice, &[]));
        write_file(world.path(), "Data/Game.esm", &plugin(&[], &[]));
        let (_, count) = counted(world.path());
        let mut pairs: Vec<_> = count
            .functions
            .iter()
            .map(|one| (one.number, &*one.name))
            .collect();
        pairs.sort_unstable();
        assert_eq!(
            pairs,
            [
                (Some(0x1500), "Let"),
                (Some(0x1501), "Print"),
                (Some(0x1502), "Eval")
            ]
        );
    }
}
