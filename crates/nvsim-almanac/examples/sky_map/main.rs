// SPDX-License-Identifier: GPL-3.0-only

//! Draws the whole sky over a place as an SVG picture.
//!
//! `cargo run -p nvsim-almanac --example sky_map -- --place las-vegas --date 2281-10-19 --time 21:30 > sky.svg`
//!
//! The place is `washington`, `las-vegas`, or three numbers such as `52.09,5.12,1`: degrees north, degrees east and hours
//! from UTC. The time is the standard time of the place.

mod chart;
mod colours;
mod moon;
mod panel;

use std::process::ExitCode;

use nvsim_almanac::{Civil, Place};

/// What to draw.
struct Wanted {
    /// The name to write over the picture.
    name: String,
    place: Place,
    date: Civil,
}

/// The numbers of a text such as `2281-10-19`, when there are as many as wanted.
fn numbers<const N: usize>(text: &str, between: char) -> Option<[f64; N]> {
    let all: Vec<f64> = text
        .split(between)
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    all.try_into().ok()
}

fn place(text: &str) -> Option<(String, Place)> {
    match text {
        "washington" => Some(("Washington, D.C.".to_owned(), Place::WASHINGTON)),
        "las-vegas" => Some(("Las Vegas".to_owned(), Place::LAS_VEGAS)),
        _ => {
            let [latitude, longitude, hours_from_utc] = numbers(text, ',')?;
            let real =
                latitude.abs() <= 90.0 && longitude.abs() <= 180.0 && hours_from_utc.abs() <= 14.0;
            let place = Place {
                latitude,
                longitude,
                hours_from_utc,
            };
            real.then(|| ("The sky".to_owned(), place))
        }
    }
}

fn wanted(arguments: impl Iterator<Item = String>) -> Result<Wanted, String> {
    let (mut name, mut day, mut time) = (None, None, None);
    let mut arguments = arguments;
    while let Some(argument) = arguments.next() {
        let value = arguments
            .next()
            .ok_or_else(|| format!("{argument} needs a value"))?;
        match argument.as_str() {
            "--place" => name = Some(value),
            "--date" => day = Some(value),
            "--time" => time = Some(value),
            _ => return Err(format!("{argument} is not known")),
        }
    }
    let name = name.ok_or("--place is missing: washington, las-vegas, or 52.09,5.12,1")?;
    let (name, place) = place(&name).ok_or_else(|| format!("{name} is no place"))?;
    let day = day.ok_or("--date is missing, such as 2281-10-19")?;
    let time = time.ok_or("--time is missing, such as 21:30")?;
    let date = date(&day, &time).ok_or_else(|| format!("{day} {time} is no date and time"))?;
    Ok(Wanted { name, place, date })
}

fn date(day: &str, time: &str) -> Option<Civil> {
    let mut parts = day.splitn(3, '-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    let [hours, minutes] = numbers(time, ':')?;
    if !(0.0..60.0).contains(&minutes) {
        return None;
    }
    Civil::new(year, month, day, hours * 3600.0 + minutes * 60.0).ok()
}

fn main() -> ExitCode {
    let picture = wanted(std::env::args().skip(1))
        .and_then(|wanted| chart::picture(&wanted).map_err(|error| error.to_string()));
    match picture {
        Ok(picture) => {
            println!("{picture}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(words: &str) -> Result<Wanted, String> {
        wanted(words.split(' ').map(str::to_owned))
    }

    #[test]
    fn a_day_and_a_night_become_a_picture_without_a_broken_number() {
        for words in [
            "--place las-vegas --date 2281-10-19 --time 21:30",
            "--place washington --date 2277-08-17 --time 12:00",
            "--place washington --date 2277-08-17 --time 5:00",
            // In the far north the sun does not set, and south of the equator everything stands on its head.
            "--place 78.2,15.6,1 --date 2281-06-21 --time 0:00",
            "--place -90,0,0 --date 1901-01-01 --time 23:59",
        ] {
            let wanted = ask(words).expect("the words are right");
            let picture = chart::picture(&wanted).expect("a text can be written");
            assert!(
                !picture.contains("NaN") && !picture.contains("inf"),
                "{words}"
            );
            let count = |what: &str| picture.matches(what).count();
            assert_eq!(count("<g"), count("</g>"), "{words}");
            assert_eq!(count("<text"), count("</text>"), "{words}");
            assert!(picture.starts_with("<svg") && picture.ends_with("</svg>"));
        }
    }

    #[test]
    fn the_stars_are_there_by_night_only() {
        let circles = |words: &str| {
            let picture = chart::picture(&ask(words).expect("the words are right"));
            picture
                .expect("a text can be written")
                .matches("<circle")
                .count()
        };
        assert!(circles("--place las-vegas --date 2281-10-19 --time 23:30") > 2000);
        assert!(circles("--place las-vegas --date 2281-10-19 --time 12:00") < 100);
    }

    #[test]
    fn what_is_missing_or_wrong_is_named() {
        for (words, part) in [
            ("--place las-vegas --date 2281-10-19", "--time is missing"),
            ("--place nowhere --date 2281-10-19 --time 1:00", "nowhere"),
            ("--place 91,0,0 --date 2281-10-19 --time 1:00", "91,0,0"),
            (
                "--place las-vegas --date 2281-02-29 --time 1:00",
                "2281-02-29",
            ),
            ("--place las-vegas --date 2281-02-28 --time 1:75", "1:75"),
            ("--colour red", "--colour"),
            ("--place", "--place"),
        ] {
            let error = ask(words).err().expect("it is refused");
            assert!(error.contains(part), "{error}");
        }
    }
}
