// SPDX-License-Identifier: GPL-3.0-only
//! The trend picture of a track: how much of what is known today was built, tested and proven on each day.
//!
//! The height is every feature of today, also for the days before, so a feature that is added lowers the whole line
//! evenly and never makes a day look worse than the one before it. What was not known on a day was not built either.

use crate::date::Date;
use crate::history::{DayCounts, History};
use crate::palette::Theme;
use crate::picture::{self, Text, WIDTH, document, legend, n_of_m, text};
use crate::progress::TrackRow;
use crate::stage::Stage;
use std::fmt::Write as _;

/// The height of the plot, and where it starts under the name.
const HEIGHT: usize = 120;
const TOP: usize = 24;

/// A length in tenths of a pixel.
fn tenths(n: usize) -> String {
    if n.is_multiple_of(10) {
        (n / 10).to_string()
    } else {
        format!("{}.{}", n / 10, n % 10)
    }
}

/// The days of a track, from the first that has it.
fn points(h: &History, id: &str) -> Vec<(Date, DayCounts)> {
    h.days()
        .iter()
        .map(|d| (d.date, d.tracks.get(id).copied()))
        .skip_while(|(_, c)| c.is_none())
        .map(|(date, c)| (date, c.unwrap_or_default()))
        .collect()
}

/// The area from the bottom of the plot up to the share of `total` that is in `stage` or further. The counts of a day
/// hold until the next one, and those of the last day for that day.
fn area(days: &[(Date, DayCounts)], stage: Stage, total: usize) -> String {
    let bottom = (TOP + HEIGHT) * 10;
    let (Some(first), Some(last)) = (days.first(), days.last()) else {
        return String::new();
    };
    let span = last.0.number() - first.0.number() + 1;
    let mut path = format!("M0 {}", tenths(bottom));
    let mut at = bottom;
    for (date, c) in days {
        // Features can leave the total, so a day may have had more than there are today.
        let share = c.from(stage).min(total) * HEIGHT * 10 / total;
        let y = bottom - share;
        if y != at {
            let x = (date.number() - first.0.number()) * WIDTH * 10 / span;
            let _ = write!(path, "H{}V{}", tenths(x), tenths(y));
            at = y;
        }
    }
    let _ = write!(path, "H{WIDTH}V{}Z", tenths(bottom));
    path
}

/// The picture, or none for a track that has no feature or no day.
#[must_use]
pub fn trend(theme: Theme, track: &TrackRow, history: &History) -> Option<String> {
    let days = points(history, &track.id);
    let (first, last) = (*days.first()?, *days.last()?);
    let total = track.counts.total;
    if total == 0 {
        return None;
    }
    let mut body = String::new();
    let name = Text {
        x: 0,
        y: 16,
        size: 14,
        anchor: "start",
        fill: theme.text(),
    };
    text(&mut body, &name, &format!("{} over time", track.title));
    let count = Text {
        x: WIDTH,
        anchor: "end",
        ..name
    };
    text(&mut body, &count, &n_of_m(&track.counts));
    let _ = writeln!(
        body,
        "  <rect x=\"0\" y=\"{TOP}\" width=\"{WIDTH}\" height=\"{HEIGHT}\" fill=\"{}\"/>",
        theme.stage(Stage::NotBuilt)
    );
    // Each area covers the lower part of the one before it.
    for stage in [Stage::Built, Stage::Tested, Stage::Proven] {
        let _ = writeln!(
            body,
            "  <path d=\"{}\" fill=\"{}\"/>",
            area(&days, stage, total),
            theme.stage(stage)
        );
    }
    let y = TOP + HEIGHT + 16;
    let from = Text {
        x: 0,
        y,
        size: 12,
        anchor: "start",
        fill: theme.quiet(),
    };
    text(&mut body, &from, &first.0.words());
    let mut description = format!(
        "{} {}",
        last.0.words(),
        picture::describe(&track.title, &track.counts)
    );
    if days.len() > 1 {
        let to = Text {
            x: WIDTH,
            anchor: "end",
            ..from
        };
        text(&mut body, &to, &last.0.words());
        let _ = write!(
            description,
            " On {}, {} of these {total} were built.",
            first.0.words(),
            first.1.from(Stage::Built).min(total)
        );
    }
    legend(&mut body, theme, y + 24, None);
    let title = format!("{}: how many features were built over time", track.title);
    Some(document(y + 28, &title, &description, &body))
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

    fn areas(svg: &str) -> Vec<&str> {
        svg.split("<path d=\"")
            .skip(1)
            .map(|p| &p[..p.find('"').unwrap()])
            .collect()
    }

    #[test]
    fn every_day_is_a_share_of_the_features_of_today() {
        covers(&[ids::pictures::trend::SHARE]);
        // Four features at first, eight now: the first day is drawn as 2 of 8, not as 2 of 4.
        let h = history(&[("2026-12-01", [2, 1, 1, 0]), ("2026-12-04", [2, 2, 2, 2])]);
        let svg = trend(Theme::Light, &track(counts(2, 2, 2, 2)), &h).unwrap();
        // Three of the four days are the first count; 120 px are the 8 features.
        assert_eq!(
            areas(&svg),
            [
                "M0 144H0V114H540V54H720V144Z",
                "M0 144H0V129H540V84H720V144Z",
                "M0 144H540V114H720V144Z",
            ]
        );
        assert!(svg.contains(">6 of 8<"), "{svg}");
        assert!(svg.contains(">1 December 2026<"), "{svg}");
        assert!(svg.contains(">4 December 2026<"), "{svg}");
        assert!(
            svg.contains("4 December 2026 Raul: 6 of 8.")
                && svg.contains("On 1 December 2026, 2 of these 8 were built."),
            "{svg}"
        );
    }

    #[test]
    fn one_day_fills_the_width_and_has_one_date() {
        covers(&[ids::pictures::trend::DAYS]);
        let h = history(&[("2026-12-24", [1, 2, 0, 0])]);
        let svg = trend(Theme::Dark, &track(counts(1, 2, 0, 0)), &h).unwrap();
        assert_eq!(
            areas(&svg),
            ["M0 144H0V64H720V144Z", "M0 144H720V144Z", "M0 144H720V144Z"]
        );
        assert_eq!(svg.matches(">24 December 2026<").count(), 1, "{svg}");
    }

    #[test]
    fn a_day_with_more_features_than_today_stays_in_the_picture() {
        covers(&[ids::pictures::trend::SHARE]);
        let h = history(&[("2026-12-01", [0, 9, 0, 0]), ("2026-12-02", [1, 2, 0, 0])]);
        let svg = trend(Theme::Light, &track(counts(1, 2, 0, 0)), &h).unwrap();
        assert_eq!(areas(&svg)[0], "M0 144H0V24H360V64H720V144Z");
        assert!(svg.contains("3 of these 3 were built"), "{svg}");
    }

    #[test]
    fn a_track_without_a_feature_or_a_day_has_no_trend() {
        covers(&[ids::pictures::trend::DAYS]);
        let h = history(&[("2026-12-24", [0, 0, 0, 0])]);
        assert_eq!(trend(Theme::Light, &track(counts(0, 0, 0, 0)), &h), None);
        let some = track(counts(1, 0, 0, 0));
        assert_eq!(trend(Theme::Light, &some, &History::default()), None);
    }

    #[test]
    fn a_track_that_came_later_starts_on_its_first_day() {
        covers(&[ids::pictures::trend::DAYS]);
        let text = history(&[("2026-12-24", [0, 1, 0, 0])]);
        let text = serde_json::to_string(&text).unwrap().replace(
            "\"days\":[",
            "\"days\":[{\"date\":\"2026-01-01\",\"results\":false,\"tracks\":{}},",
        );
        let h = crate::history::parse(&text).unwrap();
        let svg = trend(Theme::Light, &track(counts(0, 1, 0, 0)), &h).unwrap();
        assert!(!svg.contains("January"), "{svg}");
        assert_eq!(areas(&svg)[0], "M0 144H0V24H720V144Z");
    }
}
