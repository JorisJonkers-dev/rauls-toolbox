// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The command line of `raul-legacy`: what drives nv-rs until `raul play` can (ADR 0053 and ADR 0056), and the
//! benchmark. A word that this program had before is refused with the command of `raul` that does it.

#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;

mod addons;
mod bench;
pub mod play;
mod run;
// TODO(owner): `scene` links `fork_scene`, the scene library of the engine (`components/nv-rs/crates/fork-scene` in the old
// repository), which is not in this repository. Until it is, the module is compiled out and the feature cannot be on.
#[cfg(feature = "scene")]
pub mod scene;
#[cfg(feature = "scene")]
compile_error!(
    "the `scene` feature needs the `fork-scene` crate, which is not in this repository yet"
);

use std::io::Write;
use std::path::Path;

/// Exit code for success.
pub const OK: u8 = 0;
/// Exit code for a check that ran and found a problem.
pub const FOUND: u8 = 1;
/// Exit code for a command that was refused before it changed anything.
pub const REFUSED: u8 = 2;
/// Exit code for a step that failed; what it had changed was put back.
pub const FAILED: u8 = 4;
/// Exit code for a command line that could not be understood.
pub const USAGE: u8 = 5;

const HELP: &str = "raul-legacy: plays, tests and measures nv-rs, until `raul play` can start it

Everything else is a command of `raul`; `raul --help` lists them.

usage:
  raul-legacy --version | raul-legacy version
                              the version of Raul
  raul-legacy run <game|nv-rs> --instance <dir> [--profile <name>] [--viewer <program>] [--dry-run] [--wait]
                  [--restage] [--no-stage] [--no-profile] [--json] [--log-level <level>] [-- <args>...]
                              start nv-rs with a Profile; `game` needs an Instance for which `raul engine use nv-rs`
                              chose it. --viewer (or NV_VIEWER) names the program of nv-rs. --dry-run shows the plan
                              and changes nothing. The Staging tree is built when it is old: --restage always builds
                              it, --no-stage never. --no-profile leaves the user data of the run folder as it is.
                              --wait waits for the end and collects what the game changed
  raul-legacy run --stop --instance <dir> [--profile <name>] [--json]
                              ask the running game to stop between two frames
  raul-legacy bench [--quick] [--out <dir>]
                              run the benchmark suite on synthetic fixtures; writes bench.json and bench.md.
                              the LOD case stays skipped until a synthetic plan fixture exists
  raul-legacy bench compare <base.json> <head.json> [--threshold <percent>]
                              compare two reports; slower cases are warnings, never failures
  raul-legacy scene run --places <file|mojave-day|mojave-night> [--instance <dir>] [--profile <name>]
                 [--variant <name>=profile|profile-without-lod|game|<folder>]... [--only <place>,<place>]
                 [--out <dir>] [--resolution WxH] [--grids <n>] [--quick] [--game <dir>] [--no-cap]
                              pictures of the places, one game start per variant, then the difference between the
                              variants. With a Profile that has a generated LOD Mod and no --variant: the Profile
                              with it (with-lod) and without it (without-lod). Pictures go under Raul's data folder
                              unless --out says otherwise. Open both pictures before you say they are equal
  raul-legacy scene compare <a> <b> [--noise <a2>]
                              the difference between two pictures, or two folders of pictures by name
  raul-legacy scene soak --places <file> [--frames <n>] [--instance <dir>] [--profile <name>]
                              hold every place for n frames and count stops, errors and warnings
  raul-legacy scene sweep --places <file|sweep-mojave|sweep-capital|sweep-rapid> [--instance <dir>] [--profile <name>]
                              the stability sweep: a place that stops or hangs is recorded and the sweep goes on (sweep-mojave: 80
                              places; sweep-capital: 42 Capital Wasteland places for Tale of Two Wastelands)
  raul-legacy stability --suite <rapid|extended> [--instance <dir>] [--profile <name>]
                              the stability test, the same sweep as raul-legacy scene sweep, under its own command word; rapid
                              loads the 10 places most likely to crash (sweep-rapid), extended the Mojave places
                              (sweep-mojave); --places <file|sweep-mojave|sweep-capital|sweep-rapid> names a list instead
  raul-legacy scene places [--out <dir>]
                              write the place files it carries (mojave-day, mojave-night) to edit
  raul-legacy bench game --suite route|quick|mojave|soak|capital [--baseline <name> | --save-baseline <name>] [--instance <dir>]
                  [--profile <name>]
                              the in-engine benchmark: starts the game, takes the machine's game lock exclusively and
                              is never run by CI. raul-legacy bench game compare <a.json> <b.json> compares two summaries;
                              raul-legacy bench game summary <summary.json> prints one as JSON
";

/// Each word that this program no longer takes, with the command of `raul` that does it.
const MOVED: &[(&str, &str)] = &[
    ("addons", "raul addons"),
    ("backup", "raul backup"),
    ("catalog", "raul inspect catalog"),
    ("config", "raul config"),
    ("conflicts", "raul mods conflicts"),
    ("detect", "raul game find"),
    ("display", "raul settings display"),
    ("doctor", "raul doctor"),
    ("downloads", "raul mods downloads"),
    ("engine", "raul engine"),
    ("exec", "raul exec"),
    ("game", "raul settings game"),
    ("groups", "raul picks groups"),
    ("import-mo2", "raul instance import-mo2"),
    ("init", "raul instance init"),
    ("install", "raul mods install"),
    ("install-nv-rs", "raul engine update"),
    ("lod", "raul lod"),
    ("loot", "raul sort rules"),
    ("modlist", "raul modlist"),
    ("mods", "raul mods"),
    ("nexus", "raul account nexus-key"),
    ("nvse-usage", "raul inspect nvse-usage"),
    ("overwrite", "raul mods overwrite"),
    ("pe", "raul inspect pe"),
    ("picks", "raul picks"),
    ("plugins", "raul plugins"),
    ("profile", "raul profile"),
    ("report", "raul report bug"),
    ("rollback", "raul instance undo"),
    ("saves", "raul saves"),
    ("setup", "raul setup"),
    ("sort", "raul sort"),
    ("space", "raul game space"),
    ("stable", "raul profile stable"),
    ("stage", "raul profile stage"),
    ("support-bundle", "raul report bundle"),
    ("sweep", "raul mods overwrite sweep"),
    ("target", "raul engine use"),
    ("tools", "raul tools"),
    ("trash", "raul instance trash"),
    ("tree", "raul mods tree"),
    ("ttw", "raul ttw install"),
    ("update", "raul update"),
    ("verify", "raul verify"),
    ("versions", "raul profile versions"),
];

/// What `raul-legacy scene`, `stability` and `bench game` say in a build without the engine's scene library.
#[cfg(not(feature = "scene"))]
fn scene_unavailable(err: &mut dyn Write) -> u8 {
    let _ = writeln!(
        err,
        "raul-legacy: this command is not available in this build: it needs the scene library of the engine"
    );
    FAILED
}

/// Runs one command line (without the program name) and returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    run_in(None, args, out, err)
}

/// [`run`] with the run logs in the folder `state` instead of the person's own, so that a test leaves none there.
pub fn run_in(
    state: Option<&Path>,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    // One help page for every command that is here.
    if let [word, flag] = args
        && matches!(flag.as_str(), "--help" | "-h")
        && !MOVED.iter().any(|(old, _)| old == word)
    {
        return write_or_fail(out, err, HELP);
    }
    let game = args.get(1).is_some_and(|word| word == "game");
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => write_or_fail(out, err, HELP),
        Some("--version" | "-V" | "version") => match &args[1..] {
            [] => write_or_fail(
                out,
                err,
                &format!("raul-legacy {}\n", raul_core::build_info::label()),
            ),
            _ => usage(
                err,
                "version takes no words; `raul version --json` gives it as JSON",
            ),
        },
        #[cfg(feature = "scene")]
        Some("bench") if game => scene::bench_game(&args[2..], out, err),
        #[cfg(feature = "scene")]
        Some("scene") => scene::run(&args[1..], out, err),
        #[cfg(feature = "scene")]
        Some("stability") => scene::stability_test(&args[1..], out, err),
        #[cfg(not(feature = "scene"))]
        Some("bench") if game => scene_unavailable(err),
        #[cfg(not(feature = "scene"))]
        Some("scene" | "stability") => scene_unavailable(err),
        Some("bench") => bench::run(&args[1..], out, err),
        Some("run") if args.iter().any(|a| a == "--stop") => play::stop(&args[1..], out, err),
        Some("run") => play::run(&args[1..], state, out, err),
        Some(word) => {
            let command = MOVED.iter().find(|(old, _)| *old == word);
            let _ = match command {
                Some((_, command)) => writeln!(
                    err,
                    "raul-legacy: `{word}` is a command of Raul now: use `{command}`. Nothing was changed"
                ),
                None => writeln!(
                    err,
                    "raul-legacy: unknown command `{word}`. `raul-legacy --help` shows what this program does, and `raul --help` the rest"
                ),
            };
            if command.is_some() { REFUSED } else { USAGE }
        }
    }
}

fn write_or_fail(out: &mut dyn Write, err: &mut dyn Write, text: &str) -> u8 {
    if out.write_all(text.as_bytes()).is_ok() {
        OK
    } else {
        let _ = writeln!(err, "raul-legacy: the output could not be written");
        FOUND
    }
}

fn usage(err: &mut dyn Write, message: &str) -> u8 {
    let _ = writeln!(err, "raul-legacy: {message}\n\n{HELP}");
    USAGE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(line: &[&str]) -> (u8, String, String) {
        let args: Vec<String> = line.iter().map(|w| (*w).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (code, text(out), text(err))
    }

    /// The commands of the old program live on in `raul`, so the word of each names one that `raul` has.
    #[test]
    fn a_command_that_moved_is_refused_with_a_command_that_raul_has() {
        let registry = raul_jobs::registry(&raul_jobs::Env::default()).unwrap();
        let known: Vec<String> = registry
            .jobs()
            .iter()
            .map(|job| job.spec().path.join(" ") + " ")
            .collect();
        for (word, command) in MOVED {
            for flag in ["--json", "--help"] {
                let (code, out, err) = go(&[word, flag]);
                assert_eq!((code, out.as_str()), (REFUSED, ""), "{word} {flag}");
                assert!(err.contains(&format!("use `{command}`")), "{err}");
            }
            let path = command.strip_prefix("raul ").unwrap().to_owned() + " ";
            assert!(known.iter().any(|job| job.starts_with(&path)), "{command}");
        }
    }

    #[test]
    fn every_command_has_the_one_help_page() {
        for command in ["run", "bench", "scene", "stability", "version"] {
            assert_eq!(
                go(&[command, "--help"]),
                (OK, HELP.to_owned(), String::new())
            );
        }
        assert_eq!(go(&[]).1, HELP);
        assert_eq!(go(&["run"]).0, USAGE);
    }

    #[test]
    fn the_commands_that_need_the_engine_say_so() {
        for line in [&["scene", "places"][..], &["stability"], &["bench", "game"]] {
            let (code, _, err) = go(line);
            assert_eq!(code, FAILED, "{line:?}");
            assert!(err.contains("scene library"), "{err}");
        }
    }
}
