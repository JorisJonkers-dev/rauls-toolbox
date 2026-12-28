// SPDX-License-Identifier: GPL-3.0-only

//! What somebody wants of the lab.

use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::PathBuf;

use nvengine_looks::{Look, Quality};

/// The suites.
const QUICK: &str = "quick";
const SOAK: &str = "soak";
/// So long a soak goes on unless somebody says another time.
const MINUTES: f32 = 10.0;

/// What the words on the command line say.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a word on the command line"
)]
pub struct Words {
    pub suite: String,
    pub folder: PathBuf,
    pub is_game: bool,
    pub mods: Vec<PathBuf>,
    pub places: Option<PathBuf>,
    pub only: Option<String>,
    pub seconds: Option<f32>,
    /// So many minutes the suite begins again and again. Without it, it runs once.
    pub minutes: Option<f32>,
    /// Where the results stay.
    pub results: Option<PathBuf>,
    /// Others are compared with this run from now on.
    pub is_baseline: bool,
    pub is_in_turn: bool,
    /// Many threads go through the steps of the game, as Bevy does it by itself.
    pub has_many_threads: bool,
    pub size: [u32; 2],
    pub quality: Quality,
    pub style: Look,
    /// Settings with their values.
    pub set: Vec<(String, String)>,
}

/// A number of seconds or metres that something can take.
pub fn amount(word: &str) -> Option<f32> {
    word.parse()
        .ok()
        .filter(|amount: &f32| (0.1..=3600.0).contains(amount))
}

impl Words {
    /// Nothing when they are not understood.
    pub fn of(words: impl IntoIterator<Item = String>) -> Option<Self> {
        let mut words = words.into_iter();
        let suite = words
            .next()
            .filter(|suite| suite == QUICK || suite == SOAK)?;
        let mut folder = None;
        let mut all = Self {
            minutes: (suite == SOAK).then_some(MINUTES),
            suite,
            folder: PathBuf::new(),
            is_game: false,
            mods: Vec::new(),
            places: None,
            only: None,
            seconds: None,
            results: None,
            is_baseline: false,
            is_in_turn: false,
            has_many_threads: false,
            size: [1920, 1080],
            quality: Quality::VeryHigh,
            style: Look::Beautiful,
            set: Vec::new(),
        };
        while let Some(word) = words.next() {
            let is_alone = match word.as_str() {
                "--in-turn" => Some(&mut all.is_in_turn),
                "--many-threads" => Some(&mut all.has_many_threads),
                "--baseline" => Some(&mut all.is_baseline),
                _ => None,
            };
            if let Some(is_said) = is_alone {
                *is_said = true;
                continue;
            }
            let value = words.next()?;
            match word.as_str() {
                "--town" | "--game" => {
                    all.is_game = word == "--game";
                    if folder.replace(PathBuf::from(value)).is_some() {
                        return None;
                    }
                }
                "--mods" => all.mods.push(value.into()),
                "--places" => all.places = Some(value.into()),
                "--only" => all.only = Some(value),
                "--minutes" => all.minutes = Some(amount(&value)?),
                "--results" => all.results = Some(value.into()),
                "--seconds" => all.seconds = Some(amount(&value)?),
                "--size" => {
                    let (width, height) = value.split_once('x')?;
                    all.size = [width.parse().ok()?, height.parse().ok()?];
                    let is_one = |side: &u32| (64..=8192).contains(side);
                    all.size.iter().all(is_one).then_some(())?;
                }
                "--set" => {
                    let (name, value) = value.split_once('=')?;
                    all.set.push((name.to_owned(), value.to_owned()));
                }
                "--quality" => {
                    let mut steps = Quality::ALL.into_iter();
                    all.quality = steps.find(|step| step.name() == value)?;
                }
                "--style" => {
                    let mut looks = Look::ALL.into_iter();
                    all.style = looks.find(|look| look.name() == value)?;
                }
                _ => return None,
            }
        }
        all.folder = folder?;
        (all.is_game || all.mods.is_empty()).then_some(all)
    }

    /// Whether it goes on for long, so that the memory is looked at too.
    pub fn is_soak(&self) -> bool {
        self.suite == SOAK
    }

    /// The name of what is measured, which is another one as soon as two runs cannot be compared. Nobody can read a folder out
    /// of it.
    pub fn scenario(&self, card: &str) -> Result<String, String> {
        let mut hash = DefaultHasher::new();
        card.hash(&mut hash);
        (&self.set, &self.only).hash(&mut hash);
        [self.seconds, self.minutes]
            .map(|time| time.map(f32::to_bits))
            .hash(&mut hash);
        if self.is_game {
            // A written town is the same in every folder.
            (&self.folder, &self.mods).hash(&mut hash);
        }
        if let Some(file) = &self.places {
            let text = std::fs::read(file);
            let text = text.map_err(|error| format!("{}: {error}", file.display()))?;
            text.hash(&mut hash);
        }
        let [width, height] = self.size;
        Ok(format!(
            "{}-{}-{width}x{height}-{}-{}{}-{:08x}",
            self.suite,
            if self.is_game { "game" } else { "town" },
            self.style.name(),
            self.quality.name(),
            if self.is_in_turn { "-in-turn" } else { "" },
            hash.finish() >> 32
        ))
    }

    /// The folder of all results: the one that somebody named, or one in the folder of the lab.
    pub fn results(&self) -> PathBuf {
        let state = || {
            let named = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from);
            let home = || Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/state"));
            let state = named.or_else(home).unwrap_or_else(std::env::temp_dir);
            state.join("raul-lab").join("frames")
        };
        self.results.clone().unwrap_or_else(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(words: &str) -> Option<Words> {
        Words::of(words.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn the_words_are_understood_or_refused() {
        let words = of("quick --town t --in-turn --size 640x360 --set graphics.bloom=false");
        let words = words.unwrap();
        assert!(words.is_in_turn && !words.is_game && !words.is_baseline);
        assert_eq!(words.size, [640, 360]);
        let set = ("graphics.bloom".to_owned(), "false".to_owned());
        assert_eq!(words.set, [set]);
        for wrong in [
            "",
            "slow --town t",
            "quick",
            "quick --town a --town b",
            "quick --town a --mods b",
            "quick --town a --size 3",
            "quick --town a --seconds 0",
            "quick --town a --quality none",
            "quick --town a --what b",
        ] {
            assert_eq!(of(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn two_runs_have_one_name_when_they_can_be_compared() {
        let name = |words: &str| of(words).unwrap().scenario("a card").unwrap();
        assert_eq!(name("quick --town a"), name("quick --town b --baseline"));
        // So that the two can be compared.
        assert_eq!(
            name("quick --town a"),
            name("quick --town a --many-threads")
        );
        assert_ne!(name("quick --game a"), name("quick --game b"));
        assert!(!name("quick --game somewhere").contains("somewhere"));
        for other in ["--in-turn", "--seconds 2", "--only turn", "--size 640x360"] {
            assert_ne!(
                name("quick --town a"),
                name(&format!("quick --town a {other}"))
            );
        }
    }
}
