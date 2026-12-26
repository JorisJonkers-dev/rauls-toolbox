// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask game-data`: the game-data lane (test level T3) on a machine that has the game.
//!
//! It checks the variables, runs `cargo nextest run --profile game-data` for every crate that has a
//! `tests/game_data*.rs` file with `NVENGINE_GAME_DATA_REQUIRED=1`, and writes a summary of counts to the
//! report folder. The tests write their own files there (`<test>.counts` for the runner, `<test>.txt` private,
//! with a line per file but no name); the summary holds numbers only. See `docs/testing.md`, "The game-data lane".
//!
//! Some tests count how far the engine gets with every file. They write `<test>.table` files, and `report.md` in the
//! same folder is made from those: tables that a player can read and send (`docs/features/game-data-lane.md`). While a
//! long test runs, it writes how far it is to `<test>.progress`, and this task says it.
//!
//! The run is timed, and where the platform has a `time` program that reports the largest resident size of a
//! process (`/usr/bin/time -l` on macOS, `-v` on Linux) the run goes through it, so that the summary can say
//! how much memory the heaviest process of the lane needed.

mod report;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::time::{Duration, Instant};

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

/// What the name of a test file begins with whose tests give numbers for the report.
const TABLE_FILES: &str = "game_data_table";
/// The report that can be sent.
const REPORT_FILE: &str = "report.md";

/// The variables, as `--help` shows them.
const VARIABLES: &str = "Variables, for a folder that no option names:
  NVENGINE_GAME_DATA         The data folder of the game. Required.
  NVENGINE_GAME_DATA_FO3     A Fallout 3 data folder. Optional.
  NVENGINE_GAME_DATA_MODS    The mods folder of an Instance, with one sub-folder per mod. Optional.
  NVENGINE_GAME_DATA_REPORT  The folder of the private report. Optional.";

/// What the game-data lane runs.
#[derive(Debug, Args)]
#[command(after_help = VARIABLES)]
pub struct GameDataArgs {
    /// The folder of New Vegas, or its data folder (default: `NVENGINE_GAME_DATA`).
    #[arg(long, value_name = "FOLDER")]
    game: Option<PathBuf>,
    /// The folder of Fallout 3, or its data folder (default: `NVENGINE_GAME_DATA_FO3`).
    #[arg(long, value_name = "FOLDER")]
    fo3: Option<PathBuf>,
    /// The folder of an Instance, or its mods folder (default: `NVENGINE_GAME_DATA_MODS`).
    #[arg(long, value_name = "FOLDER")]
    mods: Option<PathBuf>,
    /// Only make the report that says how far the engine gets with every file, and print it.
    #[arg(long)]
    table: bool,
    /// The folder of the private report and the summary (default: `NVENGINE_GAME_DATA_REPORT`, or a folder in the
    /// system temp directory). It must not be inside the repository.
    #[arg(long)]
    report: Option<PathBuf>,
    /// Words after `--` go to nextest, for example `-- -E 'test(archive)'`.
    #[arg(last = true, conflicts_with = "table")]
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
        bail!(
            "{ENV_GAME} is not set: it names the data folder of the game, and the lane needs it (or give --game <folder>)"
        );
    };
    if !is_dir(&game) {
        bail!("--game (or {ENV_GAME}) does not name a folder that is there");
    }
    let optional = |option: &str, name: &str, what: &str| -> Result<Option<PathBuf>> {
        match set(name) {
            Some(folder) if !is_dir(&folder) => {
                bail!("{option} (or {name}) does not name a folder that is there: it is {what}")
            }
            other => Ok(other),
        }
    };
    Ok(Roots {
        fallout3: optional("--fo3", ENV_FALLOUT3, "a Fallout 3 data folder")?,
        mods: optional(
            "--mods",
            ENV_MODS,
            "the mods folder of an Instance, with one sub-folder per mod",
        )?,
        game,
    })
}

/// The folder that a person means: people name the folder of the game as often as the data folder in it.
fn meant(folder: &Path, below: &str) -> PathBuf {
    let is = |name: Option<&std::ffi::OsStr>| name.is_some_and(|n| n.eq_ignore_ascii_case(below));
    if is(folder.file_name()) {
        return folder.to_path_buf();
    }
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut found = entries.filter(|entry| is(Some(&entry.file_name())) && entry.path().is_dir());
    found
        .next()
        .map_or_else(|| folder.to_path_buf(), |entry| entry.path())
}

/// Whether a folder has a plugin right in it, as the data folder of a game does.
fn has_a_plugin(folder: &Path) -> bool {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names = entries.map(|entry| entry.path());
    names.any(|path| {
        path.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("esm"))
    })
}

impl Roots {
    /// The folders that are meant, by their whole paths, because the tests run in another folder.
    fn found(self) -> Result<Self> {
        let whole = |folder: &Path| std::path::absolute(folder).context("cannot find a folder");
        let data = |folder: &Path, option: &str| -> Result<PathBuf> {
            let folder = meant(&whole(folder)?, "data");
            if !has_a_plugin(&folder) {
                bail!(
                    "the folder of {option} has no .esm file in it, so it is not the data folder of a game"
                );
            }
            Ok(folder)
        };
        Ok(Self {
            game: data(&self.game, "--game")?,
            fallout3: self
                .fallout3
                .map(|folder| data(&folder, "--fo3"))
                .transpose()?,
            mods: self
                .mods
                .map(|folder| Ok::<_, anyhow::Error>(meant(&whole(&folder)?, "mods")))
                .transpose()?,
        })
    }

    /// The variables for the tests.
    fn variables(&self) -> impl Iterator<Item = (&'static str, &Path)> {
        let all = [
            (ENV_GAME, Some(&self.game)),
            (ENV_FALLOUT3, self.fallout3.as_ref()),
            (ENV_MODS, self.mods.as_ref()),
        ];
        all.into_iter()
            .filter_map(|(name, folder)| Some((name, folder?.as_path())))
    }
}

/// The test files of a workspace whose names begin like this, without their ending, by their package: the crates folder
/// holds one folder per crate, named like its package (ADR 0047).
fn test_files(crates: &Path, prefix: &str) -> Result<BTreeMap<String, Vec<String>>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(crates).context("cannot read crates/")? {
        let entry = entry?;
        let Ok(tests) = std::fs::read_dir(entry.path().join("tests")) else {
            continue;
        };
        let names = tests
            .flatten()
            .map(|file| file.file_name().to_string_lossy().into_owned());
        let files = names.filter_map(|name| Some(name.strip_suffix(".rs")?.to_owned()));
        let mut files: Vec<_> = files.filter(|name| name.starts_with(prefix)).collect();
        if !files.is_empty() {
            files.sort();
            found.insert(entry.file_name().to_string_lossy().into_owned(), files);
        }
    }
    Ok(found)
}

/// The arguments of `cargo` for the report alone. Cargo runs these tests by itself, so whoever makes a report needs
/// nothing but Rust.
fn table_args(files: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let mut args = vec!["test".to_owned(), "--locked".to_owned()];
    for package in files.keys() {
        args.extend(["-p".to_owned(), package.clone()]);
    }
    for file in files.values().flatten() {
        args.extend(["--test".to_owned(), file.clone()]);
    }
    args
}

/// The arguments of `cargo` for the lane.
fn nextest_args<'a>(
    packages: impl Iterator<Item = &'a String>,
    config: Option<&str>,
    extra: &[String],
) -> Vec<String> {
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
    if let Some(config) = config {
        args.extend(["--config-file".to_owned(), config.to_owned()]);
    }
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

impl Default for Run {
    /// Nothing ran, so nothing failed.
    fn default() -> Self {
        Self {
            exit_ok: true,
            seconds: 0.0,
            peak_resident_kib: None,
        }
    }
}

impl Run {
    /// This run with another one after it.
    fn and(&self, other: &Self) -> Self {
        Self {
            exit_ok: self.exit_ok && other.exit_ok,
            seconds: self.seconds + other.seconds,
            peak_resident_kib: self.peak_resident_kib.max(other.peak_resident_kib),
        }
    }
}

/// The summary: counts only, one block per test.
fn summary(roots: &Roots, run: &Run, tests: &BTreeMap<String, BTreeMap<String, u64>>) -> String {
    let peak = run.peak_resident_kib.map_or_else(
        || "not measured on this machine".to_owned(),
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

/// The files that this task writes into the report folder, beside those of the tests.
const OWN_FILES: [&str; 3] = [REPORT_FILE, "summary.txt", "time.report"];

/// Whether a file in the report folder is one that the lane writes. Everything else in it belongs to somebody.
fn is_ours(name: &str) -> bool {
    let of_a_test = [".counts", ".txt", ".table", ".table.new", ".progress"];
    OWN_FILES.contains(&name)
        || (name.starts_with("game_data") && of_a_test.iter().any(|end| name.ends_with(end)))
}

/// Removes what an earlier run left in the report folder, because its numbers would be added to the new ones.
fn clear_report(dir: &Path) -> Result<()> {
    for entry in std::fs::read_dir(dir).context("cannot read the report folder")? {
        let path = entry.context("cannot read the report folder")?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if is_ours(&name) && path.is_file() {
            std::fs::remove_file(&path)
                .with_context(|| format!("cannot remove {name} of the run before"))?;
        }
    }
    Ok(())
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

/// How far each long test is, by its name: what is done and what there is.
fn progress(dir: &Path) -> BTreeMap<String, (u64, u64)> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let read = entries.filter_map(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        let test = name.strip_suffix(".progress")?;
        let numbers = std::fs::read_to_string(entry.path()).ok()?;
        let (done, total) = numbers.trim().split_once(' ')?;
        Some((test.to_owned(), (done.parse().ok()?, total.parse().ok()?)))
    });
    read.collect()
}

/// What was said of each long test: when it was first seen, and the last share.
#[derive(Default)]
struct Said(BTreeMap<String, (Duration, u64)>);

impl Said {
    /// The lines for what is new. `now` is the time since the start of this part of the run.
    fn news(&mut self, now: Duration, progress: BTreeMap<String, (u64, u64)>) -> Vec<String> {
        /// In hundredths. Every so many are worth a line.
        const STEP: u64 = 5;
        let mut lines = Vec::new();
        for (test, (done, total)) in progress {
            let share = u64::try_from(u128::from(done) * 100 / u128::from(total.max(1)));
            let share = share.unwrap_or(100).min(100);
            let (begun, said) = self.0.entry(test.clone()).or_insert((now, 0));
            if share / STEP <= *said / STEP {
                continue;
            }
            *said = share;
            let seconds = now.saturating_sub(*begun).as_secs();
            let left = match seconds * (100 - share) / share {
                0 => String::new(),
                left => format!(", about {left} s left"),
            };
            lines.push(format!("{test}: {share} %{left}"));
        }
        lines
    }
}

/// Waits for the tests, and says how far they are.
fn wait(command: &mut Command, dir: &Path, said: &mut Said) -> Result<ExitStatus> {
    let mut child = command.spawn().context("cannot run cargo")?;
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().context("cannot wait for cargo")? {
            return Ok(status);
        }
        for line in said.news(started.elapsed(), progress(dir)) {
            eprintln!("game-data: {line}");
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Whether a folder is in another one or is that one, also by way of a link. It does not have to be there yet.
fn is_inside(folder: &Path, other: &Path) -> bool {
    let real = |path: &Path| {
        let there = path
            .ancestors()
            .find_map(|above| Some((above, above.canonicalize().ok()?)));
        there.map_or_else(
            || path.to_owned(),
            |(above, real)| real.join(path.strip_prefix(above).unwrap_or(path)),
        )
    };
    real(folder).starts_with(real(other))
}

/// The commit of this program, so that a report says what it measured.
fn version(root: &Path) -> String {
    let id = tally::check::git_in(root)
        .args(["rev-parse", "--short=10", "HEAD"])
        .output();
    let id = id.ok().filter(|output| output.status.success());
    id.map_or_else(
        || "of an unknown version".to_owned(),
        |output| String::from_utf8_lossy(&output.stdout).trim().to_owned(),
    )
}

/// Runs the lane.
pub fn run(args: &GameDataArgs) -> Result<()> {
    let root = git::root()?;
    let given = |name: &str| {
        let option = match name {
            ENV_GAME => &args.game,
            ENV_FALLOUT3 => &args.fo3,
            _ => &args.mods,
        };
        let option = option.clone().map(PathBuf::into_os_string);
        option.or_else(|| std::env::var_os(name))
    };
    let roots = check_variables(given, Path::is_dir)?.found()?;
    let report = args
        .report
        .clone()
        .or_else(|| {
            std::env::var_os(ENV_REPORT)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| std::env::temp_dir().join("nvengine-game-data-report"));
    let report = std::path::absolute(report).context("cannot find the report folder")?;
    if is_inside(&report, &root) {
        bail!("the report folder is inside the repository: game data results never are kept there");
    }
    if roots
        .variables()
        .any(|(_, folder)| is_inside(&report, folder))
    {
        bail!("the report folder is inside a folder that is read: nothing is written there");
    }
    std::fs::create_dir_all(&report).context("cannot make the report folder")?;
    clear_report(&report)?;
    let steps = steps(&root, args)?;
    let (version, ran) = (version(&root), roots.ran());
    let (mut run, mut said) = (Run::default(), Said::default());
    let mut texts = [String::new(), String::new()];
    for (at, step) in steps.iter().enumerate() {
        let what = step.what;
        eprintln!(
            "game-data: {ran}; part {} of {}: {what}",
            at + 1,
            steps.len()
        );
        run = run.and(&step.run(&roots, &report, &mut said)?);
        // After each one, so that what is known stays when the next one cannot be built.
        let about = report::About {
            version: &version,
            roots: &ran,
            seconds: run.seconds,
            passed: run.exit_ok,
            // Words for nextest leave the engine out.
            to_come: steps
                .get(at + 1)
                .map(|step| step.what)
                .or((!args.nextest.is_empty()).then_some("the engine")),
        };
        texts = write_reports(&report, &roots, &run, &about)?;
    }
    let [summary, table] = texts;
    print!("{}", if args.table { table } else { summary });
    let file = report.join(REPORT_FILE);
    if file.is_file() {
        eprintln!(
            "game-data: the report that you can send is {}",
            file.display()
        );
    }
    eprintln!("game-data: the private report is in {}", report.display());
    if !run.exit_ok {
        bail!("the game-data lane failed: see the failures above and the private report");
    }
    Ok(())
}

/// The tests of one workspace.
struct Step {
    /// What they look at.
    what: &'static str,
    folder: PathBuf,
    /// The arguments of `cargo`.
    words: Vec<String>,
}

/// What the lane runs: the readers, and then the engine, which takes longer to build.
fn steps(root: &Path, args: &GameDataArgs) -> Result<Vec<Step>> {
    let prefix = if args.table { TABLE_FILES } else { "game_data" };
    let mut steps = Vec::new();
    for (what, workspace, config) in [
        ("the readers", "", None),
        ("the engine", "engine", Some("../.config/nextest.toml")),
    ] {
        let folder = root.join(workspace);
        let files = test_files(&folder.join("crates"), prefix)?;
        // The words for nextest name tests of the readers, and it refuses to run none.
        let is_asked = args.nextest.is_empty() || config.is_none();
        if files.is_empty() || !is_asked {
            continue;
        }
        let words = if args.table {
            table_args(&files)
        } else {
            nextest_args(files.keys(), config, &args.nextest)
        };
        steps.push(Step {
            what,
            folder,
            words,
        });
    }
    if steps.is_empty() {
        bail!("no crate has a tests/game_data*.rs file");
    }
    Ok(steps)
}

impl Step {
    fn run(&self, roots: &Roots, report: &Path, said: &mut Said) -> Result<Run> {
        let time_report = report.join("time.report");
        // Not every Linux has the program.
        let wrapper = time_wrapper(std::env::consts::OS, &time_report)
            .filter(|(program, _)| Path::new(program).is_file());
        let mut command = match &wrapper {
            Some((program, flags)) => {
                let mut command = Command::new(program);
                command.args(flags).arg("cargo");
                command
            }
            None => Command::new("cargo"),
        };
        command
            .current_dir(&self.folder)
            .args(&self.words)
            .envs(roots.variables())
            .env(ENV_REQUIRED, "1")
            .env(ENV_REPORT, report)
            // Its bar would stand in the lines that say how far a test is.
            .env("NEXTEST_SHOW_PROGRESS", "none");
        let started = Instant::now();
        let status = wait(&mut command, report, said)?;
        Ok(Run {
            exit_ok: status.success(),
            seconds: started.elapsed().as_secs_f64(),
            peak_resident_kib: std::fs::read_to_string(&time_report)
                .ok()
                .and_then(|text| peak_resident_kib(&text)),
        })
    }
}

/// Writes the summary and the report of what was run up to now, and gives both.
fn write_reports(
    dir: &Path,
    roots: &Roots,
    run: &Run,
    about: &report::About<'_>,
) -> Result<[String; 2]> {
    let summary = summary(roots, run, &read_counts(dir));
    std::fs::write(dir.join("summary.txt"), &summary).context("cannot write the summary")?;
    let tables = report::Tables::read(dir)?;
    let report = tables.report(about);
    if !tables.is_empty() {
        std::fs::write(dir.join(REPORT_FILE), &report).context("cannot write the report")?;
    }
    Ok([summary, report])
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
        assert_eq!(plain.args.game, None);
        assert!(!plain.args.table);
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
            ["a".to_owned(), "b".to_owned()].iter(),
            None,
            &["-E".to_owned(), "x".to_owned()],
        );
        let line = args.join(" ");
        assert!(line.starts_with("nextest run --locked --profile game-data --no-fail-fast"));
        assert!(line.contains("-p a -p b"));
        assert!(line.ends_with("-E x"));
    }

    #[test]
    fn the_readers_run_before_the_engine_which_words_for_nextest_leave_out() {
        let root = Folder::new("steps");
        root.file(&["crates", "one", "tests", "game_data_a.rs"], "");
        root.file(&["crates", "one", "tests", "game_data_table_b.rs"], "");
        let engine = ["engine", "crates", "two", "tests", "game_data_table_c.rs"];
        root.file(&engine, "");
        let of = |table, nextest: &[&str]| {
            let args = GameDataArgs {
                game: None,
                fo3: None,
                mods: None,
                table,
                report: None,
                nextest: nextest.iter().map(|word| (*word).to_owned()).collect(),
            };
            let steps = steps(&root.0, &args).unwrap().into_iter();
            steps
                .map(|step| (step.folder, step.words.join(" ")))
                .collect::<Vec<_>>()
        };
        let folders = [root.0.join(""), root.0.join("engine")];
        let table = of(true, &[]);
        assert_eq!(table.len(), 2);
        for ((folder, words), (expected, line)) in table.iter().zip(folders.iter().zip([
            "test --locked -p one --test game_data_table_b",
            "test --locked -p two --test game_data_table_c",
        ])) {
            assert_eq!((folder, words.as_str()), (expected, line));
        }
        let all = of(false, &[]);
        assert!(all[0].1.ends_with(" -p one"), "{all:?}");
        let end = " --config-file ../.config/nextest.toml -p two";
        assert!(all[1].1.ends_with(end), "{all:?}");
        assert_eq!(of(false, &["-E", "test(a)"]).len(), 1);
    }

    #[test]
    fn a_run_of_two_parts_failed_when_one_did_and_takes_the_time_of_both() {
        let part = |exit_ok, seconds, peak_resident_kib| Run {
            exit_ok,
            seconds,
            peak_resident_kib,
        };
        let run = Run::default()
            .and(&part(true, 2.0, None))
            .and(&part(false, 3.0, Some(7)))
            .and(&part(true, 1.0, Some(5)));
        assert!(!run.exit_ok);
        assert!((run.seconds - 6.0).abs() < 1e-9);
        assert_eq!(run.peak_resident_kib, Some(7));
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
        let found = test_files(&dir.join("crates"), "game_data").unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let names: Vec<_> = found.keys().collect();
        assert_eq!(names, ["one", "three"]);
        assert_eq!(
            table_args(&found).join(" "),
            "test --locked -p one -p three --test game_data_a --test game_data"
        );
    }

    /// A folder of its own that is removed at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("xtask-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn file(&self, path: &[&str], text: &str) {
            let path = path
                .iter()
                .fold(self.0.clone(), |path, part| path.join(part));
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_folder_of_a_game_or_an_instance_is_as_good_as_the_one_below_it() {
        let dir = Folder::new("game data folders");
        dir.file(&["A Game", "DATA", "Made Up.ESM"], "");
        dir.file(&["An Instance", "mods", "One", "a.nif"], "");
        let game = dir.0.join("A Game");
        let roots = |game: PathBuf, mods: &str| Roots {
            game,
            fallout3: None,
            mods: Some(dir.0.join("An Instance").join(mods)),
        };
        let above = roots(game.clone(), "").found().unwrap();
        let below = roots(game.join("DATA"), "mods").found().unwrap();
        assert_eq!(above, below);
        assert_eq!(above.game.file_name().unwrap(), "DATA");
        let named: Vec<_> = above.variables().map(|(name, _)| name).collect();
        assert_eq!(named, [ENV_GAME, ENV_MODS]);
    }

    #[test]
    fn a_folder_without_a_plugin_is_refused_by_its_option_and_not_by_its_path() {
        let dir = Folder::new("game-data-wrong");
        dir.file(&["Data", "readme.txt"], "");
        let roots = Roots {
            game: dir.0.clone(),
            fallout3: None,
            mods: None,
        };
        let error = roots.found().unwrap_err().to_string();
        assert!(error.contains("--game has no .esm file"), "{error}");
        assert!(!error.contains("wrong"), "no path in a message: {error}");
    }

    #[test]
    fn only_the_files_of_the_lane_are_removed_from_the_report_folder() {
        let dir = Folder::new("game-data-clear");
        let ours = [
            "report.md",
            "summary.txt",
            "time.report",
            "game_data_a.txt",
            "game_data_a.table",
            "game_data_a.table.new",
            "game_data_a.progress",
            "game_data_a.counts",
        ];
        let others = ["letter.txt", "other.md", "chess.table", "game_data.esm"];
        for name in ours.iter().chain(&others) {
            dir.file(&[name], "made up");
        }
        clear_report(&dir.0).unwrap();
        for name in ours {
            assert!(!dir.0.join(name).exists(), "{name}");
        }
        for name in others {
            assert!(dir.0.join(name).exists(), "{name}");
        }
    }

    #[test]
    fn the_numbers_of_somebody_else_are_not_in_the_report() {
        let dir = Folder::new("game-data-tables");
        dir.file(&["chess.table"], "game\tkinds\ta\tb\tc\tloose\t120\n");
        dir.file(
            &["game_data_table_a.table.new"],
            "game\tkinds\ta\tb\tc\tloose\t7\n",
        );
        assert!(report::Tables::read(&dir.0).unwrap().is_empty());
        dir.file(
            &["game_data_table_a.table"],
            "game\tkinds\ta\tb\tc\tloose\t7\n",
        );
        assert!(!report::Tables::read(&dir.0).unwrap().is_empty());
        assert!(report::Tables::read(&dir.0.join("not there")).is_err());
    }

    #[test]
    fn a_report_folder_inside_a_game_is_found_before_it_is_made() {
        let dir = Folder::new("game-data-inside");
        dir.file(&["A Game", "Data", "a.esm"], "");
        let (game, new) = (dir.0.join("A Game"), Path::new("my").join("report"));
        assert!(is_inside(&game.join("Data").join(&new), &game));
        assert!(is_inside(&game, &game));
        assert!(!is_inside(&dir.0.join("A Game 2").join(&new), &game));
        #[cfg(unix)]
        {
            let link = dir.0.join("link");
            std::os::unix::fs::symlink(&game, &link).unwrap();
            assert!(is_inside(&link.join(&new), &game));
            assert!(is_inside(&game.join(&new), &link));
        }
    }

    #[test]
    fn how_far_a_test_is_gets_a_line_for_every_step_and_none_between_them() {
        let dir = Folder::new("game-data-progress");
        let mut said = Said::default();
        let mut news = |second: u64, text: &str| {
            dir.file(&["made_up.progress"], text);
            said.news(Duration::from_secs(second), progress(&dir.0))
        };
        assert_eq!(news(10, "0 2000000000\n"), [] as [String; 0]);
        let line = "made_up: 25 %, about 60 s left";
        assert_eq!(news(30, "500000000 2000000000\n"), [line]);
        assert_eq!(news(31, "510000000 2000000000\n"), [] as [String; 0]);
        // It is being written at this moment.
        assert_eq!(news(32, ""), [] as [String; 0]);
        let line = "made_up: 100 %";
        assert_eq!(news(80, "2000000000 2000000000\n"), [line]);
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
