// SPDX-License-Identifier: GPL-3.0-only

//! The rows of a catalogue as a page for readers: which functions exist, and which have a body.
//!
//! The page is `FUNCTIONS.md` beside the crate's manifest. A test compares that file with what [`overview`] writes,
//! so the page cannot fall behind the rows. Made-up rows are left out: they are no functions.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::catalogue::Catalogue;
use crate::row::{Function, Group, Source};

/// How many rows a part of the catalogue has, and how many of them say more than that they exist.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// The rows.
    pub rows: usize,
    /// The rows that say a body is bound to them.
    pub built: usize,
    /// The rows that have an opcode.
    pub with_opcode: usize,
    /// The rows that say whether they read or write.
    pub sorted: usize,
}

impl Counts {
    fn add(&mut self, function: &Function) {
        self.rows += 1;
        self.built += usize::from(function.built);
        self.with_opcode += usize::from(function.opcode.is_some());
        self.sorted += usize::from(function.effect != crate::row::Effect::Unsorted);
    }
}

/// The counts of every origin other than the made-up rows, by origin. A row with several origins counts for each.
#[must_use]
pub fn counts(catalogue: &Catalogue) -> BTreeMap<String, Counts> {
    let mut counts: BTreeMap<String, Counts> = BTreeMap::new();
    for function in real_rows(catalogue) {
        for origin in &function.origins {
            counts.entry(origin.id.clone()).or_default().add(function);
        }
    }
    counts
}

fn real_rows(catalogue: &Catalogue) -> impl Iterator<Item = &Function> {
    catalogue
        .functions()
        .filter(|function| function.source != Source::Synthetic)
}

/// Text for one cell of a table: no line break, and no bar that would end the cell.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

fn params(function: &Function) -> String {
    let params = function.params.iter().map(|param| {
        let text = format!("{}: {}", param.name, param.ty);
        if param.optional {
            format!("`[{text}]`")
        } else {
            format!("`{text}`")
        }
    });
    let rest = function.rest.iter();
    let rest = rest.map(|rest| format!("up to {} `{}: {}`", rest.most, rest.name, rest.ty));
    match params.chain(rest).collect::<Vec<_>>().join(", ") {
        none if none.is_empty() => "none".to_owned(),
        params => params,
    }
}

/// The names of a function, and its origins when they say more than the heading of the table does.
fn names(function: &Function) -> String {
    let names: Vec<String> = function.names().map(|name| format!("`{name}`")).collect();
    let names = names.join(", also ");
    let origins: Vec<String> = function.origins.iter().map(ToString::to_string).collect();
    if origins == [function.origin.as_str()] {
        names
    } else {
        format!("{names} ({})", origins.join(", "))
    }
}

fn source(source: &Source) -> String {
    match source {
        Source::Documented(address) => format!("[page]({address})"),
        other => format!("`{other}`"),
    }
}

fn row(out: &mut String, function: &Function) {
    let needs = if function.needs.is_empty() {
        "-".to_owned()
    } else {
        function
            .needs
            .iter()
            .map(|capability| capability.name())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let _ = writeln!(
        out,
        "| {} | {} | {} | {} | {needs} | {} | {} | {} |",
        names(function),
        cell(&params(function)),
        function.returns,
        cell(&function.summary),
        function.effect,
        if function.built { "yes" } else { "no" },
        source(&function.source),
    );
}

fn group(out: &mut String, group: &Group) {
    let rows: Vec<&Function> = group
        .functions
        .iter()
        .filter(|function| function.source != Source::Synthetic)
        .collect();
    if rows.is_empty() {
        return;
    }
    let _ = writeln!(
        out,
        "\n## `{}` ({}, {} rows)\n",
        group.name,
        group.origin,
        rows.len()
    );
    out.push_str(
        "| Function | Parameters | Returns | What it does | Needs | Effect | Body | Source |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for function in rows {
        row(out, function);
    }
}

/// The page: the counts by origin, then one table per group file.
#[must_use]
pub fn overview(catalogue: &Catalogue) -> String {
    let mut out = String::from(
        "# Script functions\n\n\
         Written from the rows of `catalogue/` by `nvdata_script::overview`. Do not edit this page: change a row \
         and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.\n\n\
         A row says that a function exists, what it takes and what it returns. **Body** says whether code is bound \
         to the row: a function without a body cannot be called yet. A parameter in square brackets may be left \
         out, and \"up to\" names the values that may follow the parameters. **Needs**, **Effect** and the kinds of \
         values are explained in the [README](README.md). The origins of a function \
         stand behind its name when they say more than the heading of its table: another origin, or the version that \
         brought the function. Such a row counts for each of its origins, and once under **All**. The made-up rows of the example group are not listed.\n\n\
         Every documented function, also without a row, is in [EVERY-FUNCTION.md](EVERY-FUNCTION.md).\n\n\
         | Origin | Rows | With a body | With an opcode | Sorted by effect |\n\
         | --- | ---: | ---: | ---: | ---: |\n",
    );
    let counts = counts(catalogue);
    for (origin, count) in &counts {
        let _ = writeln!(
            out,
            "| {origin} | {} | {} | {} | {} |",
            count.rows, count.built, count.with_opcode, count.sorted
        );
    }
    let mut total = Counts::default();
    for function in real_rows(catalogue) {
        total.add(function);
    }
    let _ = writeln!(
        out,
        "| **All** | {} | {} | {} | {} |",
        total.rows, total.built, total.with_opcode, total.sorted
    );
    for each in catalogue.groups() {
        group(&mut out, each);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row::parse_group;

    const REAL: &str = r#"origin = "made-up-extender"

[[function]]
name = "MadeUpCount"
alias = "muc"
returns = "int"
source = "https://docs.example.org/MadeUpCount"
summary = "Counts the entries | of a made-up list."
params = [{ name = "list", type = "form" }, { name = "from", type = "int", optional = true }]
needs = ["forms"]
effect = "reads"

[[function]]
name = "MadeUpClear"
returns = "nothing"
source = "observation:made-up-clear"
summary = "Empties a made-up list."
opcode = 0x1234
opcode_source = "observation:made-up-opcodes"
built = true
"#;

    const SYNTHETIC: &str = r#"origin = "example"

[[function]]
name = "ExampleOnly"
opcode = 0xFF10
returns = "nothing"
source = "synthetic"
summary = "Made up."
built = true
"#;

    fn catalogue() -> Catalogue {
        Catalogue::from_groups(vec![
            parse_group("example", SYNTHETIC).expect("a group"),
            parse_group("made_up", REAL).expect("a group"),
        ])
    }

    #[test]
    fn a_row_without_a_body_does_not_count_as_built() {
        let counts = counts(&catalogue());
        assert_eq!(
            counts.get("made-up-extender"),
            Some(&Counts {
                rows: 2,
                built: 1,
                with_opcode: 1,
                sorted: 1
            })
        );
        // The made-up rows are no functions, whatever they say about a body.
        assert_eq!(counts.get("example"), None);
        assert_eq!(counts.len(), 1);
    }

    #[test]
    fn the_page_says_for_every_row_whether_it_has_a_body() {
        let page = overview(&catalogue());
        assert!(
            page.contains("| made-up-extender | 2 | 1 | 1 | 1 |"),
            "{page}"
        );
        assert!(page.contains("| **All** | 2 | 1 | 1 | 1 |"), "{page}");
        assert!(
            page.contains("## `made_up` (made-up-extender, 2 rows)"),
            "{page}"
        );
        assert!(
            page.contains(
                "| `MadeUpCount`, also `muc` | `list: form`, `[from: int]` | int | Counts the entries \\| of a \
                 made-up list. | forms | reads | no | [page](https://docs.example.org/MadeUpCount) |"
            ),
            "{page}"
        );
        assert!(
            page.contains(
                "| `MadeUpClear` | none | nothing | Empties a made-up list. | - | unsorted | yes | \
                 `observation:made-up-clear` |"
            ),
            "{page}"
        );
        assert!(!page.contains("ExampleOnly"), "{page}");
        assert!(!page.contains("## `example`"), "{page}");
    }

    #[test]
    fn the_page_shows_what_follows_the_parameters_the_origins_and_every_name() {
        let shared = r#"origin = "made-up-extender"

[[function]]
name = "MadeUpEach"
alias = ["mue", "MadeUpForEach"]
origins = ["an-older-one", { id = "made-up-extender", since = "6.1.6" }]
returns = "any"
source = "https://docs.example.org/MadeUpEach"
summary = "Calls a function for each entry."
params = [{ name = "from", type = "array" }, { name = "called", type = "function" }]
rest = { name = "value", type = "any", most = 15 }

[[function]]
name = "MadeUpGather"
origins = ["made-up-extender"]
returns = "list"
source = "https://docs.example.org/MadeUpGather"
summary = "Makes a list of values."
rest = { name = "value", type = "any", most = 20 }

[[function]]
name = "MadeUpLater"
origins = [{ id = "made-up-extender", since = "6.2" }]
returns = "int"
source = "https://docs.example.org/MadeUpLater"
summary = "Counts later."
"#;
        let shared = parse_group("shared", shared).expect("a group");
        let real = parse_group("made_up", REAL).expect("a group");
        let catalogue = Catalogue::from_groups(vec![real, shared]);
        let page = overview(&catalogue);
        assert!(
            page.contains(
                "| `MadeUpEach`, also `mue`, also `MadeUpForEach` (an-older-one, made-up-extender since 6.1.6) | \
                 `from: array`, `called: function`, up to 15 `value: any` | any | Calls a function for each entry. |"
            ),
            "{page}"
        );
        // The version is said also when the origin is that of the heading.
        assert!(
            page.contains("| `MadeUpLater` (made-up-extender since 6.2) | none | int |"),
            "{page}"
        );
        // An origin that says no more than the heading is not said again.
        assert!(
            page.contains("| `MadeUpGather` | up to 20 `value: any` | list | Makes a list"),
            "{page}"
        );
        // A row with two origins counts for both, and once for all.
        assert!(page.contains("| an-older-one | 1 | 0 | 0 | 0 |"), "{page}");
        assert!(
            page.contains("| made-up-extender | 5 | 1 | 1 | 1 |"),
            "{page}"
        );
        assert!(page.contains("| **All** | 5 | 1 | 1 | 1 |"), "{page}");
    }

    #[test]
    fn a_catalogue_of_made_up_rows_only_gives_a_page_with_no_function() {
        let only =
            Catalogue::from_groups(vec![parse_group("example", SYNTHETIC).expect("a group")]);
        let page = overview(&only);
        assert!(page.contains("| **All** | 0 | 0 | 0 | 0 |"), "{page}");
        assert!(!page.contains("## "), "{page}");
    }
}
