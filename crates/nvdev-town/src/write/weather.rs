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
    // Under a full moon the sky at the horizon is the brightest part of the night, and the haze in front of the far
    // mountains stays well below it, so that no mountain glows before the sky.
    horizon: [36, 44, 64],
    fog: [10, 14, 24],
    // The engine lights the night from this alone, and one has to see where one goes.
    around: [48, 60, 84],
    sunlight: [52, 64, 92],
    clouds: [40, 48, 70],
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
        // The clear weather lets its fog end at several kilometres, so that the far mountains of the desert stay visible
        // in haze by day; a dusty weather keeps the short one.
        Weather::Clear => Kind {
            cover: [200, 200, 192],
            part: 0.0,
            sun: 1.0,
            fog: [40.0, 6000.0, 0.8],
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
        // sun of 4 May, in steps of ten minutes.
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

    /// The far mountains in the fog of the clear weather, worked out from the numbers of the record and of the pieces
    /// of the desert, without a picture. At morning, noon, evening and 22 o'clock every peak of the far ranges has the
    /// fog before it and is not hidden by it, and the peaks are darker than the sky at the horizon behind them and
    /// than the near cliffs: no far mountain glows before the sky.
    ///
    /// Each thing's own numbers are its colour here: the sky's from the record, and the mountains' and the cliffs' from
    /// their tints, as the tests of the kits treat a tint. The fog mixes the numbers of a colour and of its own by the
    /// share before the thing, as `fog.wesl` of the engine does; the share is its curve over the distance from the middle
    /// of the town. The day numbers of the fog count from sunrise to sunset and the night numbers at 22 o'clock, as
    /// the engine blends the two by the height of the sun. The cliffs are taken with the model that is drawn at their
    /// distance. What this cannot say is what the light does to each colour: that is a picture, drawn on a machine
    /// with a graphics driver.
    #[allow(
        clippy::too_many_lines,
        reason = "one check of the numbers of the fog against the pieces"
    )]
    #[test]
    fn the_far_mountains_are_darker_than_the_sky_at_the_horizon() {
        use crate::kit::With;
        use crate::tools::real;
        use crate::write::{Put, Town, Turn};

        let record = record(1, Weather::Clear);
        let sub = |sig: &[u8; 4]| {
            record
                .subs
                .iter()
                .find(|sub| sub.sig == *sig)
                .expect("a weather has it")
                .data
                .clone()
        };
        // The fog: where it begins and where it hides everything, by day and by night, in metres, and how it grows.
        let fnam = sub(b"FNAM");
        let number =
            |n: usize| f32::from_le_bytes(fnam[n * 4..n * 4 + 4].try_into().expect("four bytes"));
        let metre = |n: f32| n / UNITS;
        // The colours: ten rows of six times. The horizon is the ninth row. Morning is the sunrise, the first time;
        // noon the fifth, evening the sunset, the third, and 22 the night, the fourth.
        let nam0 = sub(b"NAM0");
        let colour = |row: usize, time: usize| -> [f32; 3] {
            let at = (row * 6 + time) * 4;
            [nam0[at], nam0[at + 1], nam0[at + 2]].map(f32::from)
        };
        let brightness = |c: [f32; 3]| (c[0] + c[1] + c[2]) / 3.0;
        let mixed = |one: [f32; 3], other: [f32; 3], share: f32| -> [f32; 3] {
            [0, 1, 2].map(|n| one[n] + (other[n] - one[n]) * share)
        };
        let share = |away: f32, near: f32, far: f32, power: f32| {
            ((away - near) / (far - near).max(1e-6))
                .clamp(0.0, 1.0)
                .powf(power)
        };
        let mean = |all: &[f32]| all.iter().sum::<f32>() / real(all.len());

        let kit = crate::kits::desert::kit();
        let map = crate::map::Map::tamarisk();
        let mut town = Town::new(map.clone());
        kit.place(&map, &mut town);
        let pieces = kit.pieces(&With::plain());
        // The eye is in the middle of the town, at the height of a standing person.
        let eye = [0.0_f32, 1.7, 0.0];
        let world = |put: &Put, at: [f32; 3]| -> [f32; 3] {
            let turned = Turn::new(put.turn).of(at.map(|n| n * put.scale));
            [0, 1, 2].map(|n| put.at[n] + turned[n])
        };
        let away = |at: [f32; 3]| {
            let d = [0, 1, 2].map(|n| at[n] - eye[n]);
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        };

        // The far ranges are the second part of the beyond piece: the plain, the ranges and the coarse land.
        let beyond = pieces
            .iter()
            .find(|piece| piece.name.piece == "beyond")
            .expect("the desert has a beyond piece");
        let [_, ranges, _] = &beyond.near[..] else {
            panic!("the plain, the ranges and the coarse land");
        };
        let put = town
            .puts()
            .iter()
            .find(|put| put.piece.piece == "beyond")
            .expect("the beyond is put in the desert");
        // The near cliffs, with the model that is drawn at their distance: up to 60 metres the near one, beyond it the far.
        let cliffs: Vec<(&Put, &crate::kit::Part)> = town
            .puts()
            .iter()
            .filter(|put| put.piece.piece.starts_with("cliff_"))
            .flat_map(|put| {
                let piece = pieces
                    .iter()
                    .find(|piece| piece.name == put.piece)
                    .expect("a cliff is a piece of the desert");
                let parts: &[crate::kit::Part] =
                    if away(world(put, [0.0; 3])) >= 60.0 && !piece.far.is_empty() {
                        &piece.far
                    } else {
                        &piece.near
                    };
                parts.iter().map(move |part| (put, part))
            })
            .collect();
        assert!(!cliffs.is_empty(), "the desert has cliffs");

        // The day takes the first two numbers of the fog and its power, the night the next two and the last.
        for (word, time, near, far, power) in [
            ("morning", 0, metre(number(0)), metre(number(1)), number(4)),
            ("noon", 4, metre(number(0)), metre(number(1)), number(4)),
            ("evening", 2, metre(number(0)), metre(number(1)), number(4)),
            ("22", 3, metre(number(2)), metre(number(3)), number(5)),
        ] {
            let fog = colour(1, time);
            let horizon = brightness(colour(8, time));
            let mut peaks = Vec::new();
            let mut shares = Vec::new();
            for (at, tint) in ranges.at.iter().zip(&ranges.tint) {
                if at[1] <= 60.0 {
                    continue;
                }
                let d = away(world(put, *at));
                let before = share(d, near, far, power);
                let own = [tint[0], tint[1], tint[2]].map(f32::from);
                peaks.push(brightness(mixed(own, fog, before)));
                shares.push(before);
            }
            assert!(peaks.len() > 300, "{word}: {} peaks", peaks.len());
            // The fog lies over every peak, and does not hide it: with an end of 1500 metres the noon share was 1.
            for before in &shares {
                assert!(
                    *before > 0.0 && *before < 1.0,
                    "{word}: a share of {before} before a peak"
                );
            }
            let drawn: Vec<f32> = cliffs
                .iter()
                .flat_map(|(put, part)| {
                    part.at.iter().zip(&part.tint).map(move |(at, tint)| {
                        let d = away(world(put, *at));
                        let own = [tint[0], tint[1], tint[2]].map(f32::from);
                        brightness(mixed(own, fog, share(d, near, far, power)))
                    })
                })
                .collect();
            let mountains = mean(&peaks);
            let near_cliffs = mean(&drawn);
            // Darker than the sky at the horizon behind them and than the near cliffs, with a margin that a change
            // of the fog would eat.
            assert!(
                mountains < horizon - 10.0 && mountains < near_cliffs - 10.0,
                "{word}: horizon {horizon:.1}, mountains {mountains:.1}, cliffs {near_cliffs:.1}"
            );
        }
    }
}
