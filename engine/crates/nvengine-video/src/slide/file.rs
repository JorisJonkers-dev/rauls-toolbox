// SPDX-License-Identifier: GPL-3.0-only

//! The text file of a slide film.

use std::ops::RangeInclusive;
use std::time::Duration;

use serde::Deserialize;

/// The largest file, in bytes.
pub const MOST_TEXT: u64 = 1024 * 1024;
const MOST_SLIDES: usize = 500;
const MOST_NOTES: usize = 2000;
/// How many notes sound at the same time. More would take longer to make than to hear.
const MOST_AT_ONCE: usize = 32;
/// The most letters on one slide.
const MOST_LETTERS: usize = 600;
/// How many pixels a slide film has from side to side, and from top to bottom.
const SIZES: RangeInclusive<u32> = 16..=2048;
/// How many seconds a slide stays.
const SECONDS: RangeInclusive<f32> = 0.1..=600.0;
/// How long a slide film is at most, in seconds.
const LONGEST: f32 = 3600.0;
/// The tones that a note may have, in waves a second.
const HERTZ: RangeInclusive<f32> = 20.0..=8000.0;

/// A slide film as its file has it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlideFile {
    /// How wide and how high it is, in pixels.
    #[serde(default = "usual_size")]
    pub size: [u32; 2],
    /// The file with its sound. Without one the notes are played.
    pub sound: Option<String>,
    #[serde(default, rename = "slide")]
    pub slides: Vec<Slide>,
    #[serde(default, rename = "note")]
    pub notes: Vec<Note>,
}

/// One picture with its time.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slide {
    /// Its file. Without one the slide is black.
    pub picture: Option<String>,
    /// How long it stays, with the time in which it comes.
    pub seconds: f32,
    /// How long it comes out of the one before, or out of black.
    #[serde(default = "usual_fade")]
    pub fade: f32,
    /// What is written over it.
    pub words: Option<String>,
    /// The point of the picture that stays in sight when it is cut, from the left and from the top, as parts of 1.
    #[serde(default = "middle")]
    pub keep: [f32; 2],
}

/// A tone that code makes.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    /// When it begins, in seconds.
    pub at: f32,
    /// How many seconds it lasts, until it is silent.
    pub lasts: f32,
    /// How many waves a second it has.
    pub hertz: f32,
    /// How loud it is, up to 1.
    pub loud: f32,
}

const fn usual_size() -> [u32; 2] {
    [1280, 720]
}

const fn usual_fade() -> f32 {
    1.0
}

const fn middle() -> [f32; 2] {
    [0.5; 2]
}

impl SlideFile {
    /// Reads the text and checks every number in it.
    pub fn read(text: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(text).map_err(|_| "the file is no text")?;
        let file: Self = toml::from_str(text).map_err(|error| {
            let line = error.span().map_or(1, |span| {
                let before = text.get(..span.start).unwrap_or_default();
                before.matches('\n').count() + 1
            });
            format!("line {line}: {}", error.message())
        })?;
        file.check()?;
        Ok(file)
    }

    fn check(&self) -> Result<(), String> {
        let [wide, high] = self.size;
        if !SIZES.contains(&wide) || !SIZES.contains(&high) {
            return Err(format!("the size is {wide} by {high} pixels"));
        }
        let (slides, notes) = (self.slides.len(), self.notes.len());
        if slides == 0 || slides > MOST_SLIDES || notes > MOST_NOTES {
            return Err(format!("there are {slides} slides and {notes} notes"));
        }
        for (slide, number) in self.slides.iter().zip(1..) {
            let wrong = |what: &str| Err(format!("slide {number}: {what}"));
            if !SECONDS.contains(&slide.seconds) {
                return wrong("`seconds` is from 0.1 to 600");
            }
            if !(0.0..=slide.seconds).contains(&slide.fade) {
                return wrong("`fade` is from 0 to `seconds`");
            }
            if !slide.keep.iter().all(|part| (0.0..=1.0).contains(part)) {
                return wrong("`keep` has two numbers from 0 to 1");
            }
            let letters = slide.words.iter().flat_map(|words| words.chars());
            if letters.count() > MOST_LETTERS {
                return wrong("there are more than 600 letters in `words`");
            }
        }
        for (note, number) in self.notes.iter().zip(1..) {
            let is_right = (0.0..=LONGEST).contains(&note.at)
                && SECONDS.contains(&note.lasts)
                && HERTZ.contains(&note.hertz)
                && (0.0..=1.0).contains(&note.loud);
            if !is_right {
                return Err(format!("note {number}: a number is out of its range"));
            }
        }
        for (note, number) in self.notes.iter().zip(1..) {
            let sounds = |one: &&Note| (one.at..=one.at + one.lasts).contains(&note.at);
            if self.notes.iter().filter(sounds).count() > MOST_AT_ONCE {
                return Err(format!("note {number}: more than 32 notes sound at once"));
            }
        }
        if self.length() > Duration::from_secs_f32(LONGEST) {
            return Err("the film is longer than an hour".to_owned());
        }
        Ok(())
    }

    /// How long it is.
    pub fn length(&self) -> Duration {
        self.slides.iter().map(|slide| time(slide.seconds)).sum()
    }
}

/// A number of seconds of the file as a time, to the thousandth, so that a slide does not end a moment beside the next picture.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is from 0 to 600"
)]
pub fn time(seconds: f32) -> Duration {
    Duration::from_millis((seconds * 1000.0).round() as u64)
}
