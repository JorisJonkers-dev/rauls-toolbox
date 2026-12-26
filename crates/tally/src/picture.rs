// SPDX-License-Identifier: GPL-3.0-only
//! The progress pictures as SVG: the card of a track, and a card with a bar for each row. A picture stands on its own card, so
//! it looks the same on every page. It shows no id, and the same counts give the same bytes.

use crate::palette::Theme;
use crate::stage::{Stage, StageCounts};
use std::fmt::Write as _;

/// The width of a picture with rows, and of the picture over time.
pub(crate) const WIDTH: usize = 720;
/// The card of a track: two of them stand side by side in a README.
const CARD: (usize, usize) = (480, 164);
/// Between the edge of a card and what is on it.
pub(crate) const PAD: usize = 24;
/// Between two parts of a bar the card shows through, so that they are apart without their colours too.
const GAP: usize = 2;
/// The least a part takes, so that a stage with one feature of a thousand is not hidden.
const LEAST: usize = 4;
/// The most characters of the name of a track, of the line under it, and of the name of a row. They leave room for the
/// numbers beside them, also in a wide font.
const NAME: usize = 25;
const LINE: usize = 45;
const ROW: usize = 60;
/// Inter is the font of the site. Where it is missing, the font of the system takes its place.
const FONT: &str =
    "font-family=\"Inter, system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif\"";

/// What stands in the place of the numbers of a track that has no feature.
pub const NO_LIST: &str = "The list of features is being made";

/// A track on its card.
#[derive(Clone, Debug)]
pub struct Card {
    pub name: String,
    /// One line of what it is.
    pub summary: Option<String>,
    pub counts: StageCounts,
}

/// One bar: a name a reader sees and its counts.
#[derive(Clone, Debug)]
pub struct Bar {
    pub name: String,
    pub counts: StageCounts,
}

/// `text` for the inside of an element or a quoted attribute.
#[must_use]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// `n of m`: the features that are built or further, of all.
#[must_use]
pub fn n_of_m(c: &StageCounts) -> String {
    format!("{} of {}", c.usable, c.total)
}

/// The notes on the counts, only those that are not 0.
#[must_use]
pub fn footnotes(c: &StageCounts) -> Vec<String> {
    let mut out = Vec::new();
    match c.needs_game {
        0 => {}
        1 => out.push("1 needs the game to prove".into()),
        n => out.push(format!("{n} need the game to prove")),
    }
    match c.works_another_way {
        0 => {}
        1 => out.push("1 works another way".into()),
        n => out.push(format!("{n} work another way")),
    }
    out
}

/// The counts in words, for someone who does not see them.
#[must_use]
pub fn describe(name: &str, c: &StageCounts) -> String {
    let mut parts: Vec<String> = Stage::ALL
        .iter()
        .rev()
        .map(|s| format!("{} {}", c.of(*s), s.words()))
        .collect();
    parts.extend(footnotes(c));
    format!("{name}: {}. {}.", n_of_m(c), parts.join(", "))
}

/// `text` cut to at most `max` characters, with an ellipsis when it was cut.
fn fit(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// The line about a track in at most `max` characters: all of it, or its first clause, or as many words as fit.
fn short(line: &str, max: usize) -> String {
    let line = line.trim_end_matches('.');
    if line.chars().count() <= max {
        return line.to_string();
    }
    let end = [": ", "; ", ", "]
        .iter()
        .filter_map(|mark| line.find(mark))
        .min();
    let clause = &line[..end.unwrap_or(line.len())];
    if clause.chars().count() <= max {
        return clause.to_string();
    }
    let mut out = String::new();
    for word in clause.split_whitespace() {
        // The word, the space before it and the ellipsis.
        if !out.is_empty() && out.chars().count() + word.chars().count() + 2 > max {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out.push('…');
    fit(&out, max)
}

/// A line that is longer than `max` characters as two that are about as long as each other.
fn in_two(line: &str, max: usize) -> Vec<String> {
    let line = line.trim_end_matches('.');
    if line.chars().count() <= max {
        return vec![line.to_string()];
    }
    let half = line.len() / 2;
    let Some((at, _)) = line
        .match_indices(' ')
        .min_by_key(|(at, _)| at.abs_diff(half))
    else {
        return vec![fit(line, max)];
    };
    vec![fit(&line[..at], max), fit(&line[at + 1..], max)]
}

/// The widths of the parts of a bar of `width`, gaps not included: in proportion, but a part that is not empty has
/// at least [`LEAST`]. What the small parts take too much, the largest gives.
fn widths(parts: [usize; 4], width: usize) -> [usize; 4] {
    let total: usize = parts.iter().sum();
    let filled = parts.iter().filter(|p| **p > 0).count();
    if total == 0 {
        return [0; 4];
    }
    let room = width - GAP * (filled - 1);
    let mut out = parts.map(|p| {
        if p == 0 {
            0
        } else {
            (p * room / total).max(LEAST)
        }
    });
    let largest = (0..4).max_by_key(|i| parts[*i]).unwrap_or(0);
    let others: usize = (0..4).filter(|i| *i != largest).map(|i| out[i]).sum();
    out[largest] = room - others;
    out
}

/// Where words stand and how they look. `y` is the line that the letters stand on.
#[derive(Clone, Copy)]
pub(crate) struct Text<'a> {
    pub x: usize,
    pub y: usize,
    pub size: usize,
    pub weight: usize,
    pub anchor: &'a str,
    pub fill: &'a str,
}

impl Text<'_> {
    /// The start of the element. Large letters stand a little closer together.
    fn open(&self) -> String {
        let spacing = match self.size {
            30.. => " letter-spacing=\"-1\"",
            20.. => " letter-spacing=\"-0.2\"",
            _ => "",
        };
        format!(
            "  <text x=\"{}\" y=\"{}\" text-anchor=\"{}\" {FONT} font-size=\"{}\" font-weight=\"{}\"{spacing} fill=\"{}\">",
            self.x, self.y, self.anchor, self.size, self.weight, self.fill
        )
    }
}

pub(crate) fn text(out: &mut String, t: &Text<'_>, words: &str) {
    if !words.is_empty() {
        let _ = writeln!(out, "{}{}</text>", t.open(), escape(words));
    }
}

/// The percentage, with a small sign beside the number.
fn percentage(out: &mut String, theme: Theme, at: &Text<'_>, sign: usize, percent: usize) {
    let _ = writeln!(
        out,
        "{}{percent}<tspan dx=\"2\" font-size=\"{sign}\" fill=\"{}\">%</tspan></text>",
        at.open(),
        theme.quiet()
    );
}

/// The mark of a stage before words that stand on `y`. The one for what is still to build is a ring, as its
/// colour is close to that of the card.
pub(crate) fn mark(out: &mut String, theme: Theme, stage: Stage, x: usize, y: usize) {
    let ring = match stage {
        Stage::NotBuilt => format!(" stroke=\"{}\"", theme.quiet()),
        _ => String::new(),
    };
    let _ = writeln!(
        out,
        "  <circle cx=\"{}\" cy=\"{}.5\" r=\"4.5\" fill=\"{}\"{ring}/>",
        x + 5,
        y - 5,
        theme.stage(stage)
    );
}

/// The place of a bar.
struct Place {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

/// The bar of these counts, the most done on the left. `n` tells the bars of one picture apart.
fn bar(out: &mut String, theme: Theme, at: &Place, n: usize, c: &StageCounts) {
    let Place {
        x,
        y,
        width,
        height,
    } = at;
    let _ = writeln!(
        out,
        "  <clipPath id=\"bar-{n}\"><rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" rx=\"{}\"/></clipPath>\n  <g clip-path=\"url(#bar-{n})\">",
        height / 2
    );
    let mut stages = Stage::ALL;
    stages.reverse();
    let mut parts: Vec<(Stage, usize)> = stages
        .into_iter()
        .zip(widths(stages.map(|s| c.of(s)), *width))
        .filter(|(_, w)| *w > 0)
        .collect();
    if parts.is_empty() {
        parts.push((Stage::NotBuilt, *width));
    }
    let mut x = *x;
    for (stage, w) in parts {
        let _ = writeln!(
            out,
            "    <rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{height}\" fill=\"{}\"/>",
            theme.stage(stage)
        );
        x += w + GAP;
    }
    out.push_str("  </g>\n");
}

/// The whole document: the size, the title and the description that stand in for the picture, the card, and `body` on it.
pub(crate) fn document(
    theme: Theme,
    (width, height): (usize, usize),
    title: &str,
    description: &str,
    body: &str,
) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\" role=\"img\" aria-labelledby=\"title description\">\n  <title id=\"title\">{}</title>\n  <desc id=\"description\">{}</desc>\n  <rect x=\"0.5\" y=\"0.5\" width=\"{}\" height=\"{}\" rx=\"14\" fill=\"{}\" stroke=\"{}\"/>\n{body}</svg>\n",
        escape(title),
        escape(description),
        width - 1,
        height - 1,
        theme.card(),
        theme.line()
    )
}

/// The description of a card with all of the line that the card may show in part.
fn with_summary(words: String, summary: &str) -> String {
    match summary.trim_end_matches('.') {
        "" => words,
        all => format!("{words} {all}."),
    }
}

/// The card of a track: its name and what it is, how much of it is built, the bar, and the number of each stage. A track
/// without a feature says that its list is being made, and has no bar.
#[must_use]
pub fn card(theme: Theme, title: &str, c: &Card) -> String {
    let (width, height) = CARD;
    let (left, right) = (PAD, width - PAD);
    let mut body = String::new();
    let name = Text {
        x: left,
        y: 42,
        size: 20,
        weight: 650,
        anchor: "start",
        fill: theme.text(),
    };
    text(&mut body, &name, &fit(&c.name, NAME));
    let line = Text {
        y: 63,
        size: 13,
        weight: 400,
        fill: theme.quiet(),
        ..name
    };
    let summary = c.summary.as_deref().unwrap_or_default();
    let Some(percent) = c.counts.percent() else {
        let lines = in_two(summary, LINE);
        for (y, words) in [63, 81].into_iter().zip(&lines) {
            text(&mut body, &Text { y, ..line }, words);
        }
        let _ = writeln!(
            body,
            "  <path d=\"M{left} 106.5H{right}\" stroke=\"{}\"/>",
            theme.line()
        );
        let list = Text {
            y: 135,
            weight: 600,
            fill: theme.text(),
            ..line
        };
        text(&mut body, &list, NO_LIST);
        let words = with_summary(format!("{}: {}.", c.name, NO_LIST), summary);
        return document(theme, CARD, title, &words, &body);
    };
    text(&mut body, &line, &short(summary, LINE));
    let large = Text {
        x: right,
        y: 50,
        size: 36,
        anchor: "end",
        ..name
    };
    percentage(&mut body, theme, &large, 20, percent);
    let count = Text {
        x: right,
        y: 68,
        size: 12,
        anchor: "end",
        ..line
    };
    text(&mut body, &count, &n_of_m(&c.counts));
    let place = Place {
        x: left,
        y: 86,
        width: right - left,
        height: 12,
    };
    bar(&mut body, theme, &place, 1, &c.counts);
    for (i, stage) in Stage::ALL.into_iter().rev().enumerate() {
        let x = left + i * (right - left) / 4;
        mark(&mut body, theme, stage, x, 131);
        let number = Text {
            x: x + 16,
            y: 131,
            size: 13,
            weight: 600,
            ..name
        };
        text(&mut body, &number, &c.counts.of(stage).to_string());
        let its = Text {
            x,
            y: 148,
            size: 12,
            ..line
        };
        text(&mut body, &its, stage.name());
    }
    let words = with_summary(describe(&c.name, &c.counts), summary);
    document(theme, (width, height), title, &words, &body)
}

/// The four stages from the most done on the left, as in a bar, each with its number in all the rows.
fn legend(out: &mut String, theme: Theme, y: usize, all: &StageCounts) {
    for (i, stage) in Stage::ALL.into_iter().rev().enumerate() {
        let x = PAD + i * 132;
        mark(out, theme, stage, x, y);
        let at = Text {
            x: x + 16,
            y,
            size: 13,
            weight: 400,
            anchor: "start",
            fill: theme.quiet(),
        };
        let _ = writeln!(
            out,
            "{}<tspan font-weight=\"600\" fill=\"{}\">{}</tspan> {}</text>",
            at.open(),
            theme.text(),
            all.of(stage),
            stage.name()
        );
    }
}

/// A card with a bar for each row, and the numbers of all rows under them. `title` says what it shows.
#[must_use]
pub fn bars(theme: Theme, title: &str, rows: &[Bar]) -> String {
    let (left, right) = (PAD, WIDTH - PAD);
    let mut body = String::new();
    let mut y = 12;
    let mut all = StageCounts::default();
    for (n, r) in rows.iter().enumerate() {
        all.merge(&r.counts);
        y += 28;
        let name = Text {
            x: left,
            y,
            size: 14,
            weight: 600,
            anchor: "start",
            fill: theme.text(),
        };
        text(&mut body, &name, &fit(&r.name, ROW));
        if let Some(percent) = r.counts.percent() {
            let end = Text {
                x: right,
                anchor: "end",
                ..name
            };
            percentage(&mut body, theme, &end, 12, percent);
        }
        let count = Text {
            x: right - 60,
            size: 12,
            weight: 400,
            anchor: "end",
            fill: theme.quiet(),
            ..name
        };
        text(&mut body, &count, &n_of_m(&r.counts));
        let place = Place {
            x: left,
            y: y + 10,
            width: right - left,
            height: 8,
        };
        bar(&mut body, theme, &place, n + 1, &r.counts);
        y += 18;
        let notes = footnotes(&r.counts);
        if !notes.is_empty() {
            y += 18;
            let note = Text {
                x: left,
                y,
                anchor: "start",
                ..count
            };
            text(&mut body, &note, &notes.join(" · "));
            y += 4;
        }
    }
    y += 22;
    let _ = writeln!(
        body,
        "  <path d=\"M{left} {y}.5H{right}\" stroke=\"{}\"/>",
        theme.line()
    );
    y += 30;
    legend(&mut body, theme, y, &all);
    let words: Vec<String> = rows.iter().map(|r| describe(&r.name, &r.counts)).collect();
    document(theme, (WIDTH, y + 22), title, &words.join(" "), &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};
    use crate::stage::counts;

    fn row(name: &str, counts: StageCounts) -> Bar {
        Bar {
            name: name.into(),
            counts,
        }
    }

    fn track(name: &str, summary: &str, counts: StageCounts) -> Card {
        Card {
            name: name.into(),
            summary: Some(summary.into()),
            counts,
        }
    }

    /// The value of an attribute of an element.
    fn value<'a>(element: &'a str, key: &str) -> &'a str {
        let (_, rest) = element.split_once(&format!(" {key}=\"")).unwrap();
        rest.split('"').next().unwrap()
    }

    fn number(element: &str, key: &str) -> usize {
        value(element, key).parse().unwrap()
    }

    /// The `x`, `width` and `fill` of the parts of each bar.
    fn parts(svg: &str) -> Vec<Vec<(usize, usize, &str)>> {
        svg.split("<g clip-path")
            .skip(1)
            .map(|bar| {
                let (bar, _) = bar.split_once("</g>").unwrap();
                bar.lines()
                    .filter(|l| l.contains("<rect"))
                    .map(|l| (number(l, "x"), number(l, "width"), value(l, "fill")))
                    .collect()
            })
            .collect()
    }

    /// Every element with words: where it stands, how large it is, and what it says.
    fn said(svg: &str) -> Vec<(usize, usize, usize, String)> {
        svg.lines()
            .filter(|l| l.contains("<text"))
            .map(|l| {
                let (_, words) = l.split_once('>').unwrap();
                let words = words
                    .split('<')
                    .map(|part| part.split_once('>').map_or(part, |(_, t)| t))
                    .collect();
                (
                    number(l, "x"),
                    number(l, "y"),
                    number(l, "font-size"),
                    words,
                )
            })
            .collect()
    }

    fn says(svg: &str, words: &str) -> bool {
        said(svg).iter().any(|(_, _, _, w)| w == words)
    }

    #[test]
    fn a_bar_fills_its_width_from_the_most_done_on_the_left() {
        covers(&[ids::pictures::bars::STAGES]);
        let svg = bars(Theme::Light, "t", &[row("Raul", counts(50, 25, 15, 10))]);
        let [parts] = &parts(&svg)[..] else {
            panic!("{svg}");
        };
        let fills: Vec<&str> = parts.iter().map(|p| p.2).collect();
        let order = [Stage::Proven, Stage::Tested, Stage::Built, Stage::NotBuilt];
        assert_eq!(fills, order.map(|s| Theme::Light.stage(s)));
        assert_eq!(parts[0].0, PAD);
        for pair in parts.windows(2) {
            assert_eq!(pair[1].0, pair[0].0 + pair[0].1 + GAP);
        }
        assert_eq!(parts[3].0 + parts[3].1, WIDTH - PAD);
        assert_eq!(
            parts.iter().map(|p| p.1).collect::<Vec<_>>(),
            [66, 99, 166, 335]
        );
    }

    #[test]
    fn a_stage_with_one_feature_of_many_is_still_seen_and_an_empty_one_takes_nothing() {
        covers(&[ids::pictures::bars::STAGES]);
        assert_eq!(widths([1, 0, 0, 9999], 720), [LEAST, 0, 0, 714]);
        assert_eq!(widths([0, 0, 7, 0], 720), [0, 0, 720, 0]);
        assert_eq!(widths([0; 4], 720), [0; 4]);
        for parts in [[1, 1, 1, 1], [3, 1, 100_000, 1], [2, 2, 0, 1]] {
            let filled = parts.iter().filter(|p| **p > 0).count();
            let sum: usize = widths(parts, 432).iter().sum();
            assert_eq!(sum + GAP * (filled - 1), 432, "{parts:?}");
        }
    }

    #[test]
    fn a_card_has_its_percentage_and_the_number_and_name_of_every_stage() {
        covers(&[ids::pictures::bars::NAMES, ids::pictures::look::CONTRAST]);
        for (c, percent) in [
            (counts(36, 73, 27, 721), "95%"),
            (counts(999, 0, 0, 1), "0%"),
            (counts(1, 0, 0, 999), "99%"),
            (counts(0, 3, 0, 5), "100%"),
            (counts(609, 26, 73, 69), "21%"),
        ] {
            let svg = card(Theme::Dark, "t", &track("Raul", "The mod manager.", c));
            for words in ["Raul", "The mod manager", percent, &n_of_m(&c)] {
                assert!(says(&svg, words), "{words} in {svg}");
            }
            // The number stands beside the mark of its stage, and the name under both.
            let all = said(&svg);
            let marks: Vec<&str> = svg.lines().filter(|l| l.contains("<circle")).collect();
            let mut sum = 0;
            for (stage, mark) in Stage::ALL.into_iter().rev().zip(&marks) {
                assert_eq!(value(mark, "fill"), Theme::Dark.stage(stage));
                let x = number(mark, "cx") - 5;
                let n = all.iter().find(|t| t.0 == x + 16).unwrap();
                assert_eq!(n.3, c.of(stage).to_string());
                sum += n.3.parse::<usize>().unwrap();
                assert!(
                    all.iter()
                        .any(|t| t.0 == x && t.1 > n.1 && t.3 == stage.name())
                );
            }
            assert_eq!((marks.len(), sum), (4, c.total));
        }
    }

    #[test]
    fn a_track_without_a_feature_says_that_its_list_is_being_made() {
        covers(&[ids::pictures::bars::EMPTY]);
        let about = "A new engine that runs the game from your own copy of its files.";
        let svg = card(
            Theme::Dark,
            "t",
            &track("Engine", about, StageCounts::default()),
        );
        assert!(says(&svg, NO_LIST), "{svg}");
        // There is room for all that it is, in two lines.
        assert!(says(&svg, "A new engine that runs the game"), "{svg}");
        assert!(says(&svg, "from your own copy of its files"), "{svg}");
        assert_eq!(parts(&svg), Vec::<Vec<_>>::new(), "{svg}");
        assert!(!svg.contains('%') && !svg.contains("0 of 0"), "{svg}");
        assert!(
            svg.contains(&format!("Engine: {NO_LIST}. {about}</desc>")),
            "{svg}"
        );
        let nothing = Card {
            summary: None,
            ..track("Engine", "", StageCounts::default())
        };
        assert!(says(&card(Theme::Light, "t", &nothing), NO_LIST));
    }

    #[test]
    fn a_row_without_a_feature_is_an_empty_bar() {
        covers(&[ids::pictures::bars::EMPTY]);
        let svg = bars(Theme::Light, "t", &[row("Play", StageCounts::default())]);
        let empty = Theme::Light.stage(Stage::NotBuilt);
        assert_eq!(parts(&svg), [[(PAD, WIDTH - 2 * PAD, empty)]], "{svg}");
        assert!(says(&svg, "0 of 0") && !svg.contains('%'), "{svg}");
    }

    #[test]
    fn a_picture_of_rows_has_the_numbers_of_each_and_those_of_all_under_them() {
        covers(&[ids::pictures::bars::NAMES]);
        let rows = [
            row("Play", counts(1, 1, 0, 0)),
            row("Diagnose", counts(0, 0, 0, 3)),
        ];
        let svg = bars(Theme::Light, "t", &rows);
        for words in [
            "Play",
            "1 of 2",
            "50%",
            "Diagnose",
            "3 of 3",
            "100%",
            "3 Proven",
            "0 Tested",
            "1 Built",
            "1 Still to build",
        ] {
            assert!(says(&svg, words), "{words} in {svg}");
        }
        assert_eq!(parts(&svg).len(), 2);
        assert!(svg.contains("id=\"bar-1\"") && svg.contains("url(#bar-2)"));
    }

    #[test]
    fn notes_are_there_only_when_they_count_something() {
        covers(&[ids::pictures::bars::FOOTNOTES]);
        let mut c = counts(1, 0, 0, 0);
        assert_eq!(footnotes(&c), Vec::<String>::new());
        c.add(Stage::Built, false, true);
        c.add(Stage::NotBuilt, true, false);
        assert_eq!(
            footnotes(&c),
            ["1 needs the game to prove", "1 works another way"]
        );
        c.add(Stage::Tested, false, true);
        c.add(Stage::NotBuilt, true, false);
        let svg = bars(Theme::Light, "t", &[row("Play", c)]);
        let words = "2 need the game to prove · 2 work another way";
        let note = said(&svg).into_iter().find(|t| t.3 == words).unwrap();
        // It stands under its bar, which is 8 high.
        let bar = svg.lines().find(|l| l.contains("<clipPath")).unwrap();
        let (_, bar) = bar.split_once("<rect").unwrap();
        assert!(note.1 >= number(bar, "y") + 8 + note.2, "{svg}");
        // The card of a track has them in its words only.
        let svg = card(Theme::Light, "t", &track("Raul", "", c));
        assert!(!says(&svg, words), "{svg}");
        assert!(
            svg.contains("2 need the game to prove, 2 work another way."),
            "{svg}"
        );
    }

    #[test]
    fn a_picture_says_in_words_what_it_shows() {
        covers(&[ids::pictures::look::WORDS]);
        let mut c = counts(4, 3, 2, 1);
        c.add(Stage::Tested, false, true);
        let title = "How far \"Raul\" is";
        for svg in [
            bars(Theme::Light, title, &[row("A & B", c)]),
            card(Theme::Light, title, &track("A & B", "", c)),
        ] {
            assert!(svg.contains("role=\"img\" aria-labelledby=\"title description\""));
            assert!(
                svg.contains("<title id=\"title\">How far &quot;Raul&quot; is</title>"),
                "{svg}"
            );
            assert!(
                svg.contains("<desc id=\"description\">A &amp; B: 7 of 11. 1 proven on Linux, Windows and macOS, 3 tested, 3 built, 4 still to build, 1 needs the game to prove.</desc>"),
                "{svg}"
            );
        }
    }

    #[test]
    fn long_words_end_before_the_numbers_beside_them() {
        covers(&[ids::pictures::bars::NAMES]);
        let long = "x".repeat(200);
        let done = counts(0, 0, 0, 100_000);
        let svg = bars(Theme::Light, "t", &[row(&long, done)]);
        assert!(says(&svg, &format!("{}…", "x".repeat(ROW - 1))), "{svg}");
        assert!(svg.contains(&format!("{long}: 100000 of 100000.")), "{svg}");
        let svg = card(Theme::Light, "t", &track(&long, &long, done));
        let all = said(&svg);
        let (name, line) = (&all[0], &all[1]);
        // A character takes about 0.6 of its size, also in a wide font, and the percentage about 100.
        assert_eq!(name.3.chars().count(), NAME);
        assert!(PAD + NAME * name.2 * 6 / 10 < CARD.0 - PAD - 100);
        assert_eq!(line.3.chars().count(), LINE);
        assert!(PAD + LINE * line.2 * 6 / 10 < CARD.0 - PAD - 60);
        assert!(svg.contains(&format!("{long}: 100000 of 100000.")), "{svg}");
    }

    #[test]
    fn the_line_about_a_track_is_cut_where_it_makes_sense() {
        for (line, is) in [
            ("The mod manager.", "The mod manager"),
            (
                "The mod manager: set up the game, manage its mods and play.",
                "The mod manager",
            ),
            (
                "A new engine that runs the game from your own copy of its files.",
                "A new engine that runs the game from your…",
            ),
            ("", ""),
        ] {
            assert_eq!(short(line, 45), is);
        }
        assert_eq!(in_two("One line.", 20), ["One line"]);
        assert_eq!(
            in_two("Two lines of about one length", 20),
            ["Two lines of", "about one length"]
        );
        assert_eq!(
            in_two(&"é".repeat(30), 20),
            [format!("{}…", "é".repeat(19))]
        );
    }

    #[test]
    fn a_picture_stands_on_a_card_of_its_own() {
        covers(&[ids::pictures::look::THEMES]);
        for theme in Theme::ALL {
            let c = counts(1, 1, 1, 1);
            for svg in [
                bars(theme, "t", &[row("Raul", c)]),
                card(theme, "t", &track("Raul", "", c)),
            ] {
                let ground = svg.lines().find(|l| l.contains("<rect")).unwrap();
                assert_eq!(value(ground, "fill"), theme.card());
                assert_eq!(value(ground, "stroke"), theme.line());
                assert_eq!(number(ground, "width"), number(&svg, "width") - 1);
                assert_eq!(number(ground, "height"), number(&svg, "height") - 1);
            }
        }
    }
}
