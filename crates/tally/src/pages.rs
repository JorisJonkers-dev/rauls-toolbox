// SPDX-License-Identifier: GPL-3.0-only
//! The pages of the progress site as plain HTML that needs no script: the tracks, a page per track, a page per
//! capability with the table of its features, and the project's own tools. They look like the rest of the site and stand
//! in its frame. Every link is relative, so the pages work under any address. A reader sees titles only, never an id.

use crate::palette::Theme;
use crate::picture::{NO_LIST, describe, escape, footnotes, n_of_m};
use crate::progress::{CapabilityRow, FeatureRow, FeatureSetRow, Progress, TrackRow};
use crate::stage::{Stage, StageCounts};
use std::fmt::Write as _;

const TOOLS: &str = "The project's own tools";

/// The name of the site, and its other sections. They are pages of the Vue site, one folder above the first page.
const SITE: &str = "Raul's Toolbox";
const SECTIONS: [(&str, &str); 4] = [
    ("roadmap", "Roadmap"),
    ("guide", "Guide"),
    ("demo", "Live demo"),
    ("download", "Download"),
];

/// The icon beside the name: `app` in `apps/raul-ui/src/ui/icons.ts`.
const ICON: &str = r#"<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="10" cy="14" r="4"/><circle cx="10" cy="14" r="1.4"/><path d="M10 8.2v1.6M10 18.2v1.6M4.2 14h1.6M14.2 14h1.6M5.9 9.9l1.1 1.1M13 17l1.1 1.1M14.1 9.9L13 11M7 17l-1.1 1.1"/><path d="M12.5 11.5L19 5M17.2 3.6a2.6 2.6 0 003.2 3.2l-1.1-.2-1.5-1.5z"/></svg>"#;

/// One page: where it is below the first one, and the pages above it.
struct Page<'a> {
    /// The way back to the first page, with a `/` at the end; `./` on that page itself.
    top: &'a str,
    /// The address and title of each page above this one, the first page included.
    above: &'a [(&'a str, &'a str)],
    title: &'a str,
}

/// The header of the site. The plain pages are its section Progress.
fn header(page: &Page<'_>) -> String {
    let top = page.top;
    let site = format!("{}../", top.trim_start_matches("./"));
    let current = if page.above.is_empty() {
        "page"
    } else {
        "true"
    };
    let mut out = format!(
        "<header class=\"top\">
<div>
<a class=\"brand\" href=\"{site}\">{ICON} {SITE}</a>
<nav aria-label=\"Sections\">
<a href=\"{top}\" aria-current=\"{current}\">Progress</a>
"
    );
    for (id, title) in SECTIONS {
        let _ = writeln!(out, "<a href=\"{site}#/{id}\">{title}</a>");
    }
    out + "</nav>\n</div>\n</header>\n"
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
        way.push_str("<nav class=\"way\" aria-label=\"The pages above\">\n");
        for (i, (href, above)) in page.above.iter().enumerate() {
            let between = if i == 0 { "" } else { "/ " };
            let _ = writeln!(way, "{between}<a href=\"{href}\">{}</a>", escape(above));
        }
        way.push_str("</nav>\n");
    }
    let mut foot = String::new();
    if let Some(date) = p.date {
        let _ = writeln!(foot, "<p>Counted on {}.</p>", date.words());
    }
    if !p.results {
        foot.push_str("<p>No test results yet, so nothing counts as proven.</p>\n");
    }
    let (top, header) = (page.top, header(page));
    format!(
        "<!DOCTYPE html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<meta name=\"color-scheme\" content=\"light dark\">
<title>{names} - {SITE}</title>
<link rel=\"stylesheet\" href=\"{top}style.css\">
</head>
<body>
<a class=\"skip\" href=\"#main\">Go to the text</a>
{header}<main id=\"main\">
{way}<h1>{title}</h1>
{body}</main>
<footer>
<div>
{foot}<p><a href=\"{top}tooling/\">{TOOLS}</a></p>
</div>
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

fn lead(text: Option<&str>) -> String {
    text.map_or_else(String::new, |s| {
        format!("<p class=\"lead\">{}</p>\n", escape(s))
    })
}

/// The stages from the most done, as a bar has them.
fn stages() -> impl Iterator<Item = Stage> {
    Stage::ALL.into_iter().rev()
}

fn class(stage: Stage) -> &'static str {
    match stage {
        Stage::NotBuilt => "not-built",
        Stage::Built => "built",
        Stage::Tested => "tested",
        Stage::Proven => "proven",
    }
}

/// The bar of these counts, with everything it says in words.
fn bar(name: &str, c: &StageCounts, thin: bool) -> String {
    let mut out = format!(
        "<div class=\"bar{}\" role=\"img\" aria-label=\"{}\">",
        if thin { " thin" } else { "" },
        escape(&describe(name, c))
    );
    for stage in stages().filter(|s| c.of(*s) > 0 || (c.total == 0 && *s == Stage::NotBuilt)) {
        let n = c.of(stage);
        let _ = write!(
            out,
            "<i class=\"{}\" style=\"flex-grow: {n}\" title=\"{}: {n}\"></i>",
            class(stage),
            stage.name()
        );
    }
    out + "</div>\n"
}

/// The percentage, large, and "n of m".
fn share(c: &StageCounts) -> String {
    let percent = c.percent().unwrap_or_default();
    format!("<b>{percent}<small>%</small></b> {}", n_of_m(c))
}

/// The number of each stage, with its colour and its name.
fn numbers(c: &StageCounts) -> String {
    let mut out = String::from("<ul class=\"numbers\">\n");
    for stage in stages() {
        let _ = writeln!(
            out,
            "<li class=\"mark {}\"><b>{}</b> <span>{}</span></li>",
            class(stage),
            c.of(stage),
            stage.name()
        );
    }
    out + "</ul>\n"
}

/// The notes on the counts, when there are any.
fn notes(c: &StageCounts) -> String {
    match footnotes(c).join(", ") {
        n if n.is_empty() => n,
        n => format!("<p class=\"note\">{n}</p>\n"),
    }
}

/// The counts of the page itself, under its title. `what` stands behind "n of m": the thing that is counted.
fn whole(name: &str, what: &str, c: &StageCounts) -> String {
    if c.total == 0 {
        return format!("<div class=\"card\"><p>{NO_LIST}.</p></div>\n");
    }
    format!(
        "<div class=\"card\">\n<p class=\"share whole\">{} {what} built</p>\n{}{}{}</div>\n",
        share(c),
        bar(name, c, false),
        numbers(c),
        notes(c)
    )
}

/// The card of a track on the first page.
fn track_card(t: &TrackRow) -> String {
    let about = t
        .summary
        .as_deref()
        .map_or_else(String::new, |s| format!("<p>{}</p>", escape(s)));
    let head = format!(
        "<div><h2><a href=\"{}/\">{}</a></h2>{about}</div>",
        t.id,
        escape(&t.title)
    );
    let c = &t.counts;
    if c.total == 0 {
        return format!(
            "<li class=\"card\">\n<div class=\"head\">{head}</div>\n<p class=\"none\">{NO_LIST}</p>\n</li>\n"
        );
    }
    format!(
        "<li class=\"card\">\n<div class=\"head\">{head}<p class=\"share\">{}</p></div>\n{}<div>{}{}</div>\n</li>\n",
        share(c),
        bar(&t.title, c, false),
        numbers(c),
        notes(c)
    )
}

/// The card of a part of a track. It leads to the page of the part, when there is one.
fn part_card(c: &CapabilityRow, has_page: bool) -> String {
    let about = c
        .summary
        .as_deref()
        .map_or_else(String::new, |s| format!("<p>{}</p>", escape(s)));
    let head = format!(
        "<div><h3>{}</h3>{about}</div>",
        if has_page {
            format!("<a href=\"{}/\">{}</a>", c.id, escape(&c.title))
        } else {
            escape(&c.title)
        }
    );
    if c.counts.total == 0 {
        return format!(
            "<li class=\"card\">\n<div class=\"head\">{head}</div>\n<p class=\"none\">{NO_LIST}</p>\n</li>\n"
        );
    }
    format!(
        "<li class=\"card\">\n<div class=\"head\">{head}<p class=\"share\">{}</p></div>\n{}<div>{}</div>\n</li>\n",
        share(&c.counts),
        bar(&c.title, &c.counts, true),
        notes(&c.counts)
    )
}

/// What each stage means.
fn meanings() -> String {
    let mut out = String::from("<section>\n<h2>What the stages mean</h2>\n<dl class=\"stages\">\n");
    for stage in stages() {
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
            "<div><dt>{}</dt><dd>{means}</dd></div>",
            mark(stage, stage.name())
        );
    }
    out + "</dl>\n</section>\n"
}

/// The words of a stage with its colour next to them.
fn mark(stage: Stage, words: &str) -> String {
    format!("<span class=\"mark {}\">{words}</span>", class(stage))
}

/// `progress/index.html`: the tracks.
#[must_use]
pub fn index(p: &Progress) -> String {
    let mut body = lead(Some(
        "What works today. Every number is counted from the list of features and the tests that check them.",
    ));
    body.push_str("<ul class=\"tracks\">\n");
    for t in &p.tracks {
        body.push_str(&track_card(t));
    }
    body.push_str("</ul>\n");
    if !p.apart.is_empty() {
        body.push_str("<ul class=\"tracks\">\n");
        for t in &p.apart {
            body.push_str(&track_card(t));
        }
        body.push_str("</ul>\n");
    }
    body.push_str(&meanings());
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
    let mut body = lead(t.summary.as_deref());
    body.push_str(&whole(&t.title, "features are", &t.counts));
    if !t.capabilities.is_empty() {
        body.push_str("<h2>Its parts</h2>\n<ul class=\"parts\">\n");
        for c in &t.capabilities {
            body.push_str(&part_card(c, true));
        }
        body.push_str("</ul>\n");
        if over_time {
            let _ = write!(
                body,
                "<div class=\"pair\">\n<section>\n<h2>Over time</h2>\n{}</section>\n{}</div>\n",
                picture(
                    "trend",
                    "How many of the features that are known today were built on each day",
                ),
                meanings()
            );
        } else {
            body.push_str(&meanings());
        }
    }
    let page = Page {
        top: "../",
        above: &[("../", "Progress")],
        title: &t.title,
    };
    document(p, &page, &body)
}

/// `progress/<id>/index.html` of counts apart: a card for all of them and one for each part.
#[must_use]
pub fn apart(p: &Progress, t: &TrackRow) -> String {
    let mut body = lead(t.summary.as_deref());
    body.push_str(&whole(&t.title, "are", &t.counts));
    if !t.capabilities.is_empty() {
        body.push_str("<h2>Its parts</h2>\n<ul class=\"parts\">\n");
        for c in &t.capabilities {
            body.push_str(&part_card(c, false));
        }
        body.push_str("</ul>\n");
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
    let mut body = lead(c.summary.as_deref());
    body.push_str(&whole(&c.title, "features are", &c.counts));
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
    let mut body = lead(Some(
        "The programs the project builds and checks itself with. No other page counts them.",
    ));
    for t in &p.tooling {
        let name = t.name.as_deref().unwrap_or(&t.id);
        let _ = writeln!(body, "<h2>{}</h2>", escape(name));
        body.push_str(&whole(name, "features are", &t.counts));
        if t.counts.total > 0 {
            body.push_str(&features(&t.feature_sets));
        }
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

/// The address of a group on its page.
fn place(s: &FeatureSetRow) -> String {
    format!("{}.{}", escape(&s.catalogue), escape(&s.id))
}

/// The features. When there are several groups, a card has a bar for each and leads to it, and each group stands on a card
/// of its own.
fn features(sets: &[FeatureSetRow]) -> String {
    if let [one] = sets {
        return format!(
            "<h2>Features</h2>\n<div class=\"card list\" id=\"{}\">\n{}</div>\n",
            place(one),
            table(one)
        );
    }
    let mut out = String::from("<h2>Groups</h2>\n<ul class=\"card groups\">\n");
    for s in sets {
        let _ = writeln!(
            out,
            "<li><a href=\"#{}\">{}</a>{}<span>{}</span></li>",
            place(s),
            words(&s.title),
            bar(&s.title, &s.counts, true).trim_end(),
            n_of_m(&s.counts)
        );
    }
    out.push_str("</ul>\n<h2>Features</h2>\n");
    for s in sets {
        let _ = write!(
            out,
            "<section class=\"card list group\" id=\"{}\">\n<div class=\"head\"><h3>{}</h3><p>{}</p></div>\n{}{}</section>\n",
            place(s),
            words(&s.title),
            n_of_m(&s.counts),
            bar(&s.title, &s.counts, true),
            table(s)
        );
    }
    out
}

/// The features of one group. The ones that are still to build come first, then built, tested and proven. Inside a stage
/// they keep the order of the catalogue.
fn table(set: &FeatureSetRow) -> String {
    let mut rows: Vec<&FeatureRow> = set.features.iter().collect();
    rows.sort_by_key(|f| f.stage);
    let mut out = String::from(
        "<table>\n<thead>\n<tr><th scope=\"col\">Feature</th><th scope=\"col\">Stage</th></tr>\n</thead>\n<tbody>\n",
    );
    for f in rows {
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
                let _ = write!(stage, " <small>{words}</small>");
            }
        }
        let _ = writeln!(
            out,
            "<tr id=\"{}.{}\"><th scope=\"row\">{}</th><td>{stage}</td></tr>",
            escape(&set.catalogue),
            escape(&f.id),
            words(&f.title),
        );
    }
    out + "</tbody>\n</table>\n"
}

/// The colours of the site, apart from the stages: the values of `apps/raul-ui/src/site/site.css`.
fn colours(theme: Theme) -> String {
    let mut out = String::from(match theme {
        Theme::Light => {
            "--bg: #F5F6F8; --raise: #FFF; --sunk: #E9ECF1; --line: #CFD6DF; --text: #1A1E24; --muted: #535D69; --accent: #0A726A; --brand: #A85508;"
        }
        Theme::Dark => {
            "--bg: #101215; --raise: #181C22; --sunk: #222831; --line: #2F353F; --text: #E6E8EB; --muted: #A3ACB7; --accent: #3DD6C6; --brand: #F59E3B;"
        }
    });
    for stage in Stage::ALL {
        let _ = write!(out, " --{}: {};", class(stage), theme.stage(stage));
    }
    out
}

/// `progress/style.css`, with the stages of the pictures.
#[must_use]
pub fn style() -> String {
    let mut out = format!(
        "/* SPDX-License-Identifier: GPL-3.0-only */
:root {{ color-scheme: light dark; {} }}
@media (prefers-color-scheme: dark) {{
  :root {{ {} }}
}}
",
        colours(Theme::Light),
        colours(Theme::Dark)
    );
    for stage in Stage::ALL {
        let _ = writeln!(out, ".{0} {{ --stage: var(--{0}); }}", class(stage));
    }
    out + include_str!("pages.css")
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
            apart: vec![TrackRow {
                id: "scripts".into(),
                title: "Script <functions>".into(),
                summary: Some("What scripts call.".into()),
                counts: counts(3, 1, 0, 0),
                catalogues: Vec::new(),
                empty_catalogues: Vec::new(),
                capabilities: vec![CapabilityRow {
                    id: "one".into(),
                    title: "The first".into(),
                    summary: None,
                    counts: counts(1, 1, 0, 0),
                    feature_sets: Vec::new(),
                }],
            }],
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
            let cell = cell.replace(" <small>", " / <");
            let mut out = String::new();
            for part in cell.split('<') {
                out.push_str(part.split_once('>').map_or(part, |(_, t)| t));
            }
            out
        };
        html.lines()
            .filter(|l| l.starts_with("<tr id="))
            .map(|l| {
                let (title, stage) = l.split_once("<td>").unwrap();
                (text(title), text(stage))
            })
            .collect()
    }

    #[test]
    fn the_features_that_are_not_built_come_first_and_the_rest_keeps_its_order() {
        covers(&[ids::site::pages::FEATURES]);
        let one = set(vec![
            row("a", Stage::Proven),
            row("b", Stage::Built),
            row("c", Stage::NotBuilt),
            row("d", Stage::Tested),
            row("e", Stage::NotBuilt),
            row("f", Stage::Built),
        ]);
        let got: Vec<(String, String)> = cells(&table(&one));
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
        let one = set(vec![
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
        ]);
        let stages: Vec<String> = cells(&table(&one)).into_iter().map(|c| c.1).collect();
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
        let page = features(&[one.clone(), one]);
        assert!(
            page.contains("Read <code>&lt;b&gt;</code> &amp; more</th>"),
            "{page}"
        );
        assert!(page.contains("<h3>Files &amp; folders</h3>"), "{page}");
        assert!(page.contains("\">Files &amp; folders</a>"), "{page}");
        let p = progress(true);
        let page = capability(&p, &p.tracks[0], &p.tracks[0].capabilities[0]);
        assert!(page.contains("<h1>Play &lt;now&gt;</h1>"), "{page}");
        assert!(
            page.contains("<title>Play &lt;now&gt; - Raul - Progress - Raul's Toolbox</title>"),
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
        assert!(
            page.contains("</b> 2 of 3 features are built</p>"),
            "{page}"
        );
        assert_eq!(cells(&page).len(), 1, "{page}");
        let first = index(&p);
        assert!(!first.contains("Feature catalogue"), "{first}");
        let foot = first.split_once("<footer>").unwrap().1;
        assert!(
            foot.contains("<a href=\"./tooling/\">The project's own tools</a>"),
            "{foot}"
        );
        let mut empty = progress(true);
        empty.tooling[0].counts = StageCounts::default();
        empty.tooling[0].feature_sets.clear();
        let page = tooling(&empty);
        assert!(page.contains(NO_LIST), "{page}");
        assert!(
            !page.contains("class=\"bar") && !page.contains("<table"),
            "{page}"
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
    fn counts_apart_stand_under_the_tracks_with_the_card_of_a_track() {
        covers(&[ids::site::pages::LEVELS]);
        let p = progress(true);
        let first = index(&p);
        let (tracks, below) = first.split_once("</ul>\n<ul class=\"tracks\">").unwrap();
        assert!(!tracks.contains("Script"), "{first}");
        assert!(
            below.contains("<h2><a href=\"scripts/\">Script &lt;functions&gt;</a></h2>"),
            "{first}"
        );
        assert!(
            below.contains("<b>25<small>%</small></b> 1 of 4"),
            "{first}"
        );
        // A part has the card of a part, and no page to lead to.
        let page = apart(&p, &p.apart[0]);
        assert!(page.contains("</b> 1 of 4 are built</p>"), "{page}");
        assert!(page.contains("<h3>The first</h3>"), "{page}");
        assert!(page.contains("</b> 1 of 2</p>"), "{page}");
        let none = index(&Progress {
            apart: Vec::new(),
            ..p
        });
        assert_eq!(none.matches("<ul class=\"tracks\">").count(), 1, "{none}");
    }

    #[test]
    fn a_page_stands_in_the_frame_of_the_site() {
        covers(&[ids::site::pages::LINKS]);
        let p = progress(true);
        let t = &p.tracks[0];
        for (page, top, site, current) in [
            (index(&p), "./", "../", "page"),
            (track(&p, t, false), "../", "../../", "true"),
            (
                capability(&p, t, &t.capabilities[0]),
                "../../",
                "../../../",
                "true",
            ),
        ] {
            for link in [
                format!("<a class=\"brand\" href=\"{site}\">"),
                format!("<a href=\"{top}\" aria-current=\"{current}\">Progress</a>"),
                format!("<a href=\"{site}#/roadmap\">Roadmap</a>"),
                format!("<a href=\"{site}#/download\">Download</a>"),
                format!("<link rel=\"stylesheet\" href=\"{top}style.css\">"),
            ] {
                assert!(page.contains(&link), "{link} in {page}");
            }
        }
    }

    #[test]
    fn a_track_and_each_part_is_a_card_with_its_numbers() {
        covers(&[ids::site::pages::LEVELS]);
        let mut p = progress(true);
        let first = index(&p);
        for words in [
            "<h2><a href=\"raul/\">Raul</a></h2><p>Mods &amp; more.</p>",
            "<b>66<small>%</small></b> 2 of 3</p>",
            "aria-label=\"Raul: 2 of 3. 0 proven on Linux, Windows and macOS, 0 tested, 2 built, 1 still to build.\"",
            "<i class=\"built\" style=\"flex-grow: 2\" title=\"Built: 2\"></i><i class=\"not-built\" style=\"flex-grow: 1\"",
            "<li class=\"mark built\"><b>2</b> <span>Built</span></li>",
        ] {
            assert!(first.contains(words), "{words} in {first}");
        }
        assert!(!first.contains(NO_LIST) && !first.contains("class=\"note\""));
        let page = track(&p, &p.tracks[0], false);
        assert!(page.contains("<h3><a href=\"play/\">Play &lt;now&gt;</a></h3>"));
        assert!(
            !page.contains("<table") && !page.contains("Over time"),
            "{page}"
        );
        let page = track(&p, &p.tracks[0], true);
        assert!(page.contains("<img src=\"trend-light.svg\""), "{page}");
        // A note is there when there is one, and a track or a part without a feature says why it has no numbers.
        let raul = &mut p.tracks[0];
        raul.counts.works_another_way = 1;
        assert!(track_card(raul).contains("<p class=\"note\">1 works another way</p>"));
        raul.capabilities[0].counts = StageCounts::default();
        let part = part_card(&raul.capabilities[0], true);
        assert!(
            part.contains(NO_LIST) && !part.contains("class=\"bar") && !part.contains("0 of 0")
        );
        raul.counts = StageCounts::default();
        raul.capabilities.clear();
        p.apart.clear();
        for page in [index(&p), track(&p, &p.tracks[0], false)] {
            assert!(page.contains(NO_LIST), "{page}");
            assert!(
                !page.contains("class=\"bar") && !page.contains("0 of 0"),
                "{page}"
            );
        }
    }

    #[test]
    fn a_part_has_a_section_with_its_bar_for_each_group_when_there_are_several() {
        covers(&[ids::site::pages::FEATURES]);
        let one = set(vec![row("a", Stage::Built)]);
        let alone = features(std::slice::from_ref(&one));
        assert!(!alone.contains("Groups") && !alone.contains("class=\"bar"));
        // Its address works all the same.
        assert!(alone.contains("<div class=\"card list\" id=\"app.play.launch\">"));
        let other = FeatureSetRow {
            id: "play.stop".into(),
            title: "Stopping the `game`".into(),
            features: vec![row("b", Stage::Built), row("c", Stage::NotBuilt)],
            ..one.clone()
        };
        let page = features(&[one, other]);
        for words in [
            "<li><a href=\"#app.play.launch\">Starting the game</a><div class=\"bar thin\"",
            "<li><a href=\"#app.play.stop\">Stopping the <code>game</code></a>",
            "<section class=\"card list group\" id=\"app.play.launch\">",
        ] {
            assert_eq!(page.matches(words).count(), 1, "{words} in {page}");
        }
        assert_eq!(page.matches("<span>0 of 1</span></li>").count(), 2);
        // The rows of a group stand under its own title and bar.
        let (_, last) = page.split_once("id=\"app.play.stop\"").unwrap();
        assert!(last.contains("<h3>Stopping the <code>game</code></h3><p>0 of 1</p>"));
        assert_eq!(last.matches("class=\"bar").count(), 1, "{last}");
        let titles: Vec<String> = cells(last).into_iter().map(|c| c.0).collect();
        assert_eq!(titles, ["Title of c", "Title of b"]);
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
