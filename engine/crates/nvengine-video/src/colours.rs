// SPDX-License-Identifier: GPL-3.0-only

//! A film of coloured fields with a tone, made by code.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Duration;

use crate::source::{FilmFrame, FilmInfo, FilmSource, Picture, Piece};

/// How many pictures a second has.
pub const PICTURES: u32 = 25;
/// How many samples a second has.
pub const RATE: u32 = 8000;

/// One field of a [`ColourFilm`]: a colour with a tone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Field {
    /// The colour, as red, green and blue.
    pub colour: [u8; 3],
    /// How many waves a second the tone has.
    pub hertz: u16,
}

/// The fields of the film that the tests play. The tones are far enough from each other to tell them apart in a twentieth of
/// a second.
pub const FIELDS: [Field; 4] = [
    Field {
        colour: [200, 40, 40],
        hertz: 200,
    },
    Field {
        colour: [40, 160, 60],
        hertz: 400,
    },
    Field {
        colour: [40, 80, 200],
        hertz: 600,
    },
    Field {
        colour: [220, 190, 60],
        hertz: 800,
    },
];

/// A film of coloured fields, each a second long and each with its tone. It is the film of the tests: colour and tone change
/// at the same moment, so whoever sees and hears it knows how far they are apart.
///
/// Its pieces come like those of a file: for each picture first its sound and then the picture.
#[derive(Debug)]
pub struct ColourFilm {
    size: [u32; 2],
    fields: Vec<Field>,
    /// The number of the next picture.
    at: u32,
    /// Whether its sound was handed out.
    is_heard: bool,
    picture: Option<(usize, Arc<Picture>)>,
    /// How far the wave of the tone is, from 0 to 1.
    wave: f32,
}

impl ColourFilm {
    /// A film of this size with these fields.
    #[must_use]
    pub fn new(size: [u32; 2], fields: impl Into<Vec<Field>>) -> Self {
        Self {
            size,
            fields: fields.into(),
            at: 0,
            is_heard: false,
            picture: None,
            wave: 0.0,
        }
    }

    fn field(&self) -> Option<(usize, Field)> {
        let number = usize::try_from(self.at / PICTURES).ok()?;
        Some((number, *self.fields.get(number)?))
    }

    fn sound(&mut self, field: Field) -> Vec<[f32; 2]> {
        let step = f32::from(field.hertz) / f32::from(u16::try_from(RATE).unwrap_or(1));
        let next = |_| {
            self.wave = (self.wave + step).fract();
            [0.3 * (self.wave * TAU).sin(); 2]
        };
        (0..RATE / PICTURES).map(next).collect()
    }
}

impl FilmSource for ColourFilm {
    fn info(&self) -> FilmInfo {
        FilmInfo {
            size: self.size,
            sounds: vec![RATE],
        }
    }

    fn next(&mut self, _: Duration) -> Result<Option<Piece>, String> {
        let Some((number, field)) = self.field() else {
            return Ok(None);
        };
        let lasts = Duration::from_secs(1) / PICTURES;
        let at = lasts * self.at;
        if !std::mem::replace(&mut self.is_heard, true) {
            let samples = self.sound(field);
            return Ok(Some(Piece::Sound { of: 0, at, samples }));
        }
        let before = self.picture.take().filter(|(of, _)| *of == number);
        let picture = if let Some((_, picture)) = before {
            picture
        } else {
            let [red, green, blue] = field.colour;
            let count = self.size.map(|length| length as usize);
            let pixels = [red, green, blue, 255].repeat(count[0] * count[1]);
            let picture = Picture::new(self.size, pixels);
            Arc::new(picture.ok_or("a film needs at least one pixel")?)
        };
        self.picture = Some((number, Arc::clone(&picture)));
        self.at += 1;
        self.is_heard = false;
        Ok(Some(Piece::Frame(FilmFrame {
            at,
            lasts,
            picture,
            words: None,
        })))
    }
}
