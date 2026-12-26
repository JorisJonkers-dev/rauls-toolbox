// SPDX-License-Identifier: GPL-3.0-only

//! What is played, for a session with other machines.

use nvsim_net::{PlayedGame, PluginUnread};

use crate::PluginFiles;

impl PluginFiles {
    /// The game and its plugins with the digest of each file, as a session compares them with those of another machine.
    /// It is the same on two computers with the same plugins, wherever their folders are.
    ///
    /// This reads every plugin from its first to its last byte, which takes from under a second to many, by the size of
    /// the plugins, the processor and the disk. So call it when a session begins and not before, and never on the thread
    /// that draws. The README has the numbers.
    ///
    /// # Errors
    ///
    /// Returns [`PluginUnread`] with the first plugin whose file cannot be read.
    pub fn for_a_session(&self) -> Result<PlayedGame, PluginUnread> {
        PlayedGame::read(self.played().name, &self.order, |plugin| self.open(plugin))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use nvbase_digest::Sha256;
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile};
    use nvdata_testkit::{TempDir, write_file};
    use nvplay_contract::describe::SettingValue;
    use nvplay_contract::game::Game;
    use nvplay_contract::plan::LaunchPlan;
    use nvsim_coop::{CharacterId, Host, HostSetup, JoinSetup, Session, SessionEvent};
    use nvsim_core::{Grants, PeerId};
    use nvsim_net::{Loopback, loopback};
    use nvsim_testkit::object;

    use super::*;

    /// A computer: a plan whose folders are in `root`, with these plugins in their order. Each is a folder of a mod, a
    /// name, and a number that says which version of the file it is.
    fn plan(root: &TempDir, plugins: &[(&str, &str, u32)]) -> LaunchPlan {
        let path = |name: &str| root.path().join(name).to_str().unwrap().to_owned();
        let mut folders = Vec::new();
        for (folder, name, version) in plugins {
            let file = PluginFile::new().group(GroupSpec::top(b"STAT").record(object(*version)));
            write_file(root.path(), &format!("{folder}/{name}"), &file.build());
            folders.push(path(folder));
        }
        folders.dedup();
        LaunchPlan {
            data_folders: folders,
            plugins: plugins.iter().map(|plugin| plugin.1.to_owned()).collect(),
            saves_folder: path("saves"),
            overwrite_folder: path("overwrite"),
            ownership_record: path("ownership.json"),
            ..LaunchPlan::default()
        }
        .sealed()
    }

    const PLUGINS: [(&str, &str, u32); 3] = [
        ("game", "Base.esm", 1),
        ("lamps", "Lamps.esp", 2),
        ("doors", "Doors.esp", 3),
    ];

    fn played(plan: &LaunchPlan) -> PlayedGame {
        let plugins = PluginFiles::find(plan).unwrap();
        plugins.for_a_session().unwrap()
    }

    fn digest(plan: &LaunchPlan) -> Sha256 {
        played(plan).digest()
    }

    #[test]
    fn two_computers_with_the_same_plugins_play_the_same() {
        let (one, other) = (TempDir::new("played-one"), TempDir::new("played-other"));
        let ours = plan(&one, &PLUGINS);
        // The other one has other folders, one for all of them, and everything else that its player chose.
        let mut theirs = plan(&other, &PLUGINS.map(|(_, name, file)| ("all", name, file)));
        theirs.archives = vec!["/made/up/Lamps - Textures.bsa".to_owned()];
        theirs.inis = vec!["/made/up/game.ini".to_owned()];
        let key = "render.fov".to_owned();
        theirs
            .setting_overrides
            .insert(key, SettingValue::Integer(90));
        let theirs = theirs.sealed();
        assert_eq!(digest(&ours), digest(&theirs));
        assert_eq!(played(&ours).game, "Fallout: New Vegas");
        // The digest of the plan says that a plan was changed. It is another one on every computer.
        assert_ne!(ours.digest, theirs.digest);
    }

    #[test]
    fn another_order_or_file_or_game_and_one_more_plugin_are_something_else() {
        let root = TempDir::new("played-others");
        let same = digest(&plan(&root, &PLUGINS));
        let [base, lamps, doors] = PLUGINS;
        let order = [base, doors, lamps];
        let file = [base, ("lamps", "Lamps.esp", 9), doors];
        let more = [base, lamps, doors, ("more", "More.esp", 4)];
        let less = [base, lamps];
        for (number, plugins) in [&order[..], &file, &more, &less].into_iter().enumerate() {
            // Each has its own computer, because a file here would change the one before.
            let root = TempDir::new(&format!("played-others-{number}"));
            assert_ne!(digest(&plan(&root, plugins)), same, "{plugins:?}");
        }
        for games in [&[Game::Fallout3][..], &[Game::NewVegas, Game::Fallout3]] {
            let games = LaunchPlan {
                games: games.to_vec(),
                ..plan(&root, &PLUGINS)
            };
            assert_ne!(digest(&games), same);
        }
    }

    #[test]
    fn the_file_that_wins_is_the_one_that_counts() {
        let (one, other) = (TempDir::new("played-copy"), TempDir::new("played-wins"));
        let [base, lamps, _] = PLUGINS;
        let mut ours = plan(&one, &[base, lamps]);
        let theirs = plan(&other, &[base, ("lamps", "Lamps.esp", 5)]);
        assert_ne!(digest(&ours), digest(&theirs));
        // A stronger folder has the version of the other computer.
        plan(&one, &[("patch", "LAMPS.esp", 5)]);
        let patch = one.path().join("patch").to_str().unwrap().to_owned();
        ours.data_folders.push(patch);
        assert_eq!(digest(&ours), digest(&theirs));
    }

    #[test]
    fn a_plugin_that_went_away_meanwhile_is_named() {
        let root = TempDir::new("played-gone");
        let plugins = PluginFiles::find(&plan(&root, &PLUGINS)).unwrap();
        std::fs::remove_file(root.path().join("lamps").join("Lamps.esp")).unwrap();
        let error = plugins.for_a_session().unwrap_err();
        assert_eq!(error.name.as_str(), "Lamps.esp");
    }

    /// The simulation of a computer and what it plays.
    fn ready(plan: &LaunchPlan) -> (nvsim_game::Simulation, PlayedGame) {
        let plugins = PluginFiles::find(plan).unwrap();
        let (simulation, problems) = plugins.start(Vec::new(), Grants::new()).unwrap();
        assert_eq!(problems, []);
        (simulation, plugins.for_a_session().unwrap())
    }

    /// Everything that a machine hears that asks a host on another computer whether it may join, and agrees.
    fn asks(host: &LaunchPlan, newcomer: &LaunchPlan) -> Vec<SessionEvent> {
        let ((game, played), (theirs, brings)) = (ready(host), ready(newcomer));
        let mut host = Host::new(game, HostSetup::new(played));
        let setup = JoinSetup::new(CharacterId(7), brings);
        let mut newcomer = Session::join(theirs, Loopback::LINK, setup);
        let (mut here, mut there) = loopback();
        let mut said = Vec::new();
        for frame in 0..100 {
            let now = Duration::from_millis(20) * frame;
            host.poll(now, &mut here);
            let events = newcomer.poll(now, &mut there);
            if matches!(events[..], [SessionEvent::Offered(_)]) {
                newcomer.accept(&mut there);
            }
            said.extend(events);
        }
        said
    }

    #[test]
    fn a_player_on_another_computer_joins_unless_a_plugin_is_another_version() {
        let (one, other) = (TempDir::new("played-host"), TempDir::new("played-guest"));
        let host = plan(&one, &PLUGINS);
        let guest = plan(&other, &PLUGINS.map(|(_, name, file)| ("all", name, file)));
        let said = asks(&host, &guest);
        assert_eq!(said[1..], [SessionEvent::Joined(PeerId(1))]);

        let newer = TempDir::new("played-newer");
        let [base, _, doors] = PLUGINS;
        let guest = plan(&newer, &[base, ("lamps", "Lamps.esp", 9), doors]);
        let said = asks(&host, &guest);
        let [SessionEvent::Refused(reasons)] = &said[..] else {
            panic!("{said:?}");
        };
        let reasons: Vec<_> = reasons.iter().map(ToString::to_string).collect();
        let told = "the host has another version of the plugin Lamps.esp";
        assert_eq!(reasons, [told]);
    }
}
