// SPDX-License-Identifier: GPL-3.0-only
//! The trend picture of a track: how much of what is known today was built, tested and proven on each day.
//!
//! The height is every feature of today, also for the days before, so a feature that is added lowers the whole line
//! evenly and never makes a day look worse than the one before it. What was not known on a day was not built either.

use crate::date::Date;
use crate::history::{DayCounts, History};
use crate::palette::Theme;
use crate::picture::{self, PAD, Text, WIDTH, document, mark, text};
use crate::progress::TrackRow;
use crate::stage::Stage;
use std::fmt::Write as _;

/// With fewer days than this there is nothing to see yet.
const LEAST_DAYS: usize = 3;
/// The edges of the plot. The scale stands on its left, the last number on its right.
const LEFT: usize = PAD + 52;
const RIGHT: usize = WIDTH - PAD - 76;
const TOP: usize = 62;
const BOTTOM: usize = TOP + 160;
/// The lines of the scale, in percent.
const SCALE: [usize; 5] = [0, 25, 50, 75, 100];

/// In a narrow window the picture is drawn small, so its words are larger there and those with less to say are gone.
const NARROW: &str = "  <style>@media (max-width: 520px) { text { font-size: 21px } .less { display: none } }</style>\n";

/// A length in tenths of a pixel.
fn tenths(n: usize) -> String {
    if n.is_multiple_of(10) {
        (n / 10).to_string()
    } else {
        format!("{}.{}", n / 10, n % 10)
    }
}

/// The days of a track, from the first on which it had a feature.
fn points(h: &History, id: &str) -> Vec<(Date, DayCounts)> {
    h.days()
        .iter()
        .map(|d| (d.date, d.tracks.get(id).copied()))
        .skip_while(|(_, c)| c.is_none_or(|c| c.from(Stage::NotBuilt) == 0))
        .map(|(date, c)| (date, c.unwrap_or_default()))
        .collect()
}

/// The line through the share of `total` that is in `stage` or further on each day, straight from one day to the next.
fn line(days: &[(Date, DayCounts)], stage: Stage, total: usize) -> String {
    let (Some(first), Some(last)) = (days.first(), days.last()) else {
        return String::new();
    };
    let span = (last.0.number() - first.0.number()).max(1);
    let mut path = String::new();
    for (i, (date, c)) in days.iter().enumerate() {
        // Features can leave the total, so a day may have had more than there are today.
        let share = c.from(stage).min(total) * (BOTTOM - TOP) * 10 / total;
        let x = LEFT * 10 + (date.number() - first.0.number()) * (RIGHT - LEFT) * 10 / span;
        let to = if i == 0 { 'M' } else { 'L' };
        let _ = write!(path, "{to}{} {}", tenths(x), tenths(BOTTOM * 10 - share));
    }
    path
}

/// The picture, or none for a track that has no feature, or too few days to see a change.
#[must_use]
pub fn trend(theme: Theme, track: &TrackRow, history: &History) -> Option<String> {
    let days = points(history, &track.id);
    let (first, last) = (*days.first()?, *days.last()?);
    let total = track.counts.total;
    let percent = track.counts.percent()?;
    if days.len() < LEAST_DAYS {
        return None;
    }
    let mut body = String::from(NARROW);
    let name = Text {
        x: PAD,
        y: 36,
        size: 15,
        weight: 600,
        anchor: "start",
        fill: theme.text(),
    };
    text(&mut body, &name, &format!("{} over time", track.title));
    let quiet = Text {
        size: 12,
        weight: 400,
        fill: theme.quiet(),
        ..name
    };
    let stages = [Stage::Built, Stage::Tested, Stage::Proven];
    body.push_str("  <g class=\"less\">\n");
    for (i, stage) in stages.into_iter().enumerate() {
        let x = RIGHT - 60 - i * 78;
        mark(&mut body, theme, stage, x, 36);
        text(&mut body, &Text { x: x + 16, ..quiet }, stage.name());
    }
    body.push_str("  </g>\n");
    // Each area covers the lower part of the one before it.
    for stage in stages {
        let _ = writeln!(
            body,
            "  <path d=\"{}V{BOTTOM}H{LEFT}Z\" fill=\"{}\"/>",
            line(&days, stage, total),
            theme.stage(stage)
        );
    }
    for share in SCALE {
        let y = BOTTOM - share * (BOTTOM - TOP) / 100;
        let _ = writeln!(
            body,
            "  <path d=\"M{LEFT} {y}.5H{RIGHT}\" stroke=\"{}\" stroke-opacity=\"0.25\"/>",
            theme.quiet()
        );
        let at = Text {
            x: LEFT - 10,
            y: y + 5,
            anchor: "end",
            ..quiet
        };
        text(&mut body, &at, &format!("{share}%"));
    }
    let end = BOTTOM - track.counts.usable * (BOTTOM - TOP) / total;
    let now = Text {
        x: RIGHT + 14,
        y: end + 6,
        size: 18,
        ..name
    };
    text(&mut body, &now, &format!("{percent}%"));
    let y = BOTTOM + 24;
    text(
        &mut body,
        &Text {
            x: LEFT,
            y,
            ..quiet
        },
        &first.0.words(),
    );
    let to = Text {
        x: RIGHT,
        y,
        anchor: "end",
        ..quiet
    };
    text(&mut body, &to, &last.0.words());
    let description = format!(
        "{} {} On {}, {} of these {total} were built.",
        last.0.words(),
        picture::describe(&track.title, &track.counts),
        first.0.words(),
        first.1.from(Stage::Built).min(total)
    );
    let title = format!("{}: how many features were built over time", track.title);
    Some(document(
        theme,
        (WIDTH, y + 24),
        &title,
        &description,
        &body,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::Day;
    use crate::history::tests::day;
    use crate::own::{covers, ids};
    use crate::stage::{StageCounts, counts};

    fn track(c: StageCounts) -> TrackRow {
        TrackRow {
            id: "raul".into(),
            title: "Raul".into(),
            summary: None,
            counts: c,
            catalogues: Vec::new(),
            empty_catalogues: Vec::new(),
            capabilities: Vec::new(),
        }
    }

    fn history(days: &[(&str, [usize; 4])]) -> History {
        let days: Vec<Day> = days
            .iter()
            .map(|(date, [not_built, built, tested, proven])| Day {
                date: day(date),
                results: true,
                tracks: [(
                    "raul".to_string(),
                    DayCounts {
                        not_built: *not_built,
                        built: *built,
                        tested: *tested,
                        proven: *proven,
                    },
                )]
                .into(),
            })
            .collect();
        let text = serde_json::json!({"schema": crate::history::SCHEMA, "days": days});
        crate::history::parse(&text.to_string()).unwrap()
    }

    /// The areas of built, tested and proven, each from its first day.
    fn areas(svg: &str) -> Vec<&str> {
        svg.split("<path d=\"")
            .skip(1)
            .map(|p| &p[..p.find('"').unwrap()])
            .filter(|p| p.ends_with('Z'))
            .collect()
    }

    #[test]
    fn every_day_is_a_share_of_the_features_of_today() {
        covers(&[ids::pictures::trend::SHARE]);
        // Four features at first, eight now: the first day is drawn as 2 of 8, not as 2 of 4.
        let h = history(&[
            ("2026-12-01", [2, 1, 1, 0]),
            ("2026-12-04", [2, 1, 2, 1]),
            ("2026-12-05", [2, 2, 2, 2]),
        ]);
        let svg = trend(Theme::Light, &track(counts(2, 2, 2, 2)), &h).unwrap();
        // 160 px are the 8 features, and three of the four days between the dates come before the second.
        assert_eq!(
            areas(&svg),
            [
                "M76 182L484 142L620 102V222H76Z",
                "M76 202L484 162L620 142V222H76Z",
                "M76 222L484 202L620 182V222H76Z",
            ]
        );
        for words in ["75%</text>", ">1 December 2026<", ">5 December 2026<"] {
            assert!(svg.contains(words), "{words} in {svg}");
        }
        assert!(
            svg.contains("5 December 2026 Raul: 6 of 8.")
                && svg.contains("On 1 December 2026, 2 of these 8 were built."),
            "{svg}"
        );
    }

    #[test]
    fn the_last_number_stands_beside_the_end_of_the_line() {
        covers(&[ids::pictures::trend::SHARE]);
        let days = [
            ("2026-12-01", [1; 4]),
            ("2026-12-02", [1; 4]),
            ("2026-12-03", [1; 4]),
        ];
        for c in [counts(0, 0, 0, 9), counts(9, 0, 0, 1), counts(9, 0, 0, 0)] {
            let svg = trend(Theme::Dark, &track(c), &history(&days)).unwrap();
            let end = BOTTOM - c.usable * (BOTTOM - TOP) / c.total + 6;
            let last = format!("<text x=\"{}\" y=\"{end}\"", RIGHT + 14);
            let line = svg.lines().find(|l| l.contains(&last)).unwrap();
            let percent = format!(">{}%</text>", c.percent().unwrap());
            assert!(line.ends_with(&percent), "{line}");
        }
    }

    #[test]
    fn a_day_with_more_features_than_today_stays_in_the_picture() {
        covers(&[ids::pictures::trend::SHARE]);
        let h = history(&[
            ("2026-12-01", [0, 9, 0, 0]),
            ("2026-12-02", [1, 2, 0, 0]),
            ("2026-12-03", [1, 1, 0, 0]),
        ]);
        let svg = trend(Theme::Light, &track(counts(1, 1, 0, 0)), &h).unwrap();
        assert_eq!(areas(&svg)[0], "M76 62L348 62L620 142V222H76Z");
        assert!(svg.contains("2 of these 2 were built"), "{svg}");
    }

    #[test]
    fn a_track_without_a_feature_or_with_a_few_days_has_no_trend() {
        covers(&[ids::pictures::trend::DAYS]);
        let some = track(counts(1, 1, 0, 0));
        let mut days = Vec::new();
        for (n, day) in ["2026-12-01", "2026-12-24", "2026-12-25"]
            .iter()
            .enumerate()
        {
            assert_eq!(trend(Theme::Light, &some, &history(&days)), None, "{n}");
            days.push((*day, [1, 1, 0, 0]));
        }
        assert!(trend(Theme::Light, &some, &history(&days)).is_some());
        let none = track(counts(0, 0, 0, 0));
        assert_eq!(trend(Theme::Light, &none, &history(&days)), None);
    }

    #[test]
    fn a_track_starts_on_the_first_day_with_a_feature() {
        covers(&[ids::pictures::trend::DAYS]);
        let days = [
            ("2026-11-01", [0; 4]),
            ("2026-12-22", [2, 0, 0, 0]),
            ("2026-12-23", [1, 1, 0, 0]),
            ("2026-12-24", [0, 2, 0, 0]),
        ];
        let text = serde_json::to_string(&history(&days)).unwrap().replace(
            "\"days\":[",
            "\"days\":[{\"date\":\"2026-01-01\",\"results\":false,\"tracks\":{}},",
        );
        let h = crate::history::parse(&text).unwrap();
        let some = track(counts(0, 2, 0, 0));
        let svg = trend(Theme::Light, &some, &h).unwrap();
        assert!(
            !svg.contains("January") && !svg.contains("November"),
            "{svg}"
        );
        assert_eq!(areas(&svg)[0], "M76 222L348 142L620 62V222H76Z");
        // Two days with a feature are too few, however many were counted before the list was made.
        assert_eq!(trend(Theme::Light, &some, &history(&days[..3])), None);
    }

    #[test]
    fn the_stages_of_the_trend_have_their_names() {
        covers(&[ids::pictures::trend::SHARE]);
        let days = ["2026-12-01", "2026-12-02", "2026-12-03"].map(|d| (d, [1; 4]));
        let svg = trend(Theme::Light, &track(counts(1, 1, 1, 1)), &history(&days)).unwrap();
        for stage in [Stage::Proven, Stage::Tested, Stage::Built] {
            assert_eq!(svg.matches(&format!(">{}</text>", stage.name())).count(), 1);
            // The mark beside the name and the area.
            let fill = format!("fill=\"{}\"", Theme::Light.stage(stage));
            assert_eq!(svg.matches(&fill).count(), 2, "{stage:?}");
        }
    }
}
