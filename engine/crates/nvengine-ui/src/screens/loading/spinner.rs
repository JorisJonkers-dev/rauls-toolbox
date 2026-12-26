// SPDX-License-Identifier: GPL-3.0-only

//! What turns while a place is loaded: things of the time in which the games are set. All of them are drawings of our own, and
//! none is that of a game.

use nvplay_contract::game::Game;

/// A thing that turns, trembles or glows while something is loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Spinner {
    /// A roulette wheel. Its ball runs against it and falls into a pocket.
    Wheel,
    /// The public warning sign for radiation as worn enamel, with an atom around it.
    Radiation,
    /// The three reels of a slot machine.
    Reels,
    /// A tape on its reel.
    Tape,
    /// The dial of a telephone.
    Dial,
    /// The numbers before an old film.
    Film,
    /// The needle of a Geiger counter.
    Geiger,
    /// A radio valve that warms up.
    Valve,
    /// A record with its arm.
    Record,
}

impl Spinner {
    /// All of them, each with its word in the settings.
    pub const ALL: [(&'static str, Self); 9] = [
        ("roulette-wheel", Self::Wheel),
        ("radiation-sign", Self::Radiation),
        ("slot-machine", Self::Reels),
        ("tape-reel", Self::Tape),
        ("telephone-dial", Self::Dial),
        ("film-countdown", Self::Film),
        ("geiger-counter", Self::Geiger),
        ("radio-valve", Self::Valve),
        ("record-player", Self::Record),
    ];

    /// Its word in the settings.
    #[must_use]
    pub fn word(self) -> &'static str {
        let own = Self::ALL.iter().find(|(_, one)| *one == self);
        own.map_or("", |(word, _)| word)
    }

    /// How wide it is when it is as high as 1.
    #[must_use]
    pub const fn shape(self) -> f32 {
        match self {
            Self::Wheel => 1.5,
            Self::Reels | Self::Record => 1.4,
            Self::Film | Self::Geiger => 1.3,
            Self::Radiation | Self::Tape | Self::Dial => 1.0,
            Self::Valve => 0.72,
        }
    }

    /// The one that belongs to a game.
    #[must_use]
    pub const fn of(game: Game) -> Self {
        match game {
            Game::NewVegas => Self::Wheel,
            Game::Fallout3 => Self::Radiation,
        }
    }
}

/// Which one the player wants to see.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WhichSpinner {
    /// That of the game that is played.
    #[default]
    Automatic,
    /// Another one each time.
    Random,
    /// Always this one.
    Only(Spinner),
    /// None.
    None,
}

impl WhichSpinner {
    /// The word for [`WhichSpinner::Automatic`].
    pub const AUTOMATIC: &'static str = "auto";
    /// The word for [`WhichSpinner::Random`].
    pub const RANDOM: &'static str = "random";
    /// The word for [`WhichSpinner::None`].
    pub const NONE: &'static str = "none";

    /// All words, in the order in which a player goes through them.
    pub fn words() -> impl Iterator<Item = &'static str> {
        [Self::AUTOMATIC, Self::RANDOM]
            .into_iter()
            .chain(Spinner::ALL.map(|(word, _)| word))
            .chain([Self::NONE])
    }

    /// The one that this word means. A word that is none means the first one.
    #[must_use]
    pub fn read(word: &str) -> Self {
        match word {
            Self::RANDOM => Self::Random,
            Self::NONE => Self::None,
            _ => {
                let mut all = Spinner::ALL.iter();
                let only = all.find(|(one, _)| *one == word);
                only.map_or(Self::Automatic, |(_, spinner)| Self::Only(*spinner))
            }
        }
    }

    /// The spinner for a loading screen of this game. `chance` is any number, another one for each loading screen, and `last` is
    /// the spinner of the one before: by chance it is never the same twice in a row.
    #[must_use]
    pub fn choose(self, game: Game, chance: u64, last: Option<Spinner>) -> Option<Spinner> {
        match self {
            Self::Automatic => Some(Spinner::of(game)),
            Self::Random => {
                let all = Spinner::ALL.into_iter().map(|(_, spinner)| spinner);
                let all: Vec<_> = all.filter(|one| Some(*one) != last).collect();
                let at = usize::try_from(chance % all.len() as u64).unwrap_or_default();
                all.get(at).copied()
            }
            Self::Only(spinner) => Some(spinner),
            Self::None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_of_the_settings_means_a_spinner() {
        let words: Vec<_> = WhichSpinner::words().collect();
        assert_eq!(words.len(), 12);
        for (word, spinner) in Spinner::ALL {
            assert_eq!(WhichSpinner::read(word), WhichSpinner::Only(spinner));
            assert_eq!(spinner.word(), word);
            assert!(words.contains(&word));
        }
        // A word of a newer version means the first one.
        assert_eq!(WhichSpinner::read("hour-glass"), WhichSpinner::Automatic);
    }

    #[test]
    fn each_game_has_its_own_and_by_chance_every_one_comes() {
        let of = |which: WhichSpinner, game, chance| which.choose(game, chance, None);
        let automatic = WhichSpinner::read("auto");
        assert_eq!(of(automatic, Game::NewVegas, 5), Some(Spinner::Wheel));
        assert_eq!(of(automatic, Game::Fallout3, 5), Some(Spinner::Radiation));
        let random = WhichSpinner::read("random");
        let mut seen: Vec<_> = (0..9)
            .filter_map(|chance| of(random, Game::NewVegas, chance))
            .collect();
        seen.sort_unstable();
        assert_eq!(seen, Spinner::ALL.map(|(_, spinner)| spinner));
        for chance in 0..40 {
            let next = random.choose(Game::NewVegas, chance, Some(Spinner::Tape));
            assert!(next.is_some_and(|next| next != Spinner::Tape), "{chance}");
        }
        let film = WhichSpinner::read("film-countdown");
        assert_eq!(of(film, Game::Fallout3, 8), Some(Spinner::Film));
        assert_eq!(of(WhichSpinner::read("none"), Game::NewVegas, 1), None);
    }
}
