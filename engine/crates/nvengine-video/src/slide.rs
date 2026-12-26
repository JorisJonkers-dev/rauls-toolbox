// SPDX-License-Identifier: GPL-3.0-only

//! A slide film: pictures with a time and a soft change, words, and a sound, from one small text file.

mod file;
mod notes;
mod picture;

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use nvengine_audio::{LARGEST, SoundSamples};

use crate::files::{FilmFile, all};
use crate::source::{FilmFrame, FilmInfo, FilmSource, Picture, Piece};
use file::{MOST_TEXT, Note, SlideFile, time};

/// How long one picture of a fade is seen.
const STEP: Duration = Duration::from_millis(40);

/// How long a piece of the sound is.
const PIECE: Duration = Duration::from_millis(100);

/// How long the sound takes to go at the end of the film.
const FADES_OUT: Duration = Duration::from_millis(1500);

/// A film made of a text file and pictures. [The page about films](../../../../docs/features/engine-films.md) says how to write one.
///
/// A picture or a sound that cannot be read is told once, and the film goes on black or silent in its place.
#[derive(Debug)]
pub struct SlideFilm {
    file: FilmFile,
    slides: SlideFile,
    length: Duration,
    /// The next slide, and when it begins.
    next: usize,
    begins: Duration,
    /// The slide that comes or stays.
    now: Option<Shown>,
    before: Arc<Picture>,
    sound: Option<Sound>,
    /// What went wrong and was not told yet.
    faults: VecDeque<String>,
}

/// A slide on the screen.
#[derive(Debug)]
struct Shown {
    picture: Arc<Picture>,
    words: Option<Arc<str>>,
    begins: Duration,
    /// When it is there in full.
    is_there: Duration,
    ends: Duration,
    /// The next moment of it.
    at: Duration,
}

/// The sound of a slide film.
#[derive(Debug)]
struct Sound {
    from: From,
    rate: u32,
    /// How many samples were handed out.
    count: u64,
    /// Those that were read and not handed out.
    waits: Vec<[f32; 2]>,
}

#[derive(Debug)]
enum From {
    File(Box<SoundSamples>),
    Notes(Vec<Note>),
}

impl SlideFilm {
    /// The ending of the names of these files.
    pub const ENDING: &str = "film";

    /// Reads the text of a slide film. Its pictures are read when their time comes.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the text, with its line.
    pub fn open(file: FilmFile) -> Result<Self, String> {
        let slides = SlideFile::read(&all(file.open()?, MOST_TEXT)?)?;
        let mut faults = VecDeque::new();
        let from = match &slides.sound {
            Some(name) => {
                let samples = file.read(name, LARGEST as u64).and_then(|bytes| {
                    SoundSamples::open(bytes).map_err(|reason| format!("{name}: {reason}"))
                });
                match samples {
                    Ok(samples) => Some((samples.rate(), From::File(Box::new(samples)))),
                    Err(reason) => {
                        faults.push_back(reason);
                        None
                    }
                }
            }
            None if slides.notes.is_empty() => None,
            None => Some((notes::RATE, From::Notes(slides.notes.clone()))),
        };
        let sound = from.map(|(rate, from)| Sound {
            from,
            rate,
            count: 0,
            waits: Vec::new(),
        });
        Ok(Self {
            before: Arc::new(picture::black(slides.size)),
            length: slides.length(),
            file,
            slides,
            next: 0,
            begins: Duration::ZERO,
            now: None,
            sound,
            faults,
        })
    }

    /// Gets the next slide ready. There is none at the end.
    fn turn(&mut self) -> Option<Shown> {
        let slide = self.slides.slides.get(self.next)?;
        self.next += 1;
        let size = self.slides.size;
        let read = slide.picture.as_ref().map(|name| {
            let bytes = self.file.read(name, picture::MOST_BYTES)?;
            picture::read(&bytes, size, slide.keep).map_err(|reason| format!("{name}: {reason}"))
        });
        let picture = match read {
            Some(Ok(picture)) => picture,
            Some(Err(reason)) => {
                self.faults.push_back(reason);
                picture::black(size)
            }
            None => picture::black(size),
        };
        let begins = self.begins;
        let ends = begins + time(slide.seconds);
        self.begins = ends;
        let fade = if self.file.less_motion() {
            Duration::ZERO
        } else {
            time(slide.fade)
        };
        Some(Shown {
            picture: Arc::new(picture),
            words: slide.words.as_deref().map(Into::into),
            begins,
            is_there: (begins + fade).min(ends),
            ends,
            at: begins,
        })
    }

    /// The next picture that somebody can still see `now`.
    fn picture(&mut self, now: Duration) -> Option<FilmFrame> {
        loop {
            if self.now.is_none() {
                self.now = Some(self.turn()?);
            }
            let shown = self.now.as_mut()?;
            let at = shown.at;
            if at >= shown.ends {
                self.before = Arc::clone(&shown.picture);
                self.now = None;
                continue;
            }
            let comes = at < shown.is_there;
            let next = if comes {
                (at + STEP).min(shown.is_there)
            } else {
                shown.ends
            };
            shown.at = next;
            if next < now {
                continue;
            }
            let picture = if comes {
                let gone = at.saturating_sub(shown.begins);
                let way = gone.div_duration_f32(shown.is_there.saturating_sub(shown.begins));
                Arc::new(picture::mix(&self.before, &shown.picture, way))
            } else {
                Arc::clone(&shown.picture)
            };
            return Some(FilmFrame {
                at,
                lasts: next.saturating_sub(at),
                picture,
                words: shown.words.clone().filter(|_| !comes),
            });
        }
    }

    /// When the next picture begins.
    fn next_picture(&self) -> Duration {
        self.now.as_ref().map_or(self.begins, |shown| shown.at)
    }
}

impl Sound {
    /// When the next samples are heard.
    #[expect(
        clippy::cast_precision_loss,
        reason = "a film is no longer than an hour"
    )]
    fn at(&self) -> Duration {
        Duration::from_secs_f64(self.count as f64 / f64::from(self.rate))
    }

    /// The next piece, in a film of this length. There is none after its end.
    fn next(&mut self, length: Duration) -> Option<Piece> {
        let at = self.at();
        let most = samples(length.saturating_sub(at).min(PIECE), self.rate);
        let mut piece = match &mut self.from {
            From::Notes(notes) => notes::play(notes, self.count, most),
            From::File(file) => {
                let mut goes_on = true;
                while goes_on && self.waits.len() < most {
                    goes_on = file.read(&mut self.waits);
                }
                let rest = self.waits.split_off(most.min(self.waits.len()));
                std::mem::replace(&mut self.waits, rest)
            }
        };
        self.count += piece.len() as u64;
        let left = length.saturating_sub(at);
        for (sample, number) in piece.iter_mut().zip(0_u16..) {
            let left = left.as_secs_f32() - f32::from(number) / rate(self.rate);
            let loud = (left / FADES_OUT.as_secs_f32()).clamp(0.0, 1.0);
            *sample = sample.map(|side| side * loud);
        }
        (!piece.is_empty()).then_some(Piece::Sound {
            of: 0,
            at,
            samples: piece,
        })
    }
}

#[expect(clippy::cast_precision_loss, reason = "no rate is that large")]
const fn rate(rate: u32) -> f32 {
    rate as f32
}

/// How many samples a while has.
fn samples(time: Duration, rate: u32) -> usize {
    let samples = time.as_nanos() * u128::from(rate) / 1_000_000_000;
    usize::try_from(samples).unwrap_or(0)
}

impl FilmSource for SlideFilm {
    fn info(&self) -> FilmInfo {
        FilmInfo {
            size: self.slides.size,
            sounds: self.sound.iter().map(|sound| sound.rate).collect(),
        }
    }

    fn next(&mut self, now: Duration) -> Result<Option<Piece>, String> {
        if let Some(reason) = self.faults.pop_front() {
            return Err(reason);
        }
        // What is heard or seen first comes first.
        let picture = self.next_picture();
        let sound = self.sound.as_mut().filter(|sound| sound.at() <= picture);
        if let Some(piece) = sound.and_then(|sound| sound.next(self.length)) {
            return Ok(Some(piece));
        }
        Ok(self.picture(now).map(Piece::Frame))
    }
}

#[cfg(test)]
mod tests;
