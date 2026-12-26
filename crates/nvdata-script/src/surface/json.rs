// SPDX-License-Identifier: GPL-3.0-only

//! The description of the functions as JSON: every key is there for every function, and each function is on one line,
//! so that a change of the table shows as the lines of what changed.
//!
//! The few forms of JSON that are needed are written here, so that the crate gets no dependency for them.

use std::fmt;

use super::name::{InEachLanguage, Language};
use super::{Argument, Described, SCHEMA, Surface};
use crate::row::FormKind;

/// A piece of JSON.
enum Json {
    Null,
    Bool(bool),
    Number(u64),
    Text(String),
    List(Vec<Self>),
    Object(Vec<(&'static str, Self)>),
}

impl Json {
    fn text(text: impl fmt::Display) -> Self {
        Self::Text(text.to_string())
    }

    fn texts(texts: &[String]) -> Self {
        Self::List(texts.iter().map(Self::text).collect())
    }

    fn or_null(value: Option<Self>) -> Self {
        value.unwrap_or(Self::Null)
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("null"),
            Self::Bool(value) => write!(f, "{value}"),
            Self::Number(value) => write!(f, "{value}"),
            Self::Text(text) => quoted(f, text),
            Self::List(values) => {
                f.write_str("[")?;
                for (at, value) in values.iter().enumerate() {
                    let comma = if at == 0 { "" } else { ", " };
                    write!(f, "{comma}{value}")?;
                }
                f.write_str("]")
            }
            Self::Object(values) => {
                f.write_str("{")?;
                for (at, (key, value)) in values.iter().enumerate() {
                    let comma = if at == 0 { "" } else { ", " };
                    write!(f, "{comma}\"{key}\": {value}")?;
                }
                f.write_str("}")
            }
        }
    }
}

fn quoted(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    f.write_str("\"")?;
    for letter in text.chars() {
        match letter {
            '"' => f.write_str("\\\"")?,
            '\\' => f.write_str("\\\\")?,
            '\n' => f.write_str("\\n")?,
            control if control < ' ' => write!(f, "\\u{:04x}", u32::from(control))?,
            letter => write!(f, "{letter}")?,
        }
    }
    f.write_str("\"")
}

fn names(names: &InEachLanguage) -> Json {
    let names = names.iter();
    Json::Object(
        names
            .map(|(language, name)| (language.id(), Json::text(name)))
            .collect(),
    )
}

fn kind(kind: Option<FormKind>) -> Json {
    Json::or_null(kind.map(Json::text))
}

/// The keys of every value that a call gives.
fn argument(argument: &Argument) -> Vec<(&'static str, Json)> {
    vec![
        ("name", Json::text(&argument.name)),
        ("names", names(&argument.names)),
        ("type", Json::text(argument.ty)),
        ("kind", kind(argument.kind)),
    ]
}

fn function(function: &Described) -> Json {
    let origins = function.origins.iter().map(|origin| {
        let since = origin.since.as_ref().map(Json::text);
        Json::Object(vec![
            ("id", Json::text(&origin.id)),
            ("since", Json::or_null(since)),
        ])
    });
    let on = function.on.as_ref().map(|on| {
        let or = on.or.as_ref().map(Json::text);
        Json::Object(vec![
            ("kind", Json::text(on.kind)),
            ("or", Json::or_null(or)),
        ])
    });
    let params = function.params.iter().map(|param| {
        let mut keys = argument(param);
        keys.push(("optional", Json::Bool(param.optional)));
        Json::Object(keys)
    });
    let rest = function.rest.as_ref().map(|rest| {
        let mut keys = argument(&rest.each);
        keys.push(("most", Json::Number(rest.most as u64)));
        Json::Object(keys)
    });
    let permissions = function.permissions.as_deref();
    let refused = permissions.err().map(|why| Json::text(why.name()));
    let since = function.since.map(|since| Json::Number(since.get().into()));
    Json::Object(vec![
        ("name", Json::text(&function.name)),
        ("also", Json::texts(&function.also)),
        ("names", names(&function.names)),
        (
            "family",
            Json::or_null(function.family.as_ref().map(Json::text)),
        ),
        ("origins", Json::List(origins.collect())),
        ("summary", Json::text(&function.summary)),
        ("on", Json::or_null(on)),
        ("params", Json::List(params.collect())),
        ("rest", Json::or_null(rest)),
        ("returns", Json::text(function.returns)),
        ("effect", Json::text(function.effect)),
        (
            "permissions",
            Json::or_null(permissions.ok().map(Json::texts)),
        ),
        ("refused", Json::or_null(refused)),
        ("works", Json::Bool(function.works)),
        ("since", Json::or_null(since)),
        ("source", Json::text(&function.source)),
    ])
}

/// A word with the text that explains it.
fn explained(word: &'static str, id: &str, text: &str) -> Json {
    Json::Object(vec![("id", Json::text(id)), (word, Json::text(text))])
}

impl Surface {
    /// The text of `api.json`. The page of the reference says what each key means.
    #[must_use]
    pub fn json(&self) -> String {
        let languages = Language::ALL.iter();
        let kinds = FormKind::ALL.iter();
        let families = self.families.iter();
        let origins = self.origins.iter();
        let lists: [(&str, Vec<Json>); 5] = [
            (
                "languages",
                languages
                    .map(|one| explained("title", one.id(), one.title()))
                    .collect(),
            ),
            (
                "kinds",
                kinds
                    .map(|one| explained("about", one.name(), one.about()))
                    .collect(),
            ),
            (
                "families",
                families
                    .map(|one| explained("title", &one.id, &one.title))
                    .collect(),
            ),
            (
                "origins",
                origins
                    .map(|one| explained("title", &one.id, &one.title))
                    .collect(),
            ),
            ("functions", self.functions.iter().map(function).collect()),
        ];
        let lists = lists.map(|(key, values)| {
            let values: Vec<String> = values.iter().map(|value| format!("\n{value}")).collect();
            format!("\"{key}\": [{}\n]", values.join(","))
        });
        format!(
            "{{\n\"schema\": {SCHEMA},\n\"table\": {},\n{}\n}}\n",
            self.table,
            lists.join(",\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Json;

    #[test]
    fn a_text_keeps_every_letter() {
        let text = Json::text("a \"b\" \\ c\nd\te \u{e9}");
        assert_eq!(
            text.to_string(),
            "\"a \\\"b\\\" \\\\ c\\nd\\u0009e \u{e9}\""
        );
    }

    #[test]
    fn an_empty_list_and_an_empty_object_are_json_too() {
        let both = Json::Object(vec![
            ("list", Json::List(Vec::new())),
            ("object", Json::Object(Vec::new())),
            ("nothing", Json::or_null(None)),
        ]);
        assert_eq!(
            both.to_string(),
            "{\"list\": [], \"object\": {}, \"nothing\": null}"
        );
    }
}
