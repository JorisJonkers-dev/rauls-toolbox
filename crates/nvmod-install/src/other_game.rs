// SPDX-License-Identifier: GPL-3.0-only

//! Of which game the files are that an install would place. The rule is [`OtherGame::find`]; this reads what it needs out
//! of the unpacked archive: the headers of the plugins and the `meta.ini`.

use crate::{Plan, read_if_there};
use nvdata_esm::{Encoding, header};
use nvmod_core::games::{Content, Game, OtherGame, of_organizer, values};
use nvmod_mo2::metaini::MetaIni;
use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};

/// The masters in the header of the plugin at `path`. A file that is no plugin has none; the Doctor names it.
fn masters_of(path: &Path) -> Vec<String> {
    File::open(path)
        .and_then(|file| {
            let length = file.metadata()?.len();
            header::read_header_from(file, length, header::Rules::TOLERANT)
        })
        .map_or_else(
            |_| Vec::new(),
            |header| header.master_names(Encoding::Windows1252),
        )
}

/// The name of the game in the `meta.ini` at `path`.
fn named_in(path: &Path) -> Option<String> {
    let bytes = read_if_there(path).ok().flatten()?;
    MetaIni::parse(&bytes).fields().game_name
}

/// Whether the `meta.ini` of the installed Mod in `folder` names another game than `own`. An install of such a Mod writes
/// that, so whoever has it there knows what it is.
pub(crate) fn is_known(folder: &Path, own: Game) -> bool {
    let named = named_in(&folder.join("meta.ini"));
    named.is_some_and(|name| of_organizer(&name).is_some_and(|game| game != own))
}

/// What the files of `plan` say. Of two for the same place the last one counts, as in the Mod.
pub(crate) fn content_of(plan: &Plan) -> Content {
    let files: BTreeMap<String, &PathBuf> = plan
        .iter()
        .map(|(source, place)| (place.to_ascii_lowercase(), source))
        .collect();
    let named = files.get("meta.ini").and_then(|path| named_in(path));
    Content::new(
        crate::final_paths(plan),
        |plugin| {
            let source = files.get(&plugin.to_ascii_lowercase());
            source.map_or_else(Vec::new, |path| masters_of(path))
        },
        named.as_deref(),
    )
}

/// Why a Mod of another game is not installed, and what to do.
pub(crate) fn refusal(other: &OtherGame) -> String {
    let mut text = format!(
        "{other}. Nothing was changed. Install it into an Instance of {}, or into this one all the same with `raul mods install --other-game`",
        values(other.game).name
    );
    if let Some(both) = other.in_both() {
        text += ". When it is made for ";
        text += both;
        text += ", install that into the Profile first";
    }
    text
}

#[cfg(test)]
mod tests {
    use crate::fomod::Answers;
    use crate::{
        InstallError, Limits, OnConflict, Placement, ReinstallRequest, Report, Request, Sign,
        install, reconfigure, reinstall,
    };
    use nvdata_testkit::TempDir;
    use nvdata_testkit::plugin_builder::PluginBuilder;
    use nvmod_core::games::{Game, values};
    use nvmod_instance::NvmodInstance;
    use nvmod_testkit::{BaseBuilder, ZipBuilder, snapshot};
    use std::path::{Path, PathBuf};

    /// An Instance of a game with the Profile `Default`, and a folder for archives.
    struct World {
        instance: NvmodInstance,
        temp: TempDir,
    }

    impl World {
        fn new(game: Game) -> Self {
            let temp = TempDir::new("other-game");
            let base = temp.path().join("base");
            BaseBuilder::steam().of(game).write(&base);
            let instance = NvmodInstance::create(&temp.path().join("instance"), &base).unwrap();
            instance.create_profile("Default").unwrap();
            Self { instance, temp }
        }

        /// The same with Tale of Two Wastelands among the active plugins.
        fn with_both() -> Self {
            let world = Self::new(Game::NewVegas);
            let list = world.instance.profile_dir("Default").join("plugins.txt");
            let both = "FalloutNV.esm\r\nFallout3.esm\r\ntaleoftwowastelands.ESM\r\n";
            std::fs::write(list, both).unwrap();
            world
        }

        fn archive(&self, files: &[(&str, Vec<u8>)]) -> PathBuf {
            let path = self.temp.path().join("Lamps-123-1-0-1700000000.zip");
            let zip = files.iter().fold(ZipBuilder::new(), |zip, (name, bytes)| {
                zip.file(name, bytes)
            });
            zip.write(&path);
            path
        }

        fn install<'a>(
            &'a self,
            archive: &'a Path,
            change: impl FnOnce(&mut Request<'a>),
        ) -> Result<Report, InstallError> {
            let mut request = Request {
                instance: &self.instance,
                profile: "Default",
                archive,
                name: Some("Lamps"),
                dry_run: false,
                answers: None,
                answers_inline: None,
                limits: Limits::default(),
                on_conflict: OnConflict::Refuse,
                placement: Placement::Top,
                other_game: false,
            };
            change(&mut request);
            install(&request)
        }

        /// The words of the refusal, which leaves the Instance as it was, with a dry run and without.
        fn refused(&self, archive: &Path) -> String {
            let before = snapshot(&self.instance.root);
            let whys = [true, false].map(|dry_run| {
                let error = self
                    .install(archive, |request| request.dry_run = dry_run)
                    .unwrap_err();
                assert!(matches!(error, InstallError::OtherGame(_)), "{error:?}");
                error.to_string()
            });
            assert_eq!(whys[0], whys[1]);
            assert_eq!(snapshot(&self.instance.root), before);
            whys[1].clone()
        }

        fn game_in_meta(&self) -> String {
            let meta = std::fs::read(self.instance.root.join("mods/Lamps/meta.ini")).unwrap();
            let meta = nvmod_mo2::metaini::MetaIni::parse(&meta);
            meta.fields().game_name.unwrap()
        }
    }

    fn plugin(masters: &[&str]) -> Vec<u8> {
        let plugin = masters.iter().fold(PluginBuilder::new(), |plugin, master| {
            plugin.requires(master)
        });
        plugin.build()
    }

    fn file() -> Vec<u8> {
        b"made up".to_vec()
    }

    #[test]
    fn each_reason_refuses_a_mod_of_the_other_game_in_both_directions_and_in_every_letter_case() {
        for (own, other, folder, main, dlc, named) in [
            (
                Game::NewVegas,
                Game::Fallout3,
                "fose",
                "Fallout3.esm",
                "zeta.esm",
                "Fallout 3",
            ),
            (
                Game::Fallout3,
                Game::NewVegas,
                "nvse",
                "FALLOUTNV.ESM",
                "LonesomeRoad.esm",
                "newvegas",
            ),
        ] {
            let world = World::new(own);
            let extender = values(other).extender.name;
            let meta = format!("[General]\r\ngameName={named}\r\n").into_bytes();
            let library = format!("{folder}/plugins/a.dll");
            let (upper, inside) = (library.to_uppercase(), format!("Lamps 1.0/Data/{library}"));
            let (library, upper, inside) = (library.as_str(), upper.as_str(), inside.as_str());
            let mods = [
                (vec![(library, file()), ("readme.txt", file())], extender),
                (vec![(upper, file()), ("TEXTURES/A.DDS", file())], extender),
                (vec![(inside, file())], extender),
                (
                    vec![
                        ("Lamps.esp", plugin(&["Base.esm", main])),
                        ("meshes/a.nif", file()),
                    ],
                    main,
                ),
                (vec![("LAMPS.ESM", plugin(&[dlc]))], dlc),
                (
                    vec![("textures/a.dds", file()), ("meta.ini", meta.clone())],
                    "meta.ini",
                ),
                (
                    vec![("Textures/a.dds", file()), ("Meta.INI", meta)],
                    "meta.ini",
                ),
            ];
            for (files, reason) in mods {
                let why = world.refused(&world.archive(&files));
                for part in [values(own).name, values(other).name, reason, "--other-game"] {
                    assert!(why.contains(part), "{part} is not in: {why}");
                }
                // A folder without a plugin of its own is no help to a Mod for both.
                let both = own == Game::NewVegas && reason != extender;
                assert_eq!(why.contains("Tale of Two Wastelands"), both, "{why}");
            }
        }
    }

    #[test]
    fn a_mod_of_the_other_game_goes_in_when_the_person_says_so() {
        let world = World::new(Game::NewVegas);
        let archive = world.archive(&[("Lamps.esp", plugin(&["Fallout3.esm"]))]);
        let report = world
            .install(&archive, |request| request.other_game = true)
            .unwrap();
        let other = report.other_game.unwrap();
        assert!(other.whole);
        assert_eq!(report.plugins, ["Lamps.esp"]);
        // Its number on Nexus Mods is one of the site of Fallout 3.
        assert_eq!(world.game_in_meta(), "fallout3");
        assert!(world.instance.root.join("mods/Lamps/Lamps.esp").is_file());
    }

    #[test]
    fn a_mod_with_a_part_for_this_game_goes_in_and_the_report_says_what_is_of_the_other() {
        let world = World::new(Game::NewVegas);
        let archive = world.archive(&[
            ("One.esp", plugin(&["FalloutNV.esm"])),
            ("Two.esp", plugin(&["Fallout3.esm"])),
        ]);
        let report = world.install(&archive, |_| ()).unwrap();
        let other = report.other_game.unwrap();
        let sign = Sign::Master {
            plugin: "Two.esp".to_owned(),
            master: "Fallout3.esm".to_owned(),
        };
        assert_eq!((other.signs, other.whole), (vec![sign], false));
        assert_eq!(world.game_in_meta(), "newvegas");
    }

    #[test]
    fn a_mod_of_this_game_or_with_a_broken_plugin_says_nothing() {
        for game in Game::ALL {
            let world = World::new(game);
            let own = values(game);
            let library = format!("{}/plugins/a.dll", own.extender.folder);
            let archive = world.archive(&[
                (&library, file()),
                ("Lamps.esp", plugin(&[own.main_file])),
                ("Broken.esp", file()),
            ]);
            let report = world.install(&archive, |_| ()).unwrap();
            assert_eq!(report.other_game, None);
            let told = serde_json::to_value(&report).unwrap();
            assert!(told.get("other_game").is_none(), "{told}");
            assert_eq!(world.game_in_meta(), own.nexus);
        }
    }

    #[test]
    fn with_tale_of_two_wastelands_only_a_mod_for_the_extender_of_fallout_3_is_refused() {
        let world = World::with_both();
        let meta = b"[General]\ngameName=fallout3\n".to_vec();
        let library = world.archive(&[("FOSE/plugins/a.dll", file()), ("meta.ini", meta.clone())]);
        let why = world.refused(&library);
        assert!(
            why.contains("`FOSE`") && !why.contains("Two Wastelands"),
            "{why}"
        );
        let lamps = world.archive(&[
            ("Lamps.esp", plugin(&["Fallout3.esm", "Anchorage.esm"])),
            ("meta.ini", meta),
        ]);
        assert_eq!(world.install(&lamps, |_| ()).unwrap().other_game, None);
    }

    #[test]
    fn the_files_that_the_installer_chooses_count_and_not_those_beside_them() {
        let world = World::new(Game::NewVegas);
        let option = |name: &str, file: &str| {
            format!(
                "<plugin name=\"{name}\"><description/><files><file source=\"{file}\" destination=\"Lamps.esp\"/></files>\
                 <typeDescriptor><type name=\"Optional\"/></typeDescriptor></plugin>"
            )
        };
        let config = format!(
            "<config><moduleName>Lamps</moduleName><installSteps order=\"Explicit\"><installStep name=\"Game\">\
             <optionalFileGroups order=\"Explicit\"><group name=\"Which\" type=\"SelectExactlyOne\">\
             <plugins order=\"Explicit\">{}{}</plugins></group></optionalFileGroups></installStep></installSteps></config>",
            option("One", "one/a.esp"),
            option("Two", "two/a.esp"),
        );
        let archive = world.archive(&[
            ("fomod/ModuleConfig.xml", config.into_bytes()),
            ("one/a.esp", plugin(&["FalloutNV.esm"])),
            ("two/a.esp", plugin(&["Fallout3.esm"])),
        ]);
        let choose =
            |option: &str| Answers::from([("Game/Which".to_owned(), vec![option.to_owned()])]);
        let (mine, other) = (choose("One"), choose("Two"));
        let refused = world.install(&archive, |request| request.answers_inline = Some(&other));
        assert!(
            matches!(refused, Err(InstallError::OtherGame(_))),
            "{refused:?}"
        );
        let report = world
            .install(&archive, |request| request.answers_inline = Some(&mine))
            .unwrap();
        assert_eq!(report.other_game, None);
        // The Mod that is there is of this game: the other choice, or another archive, is refused as at an install.
        let again = |from: Option<&Path>, answers: Option<&Answers>| {
            let request = ReinstallRequest {
                instance: &world.instance,
                profile: "Default",
                r#mod: "Lamps",
                archive: from.or(answers.is_some().then_some(&archive)),
                answers,
                dry_run: false,
                limits: Limits::default(),
            };
            match answers {
                Some(_) => reconfigure(&request),
                None => reinstall(&request),
            }
        };
        let of_the_other = world.temp.path().join("other.zip");
        let zip = ZipBuilder::new().file("Lamps.esp", &plugin(&["Fallout3.esm"]));
        zip.write(&of_the_other);
        for refused in [again(None, Some(&other)), again(Some(&of_the_other), None)] {
            assert!(
                matches!(refused, Err(InstallError::OtherGame(_))),
                "{refused:?}"
            );
        }
        // Once it is one of the other game, the person knows what it is, and nothing is refused any more.
        world
            .install(&archive, |request| {
                request.answers_inline = Some(&other);
                request.on_conflict = OnConflict::Replace;
                request.other_game = true;
            })
            .unwrap();
        for report in [again(None, None), again(None, Some(&other))] {
            assert!(report.unwrap().other_game.unwrap().whole);
        }
    }
}
