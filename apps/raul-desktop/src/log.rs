// SPDX-License-Identifier: GPL-3.0-only

//! The run log of the window: one for as long as it is open. Each run of a job has a line for its start and one for its
//! end, also when it was cut off, and what a page asked for is not in it.

use nvdiag_log::{Config, Redactor, Session};
use raul_jobs::Env;
use tracing::level_filters::LevelFilter;

/// What `raul logs` calls it.
const OP: &str = "window";

/// Gives a name to the folders that the log may meet: the home folder, the Instances and the folders of the game.
fn redactor(redactor: Redactor, env: &Env) -> Redactor {
    let instances = env
        .instances
        .iter()
        .map(|known| (&known.folder, "$INSTANCE"));
    let games = env
        .known_game_folders
        .iter()
        .map(|folder| (folder, "$GAME"));
    instances
        .chain(games)
        .fold(redactor, |redactor, (folder, name)| {
            redactor.with_folder(folder, name)
        })
}

/// Starts the log. The caller ends it with [`Session::finish`].
#[must_use]
pub fn start(env: &Env) -> Session {
    Session::start(Config {
        op: OP.to_owned(),
        version: raul_core::build_info::VERSION.to_owned(),
        state_dir: None,
        redactor: redactor(Redactor::new().with_home(), env),
        stderr_level: LevelFilter::WARN,
        write_file: true,
    })
}

#[cfg(test)]
mod tests {
    use raul_jobs::KnownInstance;

    use super::*;

    #[test]
    fn the_folders_of_the_player_have_a_name_in_the_log() {
        let env = Env {
            instances: vec![KnownInstance {
                name: "a".to_owned(),
                folder: "/s/instance".into(),
            }],
            known_game_folders: vec!["/s/game".into()],
            ..Env::default()
        };
        let redactor = redactor(Redactor::new(), &env);
        assert_eq!(redactor.apply("in /s/instance/x"), "in $INSTANCE/x");
        assert_eq!(redactor.apply("in /s/game/Data"), "in $GAME/Data");
    }
}
