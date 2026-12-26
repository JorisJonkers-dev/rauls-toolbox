// SPDX-License-Identifier: GPL-3.0-only

//! A weather: its colours for each time of the day, its clouds, its fog, its wind, and what falls.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{
    ChangeableForm, Form, FormError, FormKind, FormKinds, FormRecord, HashState, StateHash,
};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::record::{byte, form, form_in, fraction, items, path, whole, wrong};
use crate::walk::{self, Walk, Walker, list, maybe_form, maybe_text};

/// How many times of the day a weather knows.
pub const TIMES: usize = 6;
/// How many kinds of colour a weather has.
pub const KINDS: usize = 10;
/// How many layers of clouds a weather has.
pub const LAYERS: usize = 4;

/// Red, green and blue.
pub type Color = [u8; 3];

/// A colour for each [`TimeOfDay`].
pub type ByTime = [Color; TIMES];

/// The times of the day for which a weather has a colour, in the order of the record: claim C1 of
/// `specs/weather/weather-climate-and-day.md`. The number of one is its place in [`ByTime`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeOfDay {
    /// The sun rises.
    Sunrise,
    /// By day.
    Day,
    /// The sun sets.
    Sunset,
    /// By night.
    Night,
    /// The middle of the day.
    Noon,
    /// The middle of the night.
    Midnight,
}

/// What a colour is for, in the order of the record: claim C1 there. The number of one is its place in
/// [`Weather::colors`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorKind {
    /// The sky above.
    SkyAbove,
    /// The fog.
    Fog,
    /// Nothing by the page of the record. A page of an extender calls it the lower clouds, claim C7 of
    /// `specs/script/jip-textures-water-weather-worldspace.md`.
    CloudsBelow,
    /// The light around.
    Around,
    /// The light of the sun.
    Sunlight,
    /// The sun itself.
    Sun,
    /// The stars.
    Stars,
    /// The sky below.
    SkyBelow,
    /// The horizon.
    Horizon,
    /// Nothing by the page of the record, and by that of the extender the upper clouds.
    CloudsAbove,
}

/// The class of a weather, one bit each: claim C3 there. A weather can have none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Class {
    /// Fine weather.
    Pleasant = 1,
    /// Clouds.
    Cloudy = 2,
    /// Rain.
    Rainy = 4,
    /// Snow.
    Snow = 8,
}

/// A layer of clouds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Clouds {
    /// The path of the picture as the record has it. Without one there is no such layer.
    pub picture: Option<Arc<str>>,
    /// How fast it moves, as the record has it. The page of the record divides it by 2550.
    pub speed: u8,
    /// Its colours.
    pub colors: ByTime,
}

/// The fog of a day or of a night.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Fog {
    /// Where it begins.
    pub near: f32,
    /// Where it hides everything.
    pub far: f32,
    /// How it grows between them.
    pub power: f32,
}

/// When something begins to come and when it has gone, as the record has it. No page says in which unit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fades {
    /// When it begins, while the weather comes.
    pub begins: u8,
    /// When it is gone, while the weather goes.
    pub ends: u8,
}

/// The kind of a sound of a weather: claim C4 there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SoundKind {
    /// No kind of its own.
    #[default]
    Plain,
    /// Of what falls.
    Falling,
    /// Of the wind.
    Wind,
    /// Of thunder.
    Thunder,
}

impl SoundKind {
    const ALL: [Self; 4] = [Self::Plain, Self::Falling, Self::Wind, Self::Thunder];

    /// A number that no page names counts as none of the kinds.
    fn of(number: i64) -> Self {
        let found = Self::ALL.iter().find(|kind| **kind as i64 == number);
        found.copied().unwrap_or_default()
    }
}

/// What a plugin says about a weather, or a script that changed it. The claims are C1 to C5 of
/// `specs/weather/weather-climate-and-day.md`.
///
/// The record itself says for how many times of the day it has colours, four or six. A form always has six: with four the
/// day stands for noon and the night for midnight. So whoever draws a weather never asks from which game it is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Weather {
    /// The colours, by [`ColorKind`].
    pub colors: [ByTime; KINDS],
    /// The clouds.
    pub clouds: [Clouds; LAYERS],
    /// The fog by day.
    pub fog_by_day: Fog,
    /// The fog by night.
    pub fog_by_night: Fog,
    /// The speed of the wind, from 0 to 255.
    pub wind: u8,
    /// How fast it comes. See [`Weather::ticks_to_come`].
    pub change: u8,
    /// The glare of the sun.
    pub sun_glare: u8,
    /// The harm that the sun does. No page says what it is.
    pub sun_harm: u8,
    /// When rain or snow comes and goes.
    pub falling: Fades,
    /// When lightning comes and goes.
    pub lightning: Fades,
    /// How often lightning comes.
    pub lightning_often: u8,
    /// The colour of lightning.
    pub lightning_color: Color,
    /// The bits of [`Class`].
    pub class: u8,
    /// The path of the model of what falls, as the record has it.
    pub falls: Option<Arc<str>>,
    /// The modifier of the image space for each time of the day.
    pub screens: [Option<FormId>; TIMES],
    /// The sounds, each with its kind.
    pub sounds: Vec<(FormId, SoundKind)>,
}

impl Weather {
    /// The longest that a weather takes to come, in real seconds: claim C18 there.
    pub(crate) const LONGEST: u32 = 30;

    /// Whether it is of this class.
    #[must_use]
    pub const fn is(&self, class: Class) -> bool {
        self.class & class as u8 != 0
    }

    /// How many ticks it takes to come, when a real second has so many: the longest time divided by its number.
    /// `[hypothesis]`: claim C19 there.
    #[must_use]
    pub fn ticks_to_come(&self, per_second: u32) -> u32 {
        let longest = Self::LONGEST.saturating_mul(per_second);
        longest.div_ceil(u32::from(self.change.max(1)))
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add_changeable::<Weather>();
}

const COLORS: [u8; 4] = *b"NAM0";
const CLOUD_COLORS: [u8; 4] = *b"PNAM";
const CLOUD_SPEEDS: [u8; 4] = *b"ONAM";
const PICTURES: [[u8; 4]; LAYERS] = [*b"DNAM", *b"CNAM", *b"ANAM", *b"BNAM"];
const FOG: [u8; 4] = *b"FNAM";
const DATA: [u8; 4] = *b"DATA";
const SOUND: [u8; 4] = *b"SNAM";

impl Form for Weather {
    const KIND: FormKind = FormKind::new(*b"WTHR");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let (colors, times) = rows(COLORS, &items(Some(record.need(COLORS)?)))?;
        let mut clouds: [Clouds; LAYERS] = Default::default();
        // A record without colours of clouds has no clouds that anybody could see.
        let of_clouds = record.value(CLOUD_COLORS)?;
        let of_clouds: [ByTime; LAYERS] = match of_clouds {
            Some(all) => rows(CLOUD_COLORS, &items(Some(all)))?.0,
            None => Default::default(),
        };
        let speeds = items(record.value(CLOUD_SPEEDS)?);
        for (at, layer) in clouds.iter_mut().enumerate() {
            layer.picture = path(record, PICTURES[at])?;
            layer.colors = of_clouds[at];
            if let Some(Value::Unsigned(speed)) = speeds.get(at) {
                layer.speed = u8::try_from(*speed).unwrap_or(u8::MAX);
            }
        }
        let fog = record.need(FOG)?;
        let fog = |near, far, power| {
            Ok(Fog {
                near: fraction(FOG, &fog, near)?,
                far: fraction(FOG, &fog, far)?,
                power: fraction(FOG, &fog, power)?,
            })
        };
        let data = record.need(DATA)?;
        let number = |field| byte(DATA, &data, field);
        let mut sounds = Vec::new();
        for part in record.subrecords().iter().filter(|part| part.sig == SOUND) {
            let sound = record.decode(part)?;
            if let Some(named) = form_in(record, SOUND, &sound, "sound")? {
                sounds.push((named, SoundKind::of(whole(SOUND, &sound, "type")?)));
            }
        }
        let mut screens = [None; TIMES];
        for (time, screen) in (0..).zip(&mut screens) {
            *screen = form(record, [time, b'I', b'A', b'D'])?;
        }
        if times == FEWER {
            screens = with_noon(&screens[..FEWER], screens);
        }
        Ok(Self {
            colors,
            clouds,
            fog_by_day: fog("day_near", "day_far", "day_power")?,
            fog_by_night: fog("night_near", "night_far", "night_power")?,
            wind: number("wind_speed")?,
            change: number("trans_delta")?,
            sun_glare: number("sun_glare")?,
            sun_harm: number("sun_damage")?,
            falling: Fades {
                begins: number("precipitation_begin_fade_in")?,
                ends: number("precipitation_end_fade_out")?,
            },
            lightning: Fades {
                begins: number("lightning_begin_fade_in")?,
                ends: number("lightning_end_fade_out")?,
            },
            lightning_often: number("lightning_frequency")?,
            lightning_color: bytes(&items(data.field("lightning_color").cloned())),
            class: number("flags")?,
            falls: path(record, *b"MODL")?,
            screens,
            sounds,
        })
    }
}

/// How many times of the day a weather of Fallout 3 has: claim C1.
const FEWER: usize = 4;

/// The first four of six, with that of the day for noon and that of the night for midnight: claim C2.
fn with_noon<T: Copy>(four: &[T], mut six: [T; TIMES]) -> [T; TIMES] {
    six[..FEWER].copy_from_slice(four);
    six[TimeOfDay::Noon as usize] = four[TimeOfDay::Day as usize];
    six[TimeOfDay::Midnight as usize] = four[TimeOfDay::Night as usize];
    six
}

/// The rows of colours in `values`, and for how many times of the day the record has one in each row.
fn rows<const ROWS: usize>(
    name: [u8; 4],
    values: &[Value],
) -> Result<([ByTime; ROWS], usize), FormError> {
    let colors: Vec<Color> = values.iter().map(color).collect();
    let times = [FEWER, TIMES]
        .into_iter()
        .find(|times| times * ROWS == colors.len());
    let times = times.ok_or_else(|| {
        let count = colors.len();
        wrong(
            name,
            format!("has {count} colours, which are neither 4 nor 6 in each of its {ROWS} rows"),
        )
    })?;
    let mut rows = [ByTime::default(); ROWS];
    for (row, colors) in rows.iter_mut().zip(colors.chunks_exact(times)) {
        *row = match <ByTime>::try_from(colors) {
            Ok(all) => all,
            Err(_) => with_noon(colors, ByTime::default()),
        };
    }
    Ok((rows, times))
}

fn color(value: &Value) -> Color {
    let part = |field| value.field(field).cloned().unwrap_or(Value::Unsigned(0));
    bytes(&["red", "green", "blue"].map(part))
}

fn bytes(parts: &[Value]) -> Color {
    let mut color = Color::default();
    for (to, part) in color.iter_mut().zip(parts) {
        if let Value::Unsigned(number) = part {
            *to = u8::try_from(*number).unwrap_or(u8::MAX);
        }
    }
    color
}

fn walk_colors(by: &mut dyn Walker, rows: &mut [ByTime]) {
    for part in rows.as_flattened_mut().as_flattened_mut() {
        by.byte(part);
    }
}

impl Walk for Weather {
    fn walk(&mut self, by: &mut dyn Walker) {
        walk_colors(by, &mut self.colors);
        for clouds in &mut self.clouds {
            maybe_text(by, &mut clouds.picture);
            by.byte(&mut clouds.speed);
            walk_colors(by, std::slice::from_mut(&mut clouds.colors));
        }
        for fog in [&mut self.fog_by_day, &mut self.fog_by_night] {
            for number in [&mut fog.near, &mut fog.far, &mut fog.power] {
                by.fraction(number);
            }
        }
        for number in [
            &mut self.wind,
            &mut self.change,
            &mut self.sun_glare,
            &mut self.sun_harm,
            &mut self.falling.begins,
            &mut self.falling.ends,
            &mut self.lightning.begins,
            &mut self.lightning.ends,
            &mut self.lightning_often,
            &mut self.class,
        ] {
            by.byte(number);
        }
        for part in &mut self.lightning_color {
            by.byte(part);
        }
        maybe_text(by, &mut self.falls);
        for screen in &mut self.screens {
            maybe_form(by, screen);
        }
        let mut sounds: Vec<_> = self.sounds.drain(..).map(Some).collect();
        list(by, &mut sounds, |by, sound| {
            let (mut named, kind) = sound.unwrap_or((FormId::MAX, SoundKind::Plain));
            let mut number = kind as u8;
            by.form(&mut named);
            by.byte(&mut number);
            *sound = Some((named, SoundKind::of(number.into())));
        });
        self.sounds = sounds.into_iter().flatten().collect();
    }
}

impl HashState for Weather {
    fn hash_state(&self, hash: &mut StateHash) {
        walk::hash(self, hash);
    }
}

impl ChangeableForm for Weather {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        walk::write(self, *keys, out)
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        walk::read(input, *keys)
    }
}
