// SPDX-License-Identifier: GPL-3.0-only

//! What is played, so that two machines can compare it before they play together.

use std::fmt;
use std::io::{self, Read};

use nvbase_digest::{Sha256, Sha256Hasher};
use nvdata_resolve::{LoadOrder, PluginKey};

/// What is played: the game, and its plugins in their order.
///
/// It exists so that two machines agree before the first tick. All that the simulation takes from outside is in it, but
/// for the code mods, which have pins of their own. Where a machine keeps its files is not in it, and neither is what
/// only its player sees and hears.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayedGame {
    /// The game by its name, as the program shows it. The records of the plugins are read by the layouts of this game.
    pub game: String,
    /// The plugins in their order, which decides whose record counts.
    pub plugins: Vec<PluginPin>,
}

/// A plugin and the file that it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginPin {
    /// The name. Two spellings of it are one plugin.
    pub name: PluginKey,
    /// The digest of the whole file.
    pub file: Sha256,
}

impl PlayedGame {
    /// Reads the file of every plugin from its first to its last byte. `open` gives the file of a plugin, as it does for
    /// the simulation.
    ///
    /// The time is that of the disk and of SHA-256: seconds for a large game. So it belongs on a thread of its own, and
    /// only a session needs it.
    ///
    /// # Errors
    ///
    /// Returns [`PluginUnread`] with the first plugin that cannot be read.
    pub fn read<R: Read>(
        game: &str,
        order: &LoadOrder,
        mut open: impl FnMut(&PluginKey) -> io::Result<R>,
    ) -> Result<Self, PluginUnread> {
        let pin = |name: &PluginKey| {
            let read = open(name).and_then(Sha256::of_reader);
            let name = name.clone();
            match read {
                Ok((_, file)) => Ok(PluginPin { name, file }),
                Err(error) => Err(PluginUnread { name, error }),
            }
        };
        Ok(Self {
            game: game.to_owned(),
            plugins: order.iter().map(pin).collect::<Result<_, _>>()?,
        })
    }

    /// The one digest of what is played. Two machines on which it is the same can play together.
    ///
    /// It covers the game and, for every plugin in its order, the name as [`PluginKey::folded`] writes it and the digest
    /// of the file.
    #[must_use]
    pub fn digest(&self) -> Sha256 {
        let mut digest = Sha256Hasher::new();
        // The length goes first, so that no text can end where another one begins.
        let text = |digest: &mut Sha256Hasher, text: &str| {
            digest.update(&(text.len() as u64).to_le_bytes());
            digest.update(text.as_bytes());
        };
        text(&mut digest, &self.game);
        digest.update(&(self.plugins.len() as u64).to_le_bytes());
        for plugin in &self.plugins {
            text(&mut digest, plugin.name.folded());
            digest.update(plugin.file.as_bytes());
        }
        digest.finish()
    }
}

/// A plugin whose file cannot be read to its end, so nobody knows which one it is.
#[derive(Debug)]
pub struct PluginUnread {
    /// The plugin.
    pub name: PluginKey,
    /// What the system says.
    pub error: io::Error,
}

impl fmt::Display for PluginUnread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} cannot be read: {}", self.name, self.error)
    }
}

impl std::error::Error for PluginUnread {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn played(game: &str, plugins: &[(&str, &[u8])]) -> PlayedGame {
        let order = LoadOrder::from_names(plugins.iter().map(|(name, _)| *name)).unwrap();
        let open = |plugin: &PluginKey| {
            let found = plugins.iter().find(|(name, _)| *name == plugin.as_str());
            Ok(found.unwrap().1)
        };
        PlayedGame::read(game, &order, open).unwrap()
    }

    #[test]
    fn the_same_plugins_have_one_digest_however_their_names_are_spelled() {
        let one = played("Game", &[("Base.esm", b"base"), ("Lamps.esp", b"lamps")]);
        let other = played("Game", &[("BASE.esm", b"base"), ("lamps.ESP", b"lamps")]);
        assert_eq!(one.digest(), other.digest());
        assert_eq!(one, other);
        assert_eq!(one.plugins[1].file, Sha256::of(b"lamps"));
    }

    #[test]
    fn whatever_the_simulation_starts_from_gives_another_digest() {
        let (base, lamps): (&[u8], &[u8]) = (b"base", b"lamps");
        let same = played("Game", &[("Base.esm", base), ("Lamps.esp", lamps)]);
        let others = [
            played("Other", &[("Base.esm", base), ("Lamps.esp", lamps)]),
            played("Game", &[("Lamps.esp", lamps), ("Base.esm", base)]),
            played("Game", &[("Base.esm", base), ("Lamps.esp", b"lamp2")]),
            played("Game", &[("Base.esm", base), ("Lamp.esp", lamps)]),
            played("Game", &[("Base.esm", base)]),
            played(
                "Game",
                &[("Base.esm", base), ("Lamps.esp", lamps), ("Doors.esp", b"")],
            ),
            // The letters are the same, and the places where they are cut are not.
            played("GameB", &[("ase.esm", base), ("Lamps.esp", lamps)]),
        ];
        let mut digests = vec![same.digest()];
        digests.extend(others.iter().map(PlayedGame::digest));
        let different: std::collections::BTreeSet<_> = digests.iter().collect();
        assert_eq!(different.len(), digests.len());
    }

    /// Two machines work it out by themselves, so another way to do it is another version of the protocol.
    #[test]
    fn the_digest_stays_as_it_is() {
        let digest = played("Game", &[("Base.esm", b"base")]).digest();
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"\x04\0\0\0\0\0\0\0Game");
        bytes.extend_from_slice(b"\x01\0\0\0\0\0\0\0");
        bytes.extend_from_slice(b"\x08\0\0\0\0\0\0\0base.esm");
        bytes.extend_from_slice(Sha256::of(b"base").as_bytes());
        assert_eq!(digest, Sha256::of(&bytes));
    }

    #[test]
    fn a_plugin_that_cannot_be_read_is_named() {
        /// A file that breaks off.
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::ErrorKind::UnexpectedEof.into())
            }
        }
        let order = LoadOrder::from_names(["Base.esm", "Lamps.esp", "Doors.esp"]).unwrap();
        let open = |plugin: &PluginKey| -> io::Result<Box<dyn Read>> {
            match plugin.as_str() {
                "Base.esm" => Ok(Box::new(&b"base"[..])),
                "Lamps.esp" => Ok(Box::new(Broken)),
                _ => Err(io::ErrorKind::NotFound.into()),
            }
        };
        let error = PlayedGame::read("Game", &order, open).unwrap_err();
        assert_eq!(error.name.as_str(), "Lamps.esp");
        let told = error.to_string();
        assert!(told.starts_with("Lamps.esp cannot be read: "), "{told}");
    }
}
