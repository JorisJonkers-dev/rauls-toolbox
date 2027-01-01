// SPDX-License-Identifier: GPL-3.0-only

//! The run log of one command: what it is called there, which folders get a name instead of a path, and whether the
//! command writes one at all.

use std::ffi::OsString;
use std::path::Path;

use nvdiag_log::{Config, Redactor, Session};
use raul_job::{ParamKind, Registry};
use raul_jobs::Env;
use tracing::level_filters::LevelFilter;

/// The commands that write no log. `logs` shows the last run, which would be the last time somebody looked, and
/// `schema` only prints what is built in.
const QUIET: [&str; 2] = ["logs", "schema"];

/// The variable that says how much of the log also goes to standard error when the command line does not. `nvmod` has
/// the same one.
const LEVEL: &str = "NVMOD_LOG";

/// Takes the option for the level out of `args`, because it may stand before the command, and returns the other words
/// and the level. A word that is no level is left to the command line, which refuses it. After `--` there are values
/// only.
fn take_level(args: &[OsString]) -> (Vec<OsString>, Option<LevelFilter>) {
    let option = format!("--{}", raul_cli::LOG_LEVEL);
    let (mut rest, mut level) = (Vec::new(), None);
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let text = word.to_string_lossy();
        if text == "--" {
            rest.push(word.clone());
            rest.extend(words.by_ref().cloned());
        } else if text == option {
            level = words.next().and_then(|value| value.to_str()?.parse().ok());
        } else if let Some(value) = text.strip_prefix(&format!("{option}=")) {
            level = value.parse().ok();
        } else {
            rest.push(word.clone());
        }
    }
    (rest, level)
}

/// The words of `args` that name a command, without the name of the program, and never an option or a value: a value
/// may be the name of a Mod.
fn command_of(args: &[OsString], registry: &Registry) -> Vec<String> {
    let mut path: Vec<String> = Vec::new();
    for word in args.iter().skip(1).filter_map(|word| word.to_str()) {
        path.push(word.to_owned());
        let own = path.len() == 1 && raul_cli::OWN_COMMANDS.contains(&word);
        if !own && !registry.specs().any(|spec| spec.path.starts_with(&path)) {
            path.pop();
            break;
        }
    }
    path
}

/// Whether the command writes a run log: not when it only prints help, and not when it is one of [`QUIET`].
fn writes_log(command: &[String], args: &[OsString]) -> bool {
    let asks_help = args
        .iter()
        .take_while(|word| *word != "--")
        .any(|word| word == "--help" || word == "-h");
    !asks_help
        && command
            .first()
            .is_some_and(|first| !QUIET.contains(&first.as_str()))
}

/// Gives a name to every folder that the log may meet: the home folder, the Instances, the folders of the game, and
/// the paths of this command line.
fn redactor(redactor: Redactor, args: &[OsString], registry: &Registry, env: &Env) -> Redactor {
    let mut redactor = redactor;
    for instance in &env.instances {
        redactor = redactor.with_folder(&instance.folder, "$INSTANCE");
    }
    for folder in &env.known_game_folders {
        redactor = redactor.with_folder(folder, "$GAME");
    }
    let options: Vec<String> = registry
        .specs()
        .flat_map(|spec| &spec.params)
        .filter(|param| param.kind == ParamKind::Path)
        .map(|param| format!("--{}", param.long))
        .collect();
    for (index, word) in args.iter().enumerate() {
        let word = word.to_string_lossy();
        let (option, joined) = match word.split_once('=') {
            Some((option, value)) => (option, Some(value)),
            None => (word.as_ref(), None),
        };
        if options.iter().any(|known| known == option) {
            if let Some(value) = joined {
                redactor = redactor.with_folder(Path::new(value), "$GIVEN");
            } else if let Some(value) = args.get(index + 1) {
                redactor = redactor.with_folder(Path::new(value), "$GIVEN");
            }
        }
    }
    redactor
}

/// Starts the run log of the command line `args`, or joins the run of the program that started this one. The caller
/// ends it with [`Session::finish`].
pub fn start(args: &[OsString], registry: &Registry, env: &Env) -> Session {
    let (args, level) = take_level(args);
    let command = command_of(&args, registry);
    let level = level.or_else(|| std::env::var(LEVEL).ok()?.parse().ok());
    Session::start(Config {
        write_file: writes_log(&command, &args),
        op: if command.is_empty() {
            "raul".to_owned()
        } else {
            command.join(" ")
        },
        version: raul_core::build_info::VERSION.to_owned(),
        state_dir: None,
        redactor: redactor(Redactor::new().with_home(), &args, registry, env),
        stderr_level: level.unwrap_or(LevelFilter::WARN),
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use raul_jobs::KnownInstance;

    use super::*;

    fn registry() -> Registry {
        raul_jobs::registry(&Env::default()).unwrap()
    }

    fn line(words: &str) -> Vec<OsString> {
        words.split(' ').map(OsString::from).collect()
    }

    #[test]
    fn the_name_in_the_log_is_the_command_and_never_a_value() {
        let command = |words| command_of(&line(words), &registry()).join(" ");
        assert_eq!(command("raul game find --path /secret"), "game find");
        assert_eq!(command("raul game /secret"), "game");
        assert_eq!(command("raul mcp --tools player"), "mcp");
        assert_eq!(command("raul game mcp"), "game");
        assert_eq!(command("raul --version"), "");
        assert_eq!(command("raul secret"), "");
    }

    #[test]
    fn the_level_is_taken_out_wherever_it_stands_and_never_from_the_values() {
        let take = |words| {
            let (rest, level) = take_level(&line(words));
            let rest: Vec<_> = rest.iter().map(|word| word.to_str().unwrap()).collect();
            (rest.join(" "), level)
        };
        let doctor = || "raul doctor --json".to_owned();
        let debug = Some(LevelFilter::DEBUG);
        assert_eq!(
            take("raul --log-level debug doctor --json"),
            (doctor(), debug)
        );
        assert_eq!(
            take("raul doctor --log-level=debug --json"),
            (doctor(), debug)
        );
        assert_eq!(
            take("raul doctor --json --log-level loud"),
            (doctor(), None)
        );
        assert_eq!(take("raul doctor --json --log-level"), (doctor(), None));
        let after = "raul doctor -- --log-level debug";
        assert_eq!(take(after), (after.to_owned(), None));
        for word in raul_cli::LOG_LEVELS {
            assert!(word.parse::<LevelFilter>().is_ok(), "{word}");
        }
    }

    #[test]
    fn a_command_that_shows_logs_or_help_writes_none() {
        let writes = |words| {
            let args = line(words);
            writes_log(&command_of(&args, &registry()), &args)
        };
        for words in ["raul doctor", "raul game find", "raul mcp"] {
            assert!(writes(words), "{words}");
        }
        for words in [
            "raul",
            "raul --version",
            "raul doctr",
            "raul doctor --help",
            "raul logs --follow",
            "raul schema",
        ] {
            assert!(!writes(words), "{words}");
        }
    }

    #[test]
    fn known_folders_and_the_paths_of_the_command_line_have_a_name() {
        let env = Env {
            instances: vec![KnownInstance {
                name: "a".to_owned(),
                folder: PathBuf::from("/s/instance"),
            }],
            known_game_folders: vec![PathBuf::from("/s/game")],
            ..Env::default()
        };
        let hide = |words: &str, text: &str| {
            redactor(Redactor::new(), &line(words), &registry(), &env).apply(text)
        };
        assert_eq!(hide("raul doctor", "in /s/instance/x"), "in $INSTANCE/x");
        assert_eq!(hide("raul doctor", "in /s/game/Data"), "in $GAME/Data");
        assert_eq!(
            hide("raul game find --path /mine/one", "in /mine/one/Data"),
            "in $GIVEN/Data"
        );
        assert_eq!(
            hide("raul game find --path=/mine/one", "in /mine/one/Data"),
            "in $GIVEN/Data"
        );
    }
}
