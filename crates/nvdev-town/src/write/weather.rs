// SPDX-License-Identifier: GPL-3.0-only

//! The five weathers of the views, the climate that begins with the clear one, and the light of the rooms.
//!
//! What each number of a record means says `specs/weather/weather-climate-and-day.md`. The colours are ours: those of a high
//! desert, with a warm horizon because of the dust in the air.

use nvdata_testkit::plugin_file::RecordSpec;

use super::units::UNITS;
use crate::map::Weather;

/// The colours of a weather at one time: the sky above, below and at the horizon, the fog, the light around, the sunlight and
/// the clouds.
#[derive(Debug, Clone, Copy)]
struct Look {
    above: [u8; 3],
    below: [u8; 3],
    horizon: [u8; 3],
    fog: [u8; 3],
    around: [u8; 3],
    sunlight: [u8; 3],
    clouds: [u8; 3],
}

const DAY: Look = Look {
    above: [58, 104, 168],
    below: [128, 164, 200],
    horizon: [206, 206, 194],
    fog: [196, 198, 190],
    around: [122, 126, 130],
    sunlight: [255, 240, 214],
    clouds: [246, 244, 238],
};
const DAWN: Look = Look {
    above: [58, 78, 122],
    below: [152, 134, 142],
    horizon: [244, 178, 118],
    fog: [204, 166, 138],
    around: [108, 100, 108],
    sunlight: [255, 188, 124],
    clouds: [240, 186, 150],
};
const DUSK: Look = Look {
    above: [48, 62, 108],
    below: [146, 114, 124],
    horizon: [250, 158, 88],
    fog: [190, 140, 112],
    around: [106, 96, 108],
    sunlight: [255, 164, 96],
    clouds: [238, 160, 118],
};
const NIGHT: Look = Look {
    above: [8, 12, 24],
    below: [14, 20, 36],
    horizon: [26, 32, 48],
    fog: [18, 22, 34],
    // The engine lights the night from this alone, and one has to see where one goes.
    around: [48, 60, 84],
    sunlight: [52, 64, 92],
    clouds: [28, 34, 50],
};

/// A part of the way from one colour to another.
fn mixed(one: [u8; 3], other: [u8; 3], part: f32) -> [u8; 3] {
    [0, 1, 2].map(|n| {
        let mixed = f32::from(one[n]) * (1.0 - part) + f32::from(other[n]) * part;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it lies between two bytes"
        )]
        let mixed = mixed.round() as u8;
        mixed
    })
}

impl Look {
    /// Every colour of the sky goes to this one, as far as its part says, and the sun gets weaker.
    fn covered(self, by: [u8; 3], part: f32, sun: f32) -> Self {
        // By night a cover is as dark as the night.
        let light = f32::from(self.horizon[1]) / 206.0;
        let by = mixed([0; 3], by, light.min(1.0));
        Self {
            above: mixed(self.above, by, part),
            below: mixed(self.below, by, part),
            horizon: mixed(self.horizon, by, part),
            fog: mixed(self.fog, by, part),
            around: mixed(self.around, by, part * 0.35),
            sunlight: mixed([0; 3], self.sunlight, sun),
            clouds: mixed(self.clouds, by, part),
        }
    }
}

/// What makes a weather another one than the clear one.
struct Kind {
    cover: [u8; 3],
    part: f32,
    sun: f32,
    /// Where the fog begins and where it hides everything by day, in metres, and how it grows.
    fog: [f32; 3],
    /// From 0 to 255.
    wind: u8,
    class: u8,
}

const fn kind(weather: Weather) -> Kind {
    match weather {
        Weather::Clear => Kind {
            cover: [200, 200, 192],
            part: 0.0,
            sun: 1.0,
            fog: [40.0, 1500.0, 0.8],
            wind: 24,
            class: 1,
        },
        Weather::Haze => Kind {
            cover: [222, 208, 184],
            part: 0.45,
            sun: 0.85,
            fog: [12.0, 620.0, 0.7],
            wind: 14,
            class: 1,
        },
        Weather::Overcast => Kind {
            cover: [158, 162, 166],
            part: 0.85,
            sun: 0.28,
            fog: [25.0, 900.0, 0.8],
            wind: 40,
            class: 2,
        },
        Weather::Dust => Kind {
            cover: [204, 164, 114],
            part: 0.8,
            sun: 0.5,
            fog: [2.0, 210.0, 0.6],
            wind: 140,
            class: 2,
        },
        Weather::Rain => Kind {
            cover: [112, 120, 128],
            part: 0.9,
            sun: 0.15,
            fog: [8.0, 420.0, 0.7],
            wind: 90,
            class: 4,
        },
    }
}

/// The word of a weather in the file of the views, and in the name of its record.
pub(super) const fn word(weather: Weather) -> &'static str {
    match weather {
        Weather::Clear => "clear",
        Weather::Haze => "haze",
        Weather::Overcast => "overcast",
        Weather::Dust => "dust",
        Weather::Rain => "rain",
    }
}

pub(super) const ALL: [Weather; 5] = [
    Weather::Clear,
    Weather::Haze,
    Weather::Overcast,
    Weather::Dust,
    Weather::Rain,
];

fn colours(rows: &[[[u8; 3]; 6]]) -> Vec<u8> {
    let all = rows.iter().flatten();
    all.flat_map(|[red, green, blue]| [*red, *green, *blue, 0])
        .collect()
}

/// The record of a weather.
pub(super) fn record(id: u32, weather: Weather) -> RecordSpec {
    let kind = kind(weather);
    // The times in their order: sunrise, day, sunset, night, noon and midnight.
    let looks = [DAWN, DAY, DUSK, NIGHT, DAY, NIGHT];
    let looks = looks.map(|look| look.covered(kind.cover, kind.part, kind.sun));
    let of = |colour: fn(&Look) -> [u8; 3]| [0, 1, 2, 3, 4, 5].map(|n| colour(&looks[n]));
    let sun = [
        [255, 200, 140],
        [255, 250, 236],
        [255, 170, 96],
        [0; 3],
        [255, 252, 242],
        [0; 3],
    ];
    let stars = [
        [40, 40, 48],
        [0; 3],
        [34, 34, 44],
        [220, 224, 236],
        [0; 3],
        [235, 238, 246],
    ];
    let stars = stars.map(|star| mixed(star, [0; 3], kind.part));
    let rows = [
        of(|look| look.above),
        of(|look| look.fog),
        of(|look| look.clouds),
        of(|look| look.around),
        of(|look| look.sunlight),
        sun.map(|sun| mixed(sun, [0; 3], (kind.part * 1.1).min(1.0))),
        stars,
        of(|look| look.below),
        of(|look| look.horizon),
        of(|look| look.clouds),
    ];
    let [near, far, power] = kind.fog;
    let fog = [
        near * UNITS,
        far * UNITS,
        near * 0.6 * UNITS,
        far * 0.7 * UNITS,
        power,
        power,
    ];
    let glare = if kind.part < 0.5 { 180 } else { 0 };
    let name = format!("TownWeather{}\0", capital(word(weather)));
    RecordSpec::new(b"WTHR", id)
        .sub(b"EDID", name.as_bytes())
        .sub(b"FNAM", &fog.map(f32::to_le_bytes).concat())
        .sub(b"NAM0", &colours(&rows))
        .sub(b"PNAM", &colours(&[of(|look| look.clouds); 4]))
        .sub(
            b"DATA",
            &[
                kind.wind, 0, 0, 40, glare, 0, 0, 0, 0, 0, 0, kind.class, 0, 0, 0,
            ],
        )
}

fn capital(word: &str) -> String {
    let (first, rest) = word.split_at(1);
    first.to_ascii_uppercase() + rest
}

/// The climate: the clear weather comes most often, and a day is as long as in May.
pub(super) fn climate(id: u32, weathers: [u32; 5]) -> RecordSpec {
    let chances = [50_i32, 25, 12, 6, 7];
    let all = weathers
        .into_iter()
        .zip(chances)
        .flat_map(|(weather, chance)| {
            [weather.to_le_bytes(), chance.to_le_bytes(), [0; 4]].concat()
        });
    RecordSpec::new(b"CLMT", id)
        .sub(b"EDID", b"TownClimate\0")
        .sub(b"WLST", &all.collect::<Vec<_>>())
        // The morning is from ten past four to twenty to six and the evening from ten to six to twenty past seven, around the
        // sun of 10 May, in steps of ten minutes.
        .sub(b"TNAM", &[25, 34, 107, 116, 20, 3])
}

/// The light of a room: a little of it comes from everywhere, as through a dusty window, and there is no fog to speak of.
pub(super) fn of_a_room() -> Vec<u8> {
    let colours = [[46, 42, 38, 0], [58, 52, 42, 0], [40, 36, 32, 0]];
    let fog = [4.0 * UNITS, 60.0 * UNITS].map(f32::to_le_bytes).concat();
    let turns = [30_i32, 40].map(i32::to_le_bytes).concat();
    let rest = [1.0_f32, 200.0 * UNITS, 1.0].map(f32::to_le_bytes).concat();
    [colours.concat(), fog, turns, rest].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_covered_sky_hides_the_sun_and_the_stars() {
        let of = |weather, sig: &[u8; 4]| {
            let record = record(1, weather);
            let found = record.subs.into_iter().find(|sub| sub.sig == *sig);
            found.expect("a weather has it").data
        };
        let [clear, rain] = [Weather::Clear, Weather::Rain].map(|weather| of(weather, b"NAM0"));
        assert_eq!([clear.len(), of(Weather::Dust, b"PNAM").len()], [240, 96]);
        // The sun is the sixth row, and the day is its second time.
        let sun = (5 * 6 + 1) * 4;
        assert_eq!(clear[sun..sun + 3], [255, 250, 236]);
        assert!(rain[sun] < 10);
        let day_ends = |weather| {
            let fog = of(weather, b"FNAM");
            f32::from_le_bytes(fog[4..8].try_into().unwrap())
        };
        assert!(day_ends(Weather::Dust) < 0.2 * day_ends(Weather::Clear));
    }
}
