// SPDX-License-Identifier: GPL-3.0-only

//! What a game covers its land with where a plugin names no texture for it.

use crate::Ini;

const SECTION: &str = "Landscape";
const COLOURS: &str = "SDefaultLandDiffuseTexture";
const DIRECTIONS: &str = "SDefaultLandNormalTexture";
/// The folder of a file that is named alone. `[hypothesis]`: the settings file that each game comes with names two files
/// without a folder, and both are there `[observed]`.
const FOLDER: &str = "landscape";

/// The default texture of the land, as the settings files of a game name it. The paths count from the folder `textures`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DefaultLand {
    /// The file with the colours.
    pub colours: Option<String>,
    /// The file that says where each spot faces.
    pub directions: Option<String>,
}

impl DefaultLand {
    /// What these settings files say, the weakest file first. Each of the two is the one of the strongest file that names it.
    #[must_use]
    pub fn of(files: &[&str]) -> Self {
        let files: Vec<_> = files.iter().map(|text| Ini::parse(text)).collect();
        let find = |key| {
            let said = files.iter().rev();
            let mut said = said.filter_map(|ini| ini.get_first(SECTION, key));
            said.find_map(path)
        };
        Self {
            colours: find(COLOURS),
            directions: find(DIRECTIONS),
        }
    }
}

/// The path that a line means. Nothing when it is empty.
fn path(said: &str) -> Option<String> {
    let name = said.trim().trim_matches('"').trim();
    if name.is_empty() {
        None
    } else if name.contains(['\\', '/']) {
        Some(name.to_owned())
    } else {
        Some(format!("{FOLDER}\\{name}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(files: &[&str]) -> [Option<String>; 2] {
        let DefaultLand {
            colours,
            directions,
        } = DefaultLand::of(files);
        [colours, directions]
    }

    fn are(files: [Option<&str>; 2]) -> [Option<String>; 2] {
        files.map(|file| file.map(str::to_owned))
    }

    #[test]
    fn a_settings_file_names_both_files_one_or_none() {
        let both = "[Landscape]\nSDefaultLandDiffuseTexture=made.dds\nsdefaultlandnormaltexture = \"made_n.dds\" \n";
        let directions = Some("landscape\\made_n.dds");
        assert_eq!(
            found(&[both]),
            are([Some("landscape\\made.dds"), directions])
        );
        let one =
            "[Landscape]\nSDefaultLandDiffuseTexture=Made\\Mud.dds\nSDefaultLandNormalTexture=\n";
        assert_eq!(found(&[one]), are([Some("Made\\Mud.dds"), None]));
        // In another section it means nothing.
        let none = "[Display]\nSDefaultLandDiffuseTexture=made.dds\n[Landscape]\n";
        assert_eq!(found(&[none]), are([None, None]));
        assert_eq!(found(&[]), are([None, None]));
        // The file of the player is stronger than that of the game, and says only what is another one.
        assert_eq!(
            found(&[both, one]),
            are([Some("Made\\Mud.dds"), directions])
        );
        assert_eq!(found(&[one, none]), are([Some("Made\\Mud.dds"), None]));
    }
}
