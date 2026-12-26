// SPDX-License-Identifier: GPL-3.0-only

//! What the rows offer to the author of a mod: one description, from which the reference and the library of every
//! language are written.
//!
//! [`Surface::of`] makes it from the rows and from the list of names. [`Surface::json`] writes it as `api.json`, for
//! programs that are not written in Rust, and [`files`] writes it with the pages for readers. Whoever writes a library reads one of the two and never a row, so a new
//! language costs one writer.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use crate::names::{Listed, ListedOrigin, Names};
use crate::row::{Capability, Effect, Function, On, Origin, Source, ValueType};

mod json;
pub mod name;
mod page;
#[cfg(test)]
mod tests;

use name::InEachLanguage;
pub use page::{LIMIT, files};

/// The version of the form of `api.json`. A change after which an older reader goes wrong makes it higher; a new key
/// does not.
pub const SCHEMA: u32 = 1;

/// A family of functions, as a page of the reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyOf {
    /// The word that a function names.
    pub id: String,
    /// The name for readers.
    pub title: String,
}

/// A value that a call gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Argument {
    /// The name in the row.
    pub name: String,
    /// The name in each language.
    pub names: InEachLanguage,
    /// The kind of the value.
    pub ty: ValueType,
    /// The kind of the form, for a form whose page says it.
    pub kind: Option<crate::row::FormKind>,
    /// Whether a call may leave it out.
    pub optional: bool,
}

/// The values that a call may give after the others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Following {
    /// One of them.
    pub each: Argument,
    /// The most there may be.
    pub most: usize,
}

/// One function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Described {
    /// The old name, by which scripts call it. It is the key.
    pub name: String,
    /// The other old names. They give no second function in any language.
    pub also: Vec<String>,
    /// The name in each language.
    pub names: InEachLanguage,
    /// The id of its family. `None` for a function that is not on the list of names, such as one of a mod.
    pub family: Option<String>,
    /// Every origin that has it, with the version of the extender that brought it.
    pub origins: Vec<Origin>,
    /// What it does.
    pub summary: String,
    /// What it is called on. In every language that is the first parameter, `on`.
    pub on: Option<On>,
    /// The parameters after that.
    pub params: Vec<Argument>,
    /// What a call may give after the parameters.
    pub rest: Option<Following>,
    /// The kind of the result.
    pub returns: ValueType,
    /// Whether it reads or writes.
    pub effect: Effect,
    /// The permissions that a code mod needs to call it, such as `light.write`, or why no code mod can.
    pub permissions: Result<Vec<String>, Refused>,
    /// Whether it works: whether code is bound to it.
    pub works: bool,
    /// The version of the table since which it works.
    pub since: Option<NonZeroU32>,
    /// The evidence, for a documented function the address of its page.
    pub source: Source,
}

impl Described {
    fn of(row: &Function, names: &Names) -> Self {
        let argument = |name: &str, ty, kind, optional| Argument {
            name: name.to_owned(),
            names: InEachLanguage::of(name),
            ty,
            kind,
            optional,
        };
        let params = row.params.iter();
        let params = params.map(|one| argument(&one.name, one.ty, one.kind, one.optional));
        Self {
            name: row.name.clone(),
            also: row.alias.clone(),
            names: InEachLanguage::of(&row.name),
            family: names.get(&row.name).map(|listed| listed.family.clone()),
            origins: row.origins.clone(),
            summary: row.summary.clone(),
            on: row.on.clone(),
            params: params.collect(),
            rest: row.rest.as_ref().map(|rest| Following {
                each: argument(&rest.name, rest.ty, None, true),
                most: rest.most,
            }),
            returns: row.returns,
            effect: row.effect,
            permissions: permissions(row),
            works: row.built,
            since: row.since,
            source: row.source.clone(),
        }
    }
}

/// Why no code mod can call a function (docs/design/code-mods.md, Calling the function table).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// It reads or writes a file, and a code mod gets none (D24).
    Files,
    /// It changes something, and returns a value that the caller needs at once.
    Both,
    /// Nobody has said yet whether it reads or writes.
    Unsorted,
}

impl Refused {
    /// The word for it in `api.json`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Files => "files",
            Self::Both => "both",
            Self::Unsorted => "unsorted",
        }
    }

    /// The reason for readers, after "because".
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::Files => "it uses files, and a code mod gets none",
            Self::Both => "it changes something and returns a value at once",
            Self::Unsorted => "nobody has said yet whether it reads or writes",
        }
    }
}

/// The permissions that the host of code mods asks for a call. It is the rule of `needed` in the crate
/// `nvengine-codemod`: what a row writes on the screen is shown, and a sound is run.
fn permissions(row: &Function) -> Result<Vec<String>, Refused> {
    if row.needs.contains(&Capability::Files) {
        return Err(Refused::Files);
    }
    let reads = match row.effect {
        Effect::Reads => true,
        Effect::Writes => false,
        Effect::Both => return Err(Refused::Both),
        Effect::Unsorted => return Err(Refused::Unsorted),
    };
    let needs = row.needs.iter().map(|part| {
        let does = match part {
            _ if reads => "read",
            Capability::Ui => "show",
            Capability::Sound => "run",
            _ => "write",
        };
        format!("{part}.{does}")
    });
    Ok(needs.collect())
}

/// Every function with what a caller has to know about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Surface {
    /// The version of the table: the newest one that a row names.
    pub table: u32,
    /// The families, in the order in which their functions are built.
    pub families: Vec<FamilyOf>,
    /// The origins, in the order of their lists.
    pub origins: Vec<ListedOrigin>,
    /// The functions that have a row, by name.
    pub functions: Vec<Described>,
    /// The functions of which only the name, the family and the page are known, by name. They are in the reference and
    /// not in `api.json`: a library can offer nothing for them.
    pub undescribed: Vec<Listed>,
}

impl Surface {
    /// The description of these rows. `names` gives them their families, and the functions without a row.
    ///
    /// The rows do not have to be on the list: a program can add those of its own.
    #[must_use]
    pub fn of<'a>(rows: impl IntoIterator<Item = &'a Function>, names: &Names) -> Self {
        let mut with_a_row = BTreeSet::new();
        let mut functions = Vec::new();
        for row in rows {
            with_a_row.extend(row.names().map(str::to_ascii_lowercase));
            functions.push(Described::of(row, names));
        }
        functions.sort_by_cached_key(|one| one.name.to_ascii_lowercase());
        let listed = names.functions.iter();
        let mut undescribed: Vec<Listed> = listed
            .filter(|one| !with_a_row.contains(&one.name.to_ascii_lowercase()))
            .cloned()
            .collect();
        undescribed.sort_by_cached_key(|one| one.name.to_ascii_lowercase());
        let since = functions.iter().filter_map(|one| one.since);
        Self {
            table: since.max().map_or(0, NonZeroU32::get),
            families: names
                .families
                .iter()
                .map(|family| FamilyOf {
                    id: family.id.clone(),
                    title: family.title.clone(),
                })
                .collect(),
            origins: names.origins.clone(),
            functions,
            undescribed,
        }
    }
}
