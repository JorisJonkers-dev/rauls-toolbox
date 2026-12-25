// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask game-data`: the game-data lane (test level T3) on a machine that has the game.
//!
//! It checks the variables, runs `cargo nextest run --profile game-data` for every crate that has a
//! `tests/game_data*.rs` file with `NVENGINE_GAME_DATA_REQUIRED=1`, and writes a summary of counts to the
//! report folder. The tests write their own files there (`<test>.counts` for the runner, `<test>.txt` private,
//! with a line per file but no name); the summary holds numbers only. See `docs/testing.md`, "The game-data lane".
//!
//! The run is timed, and where the platform has a `time` program that reports the largest resident size of a
//! process (`/usr/bin/time -l` on macOS, `-v` on Linux) the run goes through it, so that the summary can say
//! how much memory the heaviest process of the lane needed.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::git;

/// The folder of the game's data files. Required.
const ENV_GAME: &str = "NVENGINE_GAME_DATA";
/// A Fallout 3 data folder. Optional.
const ENV_FALLOUT3: &str = "NVENGINE_GAME_DATA_FO3";
/// The `mods` folder of an Instance: one sub-folder per mod. Optional.
const ENV_MODS: &str = "NVENGINE_GAME_DATA_MODS";
/// Set by this task: a missing required root is a failure in the tests.
const ENV_REQUIRED: &str = "NVENGINE_GAME_DATA_REQUIRED";
/// The folder of the private report.
const ENV_REPORT: &str = "NVENGINE_GAME_DATA_REPORT";

/// The variables, as `--help` shows them.
const VARIABLES: &str = "Variables:
  NVENGINE_GAME_DATA         The data folder of the game. Required.
  NVENGINE_GAME_DATA_FO3     A Fallout 3 data folder. Optional.
  NVENGINE_GAME_DATA_MODS    The mods folder of an Instance, with one sub-folder per mod. Optional.
  NVENGINE_GAME_DATA_REPORT  The folder of the private report. Optional.";

/// What the game-data lane runs.
#[derive(Debug, Args)]
#[command(after_help = VARIABLES)]
pub struct GameDataArgs {
    /// The folder of the private report and the summary (default: `NVENGINE_GAME_DATA_REPORT`, or a folder in the
    /// system temp directory). It must not be inside the repository.
    #[arg(long)]
    report: Option<PathBuf>,
    /// Words after `--` go to nextest, for example `-- -E 'test(archive)'`.
    #[arg(last = true)]
    nextest: Vec<String>,
}

/// The roots this run reads.
#[derive(Debug, PartialEq, Eq)]
struct Roots {
    game: PathBuf,
    fallout3: Option<PathBuf>,
    mods: Option<PathBuf>,
}

impl Roots {
    /// Which roots run and which are skipped, without any path.
    fn ran(&self) -> String {
        let word = |set: bool, name: &str| {
            if set {
                format!("{name} ran")
            } else {
                format!("{name} skipped")
            }
        };
        [
            "game ran".to_owned(),
            word(self.fallout3.is_some(), "fo3"),
            word(self.mods.is_some(), "mods"),
        ]
        .join(", ")
    }
}

/// Check the variables: the game folder must be set and be a folder; an optional one that is set must be a folder.
fn check_variables(
    lookup: impl Fn(&str) -> Option<OsString>,
    is_dir: impl Fn(&Path) -> bool,
) -> Result<Roots> {
    let set = |name: &str| {
        lookup(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let Some(game) = set(ENV_GAME) else {
        bail!("{ENV_GAME} is not set: it names the data folder of the game, and the lane needs it");
    };
    if !is_dir(&game) {
        bail!("{ENV_GAME} does not name a folder");
    }
    let optional = |name: &str, what: &str| -> Result<Option<PathBuf>> {
        match set(name) {
            Some(folder) if !is_dir(&folder) => {
                bail!("{name} does not name a folder: it is {what}")
            }
            other => Ok(other),
        }
    };
    Ok(Roots {
        fallout3: optional(ENV_FALLOUT3, "a Fallout 3 data folder")?,
        mods: optional(
            ENV_MODS,
            "the mods folder of an Instance, with one sub-folder per mod",
        )?,
        game,
    })
}

/// The packages of the root workspace that have a `tests/game_data*.rs` file: the crates folder holds one folder
/// per crate, named like its package (ADR 0047).
fn packages_with_game_data_tests(crates: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(crates).context("cannot read crates/")? {
        let entry = entry?;
        let Ok(tests) = std::fs::read_dir(entry.path().join("tests")) else {
            continue;
        };
        let has_one = tests.flatten().any(|file| {
            let name = file.file_name().to_string_lossy().into_owned();
            name.starts_with("game_data")
                && Path::new(&name)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
        });
        if has_one {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    found.sort();
    Ok(found)
}

/// The arguments of `cargo` for the lane.
fn nextest_args(packages: &[String], extra: &[String]) -> Vec<String> {
    let mut args: Vec<String> = [
        "nextest",
        "run",
        "--locked",
        "--profile",
        "game-data",
        "--no-fail-fast",
    ]
    .map(str::to_owned)
    .into();
    for package in packages {
        args.push("-p".to_owned());
        args.push(package.clone());
    }
    args.extend(extra.iter().cloned());
    args
}

/// The `time` program and its arguments for a platform, which write the resource usage of the run to `output`.
fn time_wrapper(os: &str, output: &Path) -> Option<(String, Vec<String>)> {
    let flag = match os {
        "macos" => "-l",
        "linux" => "-v",
        _ => return None,
    };
    Some((
        "/usr/bin/time".to_owned(),
        vec![
            flag.to_owned(),
            "-o".to_owned(),
            output.display().to_string(),
        ],
    ))
}

/// The largest resident size, in KiB, from the output of `time -l` (bytes) or `time -v` (KiB).
fn peak_resident_kib(report: &str) -> Option<u64> {
    for line in report.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("Maximum resident set size (kbytes):") {
            return rest.trim().parse().ok();
        }
        if line.ends_with("maximum resident set size") {
            let bytes: u64 = line.split_whitespace().next()?.parse().ok()?;
            return Some(bytes / 1024);
        }
    }
    None
}

/// The `key=value` lines of a `.counts` file.
fn parse_counts(text: &str) -> BTreeMap<String, u64> {
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            Some((key.to_owned(), value.parse().ok()?))
        })
        .collect()
}

/// What the run itself measured.
struct Run {
    exit_ok: bool,
    seconds: f64,
    peak_resident_kib: Option<u64>,
}

/// The summary: counts only, one block per test.
fn summary(roots: &Roots, run: &Run, tests: &BTreeMap<String, BTreeMap<String, u64>>) -> String {
    let peak = run.peak_resident_kib.map_or_else(
        || "not measured on this platform".to_owned(),
        |kib| format!("{} MiB", kib / 1024),
    );
    let mut lines = vec![
        "game-data lane summary (counts only)".to_owned(),
        format!("roots: {}", roots.ran()),
        format!("result: {}", if run.exit_ok { "passed" } else { "FAILED" }),
        format!("run time: {:.1} s", run.seconds),
        format!("peak resident size of the heaviest process: {peak}"),
        format!("tests that reported: {}", tests.len()),
    ];
    for (test, counts) in tests {
        lines.push(String::new());
        lines.push(test.clone());
        lines.extend(
            counts
                .iter()
                .map(|(key, value)| format!("  {key} = {value}")),
        );
    }
    lines.join("\n") + "\n"
}

/// Remove what an earlier run left in the report folder: only the files this lane writes.
fn clear_report(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let ours = [".counts", ".txt", "time.report"]
            .iter()
            .any(|suffix| name.ends_with(suffix));
        if ours && entry.path().is_file() {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn read_counts(dir: &Path) -> BTreeMap<String, BTreeMap<String, u64>> {
    let mut tests = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return tests;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(test) = name.strip_suffix(".counts")
            && let Ok(text) = std::fs::read_to_string(entry.path())
        {
            tests.insert(test.to_owned(), parse_counts(&text));
        }
    }
    tests
}

/// Runs the lane.
pub fn run(args: &GameDataArgs) -> Result<()> {
    let root = git::root()?;
    let roots = check_variables(|name| std::env::var_os(name), Path::is_dir)?;
    let report = args
        .report
        .clone()
        .or_else(|| {
            std::env::var_os(ENV_REPORT)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| std::env::temp_dir().join("nvengine-game-data-report"));
    if report.starts_with(&root) {
        bail!("the report folder is inside the repository: game data results never are kept there");
    }
    std::fs::create_dir_all(&report).context("cannot make the report folder")?;
    clear_report(&report);
    let packages = packages_with_game_data_tests(&root.join("crates"))?;
    if packages.is_empty() {
        bail!("no crate has a tests/game_data*.rs file");
    }
    eprintln!("game-data: {} ({} crates)", roots.ran(), packages.len());

    let time_report = report.join("time.report");
    let wrapper = time_wrapper(std::env::consts::OS, &time_report);
    let mut command = match &wrapper {
        Some((program, flags)) => {
            let mut command = Command::new(program);
            command.args(flags).arg("cargo");
            command
        }
        None => Command::new("cargo"),
    };
    command
        .current_dir(&root)
        .args(nextest_args(&packages, &args.nextest))
        .env(ENV_REQUIRED, "1")
        .env(ENV_REPORT, &report);
    let started = Instant::now();
    let status = command.status().context("cannot run cargo nextest")?;
    let run = Run {
        exit_ok: status.success(),
        seconds: started.elapsed().as_secs_f64(),
        peak_resident_kib: std::fs::read_to_string(&time_report)
            .ok()
            .and_then(|text| peak_resident_kib(&text)),
    };
    let text = summary(&roots, &run, &read_counts(&report));
    std::fs::write(report.join("summary.txt"), &text).context("cannot write the summary")?;
    print!("{text}");
    eprintln!("game-data: the private report is in {}", report.display());
    if !run.exit_ok {
        bail!("the game-data lane failed: see the failures above and the private report");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(*value))
        }
    }

    fn everything_is_a_folder(_: &Path) -> bool {
        true
    }

    #[test]
    fn a_missing_game_folder_is_refused_and_the_message_names_the_variable() {
        let error = check_variables(lookup(&[]), everything_is_a_folder).unwrap_err();
        assert!(error.to_string().contains(ENV_GAME));
        let empty = check_variables(lookup(&[(ENV_GAME, "")]), everything_is_a_folder).unwrap_err();
        assert!(empty.to_string().contains(ENV_GAME));
    }

    #[test]
    fn a_game_folder_that_is_not_a_folder_is_refused() {
        let error = check_variables(lookup(&[(ENV_GAME, "/made/up")]), |_| false).unwrap_err();
        assert!(error.to_string().contains("does not name a folder"));
        assert!(
            !error.to_string().contains("/made/up"),
            "no path in a message"
        );
    }

    #[test]
    fn the_optional_roots_may_be_missing_and_say_so() {
        let roots = check_variables(lookup(&[(ENV_GAME, "/g")]), everything_is_a_folder).unwrap();
        assert_eq!(roots.ran(), "game ran, fo3 skipped, mods skipped");
    }

    #[test]
    fn an_optional_root_that_is_set_must_be_a_folder() {
        let pairs = [(ENV_GAME, "/g"), (ENV_MODS, "/nowhere")];
        let only_the_game = |path: &Path| path == Path::new("/g");
        let error = check_variables(lookup(&pairs), only_the_game)
            .unwrap_err()
            .to_string();
        assert!(error.contains(ENV_MODS), "{error}");
        assert!(error.contains("the mods folder of an Instance"), "{error}");
        assert!(!error.contains("/nowhere"), "no path in a message: {error}");
        let all = [(ENV_GAME, "/g"), (ENV_FALLOUT3, "/f"), (ENV_MODS, "/m")];
        let roots = check_variables(lookup(&all), everything_is_a_folder).unwrap();
        assert_eq!(roots.ran(), "game ran, fo3 ran, mods ran");
    }

    #[test]
    fn the_arguments_default_to_no_report_folder_and_take_one() {
        use clap::Parser;
        #[derive(Parser)]
        struct Cli {
            #[command(flatten)]
            args: GameDataArgs,
        }
        let plain = Cli::parse_from(["x"]);
        assert_eq!(plain.args.report, None);
        assert_eq!(plain.args.nextest, Vec::<String>::new());
        let given = Cli::parse_from(["x", "--report", "/r", "--", "-E", "test(a)"]);
        assert_eq!(given.args.report, Some(PathBuf::from("/r")));
        assert_eq!(given.args.nextest, ["-E", "test(a)"]);
    }

    #[test]
    fn the_help_names_every_variable_that_a_person_sets() {
        for name in [ENV_GAME, ENV_FALLOUT3, ENV_MODS, ENV_REPORT] {
            assert!(
                VARIABLES.contains(&format!("\n  {name} ")),
                "{name} is missing"
            );
        }
    }

    #[test]
    fn the_lane_runs_its_nextest_profile_for_the_given_packages_without_stopping_at_the_first_failure()
     {
        let args = nextest_args(
            &["a".to_owned(), "b".to_owned()],
            &["-E".to_owned(), "x".to_owned()],
        );
        let line = args.join(" ");
        assert!(line.starts_with("nextest run --locked --profile game-data --no-fail-fast"));
        assert!(line.contains("-p a -p b"));
        assert!(line.ends_with("-E x"));
    }

    #[test]
    fn packages_are_the_crates_with_a_lane_test_file() {
        let dir = std::env::temp_dir().join(format!("xtask-game-data-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for file in [
            "crates/one/tests/game_data_a.rs",
            "crates/one/tests/other.rs",
            "crates/two/tests/api.rs",
            "crates/three/tests/game_data.rs",
            "crates/four/src/lib.rs",
        ] {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "").unwrap();
        }
        let found = packages_with_game_data_tests(&dir.join("crates")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(found, ["one", "three"]);
    }

    #[test]
    fn the_time_program_is_used_where_it_reports_the_peak_memory() {
        let out = Path::new("/r/time.report");
        let (program, flags) = time_wrapper("macos", out).unwrap();
        assert_eq!(program, "/usr/bin/time");
        assert_eq!(flags[0], "-l");
        assert_eq!(time_wrapper("linux", out).unwrap().1[0], "-v");
        assert!(time_wrapper("windows", out).is_none());
    }

    #[test]
    fn the_peak_resident_size_is_read_from_both_forms_of_the_time_report() {
        let mac = "        1.20 real  2.0 user  0.5 sys\n  873463808  maximum resident set size\n     0  swaps\n";
        assert_eq!(peak_resident_kib(mac), Some(852_992));
        let linux = "\tCommand being timed: \"x\"\n\tMaximum resident set size (kbytes): 4096\n";
        assert_eq!(peak_resident_kib(linux), Some(4096));
        assert_eq!(peak_resident_kib("nothing here"), None);
    }

    #[test]
    fn counts_are_read_as_numbers_and_other_lines_are_ignored() {
        let counts = parse_counts("checked.game=21\nfailure.x.bad=2\nnot a count\nbad=x\n");
        assert_eq!(counts.len(), 2);
        assert_eq!(counts["checked.game"], 21);
    }

    #[test]
    fn the_summary_holds_numbers_and_the_names_of_tests_and_no_path() {
        let roots = Roots {
            game: "/the/owner/folder".into(),
            fallout3: None,
            mods: Some("/the/owner/mods".into()),
        };
        let run = Run {
            exit_ok: false,
            seconds: 12.34,
            peak_resident_kib: Some(2048),
        };
        let mut tests = BTreeMap::new();
        tests.insert(
            "game_data_a".to_owned(),
            BTreeMap::from([("checked.game".to_owned(), 21)]),
        );
        let text = summary(&roots, &run, &tests);
        assert!(text.contains("result: FAILED"));
        assert!(text.contains("run time: 12.3 s"));
        assert!(text.contains("2 MiB"));
        assert!(text.contains("game_data_a\n  checked.game = 21"));
        assert!(text.contains("game ran, fo3 skipped, mods ran"));
        assert!(!text.contains("/the/owner"));
    }
}
