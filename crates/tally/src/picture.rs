// SPDX-License-Identifier: GPL-3.0-only
//! The progress pictures as SVG: one stacked bar per row, in the four stages. A picture answers one question, has no
//! background and shows no id. The same counts give the same bytes.

use crate::palette::Theme;
use crate::stage::{Stage, StageCounts};
use std::fmt::Write as _;

pub(crate) const WIDTH: usize = 720;
const BAR: usize = 14;
/// Between two parts of a bar the page shows through, so that they are apart without their colours too.
const GAP: usize = 2;
/// The least a part takes, so that a stage with one feature of a thousand is not hidden.
const LEAST: usize = 3;
/// The most characters of a name beside its count.
const NAME: usize = 72;
const FONT: &str = "font-family=\"system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif\"";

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

/// The footnotes of a bar, only those that are not 0.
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

/// A bar in words, for someone who does not see it.
#[must_use]
pub fn describe(name: &str, c: &StageCounts) -> String {
    let mut parts: Vec<String> = Stage::ALL
        .iter()
        .rev()
        .map(|s| format!("{} {}", c.of(*s), lower_first(s.words())))
        .collect();
    parts.extend(footnotes(c));
    format!("{name}: {}. {}.", n_of_m(c), parts.join(", "))
}

/// "Proven on Linux" as "proven on Linux": the names of the systems keep their capitals.
pub(crate) fn lower_first(text: &str) -> String {
    let mut c = text.chars();
    c.next()
        .map_or_else(String::new, |f| f.to_lowercase().chain(c).collect())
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

pub(crate) struct Text<'a> {
    pub x: usize,
    pub y: usize,
    pub size: usize,
    pub anchor: &'a str,
    pub fill: &'a str,
}

pub(crate) fn text(out: &mut String, t: &Text<'_>, words: &str) {
    let _ = writeln!(
        out,
        "  <text x=\"{}\" y=\"{}\" text-anchor=\"{}\" {FONT} font-size=\"{}\" fill=\"{}\">{}</text>",
        t.x,
        t.y,
        t.anchor,
        t.size,
        t.fill,
        escape(words)
    );
}

/// The four stages from the most done on the left, as in a bar; each with its number when there is one bar.
pub(crate) fn legend(out: &mut String, theme: Theme, y: usize, counts: Option<&StageCounts>) {
    let mut x = 0;
    for stage in Stage::ALL.into_iter().rev() {
        let words = match counts {
            Some(c) => format!("{} {}", c.of(stage), lower_first(stage.words())),
            None => stage.words().to_string(),
        };
        let _ = writeln!(
            out,
            "  <rect x=\"{x}\" y=\"{}\" width=\"10\" height=\"10\" rx=\"2\" fill=\"{}\"/>",
            y - 9,
            theme.stage(stage)
        );
        let at = Text {
            x: x + 15,
            y,
            size: 12,
            anchor: "start",
            fill: theme.quiet(),
        };
        text(out, &at, &words);
        // About 6.6 px for a character of 12 px, and room before the next entry.
        x += 15 + words.chars().count() * 66 / 10 + 18;
    }
}

fn bar(out: &mut String, theme: Theme, y: usize, c: &StageCounts) {
    if c.total == 0 {
        // Nothing to fill: only the outline says that there is a bar.
        let _ = writeln!(
            out,
            "  <rect x=\"0.5\" y=\"{y}.5\" width=\"{}\" height=\"{}\" rx=\"3\" fill=\"none\" stroke=\"{}\"/>",
            WIDTH - 1,
            BAR - 1,
            theme.stage(Stage::NotBuilt)
        );
        return;
    }
    let mut stages = Stage::ALL;
    stages.reverse();
    let mut x = 0;
    for (stage, w) in stages
        .into_iter()
        .zip(widths(stages.map(|s| c.of(s)), WIDTH))
    {
        if w > 0 {
            let _ = writeln!(
                out,
                "  <rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{BAR}\" rx=\"3\" fill=\"{}\"/>",
                theme.stage(stage)
            );
            x += w + GAP;
        }
    }
}

/// The whole document around a body: the size, and the title and the description that stand in for the picture.
pub(crate) fn document(height: usize, title: &str, description: &str, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{height}\" viewBox=\"0 0 {WIDTH} {height}\" role=\"img\" aria-labelledby=\"title description\">\n  <title id=\"title\">{}</title>\n  <desc id=\"description\">{}</desc>\n{body}</svg>\n",
        escape(title),
        escape(description)
    )
}

/// A picture with a bar for each row. `title` says what it shows.
#[must_use]
pub fn bars(theme: Theme, title: &str, rows: &[Bar]) -> String {
    let mut body = String::new();
    let mut y = 0;
    for r in rows {
        y += 16;
        let name = Text {
            x: 0,
            y,
            size: 14,
            anchor: "start",
            fill: theme.text(),
        };
        text(&mut body, &name, &fit(&r.name, NAME));
        let count = Text {
            x: WIDTH,
            anchor: "end",
            ..name
        };
        text(&mut body, &count, &n_of_m(&r.counts));
        y += 8;
        bar(&mut body, theme, y, &r.counts);
        y += BAR;
        let notes = footnotes(&r.counts);
        if !notes.is_empty() {
            y += 15;
            let note = Text {
                x: 0,
                y,
                size: 11,
                anchor: "start",
                fill: theme.quiet(),
            };
            text(&mut body, &note, &notes.join(" · "));
        }
        y += 14;
    }
    y += 10;
    let one = match rows {
        [r] => Some(&r.counts),
        _ => None,
    };
    legend(&mut body, theme, y, one);
    let words: Vec<String> = rows.iter().map(|r| describe(&r.name, &r.counts)).collect();
    document(y + 4, title, &words.join(" "), &body)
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

    /// The `x`, `width` and `fill` of the parts of the bars.
    fn parts(svg: &str) -> Vec<(usize, usize, String)> {
        let value = |line: &str, key: &str| {
            let rest = &line[line.find(&format!(" {key}=\"")).unwrap() + key.len() + 3..];
            rest[..rest.find('"').unwrap()].to_string()
        };
        svg.lines()
            .filter(|l| l.contains(&format!("height=\"{BAR}\"")))
            .map(|l| {
                (
                    value(l, "x").parse().unwrap(),
                    value(l, "width").parse().unwrap(),
                    value(l, "fill"),
                )
            })
            .collect()
    }

    #[test]
    fn a_bar_fills_its_width_from_the_most_done_on_the_left() {
        covers(&[ids::pictures::bars::STAGES]);
        let svg = bars(Theme::Light, "t", &[row("Raul", counts(50, 25, 15, 10))]);
        let parts = parts(&svg);
        let fills: Vec<&str> = parts.iter().map(|p| p.2.as_str()).collect();
        let order = [Stage::Proven, Stage::Tested, Stage::Built, Stage::NotBuilt];
        assert_eq!(fills, order.map(|s| Theme::Light.stage(s)));
        assert_eq!(parts[0].0, 0);
        for pair in parts.windows(2) {
            assert_eq!(pair[1].0, pair[0].0 + pair[0].1 + GAP);
        }
        assert_eq!(parts[3].0 + parts[3].1, WIDTH);
        assert_eq!(
            parts.iter().map(|p| p.1).collect::<Vec<_>>(),
            [71, 107, 178, 358]
        );
    }

    #[test]
    fn a_stage_with_one_feature_of_many_is_still_seen_and_an_empty_one_takes_nothing() {
        covers(&[ids::pictures::bars::STAGES]);
        assert_eq!(widths([1, 0, 0, 9999], 720), [LEAST, 0, 0, 715]);
        assert_eq!(widths([0, 0, 7, 0], 720), [0, 0, 720, 0]);
        assert_eq!(widths([0; 4], 720), [0; 4]);
        for parts in [[1, 1, 1, 1], [3, 1, 100_000, 1], [2, 2, 0, 1]] {
            let filled = parts.iter().filter(|p| **p > 0).count();
            let sum: usize = widths(parts, 720).iter().sum();
            assert_eq!(sum + GAP * (filled - 1), 720, "{parts:?}");
        }
    }

    #[test]
    fn a_bar_without_a_feature_is_an_outline_that_says_0_of_0() {
        covers(&[ids::pictures::bars::EMPTY]);
        let svg = bars(Theme::Dark, "t", &[row("Engine", StageCounts::default())]);
        assert_eq!(parts(&svg), [], "{svg}");
        assert!(svg.contains("fill=\"none\" stroke="), "{svg}");
        assert!(svg.contains(">0 of 0</text>"), "{svg}");
    }

    #[test]
    fn a_picture_has_a_name_and_a_count_for_each_bar_and_one_legend() {
        covers(&[ids::pictures::bars::NAMES]);
        let rows = [
            row("Play", counts(1, 1, 0, 0)),
            row("Diagnose", counts(0, 0, 0, 3)),
        ];
        let svg = bars(Theme::Light, "t", &rows);
        for words in [">Play<", ">1 of 2<", ">Diagnose<", ">3 of 3<"] {
            assert_eq!(svg.matches(words).count(), 1, "{words} in {svg}");
        }
        for stage in Stage::ALL {
            assert_eq!(svg.matches(&format!(">{}<", stage.words())).count(), 1);
        }
    }

    #[test]
    fn the_legend_of_a_single_bar_has_the_number_of_each_stage() {
        covers(&[ids::pictures::bars::NAMES]);
        let svg = bars(Theme::Light, "t", &[row("Raul", counts(4, 3, 2, 1))]);
        for words in [
            ">1 proven on Linux, Windows and macOS<",
            ">2 tested<",
            ">3 built<",
            ">4 not built<",
        ] {
            assert!(svg.contains(words), "{words} in {svg}");
        }
    }

    #[test]
    fn footnotes_are_there_only_when_they_count_something() {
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
        assert!(
            svg.contains(">2 need the game to prove · 2 work another way<"),
            "{svg}"
        );
    }

    #[test]
    fn a_picture_says_in_words_what_it_shows() {
        covers(&[ids::pictures::look::WORDS]);
        let mut c = counts(4, 3, 2, 1);
        c.add(Stage::Tested, false, true);
        let svg = bars(Theme::Light, "How far \"Raul\" is", &[row("A & B", c)]);
        assert!(svg.contains("role=\"img\" aria-labelledby=\"title description\""));
        assert!(
            svg.contains("<title id=\"title\">How far &quot;Raul&quot; is</title>"),
            "{svg}"
        );
        assert!(
            svg.contains("<desc id=\"description\">A &amp; B: 7 of 11. 1 proven on Linux, Windows and macOS, 3 tested, 3 built, 4 not built, 1 needs the game to prove.</desc>"),
            "{svg}"
        );
    }

    #[test]
    fn a_long_name_is_cut_before_the_count_but_not_in_the_words() {
        covers(&[ids::pictures::bars::NAMES]);
        let long = "x".repeat(200);
        let svg = bars(Theme::Light, "t", &[row(&long, counts(1, 0, 0, 0))]);
        assert!(
            svg.contains(&format!(">{}…<", "x".repeat(NAME - 1))),
            "{svg}"
        );
        assert!(svg.contains(&format!("{long}: 0 of 1.")), "{svg}");
    }

    /// The number that the first line with `mark` states for `key`.
    fn stated(svg: &str, mark: &str, key: &str) -> usize {
        let line = svg.lines().find(|line| line.contains(mark)).unwrap();
        let rest = line.split(&format!(" {key}=\"")).nth(1).unwrap();
        rest[..rest.find('"').unwrap()].parse().unwrap()
    }

    #[test]
    fn the_entries_of_the_legend_stand_side_by_side_inside_the_picture() {
        let svg = bars(Theme::Light, "t", &[row("Raul", counts(4, 3, 2, 1))]);
        let entries: Vec<(usize, usize)> = Stage::ALL
            .into_iter()
            .rev()
            .map(|stage| {
                let words = format!(
                    ">{} {}</text>",
                    counts(4, 3, 2, 1).of(stage),
                    lower_first(stage.words())
                );
                // The square stands 15 before its words, which take 6 to 7 px for a character.
                (
                    stated(&svg, &words, "x") - 15,
                    words.len() - ">".len() - "</text>".len(),
                )
            })
            .collect();
        for pair in entries.windows(2) {
            let (taken, words) = (pair[1].0 - pair[0].0, pair[0].1);
            assert!(
                (15 + 6 * words..=45 + 7 * words).contains(&taken),
                "{entries:?}"
            );
        }
        let (at, words) = entries[3];
        assert!(at + 15 + 7 * words < WIDTH, "{entries:?}");
    }

    #[test]
    fn the_footnote_of_a_bar_stands_under_it() {
        let mut c = counts(1, 0, 0, 0);
        c.add(Stage::Built, false, true);
        let svg = bars(Theme::Light, "t", &[row("Play", c)]);
        let bar = stated(&svg, &format!("height=\"{BAR}\""), "y");
        let note = stated(&svg, "needs the game to prove</text>", "y");
        assert!(note >= bar + BAR + 11, "{svg}");
    }

    #[test]
    fn a_picture_has_no_background() {
        covers(&[ids::pictures::look::THEMES]);
        for theme in Theme::ALL {
            let svg = bars(theme, "t", &[row("Raul", counts(1, 1, 1, 1))]);
            assert!(!svg.contains("height=\"100%\""), "{svg}");
            let height = svg.split("height=\"").nth(1).unwrap();
            let height = &height[..height.find('"').unwrap()];
            assert_eq!(svg.matches(&format!("height=\"{height}\"")).count(), 1);
        }
    }
}
