// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The `raul` command line. The Toolbox's own commands are handled here; every other command is nvmod's and is run
//! by `nvmod_cli` in this process (ADR-0002), so everything the GUI does is reachable from a shell.

#![forbid(unsafe_code)]

pub mod addons;
mod bench;
mod config;
mod detect;
mod display;
mod engine;
mod game;
mod lod;
mod lod_settings;
mod loot;
mod modlist;
mod modlist_choices;
mod modlist_export;
mod modlist_fill;
mod modlist_fomod;
mod modlist_groups;
mod modlist_install;
mod modlist_install_stream;
mod modlist_nexus;
mod modlist_watch;
mod stable;
mod versions;

mod nexus;
pub mod play;
mod printer;
mod program_name;
// TODO(owner): `scene` links `fork_scene`, the scene library of the engine (`components/nv-rs/crates/fork-scene` in the old
// repository), which is not in this repository. Until it is, the module is compiled out and the feature cannot be on.
#[cfg(feature = "scene")]
pub mod scene;
#[cfg(feature = "scene")]
compile_error!(
    "the `scene` feature needs the `fork-scene` crate, which is not in this repository yet"
);
mod setup;
mod sort;
mod space;
mod support_bundle;
mod target;
mod ttw;
mod update;
mod version;

pub use config::json_answer as config_answer;
pub use detect::copies as detect_copies;
pub use detect::copies_in as detect_copies_in;
pub use display::answer as display_answer;
pub use game::answer as game_answer;
pub use lod::{LodJob, generate_job as lod_generate_job, generate_job_in as lod_generate_job_in};
pub use lod::{
    Refusal as LodRefusal, estimate_document as lod_estimate_document,
    masters_document as lod_masters_document, mods_document as lod_mods_document,
    plan_document as lod_plan_document,
};
pub use lod_settings::answer as lod_settings_answer;
pub use stable::answer as stable_answer;
pub use ttw::{TtwJob, install_job as ttw_install_job, install_job_in as ttw_install_job_in};
pub use update::{Failure as UpdateFailure, answer as update_answer};
pub use version::document as version_document;
pub use versions::answer as versions_answer;

use std::io::Write;

pub use raul_core::context::Context;

/// Exit code for success.
pub const OK: u8 = nvmod_cli::OK;
/// Exit code for a check that ran and found a problem.
pub const FOUND: u8 = nvmod_cli::FOUND;
/// Exit code for a command that was refused before it changed anything.
pub const REFUSED: u8 = nvmod_cli::REFUSED;
/// Exit code for a step that failed; what it had changed was put back.
pub const FAILED: u8 = nvmod_cli::ROLLED_BACK;
/// Exit code for a command line that could not be understood.
pub const USAGE: u8 = nvmod_cli::USAGE;

/// The commands `raul` owns; anything else goes to nvmod. The GUI build exposes the same list (ADR-0004). An own
/// command takes precedence over an nvmod command of the same name, which `raul` then never reaches.
pub const OWN_COMMANDS: &[&str] = &[
    "version",
    "detect",
    "space",
    "bench",
    "scene",
    "stability",
    "update",
    "config",
    "setup",
    "ttw",
    "lod",
    "display",
    "game",
    "addons",
    "modlist",
    "stable",
    "versions",
    "engine",
    "loot",
    "nexus",
    "support-bundle",
    "report",
    "target",
    "install-nv-rs",
    "help",
];

/// Who runs a command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// One of the Toolbox's own commands ([`OWN_COMMANDS`], plus `--version`, `--help` and no command at all).
    Own,
    /// nvmod, in this process.
    Nvmod,
}

/// Who runs `args`.
#[must_use]
pub fn route(args: &[String]) -> Route {
    match args.first().map(String::as_str) {
        None | Some("--help" | "-h" | "--version" | "-V") => Route::Own,
        Some(command) if OWN_COMMANDS.contains(&command) => Route::Own,
        Some(_) => Route::Nvmod,
    }
}

const HELP: &str = "raul: Raul's tRusty Toolbox

usage:
  raul --version | raul version [--json]
                              the Toolbox version
  raul space --folder <dir> [--json]
                              the free space on the storage the folder is, or would be made, on
  raul detect [--folder <dir>] [--json]
                              find Fallout: New Vegas and Fallout 3 copies (Steam, GOG, Epic), or check one folder
  raul bench [--quick] [--out <dir>]
                              run the benchmark suite on synthetic fixtures; writes bench.json and bench.md.
                              the LOD case stays skipped until a synthetic plan fixture exists
  raul bench compare <base.json> <head.json> [--threshold <percent>]
                              compare two reports; slower cases are warnings, never failures
  raul scene run --places <file|mojave-day|mojave-night> [--instance <dir>] [--profile <name>]
                 [--variant <name>=profile|profile-without-lod|game|<folder>]... [--only <place>,<place>]
                 [--out <dir>] [--resolution WxH] [--grids <n>] [--quick] [--game <dir>] [--no-cap]
                              pictures of the places, one game start per variant, then the difference between the
                              variants. With a Profile that has a generated LOD Mod and no --variant: the Profile
                              with it (with-lod) and without it (without-lod). Pictures go under raul's data folder
                              unless --out says otherwise. Open both pictures before you say they are equal
  raul scene compare <a> <b> [--noise <a2>]
                              the difference between two pictures, or two folders of pictures by name
  raul scene soak --places <file> [--frames <n>] [--instance <dir>] [--profile <name>]
                              hold every place for n frames and count stops, errors and warnings
  raul scene sweep --places <file|sweep-mojave|sweep-capital|sweep-rapid> [--instance <dir>] [--profile <name>]
                              the stability sweep: a place that stops or hangs is recorded and the sweep goes on (sweep-mojave: 80
                              places; sweep-capital: 42 Capital Wasteland places for Tale of Two Wastelands)
  raul stability --suite <rapid|extended> [--instance <dir>] [--profile <name>]
                              the stability test, the same sweep as raul scene sweep, under its own command word; rapid
                              loads the 10 places most likely to crash (sweep-rapid), extended the Mojave places
                              (sweep-mojave); --places <file|sweep-mojave|sweep-capital|sweep-rapid> names a list instead
  raul scene places [--out <dir>]
                              write the place files raul carries (mojave-day, mojave-night) to edit
  raul bench game --suite route|quick|mojave|soak|capital [--baseline <name> | --save-baseline <name>] [--instance <dir>]
                  [--profile <name>]
                              the in-engine benchmark: starts the game, takes the machine's game lock exclusively and
                              is never run by CI. raul bench game compare <a.json> <b.json> compares two summaries; raul bench game summary <summary.json> prints one as JSON.
                              `raul bench` and `raul bench compare` (the synthetic suite) are unchanged
  raul update check [--json]  look for a newer Toolbox release on GitHub (nothing is downloaded or sent)
  raul update status [--json] whether this install can update itself, and what is downloaded or kept
  raul update download [--tag <tag>] [--allow-older] [--json]
                              download the newest release (or that tag), check it against the release's checksums
                              and get it ready; this is the only update command that downloads. An older version
                              is refused unless --allow-older
  raul update install [--json]
                              install what was downloaded, check that the new version starts and works, and go back
                              at once if it does not
  raul update rollback [--json]
                              go back to the version before the last update
  raul update self-check [--expect <version>] [--json]
                              the check a new version runs on itself (used by install)
  raul update auto [on|off] [--json]   show or set the GUI's update check at start (off until turned on)
  raul config list|get <key>|set <key> <path>|unset <key> [--json]
                              the game folders, the TTW package and the storage folder (game.newvegas,
                              game.fallout3, ttw.package, storage.root; instance is derived)
  raul setup --base <dir> --instance <dir> --masterlist <file> [--import-mo2 <dir>] [--mod <archive>]...
             [--fallout3 <dir> [--package <file>]] [--profile <name>] [--skip-nv-rs]
             [--sort] [--copy] [--keep-partial] [--dry-run] [--json]
  raul setup --resume --instance <dir> [--json]
  raul setup --restart --instance <dir> --yes [--json]
                              a base copy to a modded, checked Instance in one run, resumable: each finished step is
                              kept in the Instance's journal, so --resume continues at the first unfinished step and
                              --restart removes an unfinished Instance; --json streams the events the setup wizard reads
  raul ttw [--instance <dir>] [--profile <name>] [--fallout3 <dir>] [--newvegas <dir>] [--package <file>]
           [--dry-run] [--resume] [--json]
                              install TTW with ttwright, which runs inside raul, and add it to the Instance as one Mod; what
                              the flags leave open comes from `raul config`; --json streams raul-events lines
  raul lod plan [--instance <dir>] [--profile <name>] [--world <name>]... [--allow-in-repo] [--json]
                              the lodwright request a LOD run would send for the Profile (its active plugins,
                              its Staging tree and its raul-lod.toml); nothing is run. An output folder inside a
                              git working tree is refused unless --allow-in-repo (this run only) or the Profile's
                              allow_in_repo key allows it
  raul lod generate [--instance <dir>] [--profile <name>] [--world <name>]... [--allow-in-repo] [--dry-run]
                    [--timeout-secs <n>] [--json]
                              generate LOD with lodwright, linked into raul, from that request and keep the output
                              as the Mod `Generated LOD (<Profile>)`; --json streams raul-events lines. --timeout-secs is
                              checked between terrain blocks, worlds and steps, so a step already running finishes
                              first
  raul lod mods [--instance <dir>] [--profile <name>] [--json]
                              the generated LOD Mods the profile lists, highest priority first; nothing is written
  raul lod estimate [--instance <dir>] [--profile <name>] [--json]
  raul lod masters [--instance <dir>] [--profile <name>] [--json]
                              the size and time lodwright's plan expects for a run (terrain only; objects and trees
                              are not in the plan); reads the plugins, writes nothing
  raul lod settings show [--instance <dir>] [--profile <name>] [--json]
                              every LOD option of the Profile with its value and default; * marks one its
                              raul-lod.toml sets
  raul lod settings set <key> <value>... [--instance <dir>] [--profile <name>] [--json]
                              set one option (true/false, a number, or the names of a list); checked first, and a
                              refused value changes nothing
  raul lod settings unset <key> [--instance <dir>] [--profile <name>] [--json]
                              remove one key from raul-lod.toml, so the option takes its default
  raul lod settings reset [--dry-run] [--instance <dir>] [--profile <name>] [--json]
                              Restore defaults: remove every LOD generation setting (allow_in_repo stays), keeping
                              the file as it was in raul-lod.toml.previous; --dry-run names what it would remove
  raul lod settings undo [--instance <dir>] [--profile <name>] [--json]
                              put back the file the last reset kept (one level; a later set or unset ends it)
  raul stable record|show|revert [--instance <dir>] [--profile <name>] [--json]
                              the last stable point of the profile: `record` notes the setup as stable (a passed
                              stability test does this), `show` says whether there is one and how many changes
                              going back undoes, `revert` undoes every change since, newest first, with the
                              change journal's undo; it refuses when there is no point or the journal cannot
                              reach it
  raul engine status [--check]|channel <stable|latest>|update [--to <version>]|rollback|remove <version> [--instance <dir>] [--json]
                              the engine program that runs the game: `status` shows the engine in use and the channel,
                              `update` installs the newest engine the channel offers after checking it against the
                              Instance (it runs from the next play), `rollback` goes back to the one before, `remove`
                              deletes an engine kept on this computer; the last three refuse while the game runs
  raul loot rules update|status [--instance <dir>] [--json]
                              the LOOT sorting rules: `update` fetches the pinned masterlist (checked against its
                              checksum) and says how many of its messages are new; `status` says when it was updated
  raul versions list|save <name>|update|discard|revert <version>|delete <version> [--instance <dir>] [--profile <name>] [--json]
                              the saved versions of the profile (a version is made only when you save): `list`
                              says which one the profile is on and whether it changed since; `save` makes a new
                              version from the profile as it is; `update` moves the current version to it;
                              `discard` and `revert` put a version's files back, after a snapshot of the present
                              state (--dry-run says what it would drop); `update --replace-stable` replaces a
                              setup that passed a stability test
  raul addons list [--instance <dir>] [--profile <name>] [--json]
                              raul's add-ons (small Mods raul makes on this machine for a mod the Profile has, such
                              as a small lamp glow for Street Lights TTW) and where each stands; nothing is written
  raul addons apply [--instance <dir>] [--profile <name>] [--dry-run] [--json]
                              add or update them: a Profile with the add-on's plugin active gets its Mod, above
                              that mod; one without it is not touched; one you turned off stays off. `raul setup`
                              does this at its end, and `raul run` and `raul scene` check it before the game starts
  raul modlist list [--json]
                              the Mod lists raul carries
  raul modlist show <list> [--json]
                              what a Mod list holds, in the order the Mods go in; <list> is a bundled id (such as
                              beautiful) or a file; nothing is written
  raul modlist plan <list> [--instance <dir>] [--profile <name>] [--json]
                              what the Profile has of the list and what it lacks, where to download each missing Mod
                              (a Nexus page or another link, or what to do by hand) and the install order; nothing
                              is read from Nexus and nothing is written
  raul modlist masters [--instance <dir>] [--profile <name>] [--json]
                              the plugins of the Mods the Profile has in its folder and the masters each one names in
                              its header, as JSON, so a plugin that waits for a master that is not there can be told;
                              nothing is written
  raul modlist export --instance <dir> [--profile <name>] [--id <slug>] [--name <text>] [--target vanilla|ttw] [-o <file>] [--notes <list>] [--json]
                              write a Profile as a Mod list: the Mods in the order they go in, whether each is on, the
                              Plugins it brings and, from its meta.ini, the Nexus mod and file; a Mod with no Nexus id is
                              listed as by hand with a note. A Mod installed from a FOMOD carries the choices it was
                              installed with; --notes keeps that collection's messages, reasons and locks. Without -o the list goes to standard output; the Instance
                              is only read
  raul modlist fetch <list> [--open] [--all] [--limit <n>] [--instance <dir>] [--profile <name>]
                              the page to download each missing Mod from, one per line; with --open each page opens
                              in your browser (at most --limit, 10 by default), through the system's opener. --all
                              lists every Mod and not only the missing ones; nothing is written
  raul modlist watch <list> [--downloads <dir>] [--also <dir>] [--install] [--once] [--fetch] [--scan-existing]
                     [--instance <dir>] [--profile <name>] [--json]
                              wait for archives you download by hand and recognise each one by file name, then size,
                              then md5 (when the list has them): without --downloads it watches your download folders
                              (XDG, ~/Downloads) and the Instance's downloads folder. A match is copied into the
                              Instance's downloads folder (your file stays where it is); --install then installs it
                              into the Profile with `nvmod downloads install` (placed last, not yet in list order,
                              #681; a FOMOD that asks questions is left staged). --once scans what is there and stops;
                              --scan-existing also takes archives already in the folder. --also names one more folder
                              to look in (repeatable). --fetch downloads the files the list gives a direct link for,
                              after the scan. Stops when everything wanted is in, or on Ctrl+C. --json prints one
                              document at the end: the files taken in (file, Mod), the files refused (Mod id, file,
                              why), the files downloaded and those that failed, and how many are still wanted
  raul modlist fill <list> [--instance <dir>] [--profile <name>] [--downloads <dir>] [--only <mod id>] [--no-install] [--json] [--dry-run]
                              fetch the files the list wants and the Profile lacks from Nexus Mods (a Premium key downloads
                              them; any other answer names each file's page for a hand download), then install the list
                              with modlist install. Finished files are not fetched again, so a run is safe to repeat.
                              --json prints one document at the end: what is in place, what is by hand, what failed, and
                              the install's own document. --dry-run fetches nothing and plans the install (install --dry-run)
  raul modlist nexus <link> [--json] [--save] [--all-enabled]
                              read a Nexus collection (a link to a New Vegas collection, with an optional /revisions/<n>)
                              and say what it holds: its name, revision, mods, size and whether it needs Tale of Two
                              Wastelands. Nothing is downloaded. --save writes it as a Mod list into the Toolbox's
                              collections folder, where modlist list and install find it; --all-enabled saves every Mod on
  raul modlist choices <list> [--instance <dir>] [--profile <name>] [--downloads <dir>] [--check] [--mod <id> [--set <answers.json> | --clear | --reinstall]] [--json]
                              the FOMOD choices of the list's Mods for the Profile (ADR-0034): each Mod whose installer
                              asks, baked (the list's choices), custom (yours) or asks (no choices); --check says what
                              does not fit its archive (a missing option, an uncovered step, a missing master). --mod
                              shows that Mod's installer steps with what is chosen and why; --set saves your answers as
                              the Profile's choices (never into the list), --clear drops them, --reinstall installs the
                              Mod again with its choices.
  raul modlist install <list> [--instance <dir>] [--profile <name>] [--downloads <dir>] [--dry-run] [--no-sort] [--masterlist <file>]
                              [--fomod recommended|ask] [--only <mod id> [--answers <file>]] [--json [--progress]]
                              install every Mod of the list whose archive is in the downloads folder, in the list's order
                              and under the list's names (the list's own place for each Mod, a disabled Mod switched off).
                              A Mod with no archive is reported and left. A FOMOD installs with the list's recommended
                              choices when they still match (ADR-0034); otherwise, and with --fomod ask, it waits for
                              your choices (needs-answers, with why) and the rest goes on. --only installs one Mod of
                              the list, with --answers your own choices for its installer. When
                              the list says plugins = loot the Plugins are then sorted with loot-rs (--no-sort skips that).
                              --dry-run lists what would be installed and writes nothing. --progress prints, before
                              the --json document, one line as each Mod begins and ends (stream modlist-install). The
                              Mods then sit on the Installed mods page in groups named after the list's own groups, in
                              its order; a Mod already in a group stays, and the person's own groups are left alone
  raul modlist enable <list> [--off] [--instance <dir>] [--profile <name>] [--json]
                              switch on (--off: switch off) the Mods of the list the Profile has, as one change, and put the
                              ones that are in no group into the list's groups; the groups are kept when switched off

  raul nexus key set [--file]|clear|status [--json]
                              the Nexus Mods API key: set reads it from standard input (never the command line) and keeps it
                              in the OS keyring, or with --file in a file only you can read; NEXUS_API_KEY overrides both.
                              status asks Nexus who the key belongs to and whether the account is premium
  raul display show|set [--resolution <w>x<h>] [--window fullscreen|windowed] [--vsync on|off] [--frame-rate <n>|unlimited] [--instance <dir>] [--profile <name>] [--json]
                              a Profile's game display settings: the window size and mode, V-sync and the frame rate
                              cap, in the files the game reads. set changes only what it is given
  raul game show|set --values <json> [--all-profiles] [--instance <dir>] [--profile <name>] [--json]
                              the game settings of the Game settings page, in the INI files the game reads (one set
                              for every Profile with --all-profiles). set changes only the options it is given
  raul support-bundle [--instance <dir>] [--hide-names] [--out <file>] [--apply] [--json]
                              what a bug report needs, in one zip: versions, system, the folders of `raul config`,
                              the Instance's Mods, plugins and Doctor report, and the last run logs. Without --apply
                              it prints the plan; nothing is sent and no game file's contents are read. The home
                              folder is written as `~`; --hide-names also replaces Mod and plugin names with hashes
  raul report bug -o <file> [--hide-names] [--json]
                              the bug report zip to attach to an issue: the versions of the Toolbox and its parts,
                              the system, the Instance's Mods, plugins and Doctor report, and the last logs. Nothing
                              is sent; game files and the Nexus key never go in; the home folder is `~`;
                              --hide-names replaces Mod and plugin names with codes
  raul run --stop --instance <dir> [--profile <name>] [--json]
                              ask the running game to stop between two frames (the play mode's stop file)
  raul <nvmod command> ...    every nvmod command (install, sort, run, profile, doctor, ...);
                              `raul nvmod-help` shows them
";

/// What `raul scene` and `raul bench game` say in a build without the engine's scene library.
#[cfg(not(feature = "scene"))]
fn scene_unavailable(err: &mut dyn Write) -> u8 {
    let _ = writeln!(
        err,
        "raul scene: not available in this build (it needs the engine's scene library)"
    );
    FAILED
}

/// Runs one command line (without the program name) and returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    run_in(&Context::default(), args, out, err)
}

/// [`run`] with the folders and switches of `ctx` instead of the person's own: how the window and the tests run a
/// command without touching the environment of the process.
pub fn run_in(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    // `raul <command> --help` shows the one help page of the Toolbox: no command has a page of its own.
    if let [command, flag] = args
        && OWN_COMMANDS.contains(&command.as_str())
        && matches!(flag.as_str(), "--help" | "-h")
    {
        return write_or_fail(out, err, HELP);
    }
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => write_or_fail(out, err, HELP),
        Some("--version" | "-V") => version::run(&[], out, err),
        Some("version") => version::run(&args[1..], out, err),
        Some("detect") => detect::run(ctx, &args[1..], out, err),
        Some("space") => space::run(ctx, &args[1..], out, err),
        #[cfg(feature = "scene")]
        Some("bench") if args.get(1).map(String::as_str) == Some("game") => {
            scene::bench_game(ctx, &args[2..], out, err)
        }
        #[cfg(not(feature = "scene"))]
        Some("bench") if args.get(1).map(String::as_str) == Some("game") => scene_unavailable(err),
        Some("bench") => bench::run(&args[1..], out, err),
        #[cfg(feature = "scene")]
        Some("scene") => scene::run(ctx, &args[1..], out, err),
        #[cfg(not(feature = "scene"))]
        Some("scene") => scene_unavailable(err),
        #[cfg(feature = "scene")]
        Some("stability") => scene::stability_test(ctx, &args[1..], out, err),
        #[cfg(not(feature = "scene"))]
        Some("stability") => scene_unavailable(err),
        Some("update") => update::run(ctx, &args[1..], out, err),
        Some("config") => config::run(ctx, &args[1..], out, err),
        Some("setup") => setup::run(&args[1..], out, err),
        Some("ttw") => ttw::run(ctx, &args[1..], out, err),
        Some("lod") => lod::run(ctx, &args[1..], out, err),
        Some("display") => display::run(ctx, &args[1..], out, err),
        Some("game") => game::run(ctx, &args[1..], out, err),
        Some("addons") => addons::run(ctx, &args[1..], out, err),
        Some("modlist") => modlist::run(ctx, &args[1..], out, err),
        Some("stable") => stable::run(ctx, &args[1..], out, err),
        Some("versions") => versions::run(ctx, &args[1..], out, err),
        Some("engine") => engine::run(ctx, &args[1..], out, err),
        Some("loot") => loot::run(&args[1..], out, err),

        Some("nexus") => nexus::run(ctx, &args[1..], out, err),
        Some("support-bundle") => support_bundle::run(ctx, &args[1..], out, err),
        Some("report") => support_bundle::report_bug(ctx, &args[1..], out, err),
        Some("install-nv-rs") => gone_install_nv_rs(err),
        Some("target") => target::run(args, out, err),
        Some("run") if args.iter().any(|a| a == "--stop") => play::stop(&args[1..], out, err),
        Some("run") if play::enabled() => {
            addons_before_run(args, err);
            run_in_play_mode(args, out, err)
        }
        Some("run") if args.iter().any(|a| a == "--json") => {
            addons_before_run(args, err);
            play::run_plain(args, ctx.run_log(), out, err)
        }
        Some("run") => {
            addons_before_run(args, err);
            let mut out = program_name::Renamed::new(out);
            let mut err = program_name::Renamed::new(err);
            play::run_plain(args, ctx.run_log(), &mut out, &mut err)
        }
        Some("sort") => {
            if let Err(code) = sort::stage_first(&args[1..], err) {
                return code;
            }
            match sort::prepare(&args[1..], err) {
                Ok(None) => nvmod(ctx, args, out, err),
                Ok(Some(rest)) => {
                    let mut words = vec!["sort".to_owned()];
                    words.extend(rest);
                    nvmod(ctx, &words, out, err)
                }
                Err(code) => code,
            }
        }
        Some("nvmod-help") => nvmod(ctx, &["--help".to_string()], out, err),
        // The base copy is recorded for good: a folder that is not the game is refused before anything is written.
        Some("init") if init_base_refusal(args).is_some() => {
            let why = init_base_refusal(args).unwrap_or_default();
            let _ = writeln!(err, "raul: {why}");
            REFUSED
        }
        Some(_) if route(args) == Route::Own => {
            let _ = writeln!(err, "raul: {} has no handler", args[0]);
            FAILED
        }
        Some(_) => nvmod(ctx, args, out, err),
    }
}

/// Why `raul init --base <folder>` is refused before nvmod makes anything: the folder is not a game folder.
fn init_base_refusal(args: &[String]) -> Option<String> {
    let at = args.iter().position(|a| a == "--base")?;
    let base = args.get(at + 1)?;
    raul_core::game_folder::refusal(std::path::Path::new(base))
}

/// An nvmod command, with its run log unless the context says none.
fn nvmod(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    // A `--json` document is data for a program: its text is not rewritten.
    if args.iter().any(|a| a == "--json") {
        return if ctx.run_log() {
            nvmod_cli::run_logged(args, out, err)
        } else {
            nvmod_cli::run(args, out, err)
        };
    }
    let mut out = program_name::Renamed::new(out);
    let mut err = program_name::Renamed::new(err);
    if ctx.run_log() {
        nvmod_cli::run_logged(args, &mut out, &mut err)
    } else {
        nvmod_cli::run(args, &mut out, &mut err)
    }
}

/// `raul run` with the game started as raul's own play mode, logged like every nvmod command.
/// The add-ons check before `raul run` starts the game (not for a dry run): the Instance and Profile come from the
/// command line; without `--instance` nvmod finds none either, and nothing is checked. It never stops the run.
fn addons_before_run(args: &[String], err: &mut dyn Write) {
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
    };
    if args.iter().any(|a| a == "--dry-run") {
        return;
    }
    if let Some(root) = value("--instance") {
        addons::before_game(
            std::path::Path::new(root),
            value("--profile").map(String::as_str),
            true,
            err,
        );
    }
}

fn run_in_play_mode(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    match nvmod_cli::begin_run_log(args) {
        Ok((rest, session)) => {
            let code = play::run(&rest, out, err);
            session.finish(code);
            code
        }
        Err(why) => {
            let _ = writeln!(err, "nvmod: {why}");
            USAGE
        }
    }
}

/// `raul install-nv-rs` is gone: the engine is part of `raul` (ADR-0016). The name stays reserved so that nvmod's
/// command of the same name, which fetches a release, is never reached through `raul`.
fn gone_install_nv_rs(err: &mut dyn Write) -> u8 {
    let _ = writeln!(
        err,
        "raul install-nv-rs: this command is gone: the engine is part of raul and needs no install; \
         `raul target nv-rs --instance <dir>` makes an Instance run on it"
    );
    USAGE
}

/// At start, for a `raul` that a parent started: when the first argument is `--key-on-stdin`, reads the key the
/// parent handed over on `input` (one line, the key or nothing), makes it this process's answer for the keyring so it
/// never opens the keyring, and returns the arguments without the flag. A command line without the flag (a command
/// run by hand) is returned as it is and nothing is read.
///
/// # Errors
/// What went wrong reading the handed-over key, never the key itself.
pub fn take_key_handoff(
    args: &[String],
    input: &mut dyn std::io::BufRead,
) -> Result<Vec<String>, String> {
    use raul_core::nexus::key;
    if args.first().map(String::as_str) != Some(key::KEY_ON_STDIN_FLAG) {
        return Ok(args.to_vec());
    }
    let handed = key::read_handoff(input).map_err(|e| format!("raul: {e}"))?;
    key::hand_over(handed);
    Ok(args[1..].to_vec())
}

/// At start, before anything else: settle an update that is half done or not yet confirmed (ADR-0020). Returns an exit
/// code when this program must stop because the old version was put back (the person starts raul again), else `None`.
#[must_use]
pub fn settle_update_at_start(args: &[String], err: &mut dyn Write) -> Option<u8> {
    update::settle_at_start(args, err)
}

pub(crate) fn write_or_fail(out: &mut dyn Write, err: &mut dyn Write, text: &str) -> u8 {
    if out.write_all(text.as_bytes()).is_ok() {
        OK
    } else {
        let _ = writeln!(err, "raul: could not write the output");
        FOUND
    }
}

pub(crate) fn usage(err: &mut dyn Write, message: &str) -> u8 {
    let _ = writeln!(err, "raul: {message}\n\n{HELP}");
    USAGE
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_testkit::{covers, ids};

    fn words(line: &[&str]) -> Vec<String> {
        line.iter().map(|w| (*w).to_owned()).collect()
    }

    #[test]
    fn every_own_command_is_routed_to_the_toolbox_and_the_rest_to_nvmod() {
        covers(&[ids::cli::commands::OWN_COMMANDS]);
        for command in OWN_COMMANDS {
            assert_eq!(route(&words(&[command, "--json"])), Route::Own, "{command}");
        }
        for line in [&[][..], &["--help"], &["-V"]] {
            assert_eq!(route(&words(line)), Route::Own);
        }
        for command in ["catalog", "sort", "init", "plugins", "nvmod-help"] {
            assert_eq!(route(&words(&[command])), Route::Nvmod, "{command}");
        }
    }

    #[test]
    fn help_after_any_own_command_prints_the_one_help_page_and_succeeds() {
        for command in OWN_COMMANDS {
            for flag in ["--help", "-h"] {
                let (mut out, mut err) = (Vec::new(), Vec::new());
                let code = run(&words(&[command, flag]), &mut out, &mut err);
                assert_eq!(code, 0, "{command} {flag}");
                assert_eq!(String::from_utf8(out).unwrap(), HELP, "{command} {flag}");
                assert!(err.is_empty(), "{command} {flag}");
            }
        }
    }

    #[test]
    fn help_after_a_command_with_more_words_is_left_to_that_command() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&words(&["version", "--json", "--help"]), &mut out, &mut err);
        assert_ne!(code, 0);
        assert_eq!(out, Vec::<u8>::new());
    }

    #[test]
    fn the_key_handoff_flag_is_taken_off_and_a_hand_run_reads_nothing() {
        struct Never;
        impl std::io::Read for Never {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                panic!("standard input was read");
            }
        }
        let args = words(&["modlist", "fill"]);
        // No flag: the arguments come back and standard input is not touched.
        let mut never = std::io::BufReader::new(Never);
        assert_eq!(take_key_handoff(&args, &mut never).unwrap(), args);
        // A line that is not a key is an error that does not echo it.
        let with_flag = words(&["--key-on-stdin", "modlist"]);
        let err = take_key_handoff(&with_flag, &mut &b"has space\n"[..]).unwrap_err();
        assert!(!err.contains("has space"), "{err}");
    }

    #[test]
    fn the_commands_that_moved_from_nvmod_are_own_commands() {
        for command in ["config", "setup", "ttw", "lod", "target"] {
            assert!(OWN_COMMANDS.contains(&command), "{command}");
        }
    }

    /// `raul run` without a target is refused by nvmod's usage rule before anything starts; the words say `raul`,
    /// except in a `--json` run, where the text is left as it is.
    #[test]
    fn a_run_with_no_target_is_a_usage_error_that_names_raul() {
        let ctx = Context::default().without_run_log();
        for (line, renamed) in [(&["run"][..], true), (&["run", "--json"], false)] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run_in(&ctx, &words(line), &mut out, &mut err);
            assert_eq!(code, USAGE, "{line:?}");
            let text = String::from_utf8(err).unwrap() + &String::from_utf8(out).unwrap();
            assert_eq!(text.contains("raul run"), renamed, "{line:?}: {text}");
            assert!(renamed || text.contains("nvmod run"), "{text}");
        }
    }
}
