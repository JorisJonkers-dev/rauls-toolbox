// SPDX-License-Identifier: GPL-3.0-only

//! The comparison of two JSON schemas. Both are walked together from their roots, `$ref` within
//! the file is resolved, and `allOf`, `oneOf`, `anyOf`, `enum`, `const` and a list of types become
//! one list of choices, so that the same promise written in another way is no difference.
//! A keyword that the walk does not know is compared as it stands, and cannot be compared when it
//! differs or holds a `$ref`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::diff::{Difference, Rule, escape};

/// Keywords that say nothing about a document.
const TEXTS: &[&str] = &[
    "$defs",
    "definitions",
    "$schema",
    "$id",
    "$comment",
    "title",
    "description",
    "examples",
    "x-open-enum",
];

/// Keywords that the walk reads by itself.
const READ: &[&str] = &[
    "$ref",
    "allOf",
    "oneOf",
    "anyOf",
    "enum",
    "const",
    "type",
    "properties",
    "required",
    "items",
    "additionalProperties",
];

/// Keywords that narrow a type and hold no schema.
const LIMITS: &[&str] = &[
    "format",
    "pattern",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
    "multipleOf",
    "minLength",
    "maxLength",
    "minItems",
    "maxItems",
    "uniqueItems",
];

/// The words that count as a unit in a description, each with the name it is compared by.
/// Only plurals and short forms: "a second file" or "the tick in which" state no unit.
const UNITS: &[(&str, &str)] = &[
    ("ns", "nanoseconds"),
    ("nanoseconds", "nanoseconds"),
    ("microseconds", "microseconds"),
    ("ms", "milliseconds"),
    ("milliseconds", "milliseconds"),
    ("seconds", "seconds"),
    ("minutes", "minutes"),
    ("hours", "hours"),
    ("days", "days"),
    ("bytes", "bytes"),
    ("kb", "kb"),
    ("kib", "kib"),
    ("mb", "mb"),
    ("mib", "mib"),
    ("gb", "gb"),
    ("gib", "gib"),
    ("pixels", "pixels"),
    ("px", "pixels"),
    ("texels", "texels"),
    ("cells", "cells"),
    ("ticks", "ticks"),
    ("frames", "frames"),
    ("percent", "percent"),
    ("degrees", "degrees"),
    ("radians", "radians"),
    ("hz", "hertz"),
    ("hertz", "hertz"),
    ("metres", "metres"),
    ("meters", "metres"),
];

/// A place that several schemas apply to at once: their pointers in the file, sorted.
type Conjunction = Vec<String>;

/// The schemas that apply to one alternative of a place.
#[derive(Debug, Clone, Default)]
struct Branch {
    layers: Vec<String>,
    /// The lists and definitions this branch came through: what an open list is matched against.
    via: BTreeSet<String>,
    /// Where this alternative is written.
    home: String,
}

/// One alternative with one type, and one value when the schema names it.
#[derive(Debug)]
struct Choice {
    branch: Branch,
    kind: String,
    value: Option<String>,
    place: String,
}

/// What a choice is matched by.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Value(String),
    Tag(String),
    Type(String),
}

struct File<'a>(&'a Value);

impl<'a> File<'a> {
    fn object(&self, pointer: &str) -> Option<&'a Map<String, Value>> {
        self.0.pointer(pointer)?.as_object()
    }

    fn layers<'b>(
        &'b self,
        layers: &'b [String],
    ) -> impl Iterator<Item = (&'b String, &'a Map<String, Value>)> + 'b {
        layers
            .iter()
            .filter_map(|pointer| Some((pointer, self.object(pointer)?)))
    }

    /// Adds the schema at `pointer` to every branch, and splits the branches at its choices.
    fn add(
        &self,
        pointer: &str,
        mut branches: Vec<Branch>,
        refs: &mut Vec<String>,
    ) -> Result<Vec<Branch>, String> {
        let schema = self
            .0
            .pointer(pointer)
            .ok_or_else(|| format!("no schema at `#{pointer}`"))?;
        let object = match schema {
            Value::Bool(true) => return Ok(branches),
            Value::Bool(false) => None,
            Value::Object(object) => Some(object),
            _ => return Err(format!("`#{pointer}` is no schema")),
        };
        for branch in &mut branches {
            branch.layers.push(pointer.to_owned());
            if object.is_some_and(|object| object.contains_key("enum")) {
                branch.via.insert(pointer.to_owned());
            }
        }
        let Some(object) = object else {
            return Ok(branches);
        };
        if let Some(reference) = object.get("$ref") {
            let target = reference
                .as_str()
                .and_then(|text| text.strip_prefix('#'))
                .ok_or_else(|| format!("`$ref` {reference} leads out of the file"))?;
            if refs.iter().any(|seen| seen == target) {
                return Err(format!("`#{target}` is one of its own alternatives"));
            }
            refs.push(target.to_owned());
            for branch in &mut branches {
                branch.via.insert(target.to_owned());
                target.clone_into(&mut branch.home);
            }
            branches = self.add(target, branches, refs)?;
            refs.pop();
        }
        if let Some(all) = object.get("allOf").and_then(Value::as_array) {
            for index in 0..all.len() {
                branches = self.add(&format!("{pointer}/allOf/{index}"), branches, refs)?;
            }
        }
        for keyword in ["oneOf", "anyOf"] {
            let Some(list) = object.get(keyword).and_then(Value::as_array) else {
                continue;
            };
            let mut split = Vec::new();
            for index in 0..list.len() {
                let alternative = format!("{pointer}/{keyword}/{index}");
                let mut copies = branches.clone();
                for copy in &mut copies {
                    copy.via.insert(pointer.to_owned());
                    alternative.clone_into(&mut copy.home);
                }
                split.extend(self.add(&alternative, copies, refs)?);
            }
            if split.len() > 500 {
                return Err(format!("`#{pointer}` has too many alternatives"));
            }
            branches = split;
        }
        Ok(branches)
    }

    /// The choices of a place. A place that no schema names allows anything.
    fn choices(&self, at: &Conjunction) -> Result<Vec<Choice>, String> {
        let mut branches = vec![Branch {
            home: at.first().cloned().unwrap_or_default(),
            ..Branch::default()
        }];
        for pointer in at {
            branches = self.add(pointer, branches, &mut Vec::new())?;
        }
        let mut choices = Vec::new();
        for branch in branches {
            let mut types: Option<BTreeSet<String>> = None;
            let mut values: Option<Vec<(String, &Value)>> = None;
            let never = branch
                .layers
                .iter()
                .any(|pointer| self.0.pointer(pointer) == Some(&Value::Bool(false)));
            for (pointer, object) in self.layers(&branch.layers) {
                if let Some(of) = object.get("type") {
                    let these: BTreeSet<String> = of
                        .as_array()
                        .map_or_else(|| vec![of], |list| list.iter().collect())
                        .into_iter()
                        .filter_map(|one| one.as_str().map(str::to_owned))
                        .collect();
                    types = Some(match types {
                        Some(before) => before.intersection(&these).cloned().collect(),
                        None => these,
                    });
                }
                if let Some(one) = object.get("const") {
                    values = Some(vec![(format!("{pointer}/const"), one)]);
                } else if let Some(list) = object.get("enum").and_then(Value::as_array) {
                    values = Some(
                        list.iter()
                            .enumerate()
                            .map(|(index, one)| (format!("{pointer}/enum/{index}"), one))
                            .collect(),
                    );
                }
            }
            if let Some(values) = values {
                for (place, value) in values {
                    let kind = match value {
                        Value::Null => "null",
                        Value::Bool(_) => "boolean",
                        Value::Number(number) if number.is_f64() => "number",
                        Value::Number(_) => "integer",
                        Value::String(_) => "string",
                        Value::Array(_) => "array",
                        Value::Object(_) => "object",
                    };
                    let place = if place.ends_with("/const") {
                        branch.home.clone()
                    } else {
                        place
                    };
                    choices.push(Choice {
                        branch: branch.clone(),
                        kind: kind.to_owned(),
                        value: Some(value.to_string()),
                        place,
                    });
                }
                continue;
            }
            let kinds = if never {
                vec!["never".to_owned()]
            } else {
                types.map_or_else(|| vec!["any".to_owned()], |all| all.into_iter().collect())
            };
            for kind in kinds {
                choices.push(Choice {
                    place: branch.home.clone(),
                    branch: branch.clone(),
                    kind,
                    value: None,
                });
            }
        }
        Ok(choices)
    }

    fn properties(&self, choice: &Choice) -> BTreeMap<String, Conjunction> {
        let mut found: BTreeMap<String, Conjunction> = BTreeMap::new();
        for (pointer, object) in self.layers(&choice.branch.layers) {
            let Some(properties) = object.get("properties").and_then(Value::as_object) else {
                continue;
            };
            for name in properties.keys() {
                let at = format!("{pointer}/properties/{}", escape(name));
                found.entry(name.clone()).or_default().push(at);
            }
        }
        for at in found.values_mut() {
            at.sort();
        }
        found
    }

    fn required(&self, choice: &Choice) -> BTreeSet<String> {
        self.layers(&choice.branch.layers)
            .filter_map(|(_, object)| object.get("required")?.as_array())
            .flatten()
            .filter_map(|name| name.as_str().map(str::to_owned))
            .collect()
    }

    /// The one value that `name` has in this choice, which makes it a tag.
    fn tag(&self, choice: &Choice, name: &str) -> Option<String> {
        let at = self.properties(choice).remove(name)?;
        match self.choices(&at).ok()?.as_slice() {
            [only] => only.value.clone(),
            _ => None,
        }
    }

    /// Whether this choice refuses a field it does not know, and the schemas of such fields.
    fn others(&self, choice: &Choice) -> (bool, Conjunction) {
        let mut closed = false;
        let mut schemas = Vec::new();
        for (pointer, object) in self.layers(&choice.branch.layers) {
            match object.get("additionalProperties") {
                Some(Value::Bool(false)) => closed = true,
                Some(Value::Object(_)) => schemas.push(format!("{pointer}/additionalProperties")),
                _ => {}
            }
        }
        schemas.sort();
        (closed, schemas)
    }

    fn items(&self, choice: &Choice) -> Conjunction {
        let mut found: Conjunction = self
            .layers(&choice.branch.layers)
            .filter(|(_, object)| object.contains_key("items"))
            .map(|(pointer, _)| format!("{pointer}/items"))
            .collect();
        found.sort();
        found
    }

    fn units(&self, choice: &Choice) -> BTreeSet<&'static str> {
        self.layers(&choice.branch.layers)
            .filter_map(|(_, object)| object.get("description")?.as_str())
            .flat_map(units)
            .collect()
    }

    /// Every keyword that the walk does not read, with the values it has in this choice.
    fn rest(&self, choice: &Choice) -> BTreeMap<&'a str, Vec<&'a Value>> {
        let mut found: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
        for (_, object) in self.layers(&choice.branch.layers) {
            for (keyword, value) in object {
                let keyword = keyword.as_str();
                if !TEXTS.contains(&keyword) && !READ.contains(&keyword) {
                    found.entry(keyword).or_default().push(value);
                }
            }
        }
        for values in found.values_mut() {
            values.sort_by_key(ToString::to_string);
            values.dedup();
        }
        found
    }

    /// The choice as it is written, to tell alternatives without a tag from each other.
    fn written(&self, choice: &Choice) -> String {
        self.layers(&choice.branch.layers)
            .map(|(_, object)| Value::Object(object.clone()).to_string())
            .collect()
    }
}

/// The units that a text names.
fn units(text: &str) -> BTreeSet<&'static str> {
    let text = text.to_lowercase().replace('%', " percent ");
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter_map(|word| UNITS.iter().find(|(written, _)| *written == word))
        .map(|(_, unit)| *unit)
        .collect()
}

/// The property that tells the object alternatives of a place apart: one that each of them on both
/// sides has with one value.
fn tag_name(old: &File, a: &[Choice], new: &File, b: &[Choice]) -> Option<String> {
    let objects = |all: &[Choice]| {
        all.iter()
            .filter(|c| c.value.is_none() && c.kind == "object")
            .count()
    };
    if objects(a).max(objects(b)) < 2 {
        return None;
    }
    let sides = [(old, a), (new, b)];
    let mut all = sides.iter().flat_map(|(file, choices)| {
        choices
            .iter()
            .filter(|c| c.value.is_none() && c.kind == "object")
            .map(move |choice| (*file, choice))
    });
    let (file, first) = all.next()?;
    let rest: Vec<_> = all.collect();
    file.properties(first)
        .into_keys()
        .filter_map(|name| {
            let mut values = BTreeSet::from([file.tag(first, &name)?]);
            for (file, choice) in &rest {
                values.insert(file.tag(choice, &name)?);
            }
            Some((values.len(), name))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)))
        .map(|(_, name)| name)
}

fn keyed<'c>(
    file: &File,
    choices: &'c [Choice],
    tag: Option<&str>,
) -> BTreeMap<Key, Vec<&'c Choice>> {
    let mut found: BTreeMap<Key, Vec<&Choice>> = BTreeMap::new();
    for choice in choices {
        let tagged = tag
            .filter(|_| choice.kind == "object")
            .and_then(|name| file.tag(choice, name));
        let key = match (&choice.value, tagged) {
            (Some(value), _) => Key::Value(value.clone()),
            (None, Some(value)) => Key::Tag(value),
            (None, None) => Key::Type(choice.kind.clone()),
        };
        found.entry(key).or_default().push(choice);
    }
    found
}

/// Whether `new` is `old` with fields more: what a default of an object does when the object gains
/// a field.
fn grown(old: &[&Value], new: &[&Value]) -> bool {
    old.len() == new.len()
        && old.iter().zip(new).all(|(old, new)| match (old, new) {
            (Value::Object(old), Value::Object(new)) => {
                old.iter().all(|(name, value)| new.get(name) == Some(value))
            }
            _ => old == new,
        })
}

struct Walk<'a> {
    old: File<'a>,
    new: File<'a>,
    open: &'a BTreeSet<String>,
    seen: BTreeSet<(Conjunction, Conjunction)>,
    found: BTreeSet<Difference>,
}

impl Walk<'_> {
    fn report(&mut self, place: &str, rule: Rule) {
        self.found.insert(Difference::new(place, rule));
    }

    /// Compares one place of both files. `seen` ends the walk of a schema that holds itself.
    fn compare(&mut self, old: &Conjunction, new: &Conjunction, place: &str) {
        if !self.seen.insert((old.clone(), new.clone())) {
            return;
        }
        let (a, b) = match (self.old.choices(old), self.new.choices(new)) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(reason), _) | (_, Err(reason)) => {
                return self.report(place, Rule::CannotCompare(reason));
            }
        };
        let kinds =
            |all: &[Choice]| -> BTreeSet<String> { all.iter().map(|c| c.kind.clone()).collect() };
        let same_types = kinds(&a) == kinds(&b);
        if !same_types {
            self.report(place, Rule::AnotherType);
        }
        let tag = tag_name(&self.old, &a, &self.new, &b);
        let a = keyed(&self.old, &a, tag.as_deref());
        let b = keyed(&self.new, &b, tag.as_deref());
        // A value is new in a list only where there was a list before.
        let listed = a.keys().any(|key| !matches!(key, Key::Type(_)));
        let keys: BTreeSet<&Key> = a.keys().chain(b.keys()).collect();
        for key in keys {
            match (a.get(key), b.get(key)) {
                (Some(a), Some(b)) if a.len() == 1 && b.len() == 1 => {
                    self.choice(a[0], b[0], place);
                }
                (Some(a), Some(b)) => {
                    let old: Vec<String> = a.iter().map(|c| self.old.written(c)).collect();
                    let new: Vec<String> = b.iter().map(|c| self.new.written(c)).collect();
                    if old == new {
                        for (a, b) in a.iter().zip(b) {
                            self.choice(a, b, place);
                        }
                    } else {
                        let reason = "alternatives that no tag tells apart changed".to_owned();
                        self.report(place, Rule::CannotCompare(reason));
                    }
                }
                (Some(a), None) if !matches!(key, Key::Type(_)) => {
                    self.report(&a[0].place, Rule::ValueGone);
                }
                (None, Some(b)) if !matches!(key, Key::Type(_)) => {
                    if listed {
                        let open = self.open.contains(&b[0].place)
                            || b[0].branch.via.iter().any(|list| self.open.contains(list));
                        let rule = if open {
                            Rule::NewInOpenList
                        } else {
                            Rule::ValueAdded
                        };
                        self.report(&b[0].place, rule);
                    }
                }
                _ if same_types => self.report(place, Rule::AnotherType),
                _ => {}
            }
        }
    }

    /// Compares two alternatives that stand for the same thing.
    fn choice(&mut self, a: &Choice, b: &Choice, place: &str) {
        let (before, after) = (self.old.units(a), self.new.units(b));
        if !before.is_subset(&after) {
            self.report(place, Rule::AnotherUnit);
        }
        self.fields(a, b);
        let (old, new) = (self.old.items(a), self.new.items(b));
        if let Some(at) = new.first().or_else(|| old.first()).cloned() {
            self.compare(&old, &new, &at);
        }
        let ((old_closed, old), (new_closed, new)) = (self.old.others(a), self.new.others(b));
        if old_closed != new_closed || old.is_empty() != new.is_empty() {
            self.report(place, Rule::AnotherType);
        } else if let Some(at) = new.first().cloned() {
            self.compare(&old, &new, &at);
        }
        self.keywords(a, b, place);
    }

    fn fields(&mut self, a: &Choice, b: &Choice) {
        let (old, new) = (self.old.properties(a), self.new.properties(b));
        let (needed, needs) = (self.old.required(a), self.new.required(b));
        let closed = self.new.others(b).0;
        let names: BTreeSet<&String> = old
            .keys()
            .chain(new.keys())
            .chain(&needed)
            .chain(&needs)
            .collect();
        for name in names {
            match (old.get(name), new.get(name)) {
                (Some(old), None) => self.report(&old[0], Rule::FieldGone),
                (None, Some(new)) => {
                    let rule = if needs.contains(name) {
                        Rule::NewRequiredField
                    } else if closed {
                        Rule::NewFieldInClosedObject
                    } else {
                        Rule::NewOptionalField
                    };
                    self.report(&new[0], rule);
                }
                (old, new) => {
                    let at = new.map_or_else(
                        || format!("{}/required/{}", b.place, escape(name)),
                        |at| at[0].clone(),
                    );
                    match (needed.contains(name), needs.contains(name)) {
                        (false, true) => self.report(&at, Rule::NowRequired),
                        (true, false) => self.report(&at, Rule::NowOptional),
                        _ => {}
                    }
                    if let (Some(old), Some(new)) = (old, new) {
                        self.compare(old, new, &at);
                    }
                }
            }
        }
    }

    fn keywords(&mut self, a: &Choice, b: &Choice, place: &str) {
        let (old, new) = (self.old.rest(a), self.new.rest(b));
        let keywords: BTreeSet<&str> = old.keys().chain(new.keys()).copied().collect();
        for keyword in keywords {
            let before = old.get(keyword).map_or(&[][..], Vec::as_slice);
            let after = new.get(keyword).map_or(&[][..], Vec::as_slice);
            let known = keyword == "default" || LIMITS.contains(&keyword);
            let follows = !known
                && (keyword.starts_with('$')
                    || after.iter().any(|v| v.to_string().contains("\"$ref\"")));
            let rule = match (before == after, keyword) {
                _ if follows => Rule::CannotCompare(format!("`{keyword}` is not read")),
                (true, _) => continue,
                (false, "default") if grown(before, after) => continue,
                (false, "default") => Rule::AnotherDefault,
                (false, _) if known => Rule::AnotherType,
                (false, _) => Rule::CannotCompare(format!("`{keyword}` is not read")),
            };
            self.report(place, rule);
        }
    }
}

/// The differences between two schemas. `open` holds the pointers of the lists of the new schema
/// that a reader need not understand completely.
pub fn compare(old: &Value, new: &Value, open: &BTreeSet<String>) -> Vec<Difference> {
    if old == new {
        return Vec::new();
    }
    let mut walk = Walk {
        old: File(old),
        new: File(new),
        open,
        seen: BTreeSet::new(),
        found: BTreeSet::new(),
    };
    let root = vec![String::new()];
    let describes = |schema: &Value| {
        schema
            .as_object()
            .is_none_or(|object| object.keys().any(|key| !TEXTS.contains(&key.as_str())))
    };
    if describes(old) || describes(new) {
        walk.compare(&root, &root, "");
    } else {
        let reason = "the schema describes no document at its root".to_owned();
        walk.report("", Rule::CannotCompare(reason));
    }
    walk.found.into_iter().collect()
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
