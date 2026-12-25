// SPDX-License-Identifier: GPL-3.0-only

//! The two games, and what belongs to each of them.
//!
//! [`Game`] is the word of the project for one of the two games. Two other enums have that name, and
//! both stay. That of `nvdata-records` names the layouts that ship with it: it is below this family, so
//! it cannot use this one. That of `nvdev-synth` makes the test worlds: it has names of its own, so a
//! wrong name in the table here does not make a test pass.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// This comment and those of the two games are in the schemas of Raul's commands.
/// Which game an install is.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Game {
    /// Fallout: New Vegas.
    NewVegas,
    /// Fallout 3.
    Fallout3,
}

/// What belongs to one game.
#[derive(Debug, PartialEq, Eq)]
pub struct OwnValues {
    /// The game.
    pub game: Game,
    /// The file name of its executable.
    pub executable: &'static str,
    /// The main file of each DLC.
    pub dlc: &'static [&'static str],
}

/// The values of each game, in the order of [`Game::ALL`].
///
/// The names are `[documented]`: those of the plugins on
/// <https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484>, and the
/// four packs in <https://raw.githubusercontent.com/loot/falloutnv/master/masterlist.yaml>.
const OWN: [OwnValues; 2] = [
    OwnValues {
        game: Game::NewVegas,
        executable: "FalloutNV.exe",
        dlc: &[
            "DeadMoney.esm",
            "HonestHearts.esm",
            "OldWorldBlues.esm",
            "LonesomeRoad.esm",
            "GunRunnersArsenal.esm",
            "CaravanPack.esm",
            "ClassicPack.esm",
            "MercenaryPack.esm",
            "TribalPack.esm",
        ],
    },
    OwnValues {
        game: Game::Fallout3,
        executable: "Fallout3.exe",
        dlc: &[
            "Anchorage.esm",
            "ThePitt.esm",
            "BrokenSteel.esm",
            "PointLookout.esm",
            "Zeta.esm",
        ],
    },
];

impl Game {
    /// Both games. A folder that has the executable of both is taken as the first.
    pub const ALL: [Self; 2] = [Self::NewVegas, Self::Fallout3];

    /// What belongs to this game.
    #[must_use]
    pub const fn own(self) -> &'static OwnValues {
        &OWN[self as usize]
    }

    /// The main files of this game's DLC.
    #[must_use]
    pub const fn dlc(self) -> &'static [&'static str] {
        self.own().dlc
    }

    /// The file name of this game's executable.
    #[must_use]
    pub const fn executable_name(self) -> &'static str {
        self.own().executable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_values_of_a_game_are_its_own() {
        for game in Game::ALL {
            assert_eq!(game.own().game, game);
        }
        let words = Game::ALL.map(|game| serde_json::to_value(game).unwrap());
        assert_eq!(words, ["new-vegas", "fallout3"]);
    }
}
