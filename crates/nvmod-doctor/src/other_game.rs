// SPDX-License-Identifier: GPL-3.0-only
//! A Mod that takes part in the game and is of the other one. [`OtherGame::find`] says it, as at the install; this reads
//! the top of the folder of each Mod for it.

use nvmod_core::games::{Content, Game, OtherGame, of_organizer, values};
use nvmod_core::{Finding, Severity};
use nvmod_instance::find_ci;
use nvmod_mo2::metaini::MetaIni;
use std::path::Path;

/// The names at the top of `folder`, in their order. A folder ends with `/`.
fn top_of(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names: Vec<String> = entries
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let end = if entry.path().is_dir() { "/" } else { "" };
            name + end
        })
        .collect();
    names.sort();
    names
}

/// What the Mod in `folder` says. Raul and Mod Organizer 2 both write the game of their own setup into the `meta.ini` of
/// every Mod, so the name of `own` in it says nothing here.
fn content_of(folder: &Path, own: Game) -> Content {
    let named = find_ci(folder, "meta.ini")
        .and_then(|path| nvdata_vfs::limited::read_limited(&path).ok())
        .and_then(|bytes| MetaIni::parse(&bytes).fields().game_name)
        .filter(|name| of_organizer(name) != Some(own));
    Content::new(
        top_of(folder),
        // `loadorder.plugin-unreadable` names a plugin that cannot be read.
        |plugin| nvmod_sort::masters_of(&folder.join(plugin)).unwrap_or_default(),
        named.as_deref(),
    )
}

/// The findings about `mods`, each with its name and its folder, which all take part in the game `own`. `active` are the
/// active plugins of the Profile.
pub(crate) fn check<'a>(
    mods: impl IntoIterator<Item = (&'a str, impl AsRef<Path>)>,
    own: Game,
    active: &[String],
) -> Vec<Finding> {
    let find = |(name, folder): (&str, _)| {
        let other = OtherGame::find(&content_of(AsRef::as_ref(&folder), own), own, active)?;
        other.whole.then(|| finding(name, &other))
    };
    mods.into_iter().filter_map(find).collect()
}

fn finding(name: &str, other: &OtherGame) -> Finding {
    let mut text = format!(
        "{other}. Turn it off, or get the one for {}",
        values(other.own).name
    );
    if let Some(both) = other.in_both() {
        text += ". A Mod for ";
        text += both;
        text += " needs that in the Profile";
    }
    Finding::new("mod.other-game", Severity::Warning, name.to_owned(), text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::codes;
    use nvdata_testkit::plugin_builder::PluginBuilder;
    use nvdata_testkit::{TempDir, write_file};

    fn plugin(master: &str) -> Vec<u8> {
        PluginBuilder::new().requires(master).build()
    }

    fn found(files: &[(&str, &[u8])], own: Game, active: &[&str]) -> Vec<Finding> {
        let folder = TempDir::new("doctor-other-game");
        for (path, bytes) in files {
            write_file(folder.path(), path, bytes);
        }
        let active: Vec<String> = active.iter().map(ToString::to_string).collect();
        check([("Lamps", folder.path())], own, &active)
    }

    #[test]
    fn each_sign_of_the_other_game_is_a_finding_in_both_directions() {
        for (own, other, library, master, named) in [
            (
                Game::NewVegas,
                "Fallout 3",
                "FOSE/Plugins/a.dll",
                "fallout3.esm",
                "Fallout3",
            ),
            (
                Game::Fallout3,
                "Fallout: New Vegas",
                "nvse/plugins/a.dll",
                "DEADMONEY.esm",
                "FalloutNV",
            ),
        ] {
            let meta = format!("[General]\ngameName={named}\n").into_bytes();
            let plugin = plugin(master);
            for files in [
                [(library, b"x".as_slice()), ("textures/a.dds", b"x")],
                [("Lamps.ESP", &plugin), ("meshes/a.nif", b"x")],
                [("meta.ini", &meta), ("textures/a.dds", b"x")],
                [("Meta.INI", &meta), ("textures/a.dds", b"x")],
            ] {
                let got = found(&files, own, &[]);
                assert_eq!(codes(&got), ["mod.other-game"], "{files:?}");
                assert_eq!(
                    (got[0].subject.as_str(), got[0].severity),
                    ("Lamps", Severity::Warning)
                );
                assert!(
                    got[0]
                        .message
                        .starts_with(&format!("the Mod is of {other}")),
                    "{}",
                    got[0].message
                );
            }
        }
    }

    #[test]
    fn what_the_manager_wrote_into_the_meta_file_does_not_make_the_mod_one_of_this_game() {
        let plugin = plugin("Fallout3.esm");
        let files: [(&str, &[u8]); 2] = [
            ("Lamps.esp", &plugin),
            ("meta.ini", b"[General]\ngameName=newvegas\n"),
        ];
        assert_eq!(
            codes(&found(&files, Game::NewVegas, &[])),
            ["mod.other-game"]
        );
    }

    #[test]
    fn a_mod_with_a_part_for_this_game_and_one_beside_tale_of_two_wastelands_are_fine() {
        let (one, two) = (plugin("FalloutNV.esm"), plugin("Fallout3.esm"));
        assert_eq!(
            found(&[("One.esp", &one), ("Two.esp", &two)], Game::NewVegas, &[]),
            []
        );
        let both = ["FalloutNV.esm", "TaleOfTwoWastelands.esm"];
        assert_eq!(found(&[("Two.esp", &two)], Game::NewVegas, &both), []);
        let library = found(&[("fose/plugins/a.dll", b"x")], Game::NewVegas, &both);
        assert_eq!(codes(&library), ["mod.other-game"]);
        assert!(
            !library[0].message.contains("Two Wastelands"),
            "{}",
            library[0].message
        );
    }
}
