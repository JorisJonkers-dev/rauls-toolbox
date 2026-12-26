// SPDX-License-Identifier: GPL-3.0-only
//! The pages of the progress site as plain HTML that needs no script: the tracks, a page per track, a page per
//! capability with the table of its features, and the project's own tools. Every link is relative, so the pages work
//! under any address. A reader sees titles only, never an id.

use crate::palette::Theme;
use crate::picture::{escape, footnotes, n_of_m};
use crate::progress::{CapabilityRow, FeatureRow, FeatureSetRow, Progress, TrackRow};
use crate::stage::Stage;
use std::fmt::Write as _;

const TOOLS: &str = "The project's own tools";

/// One page: where it is below the first one, and the pages above it.
struct Page<'a> {
    /// The way back to the first page, with a `/` at the end; `./` on that page itself.
    top: &'a str,
    /// The address and title of each page above this one, the first page included.
    above: &'a [(&'a str, &'a str)],
    title: &'a str,
}

/// The whole document around `body`.
fn document(p: &Progress, page: &Page<'_>, body: &str) -> String {
    let title = escape(page.title);
    let mut names = title.clone();
    let mut way = String::new();
    for (_, above) in page.above.iter().rev() {
        let _ = write!(names, " - {}", escape(above));
    }
    if !page.above.is_empty() {
        way.push_str("<nav aria-label=\"The pages above\">\n");
        for (href, above) in page.above {
            let _ = writeln!(way, "<a href=\"{href}\">{}</a> /", escape(above));
        }
        let _ = writeln!(way, "<span aria-current=\"page\">{title}</span>\n</nav>");
    }
    let mut foot = String::new();
    if let Some(date) = p.date {
        let _ = writeln!(foot, "<p>Counted on {}.</p>", date.words());
    }
    if !p.results {
        foot.push_str("<p>No test results yet, so nothing counts as proven.</p>\n");
    }
    let top = page.top;
    format!(
        "<!DOCTYPE html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<meta name=\"color-scheme\" content=\"light dark\">
<title>{names}</title>
<link rel=\"stylesheet\" href=\"{top}style.css\">
</head>
<body>
{way}<main>
<h1>{title}</h1>
{body}</main>
<footer>
{foot}<p><a href=\"{top}tooling/\">{TOOLS}</a></p>
</footer>
</body>
</html>
"
    )
}

/// A picture in the variant for the page, with `words` for someone who does not see it.
fn picture(name: &str, words: &str) -> String {
    format!(
        "<picture>
<source srcset=\"{name}-dark.svg\" media=\"(prefers-color-scheme: dark)\">
<img src=\"{name}-light.svg\" alt=\"{}\">
</picture>
",
        escape(words)
    )
}

/// A title as HTML; what it has in backticks is code.
fn words(title: &str) -> String {
    let mut out = String::new();
    let mut parts = title.split('`').peekable();
    let mut code = false;
    while let Some(part) = parts.next() {
        match (code, parts.peek()) {
            (true, Some(_)) => {
                let _ = write!(out, "<code>{}</code>", escape(part));
            }
            // The last backtick has no partner, so it is a character of the title.
            (true, None) => {
                let _ = write!(out, "`{}", escape(part));
            }
            (false, _) => out.push_str(&escape(part)),
        }
        code = !code;
    }
    out
}

fn summary(text: Option<&str>) -> String {
    text.map_or_else(String::new, |s| format!("<p>{}</p>\n", escape(s)))
}

/// What each stage means, for the first page.
fn stages() -> String {
    let mut out = String::from("<h2>What the stages mean</h2>\n<dl>\n");
    for stage in Stage::ALL {
        let means = match stage {
            Stage::NotBuilt => {
                "You cannot use it here yet. Some of these features work another way, for example in an older program of the project; a note counts them."
            }
            Stage::Built => "You can use it. No automatic test checks it yet.",
            Stage::Tested => "You can use it, and an automatic test checks it.",
            Stage::Proven => "Its tests passed on Linux, Windows and macOS.",
        };
        let _ = writeln!(
            out,
            "<dt>{}</dt>\n<dd>{means}</dd>",
            mark(stage, stage.name())
        );
    }
    out + "</dl>\n"
}

/// The words of a stage with its colour next to them.
fn mark(stage: Stage, words: &str) -> String {
    format!("<span class=\"stage {}\">{words}</span>", class(stage))
}

fn class(stage: Stage) -> &'static str {
    match stage {
        Stage::NotBuilt => "not-built",
        Stage::Built => "built",
        Stage::Tested => "tested",
        Stage::Proven => "proven",
    }
}

/// `progress/index.html`: the tracks.
#[must_use]
pub fn index(p: &Progress) -> String {
    let mut body = String::from(
        "<p>What works today. Every number is counted from the list of features and the tests that check them.</p>\n",
    );
    for t in &p.tracks {
        let _ = write!(
            body,
            "<section>\n<h2><a href=\"{0}/\">{1}</a></h2>\n{2}{3}</section>\n",
            t.id,
            escape(&t.title),
            summary(t.summary.as_deref()),
            picture(&t.id, &format!("{} features are built", n_of_m(&t.counts)))
        );
    }
    body.push_str(&stages());
    let page = Page {
        top: "./",
        above: &[],
        title: "Progress",
    };
    document(p, &page, &body)
}

/// `progress/<track>/index.html`: the capabilities of a track, and how the track changed when there is a picture of it.
#[must_use]
pub fn track(p: &Progress, t: &TrackRow, over_time: bool) -> String {
    let mut body = summary(t.summary.as_deref());
    if t.capabilities.is_empty() {
        let words = format!("{} features are built", n_of_m(&t.counts));
        body.push_str(&picture(&format!("../{}", t.id), &words));
        body.push_str("<p>No feature is listed here yet.</p>\n");
    } else {
        body.push_str(&picture(
            "capabilities",
            "A bar for each part; the table below has the numbers",
        ));
        body.push_str("<table>\n<thead>\n<tr><th scope=\"col\">Part</th><th scope=\"col\">Built</th></tr>\n</thead>\n<tbody>\n");
        for c in &t.capabilities {
            let more = c
                .summary
                .as_deref()
                .map_or_else(String::new, |s| format!("<br><small>{}</small>", escape(s)));
            let _ = writeln!(
                body,
                "<tr><th scope=\"row\"><a href=\"{}/\">{}</a>{more}</th><td>{}</td></tr>",
                c.id,
                escape(&c.title),
                n_of_m(&c.counts)
            );
        }
        body.push_str("</tbody>\n</table>\n");
        if over_time {
            body.push_str("<h2>Over time</h2>\n");
            body.push_str(&picture(
                "trend",
                "How many of the features that are known today were built on each day",
            ));
        }
    }
    let page = Page {
        top: "../",
        above: &[("../", "Progress")],
        title: &t.title,
    };
    document(p, &page, &body)
}

/// `progress/<track>/<capability>/index.html`: the feature sets and the table of the features.
#[must_use]
pub fn capability(p: &Progress, t: &TrackRow, c: &CapabilityRow) -> String {
    let mut body = summary(c.summary.as_deref());
    body.push_str(&picture(
        "feature-sets",
        "A bar for each group of features; the table below lists them",
    ));
    let _ = writeln!(body, "<p>{} features are built.</p>", n_of_m(&c.counts));
    body.push_str(&features(&c.feature_sets));
    let page = Page {
        top: "../../",
        above: &[("../../", "Progress"), ("../", &t.title)],
        title: &c.title,
    };
    document(p, &page, &body)
}

/// `progress/tooling/index.html`: the project's own tools, which are on no track.
#[must_use]
pub fn tooling(p: &Progress) -> String {
    let mut body = String::from(
        "<p>The programs the project builds and checks itself with. No other page counts them.</p>\n",
    );
    for t in &p.tooling {
        let mut notes = vec![format!("{} features are built", n_of_m(&t.counts))];
        notes.extend(footnotes(&t.counts));
        let _ = write!(
            body,
            "<h2>{}</h2>\n<p>{}.</p>\n{}",
            escape(t.name.as_deref().unwrap_or(&t.id)),
            notes.join(", "),
            features(&t.feature_sets)
        );
    }
    if p.tooling.is_empty() {
        body.push_str("<p>No tool has a list of features yet.</p>\n");
    }
    let page = Page {
        top: "../",
        above: &[("../", "Progress")],
        title: TOOLS,
    };
    document(p, &page, &body)
}

/// The table of features: the ones that are not built first, then built, tested and proven. Inside a stage they keep
/// the order of the catalogues.
fn features(sets: &[FeatureSetRow]) -> String {
    let mut rows: Vec<(&FeatureSetRow, &FeatureRow)> = sets
        .iter()
        .flat_map(|s| s.features.iter().map(move |f| (s, f)))
        .collect();
    rows.sort_by_key(|(_, f)| f.stage);
    let mut out = String::from(
        "<table>\n<thead>\n<tr><th scope=\"col\">Feature</th><th scope=\"col\">Group</th><th scope=\"col\">Stage</th></tr>\n</thead>\n<tbody>\n",
    );
    for (set, f) in rows {
        let later = if f.later { ", later" } else { "" };
        let mut stage = mark(f.stage, &format!("{}{later}", f.stage.name()));
        for (is, words) in [
            (f.reach.is_some(), "Works in the old programs"),
            (
                f.works_another_way && f.reach.is_none(),
                "Works another way",
            ),
            (f.needs_game, "Needs the game to prove"),
        ] {
            if is {
                let _ = write!(stage, "<br><small>{words}</small>");
            }
        }
        let _ = writeln!(
            out,
            "<tr id=\"{}.{}\"><th scope=\"row\">{}</th><td>{}</td><td>{stage}</td></tr>",
            escape(&set.catalogue),
            escape(&f.id),
            words(&f.title),
            words(&set.title)
        );
    }
    out + "</tbody>\n</table>\n"
}

/// `progress/style.css`, with the colours of the pictures.
#[must_use]
pub fn style() -> String {
    let colours = |theme: Theme| {
        let mut out = format!(
            "--page: {}; --text: {}; --quiet: {};",
            theme.card(),
            theme.text(),
            theme.quiet()
        );
        for stage in Stage::ALL {
            let _ = write!(out, " --{}: {};", class(stage), theme.stage(stage));
        }
        out
    };
    let mut out = format!(
        "/* SPDX-License-Identifier: GPL-3.0-only */
:root {{ color-scheme: light dark; --line: #d1d9e0; --link: #0550ae; {} }}
@media (prefers-color-scheme: dark) {{
  :root {{ --line: #3d444d; --link: #79b8ff; {} }}
}}
body {{ max-width: 720px; margin: 0 auto; padding: 24px 16px; background: var(--page); color: var(--text); font: 16px/1.5 system-ui, -apple-system, \"Segoe UI\", Roboto, sans-serif; }}
a {{ color: var(--link); }}
h1 {{ font-size: 1.75rem; line-height: 1.25; }}
h2 {{ margin-top: 2rem; font-size: 1.25rem; }}
img {{ display: block; max-width: 100%; height: auto; }}
table {{ width: 100%; margin: 1.5rem 0; border-collapse: collapse; }}
th, td {{ padding: 8px 12px 8px 0; border-bottom: 1px solid var(--line); text-align: left; vertical-align: top; font-weight: normal; }}
thead th {{ color: var(--quiet); font-size: 0.875rem; }}
small, nav, footer {{ color: var(--quiet); font-size: 0.875rem; }}
dt {{ margin-top: 0.75rem; }}
dd {{ margin: 0; color: var(--quiet); }}
footer {{ margin-top: 3rem; border-top: 1px solid var(--line); }}
tr:target {{ outline: 2px solid var(--link); }}
.stage::before {{ content: \"\"; display: inline-block; width: 10px; height: 10px; margin-right: 6px; border-radius: 2px; background: var(--stage); }}
",
        colours(Theme::Light),
        colours(Theme::Dark)
    );
    for stage in Stage::ALL {
        let _ = writeln!(out, ".{0} {{ --stage: var(--{0}); }}", class(stage));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::Reach;
    use crate::own::{covers, ids};
    use crate::progress::ToolRow;
    use crate::stage::counts;

    fn row(id: &str, stage: Stage) -> FeatureRow {
        FeatureRow {
            id: format!("play.launch.{id}"),
            title: format!("Title of {id}"),
            stage,
            later: false,
            works_another_way: false,
            needs_game: false,
            reach: None,
            ported_from: None,
        }
    }

    fn set(features: Vec<FeatureRow>) -> FeatureSetRow {
        FeatureSetRow {
            id: "play.launch".into(),
            catalogue: "app".into(),
            title: "Starting the game".into(),
            counts: counts(1, 0, 0, 0),
            features,
        }
    }

    fn progress(results: bool) -> Progress {
        let feature_sets = vec![set(vec![row("start", Stage::Built)])];
        Progress {
            schema: crate::progress::SCHEMA,
            tool: "tally test".into(),
            date: crate::date::Date::parse("2026-12-24").ok(),
            results,
            tracks: vec![TrackRow {
                id: "raul".into(),
                title: "Raul".into(),
                summary: Some("Mods & more.".into()),
                counts: counts(1, 2, 0, 0),
                catalogues: Vec::new(),
                empty_catalogues: Vec::new(),
                capabilities: vec![CapabilityRow {
                    id: "play".into(),
                    title: "Play <now>".into(),
                    summary: Some("Start the game.".into()),
                    counts: counts(1, 2, 0, 0),
                    feature_sets: feature_sets.clone(),
                }],
            }],
            sources: Vec::new(),
            tooling: vec![ToolRow {
                id: "tally".into(),
                name: Some("Feature catalogue".into()),
                counts: counts(1, 2, 0, 0),
                feature_sets,
            }],
            without_track: Vec::new(),
            broken: Vec::new(),
        }
    }

    /// The text of every cell of the last column, in the order of the rows, with the title before it.
    fn cells(html: &str) -> Vec<(String, String)> {
        let text = |cell: &str| {
            let cell = cell.replace("<br>", " / ");
            let mut out = String::new();
            for part in cell.split('<') {
                out.push_str(part.split_once('>').map_or(part, |(_, t)| t));
            }
            out
        };
        html.lines()
            .filter(|l| l.starts_with("<tr id="))
            .map(|l| {
                let (title, rest) = l.split_once("</th>").unwrap();
                let (_, stage) = rest.rsplit_once("<td>").unwrap();
                (text(title), text(stage))
            })
            .collect()
    }

    #[test]
    fn the_features_that_are_not_built_come_first_and_the_rest_keeps_its_order() {
        covers(&[ids::site::pages::FEATURES]);
        let sets = [
            set(vec![
                row("a", Stage::Proven),
                row("b", Stage::Built),
                row("c", Stage::NotBuilt),
            ]),
            set(vec![
                row("d", Stage::Tested),
                row("e", Stage::NotBuilt),
                row("f", Stage::Built),
            ]),
        ];
        let got: Vec<(String, String)> = cells(&features(&sets));
        let want = [
            ("Title of c", "Still to build"),
            ("Title of e", "Still to build"),
            ("Title of b", "Built"),
            ("Title of f", "Built"),
            ("Title of d", "Tested"),
            ("Title of a", "Proven"),
        ];
        assert_eq!(got, want.map(|(t, s)| (t.to_string(), s.to_string())));
    }

    #[test]
    fn a_feature_has_its_notes_next_to_its_stage() {
        covers(&[ids::site::pages::FEATURES]);
        let sets = [set(vec![
            FeatureRow {
                later: true,
                ..row("later", Stage::NotBuilt)
            },
            FeatureRow {
                works_another_way: true,
                ..row("other", Stage::NotBuilt)
            },
            FeatureRow {
                works_another_way: true,
                reach: Some(Reach::OldPrograms),
                ported_from: None,
                ..row("old", Stage::NotBuilt)
            },
            FeatureRow {
                needs_game: true,
                ..row("game", Stage::Tested)
            },
        ])];
        let stages: Vec<String> = cells(&features(&sets)).into_iter().map(|c| c.1).collect();
        assert_eq!(
            stages,
            [
                "Still to build, later",
                "Still to build / Works another way",
                "Still to build / Works in the old programs",
                "Tested / Needs the game to prove",
            ]
        );
    }

    #[test]
    fn titles_are_escaped_and_their_backticks_are_code() {
        covers(&[ids::site::pages::WORDS]);
        assert_eq!(
            words("Read `a<b>` & `c`"),
            "Read <code>a&lt;b&gt;</code> &amp; <code>c</code>"
        );
        assert_eq!(words("A lone ` stays"), "A lone ` stays");
        let mut one = set(vec![FeatureRow {
            title: "Read `<b>` & more".into(),
            ..row("read", Stage::Built)
        }]);
        one.title = "Files & folders".into();
        let table = features(&[one]);
        assert!(
            table.contains("Read <code>&lt;b&gt;</code> &amp; more</th>"),
            "{table}"
        );
        assert!(table.contains("<td>Files &amp; folders</td>"), "{table}");
        let p = progress(true);
        let page = capability(&p, &p.tracks[0], &p.tracks[0].capabilities[0]);
        assert!(page.contains("<h1>Play &lt;now&gt;</h1>"), "{page}");
        assert!(
            page.contains("<title>Play &lt;now&gt; - Raul - Progress</title>"),
            "{page}"
        );
        assert!(!page.contains("<now>"), "{page}");
        assert!(index(&p).contains("<p>Mods &amp; more.</p>"));
    }

    #[test]
    fn a_page_says_the_day_and_when_there_are_no_results() {
        covers(&[ids::site::pages::WORDS]);
        for (results, says) in [(false, true), (true, false)] {
            let p = progress(results);
            let t = &p.tracks[0];
            for page in [
                index(&p),
                track(&p, t, true),
                capability(&p, t, &t.capabilities[0]),
                tooling(&p),
            ] {
                assert!(page.contains("Counted on 24 December 2026."), "{page}");
                let found = page.contains("No test results yet, so nothing counts as proven.");
                assert_eq!(found, says, "{page}");
            }
        }
    }

    #[test]
    fn a_tool_is_on_its_own_page_only() {
        covers(&[ids::site::pages::TOOLING]);
        let p = progress(true);
        let page = tooling(&p);
        assert!(page.contains("<h2>Feature catalogue</h2>"), "{page}");
        assert!(page.contains("<p>2 of 3 features are built.</p>"), "{page}");
        assert_eq!(cells(&page).len(), 1, "{page}");
        let first = index(&p);
        assert!(!first.contains("Feature catalogue"), "{first}");
        let foot = first.split_once("<footer>").unwrap().1;
        assert!(
            foot.contains("<a href=\"./tooling/\">The project's own tools</a>"),
            "{foot}"
        );
        let none = tooling(&Progress {
            tooling: Vec::new(),
            ..p
        });
        assert!(
            none.contains("No tool has a list of features yet."),
            "{none}"
        );
    }

    #[test]
    fn the_colours_of_the_pages_are_those_of_the_pictures() {
        covers(&[ids::site::pages::LEVELS]);
        let css = style();
        let (light, dark) = css.split_once("@media").unwrap();
        for stage in Stage::ALL {
            let name = class(stage);
            let light_is = format!("--{name}: {};", Theme::Light.stage(stage));
            let dark_is = format!("--{name}: {};", Theme::Dark.stage(stage));
            assert!(light.contains(&light_is), "{css}");
            assert!(dark.contains(&dark_is), "{css}");
            assert!(
                css.contains(&format!(".{name} {{ --stage: var(--{name}); }}")),
                "{css}"
            );
        }
    }
}
