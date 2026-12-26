// SPDX-License-Identifier: GPL-3.0-only

//! The reference for readers, written from the description: a page for each family, a page with every old name, and
//! the page that explains them. `docs/reference/` holds them, and a test compares each with what [`files`] writes.
//!
//! No page is longer than [`LIMIT`]. A family with more goes on in a second page, and so does the list of names.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::name::{InEachLanguage, Language};
use super::{Argument, Described, FamilyOf, SCHEMA, Surface};
use crate::names::{Listed, Page};
use crate::row::{FormKind, Origin, Source};

/// The most bytes of a page. A browser is slow with a longer one, and so are readers.
pub const LIMIT: usize = 100 * 1024;

/// What the head of a page and the list of links at its end may take of [`LIMIT`].
const ROOM_FOR_THE_REST: usize = 2 * 1024;

const DO_NOT_EDIT: &str = "Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit \
this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script \
the_overview_page_is_up_to_date`.";

/// The heading of the functions without a row.
const NOT_DESCRIBED: &str = "Not described yet";

/// Every file of the reference by its name: the pages and `api.json`. A function without a family is on no page.
#[must_use]
pub fn files(surface: &Surface) -> BTreeMap<String, String> {
    files_up_to(surface, LIMIT)
}

/// A piece of a page that stays in one piece.
struct Block {
    /// The heading that it stands under.
    heading: String,
    /// The function that it is about, by its old name.
    name: String,
    text: String,
}

/// The files, with no page longer than `limit`, unless one function alone is.
pub(super) fn files_up_to(surface: &Surface, limit: usize) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut counts = String::new();
    // Where each function stands: the page and the place on it.
    let mut places: BTreeMap<String, (String, bool)> = BTreeMap::new();
    for family in &surface.families {
        let pages = pages_of(blocks(surface, family), limit);
        for (at, blocks) in pages.iter().enumerate() {
            let file = file_name(&family.id, at);
            for block in blocks {
                let described = block.heading != NOT_DESCRIBED;
                places.insert(block.name.clone(), (file.clone(), described));
            }
            let head = format!(
                "{}{DO_NOT_EDIT}\n\nHow to read an entry is on the [first page](README.md), and [every name](names.md) \
                 is on a page of its own.\n",
                title(&family.title, &family.id, at, pages.len())
            );
            files.insert(file, page(&head, blocks));
        }
        counts.push_str(&count(surface, family, pages.len()));
    }
    files.extend(names(surface, &places, limit));
    files.insert("README.md".to_owned(), first_page(surface, &counts));
    files.insert("api.json".to_owned(), surface.json());
    files
}

/// The name of a page of something that may need several.
fn file_name(stem: &str, at: usize) -> String {
    match at {
        0 => format!("{stem}.md"),
        at => format!("{stem}-{}.md", at + 1),
    }
}

/// The title of a page, and the links to the others when there are several.
fn title(title: &str, stem: &str, at: usize, of: usize) -> String {
    if of < 2 {
        return format!("# {title}\n\n");
    }
    let all = (0..of).map(|other| match other {
        other if other == at => format!("page {}", at + 1),
        other => format!("[page {}]({})", other + 1, file_name(stem, other)),
    });
    let all: Vec<String> = all.collect();
    format!(
        "# {title}, page {} of {of}\n\n{}\n\n",
        at + 1,
        all.join(", ")
    )
}

/// Puts the blocks on as few pages as hold them, in their order.
fn pages_of(blocks: Vec<Block>, limit: usize) -> Vec<Vec<Block>> {
    let room = limit.saturating_sub(ROOM_FOR_THE_REST);
    let mut pages = vec![Vec::new()];
    let mut taken = 0;
    for block in blocks {
        let size = block.text.len() + block.heading.len();
        let page = pages.last_mut().expect("the first page is there");
        if taken + size > room && !page.is_empty() {
            taken = size;
            pages.push(vec![block]);
        } else {
            taken += size;
            page.push(block);
        }
    }
    pages
}

/// A page: its head, and the blocks under their headings. A block may end with an empty line, and a page does not.
fn page(head: &str, blocks: &[Block]) -> String {
    let mut out = head.to_owned();
    let mut heading = "";
    for block in blocks {
        if block.heading != heading {
            heading = &block.heading;
            out.truncate(out.trim_end().len());
            let _ = write!(out, "\n\n## {heading}\n\n");
            if heading == NOT_DESCRIBED {
                out.push_str(
                    "Nobody has written down here what these take and what they return. The link leads to the public \
                     page of each. None of them works yet.\n\n",
                );
            }
        }
        out.push_str(&block.text);
    }
    out.truncate(out.trim_end().len());
    out.push('\n');
    out
}

/// The functions of a family: first those with a row, then the others.
fn blocks(surface: &Surface, family: &FamilyOf) -> Vec<Block> {
    let described = surface.functions.iter();
    let described = described.filter(|one| one.family.as_ref() == Some(&family.id));
    let described = described.map(|one| Block {
        heading: "Functions".to_owned(),
        name: one.name.clone(),
        text: entry(surface, one),
    });
    let others = surface.undescribed.iter();
    let others = others.filter(|one| one.family == family.id);
    let others = others.map(|one| Block {
        heading: NOT_DESCRIBED.to_owned(),
        name: one.name.clone(),
        text: undescribed(surface, one),
    });
    described.chain(others).collect()
}

fn undescribed(surface: &Surface, function: &Listed) -> String {
    let origins = function.origins.iter();
    let origins: Vec<&str> = origins.map(|id| surface.origin(id)).collect();
    let origins = origins.join(", ");
    match &function.page {
        Page::Own(address) => format!("- [`{}`]({address}): {origins}\n", function.name),
        Page::Wanted { seen_on } => format!(
            "- `{}`: {origins}. Its own page is not known here, [this one]({seen_on}) names it\n",
            function.name
        ),
    }
}

/// What the reference says about a function that has a row.
fn entry(surface: &Surface, function: &Described) -> String {
    let mut lines = vec![("Name", in_languages(&function.names))];
    if !function.also.is_empty() {
        lines.push(("Other old names", codes(&function.also).join(", ")));
    }
    if let Some(on) = &function.on {
        let instead = on.or.as_ref();
        let instead = instead.map(|or| format!(", or on nothing when `{or}` is given"));
        lines.push((
            "Called on",
            with_word(on.kind) + &instead.unwrap_or_default(),
        ));
    }
    lines.push(("Parameters", params(function)));
    lines.push(("Returns", format!("`{}`", function.returns)));
    lines.push(("Permission", permission(function)));
    lines.push(("Works", works(function)));
    let origins = function.origins.iter();
    let origins: Vec<String> = origins.map(|origin| from(surface, origin)).collect();
    let source = source(&function.source);
    lines.push(("From", format!("{} ({source})", origins.join(", "))));

    let mut out = format!("### {}\n\n{}\n\n", function.name, function.summary);
    for (what, text) in lines {
        // A list begins on the next line.
        let space = if text.starts_with('\n') { "" } else { " " };
        let _ = writeln!(out, "- **{what}:**{space}{text}");
    }
    out.push('\n');
    out
}

/// The parameters as a list, and what may follow them.
fn params(function: &Described) -> String {
    let mut out = String::new();
    for param in &function.params {
        let _ = write!(out, "\n  - {}", argument(param));
        if param.optional {
            out.push_str(". It may be left out");
        }
    }
    if let Some(rest) = &function.rest {
        let each = argument(&rest.each);
        let _ = write!(out, "\n  - up to {} more values, each {each}", rest.most);
    }
    if out.is_empty() {
        out.push_str("none");
    }
    out
}

fn codes(words: &[String]) -> Vec<String> {
    words.iter().map(|word| format!("`{word}`")).collect()
}

fn from(surface: &Surface, origin: &Origin) -> String {
    let title = surface.origin(&origin.id);
    match &origin.since {
        Some(since) => format!("{title} since version {since}"),
        None => title.to_owned(),
    }
}

fn source(source: &Source) -> String {
    match source {
        Source::Documented(address) => format!("[page]({address})"),
        other => format!("`{other}`"),
    }
}

/// A kind of form for a reader, and the word for it.
fn with_word(kind: FormKind) -> String {
    format!("{} (`{kind}`)", kind.about())
}

/// `a, b and c`.
fn and(words: &[String]) -> String {
    match words {
        [others @ .., last] if !others.is_empty() => format!("{} and {last}", others.join(", ")),
        words => words.concat(),
    }
}

fn titles(languages: &[Language]) -> String {
    if languages.len() == Language::ALL.len() {
        return "every language".to_owned();
    }
    let titles: Vec<String> = languages.iter().map(|one| one.title().to_owned()).collect();
    and(&titles)
}

fn in_languages(names: &InEachLanguage) -> String {
    let names = names.grouped().into_iter();
    let names = names.map(|(name, languages)| format!("`{name}` in {}", titles(&languages)));
    names.collect::<Vec<_>>().join(", ")
}

/// A parameter: its name, the languages where it has another one, and what it takes.
fn argument(argument: &Argument) -> String {
    let others = argument.names.grouped().into_iter();
    let others = others.filter(|(name, _)| *name != argument.name);
    let others = others.map(|(name, languages)| format!("`{name}` in {}", titles(&languages)));
    let others = match others.collect::<Vec<_>>().join(", ") {
        none if none.is_empty() => none,
        others => format!(" ({others})"),
    };
    let kind = argument.kind.map(|kind| format!(", {}", with_word(kind)));
    format!(
        "`{}`{others}: `{}`{}",
        argument.name,
        argument.ty,
        kind.unwrap_or_default()
    )
}

fn permission(function: &Described) -> String {
    match &function.permissions {
        Ok(needed) if needed.is_empty() => "none".to_owned(),
        Ok(needed) => and(&codes(needed)),
        Err(why) => format!("a code mod cannot call it, because {}", why.reason()),
    }
}

fn works(function: &Described) -> String {
    match (function.works, function.since) {
        (true, Some(since)) => format!("yes, since version {since} of the table"),
        (true, None) => "yes".to_owned(),
        (false, _) => {
            "**no**. It has no code behind it yet, and a call gives the error `NoBody`".to_owned()
        }
    }
}

/// The pages with every old name, in the order of the alphabet.
fn names(
    surface: &Surface,
    places: &BTreeMap<String, (String, bool)>,
    limit: usize,
) -> BTreeMap<String, String> {
    // A link by a short word that the end of the page explains, or the page would be too long.
    let mut files: Vec<&str> = places.values().map(|(file, _)| file.as_str()).collect();
    files.sort_unstable();
    files.dedup();
    let link = |name: &str| {
        let (file, described) = places.get(name)?;
        Some(if *described {
            format!("[{name}]({file}#{})", name.to_ascii_lowercase())
        } else {
            let at = files.iter().position(|one| one == file)?;
            format!("[{name}][{at}]")
        })
    };
    let mut lines: Vec<(String, String)> = Vec::new();
    for function in &surface.functions {
        let Some(link) = link(&function.name) else {
            continue;
        };
        for also in &function.also {
            lines.push((also.clone(), format!("- {also}: see {link}\n")));
        }
        lines.push((function.name.clone(), format!("- {link}\n")));
    }
    for function in &surface.undescribed {
        let link = link(&function.name);
        lines.extend(link.map(|link| (function.name.clone(), format!("- {link}\n"))));
    }
    lines.sort_by_cached_key(|(name, _)| name.to_ascii_lowercase());
    let blocks = lines.into_iter().map(|(name, text)| Block {
        heading: name.chars().take(1).collect::<String>().to_uppercase(),
        name,
        text,
    });
    let pages = pages_of(blocks.collect(), limit);
    let of = pages.len();
    let pages = pages.into_iter().enumerate().map(|(at, blocks)| {
        let head = format!(
            "{}{DO_NOT_EDIT}\n\nEvery documented function by its old name, the one in scripts. The link leads to the \
             page of its family.\n",
            title("Every name", "names", at, of)
        );
        let mut text = page(&head, &blocks);
        text.push('\n');
        for (at, file) in files.iter().enumerate() {
            if text.contains(&format!("][{at}]\n")) {
                let _ = writeln!(text, "[{at}]: {file}");
            }
        }
        (file_name("names", at), text)
    });
    pages.collect()
}

/// The line of a family in the table of the first page.
fn count(surface: &Surface, family: &FamilyOf, pages: usize) -> String {
    let functions = surface.functions.iter();
    let its = functions.filter(|one| one.family.as_ref() == Some(&family.id));
    let (mut described, mut work) = (0, 0);
    for function in its {
        described += 1;
        work += usize::from(function.works);
    }
    let others = surface.undescribed.iter();
    let others = others.filter(|one| one.family == family.id).count();
    let more = (1..pages).map(|at| format!(", [page {}]({})", at + 1, file_name(&family.id, at)));
    format!(
        "| [{}]({}){} | {} | {described} | {work} |\n",
        family.title,
        file_name(&family.id, 0),
        more.collect::<String>(),
        described + others,
    )
}

/// The page that explains the others.
fn first_page(surface: &Surface, counts: &str) -> String {
    let works = surface.functions.iter().filter(|one| one.works).count();
    let described = surface.functions.len();
    let mut kinds = String::new();
    for kind in FormKind::ALL {
        let _ = writeln!(kinds, "| `{kind}` | {} |", kind.about());
    }
    format!(
        "# Reference of the script functions

{DO_NOT_EDIT}

Every documented function of the game and of the script extenders, with its name in each language in which somebody \
can write a mod. It is for authors of old scripts and of new mods.

**You know the old name?** [Every name](names.md) is on one page, in the order of the alphabet. A short name such as \
`gpc` is there too.

| Family | Functions | Described | Work |
| --- | ---: | ---: | ---: |
{counts}| **All** | {} | {described} | {works} |

\"Described\" counts the functions that have a row: we know what they take and what they return. \"Work\" counts those \
of them that have code behind them. The others give the error `NoBody` when a script or a mod calls them.

Today a mod is written in Rust, and [code mods](../features/code-mods.md) says what such a mod can do and what not. \
The names in Luau, Python and Ruby are the ones that their libraries will have.

## An entry

| Line | Says |
| --- | --- |
| Name | The name in each language |
| Other old names | More names that scripts use for the same function. They give no function of their own in the other languages |
| Called on | What stands before the point in a script: `Lamp.SetRadius 200` is called on `Lamp`. In the other languages it will be the first parameter, with the name `on`. An entry without this line has none, or its page does not say it |
| Parameters | The name and the kind of each value ([kinds of values](../../crates/nvdata-script/README.md#kinds-of-values)). When a language writes the name in another way, that stands behind it. For a form it says which kind of form, if the page does |
| Returns | The kind of the result. A code mod gets it at once from a function that reads. From one that writes it gets a ticket, and the result comes with a later tick |
| Permission | What a code mod asks for in its manifest to call the function, and the player agrees to. A script of a plugin needs none |
| Works | Whether there is code behind the function, and since which version of the table. This is version {}. For a compiled script of a plugin that is not enough: it calls a function by a number, and does not reach [a row without that number](../../crates/nvdata-script/README.md#a-row-without-an-opcode) |
| From | The game or the extenders that have the function, and the public page that our description comes from |

## The names

A name in a language follows from the old one by one rule, and nobody writes it by hand. The old name is cut into \
words: `GetUIString` is `Get`, `UI` and `String`. A digit belongs to what stands before it, so `V3Lerp` is `V3` and \
`Lerp`.

| Language | A name is | `GetUIString` | `Ar_Size` |
| --- | --- | --- | --- |
| Luau | The words without a space, the first one small | `getUIString` | `arSize` |
| Python, Ruby, Rust | The words in small letters with an underscore between them | `get_ui_string` | `ar_size` |

A word that the language keeps for itself gets an underscore behind it: a parameter `global` is `global_` in Python. So do \
`call`, `data` and `on` in every language, because our libraries use them. Parameters follow the same rule. No two \
functions have the same name in any language, and a test makes sure of it.

## Kinds of forms

A form is a record of the game or of a mod. The word behind it says which kind a function wants.

| Word | Is |
| --- | --- |
{kinds}
An entry that says only `form` takes any, or its page leaves it open.

## For programs

[api.json](api.json) holds the same for programs, and the library of each language will be written from it. Every function \
that has a row is there with every key, one function on each line. What is only on the list of names is not in it, \
because no library can offer it.

| Key | Holds |
| --- | --- |
| `schema` | The version of the form of this file, now {SCHEMA}. It gets higher when a reader of before would go wrong. A new key does not change it |
| `table` | The version of the table: the newest `since` of a function |
| `languages`, `kinds`, `families`, `origins` | The words that the functions use, each with its `id` and a text |
| `functions` | The functions, by name |

A function has these keys:

| Key | Holds |
| --- | --- |
| `name`, `also` | The old name, which is the key, and the other old names |
| `names` | The name in each language |
| `family`, `origins` | The `id` of its family, and those of its origins, each with the version `since` which it has the function, or `null` |
| `summary`, `source` | What it does, and the evidence: the public page, or `observation:` with the name of our own |
| `on` | `null`, or the `kind` of what it is called on. `or` is the parameter that a call can give instead, or `null` |
| `params` | For each parameter its `name`, its `names`, its `type`, the `kind` of a form or `null`, and whether it is `optional` |
| `rest` | `null`, or the values that may follow the parameters: the keys of a parameter, with the `most` there may be in the place of `optional` |
| `returns` | The type of the result |
| `effect` | `reads`, `writes`, `both` or `unsorted` |
| `permissions`, `refused` | The permissions that a code mod needs, or `null` when it cannot call the function. `refused` then says why: `files`, `both` or `unsorted` |
| `works`, `since` | Whether there is code behind it, and since which version of the table, or `null` |
",
        described + surface.undescribed.len(),
        surface.table,
    )
}

impl Surface {
    /// The name of an origin that players know, or its id when it is on no list.
    fn origin<'a>(&'a self, id: &'a str) -> &'a str {
        let mut origins = self.origins.iter();
        origins
            .find(|one| one.id == id)
            .map_or(id, |one| one.title.as_str())
    }
}
