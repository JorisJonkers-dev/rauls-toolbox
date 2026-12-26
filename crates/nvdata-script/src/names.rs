// SPDX-License-Identifier: GPL-3.0-only

//! Every documented script function by its name, with its family and its page, whether it has a row or not.
//!
//! The names live in `names/<origin>.toml`, one file for each origin, and the families in `families.toml`, in the
//! order in which their functions are built. How far a function is stands nowhere in these files: [`state`] works it
//! out from the rows. [`every_function`] writes the page `EVERY-FUNCTION.md`, and [`progress`] the counts from which
//! the project's site draws a bar for each origin.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Deserialize;

use crate::catalogue::Catalogue;
use crate::row::{Source, is_id};
use crate::{FAMILIES, NAME_FILES};

mod page;
#[cfg(test)]
mod tests;

pub use page::{every_function, progress};

/// The origin of the functions of the game itself.
const GAME: &str = "vanilla";

/// Functions for one purpose. The families stand in the order in which their functions are built.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    /// The word that the lists of names use.
    pub id: String,
    /// The name for readers.
    pub title: String,
    /// The families of the reference that belong to it.
    pub wiki: Vec<String>,
}

/// Where functions come from: the game, an extender or a plugin of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedOrigin {
    /// The id that rows use too.
    pub id: String,
    /// The name that players know.
    pub title: String,
}

/// Where a function is documented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    /// The page about the function.
    Own(String),
    /// The page about the function is not saved. This other page names it.
    Wanted {
        /// The address of the page that names it.
        seen_on: String,
    },
}

/// One documented function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// The name, as its page writes it. Case does not count.
    pub name: String,
    /// The id of its family.
    pub family: String,
    /// The ids of its origins. The first is the one of its file.
    pub origins: Vec<String>,
    /// Where it is documented.
    pub page: Page,
}

/// How far a function is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// Only its name is known here.
    NoRow,
    /// It has a row, which says what it takes and returns.
    Row,
    /// It has a row, and code is bound to it.
    Body,
}

/// How far a function is, by the rows of a catalogue. A made-up row says nothing about a function that exists.
#[must_use]
pub fn state(name: &str, catalogue: &Catalogue) -> State {
    let row = catalogue.by_name(name);
    match row.filter(|row| row.source != Source::Synthetic) {
        None => State::NoRow,
        Some(row) if row.built => State::Body,
        Some(_) => State::Row,
    }
}

/// Every documented function.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    /// The families, in the order in which they are built.
    pub families: Vec<Family>,
    /// The origins, in the order of their files.
    pub origins: Vec<ListedOrigin>,
    /// The functions, file by file.
    pub functions: Vec<Listed>,
}

/// A list of names, or the list of families, that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamesError {
    /// The file, from the folder of the crate.
    pub file: String,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for NamesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.message)
    }
}

impl std::error::Error for NamesError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FamiliesFile {
    family: Vec<Family>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NamesFile {
    origin: String,
    title: String,
    /// What stands before the title of a page in its address.
    pages: String,
    /// The page that names every function of the file that says nothing about its page.
    seen_on: Option<String>,
    #[serde(default)]
    functions: Vec<Line>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    name: String,
    family: String,
    page: Option<String>,
    seen_on: Option<String>,
    #[serde(default)]
    also: Vec<String>,
}

fn read<T: for<'de> Deserialize<'de>>(file: &str, text: &str) -> Result<T, NamesError> {
    toml::from_str(text).map_err(|error| NamesError {
        file: file.to_owned(),
        message: error.to_string().trim_end().to_owned(),
    })
}

impl NamesFile {
    /// The page of a function. Without a word about it, that is the page with the function's name, or in a file that
    /// names a page for all of them, only that one.
    fn page(&self, line: &Line) -> Page {
        let whole = |page: &str| {
            if page.starts_with("https://") {
                page.to_owned()
            } else {
                format!("{}{page}", self.pages)
            }
        };
        match (&line.page, line.seen_on.as_ref().or(self.seen_on.as_ref())) {
            (Some(page), _) => Page::Own(whole(page)),
            (None, Some(seen_on)) => Page::Wanted {
                seen_on: seen_on.clone(),
            },
            (None, None) => Page::Own(whole(&line.name)),
        }
    }
}

impl Names {
    /// The functions that ship in the crate.
    ///
    /// # Errors
    ///
    /// Returns a [`NamesError`] when a file cannot be read. The tests of this crate make that impossible for the files
    /// that ship.
    pub fn builtin() -> Result<Self, NamesError> {
        Self::from_files(FAMILIES, NAME_FILES)
    }

    /// Reads the list of families and the lists of names, each with the stem of its file.
    ///
    /// # Errors
    ///
    /// Returns a [`NamesError`] for the first file that is no such list.
    pub fn from_files(families: &str, files: &[(&str, &str)]) -> Result<Self, NamesError> {
        let mut names = Self {
            families: read::<FamiliesFile>("families.toml", families)?.family,
            ..Self::default()
        };
        for (stem, text) in files {
            let file: NamesFile = read(&format!("names/{stem}.toml"), text)?;
            for line in &file.functions {
                let mut origins = vec![file.origin.clone()];
                origins.extend(line.also.iter().cloned());
                names.functions.push(Listed {
                    name: line.name.clone(),
                    family: line.family.clone(),
                    origins,
                    page: file.page(line),
                });
            }
            names.origins.push(ListedOrigin {
                id: file.origin,
                title: file.title,
            });
        }
        Ok(names)
    }

    /// The function with this name, compared without regard to case.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Listed> {
        self.functions
            .iter()
            .find(|function| function.name.eq_ignore_ascii_case(name))
    }

    /// Every rule that the list breaks, also together with the rows. An empty list means it is valid.
    #[must_use]
    pub fn problems(&self, catalogue: &Catalogue) -> Vec<String> {
        let mut problems = self.problems_of_the_lists();
        let mut listed: BTreeMap<String, Vec<&Listed>> = BTreeMap::new();
        for function in &self.functions {
            let name = function.name.to_ascii_lowercase();
            listed.entry(name).or_default().push(function);
        }
        for (name, functions) in &listed {
            if functions.len() > 1 {
                let origins: Vec<&str> = functions.iter().map(|one| &*one.origins[0]).collect();
                problems.push(format!(
                    "`{name}` is listed more than once ({}): leave it in one file, with the other origins under `also`",
                    origins.join(", ")
                ));
            }
        }
        let rows = catalogue.functions();
        for row in rows.filter(|row| row.source != Source::Synthetic) {
            let mut names = row.names();
            let first = names.next().unwrap_or_default();
            for other in names.filter(|other| listed.contains_key(&other.to_ascii_lowercase())) {
                problems.push(format!(
                    "`{other}` is a second name of `{first}`, so it is no function of its own: take it off the list"
                ));
            }
            let Some(functions) = listed.get(&first.to_ascii_lowercase()) else {
                problems.push(format!(
                    "`{first}` has a row and is not on the list: add it to names/, to the file of `{}`",
                    row.origin
                ));
                continue;
            };
            let known = |id: &String| functions.iter().any(|one| one.origins.contains(id));
            for origin in row.origins.iter().filter(|origin| !known(&origin.id)) {
                problems.push(format!(
                    "the row of `{first}` has the origin `{}`, which the list does not name",
                    origin.id
                ));
            }
        }
        problems
    }

    /// The rules that need no row.
    fn problems_of_the_lists(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut once = |what: &str, ids: Vec<&str>| {
            let mut seen = BTreeSet::new();
            for id in ids {
                if !is_id(id) {
                    problems.push(format!("the {what} `{id}` is no id"));
                }
                if !seen.insert(id.to_owned()) {
                    problems.push(format!("the {what} `{id}` is there twice"));
                }
            }
            seen
        };
        let families = once("family", self.families.iter().map(|one| &*one.id).collect());
        let origins = once("origin", self.origins.iter().map(|one| &*one.id).collect());
        for function in &self.functions {
            let name = &function.name;
            if !is_id(name) || name.contains('-') {
                problems.push(format!(
                    "`{name}` is not a name: use letters, digits and `_`"
                ));
            }
            if !families.contains(&function.family) {
                problems.push(format!(
                    "`{name}` is of the family `{}`, which families.toml does not have",
                    function.family
                ));
            }
            let mut its = BTreeSet::new();
            for origin in &function.origins {
                if !origins.contains(origin) {
                    problems.push(format!(
                        "`{name}` has the origin `{origin}`, which has no file"
                    ));
                }
                if !its.insert(origin) {
                    problems.push(format!("`{name}` has the origin `{origin}` twice"));
                }
            }
            let (Page::Own(address) | Page::Wanted { seen_on: address }) = &function.page;
            if !address.starts_with("https://") {
                problems.push(format!(
                    "`{name}`: `{address}` is no https address of a page"
                ));
            }
        }
        problems
    }
}
