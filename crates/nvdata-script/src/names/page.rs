// SPDX-License-Identifier: GPL-3.0-only

//! What is written from the list of names: the page for readers, and the counts for the bars of the site.

use std::cmp::Reverse;
use std::fmt::Write as _;

use super::{GAME, Listed, ListedOrigin, Names, Page, State, state};
use crate::catalogue::Catalogue;

/// How many functions there are, and how far they are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Count {
    all: usize,
    rows: usize,
    bodies: usize,
    wanted: usize,
}

impl Count {
    fn of<'a>(functions: impl Iterator<Item = &'a (&'a Listed, State)>) -> Self {
        let mut count = Self::default();
        for (function, state) in functions {
            count.all += 1;
            count.rows += usize::from(*state >= State::Row);
            count.bodies += usize::from(*state == State::Body);
            count.wanted += usize::from(matches!(function.page, Page::Wanted { .. }));
        }
        count
    }

    fn cells(&self) -> String {
        format!(
            "{} | {} | {} | {}",
            self.all, self.rows, self.bodies, self.wanted
        )
    }
}

/// Every function with how far it is.
fn with_state<'a>(names: &'a Names, catalogue: &Catalogue) -> Vec<(&'a Listed, State)> {
    let functions = names.functions.iter();
    functions
        .map(|function| (function, state(&function.name, catalogue)))
        .collect()
}

/// The origins with their counts: the game first, and then the one with the most functions.
fn by_origin<'a>(
    names: &'a Names,
    functions: &[(&Listed, State)],
) -> Vec<(&'a ListedOrigin, Count)> {
    let mut origins: Vec<_> = names
        .origins
        .iter()
        .map(|origin| {
            let its = |(function, _): &&(&Listed, State)| function.origins.contains(&origin.id);
            (origin, Count::of(functions.iter().filter(its)))
        })
        .collect();
    origins.sort_by_key(|(origin, count)| (origin.id != GAME, Reverse(count.all), &origin.id));
    origins
}

const HEAD: &str = "# Every documented script function

Written from `names/`, `families.toml` and the rows of `catalogue/` by `nvdata_script::every_function`. Do not edit \
this page: change one of them and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script \
the_overview_page_is_up_to_date`.

Every function that a public page documents is here once, with a link to its page. **State** says how far it is: \
\"no row\" when only its name is known here, \"row\" when a row says what it takes and returns, and \"body\" when code \
is bound to that row. What the rows say is in [FUNCTIONS.md](FUNCTIONS.md), and the [README](README.md#every-function-by-name) \
says where the names come from.

The families stand in the order in which their functions are built. It is the order of \
[the design page](../../docs/design/old-mods.md#the-families-of-functions) until \
[#635](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/635) has counted which functions the mods call: no such \
count is known yet for any function. Inside a family the functions stand by their names.

**Page wanted** counts the functions whose own page is not saved, so that nothing but the name is known from it. Their \
link leads to a page that names them. The game has more functions than are listed: the page that lists them all is \
wanted too.

A function with several origins counts for each of them, and once under **All**.

";

/// The page: the counts by origin and by family, then the functions of each family.
#[must_use]
pub fn every_function(names: &Names, catalogue: &Catalogue) -> String {
    let functions = with_state(names, catalogue);
    let mut out = HEAD.to_owned();
    out.push_str(
        "| Origin | Id | Functions | With a row | With a body | Page wanted |\n\
         | --- | --- | ---: | ---: | ---: | ---: |\n",
    );
    for (origin, count) in by_origin(names, &functions) {
        let _ = writeln!(
            out,
            "| {} | `{}` | {} |",
            origin.title,
            origin.id,
            count.cells()
        );
    }
    let all = Count::of(functions.iter()).cells();
    let _ = writeln!(out, "| **All** | | {all} |");
    out.push_str(
        "\n| Order | Family | Functions | With a row | With a body | Page wanted |\n\
         | ---: | --- | ---: | ---: | ---: | ---: |\n",
    );
    let mut tables = String::new();
    for (at, family) in names.families.iter().enumerate() {
        let its = |(function, _): &&(&Listed, State)| function.family == family.id;
        let mut its: Vec<_> = functions.iter().filter(its).copied().collect();
        its.sort_by_cached_key(|(function, _)| function.name.to_ascii_lowercase());
        let cells = Count::of(its.iter()).cells();
        let _ = writeln!(out, "| {} | {} | {cells} |", at + 1, family.title);
        let _ = write!(
            tables,
            "\n## {}. {}\n\n| Function | Origins | State |\n| --- | --- | --- |\n",
            at + 1,
            family.title
        );
        for (function, state) in its {
            line(&mut tables, function, state);
        }
    }
    out + &tables
}

fn line(out: &mut String, function: &Listed, state: State) {
    let page = match &function.page {
        Page::Own(address) => format!("[`{}`]({address})", function.name),
        Page::Wanted { seen_on } => {
            format!("`{}`, page wanted, [named here]({seen_on})", function.name)
        }
    };
    let state = match state {
        State::NoRow => "no row",
        State::Row => "row",
        State::Body => "body",
    };
    let origins = function.origins.join(", ");
    let _ = writeln!(out, "| {page} | {origins} | {state} |");
}

/// The counts of all functions and of every origin as TOML, for `tally`, which draws a bar for each.
#[must_use]
pub fn progress(names: &Names, catalogue: &Catalogue) -> String {
    let functions = with_state(names, catalogue);
    let counts = |count: &Count| format!("total = {}\nbuilt = {}\n", count.all, count.bodies);
    let mut out = format!(
        "# SPDX-License-Identifier: GPL-3.0-only\n\
         # How many script functions there are and how many of them have a body: all of them once, and then those of each\n\
         # origin. Read by tally for the site (catalogue/tracks.toml).\n\
         # Written by `nvdata_script::names::progress` with EVERY-FUNCTION.md. Do not edit this file.\n\
         {}",
        counts(&Count::of(functions.iter()))
    );
    for (origin, count) in by_origin(names, &functions) {
        let _ = write!(
            out,
            "\n[[bar]]\nid = {:?}\ntitle = {:?}\n{}",
            origin.id,
            origin.title,
            counts(&count)
        );
    }
    out
}
