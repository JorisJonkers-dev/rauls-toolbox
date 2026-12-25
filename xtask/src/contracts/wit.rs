// SPDX-License-Identifier: GPL-3.0-only

//! The comparison of two WIT files. No parser for WIT is in the lock file, so this reads the
//! subset that the interface of code mods uses (a package line, interfaces with `use`, `type`,
//! `record`, `variant` and functions, and worlds with `import` and `export`) and refuses what it
//! does not know.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};

use super::diff::{Difference, Rule};

/// One WIT file as a list of its items.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Package {
    /// `namespace:name`, without the version.
    pub name: String,
    pub version: (u64, u64, u64),
    /// Each item by its place, such as `/types/value/int`, with what it is.
    pub items: BTreeMap<String, String>,
    /// The fields of each record and the cases of each variant, in their order.
    order: BTreeMap<String, Vec<String>>,
}

struct Words<'a> {
    words: Vec<&'a str>,
    next: usize,
}

impl<'a> Words<'a> {
    fn read(text: &'a str) -> Result<Self> {
        let mut words = Vec::new();
        for line in text.lines() {
            let mut rest = line.split_once("//").map_or(line, |(code, _)| code);
            while let Some(first) = rest.trim_start().chars().next() {
                rest = rest.trim_start();
                let name = |c: char| c.is_ascii_alphanumeric() || "-_%".contains(c);
                let length = if rest.starts_with("->") {
                    2
                } else if name(first) {
                    rest.find(|c| !name(c)).unwrap_or(rest.len())
                } else if "{}()<>,:;=.@".contains(first) {
                    1
                } else {
                    bail!("the reader of WIT does not know `{first}`");
                };
                words.push(&rest[..length]);
                rest = &rest[length..];
            }
        }
        Ok(Self { words, next: 0 })
    }

    fn peek(&self) -> Option<&'a str> {
        self.words.get(self.next).copied()
    }

    fn take(&mut self) -> Result<&'a str> {
        let word = self.peek().context("the WIT file ends too early")?;
        self.next += 1;
        Ok(word)
    }

    fn is(&mut self, word: &str) -> bool {
        let found = self.peek() == Some(word);
        self.next += usize::from(found);
        found
    }

    fn expect(&mut self, word: &str) -> Result<()> {
        let found = self.take()?;
        if found != word {
            bail!("the reader of WIT expected `{word}` and found `{found}`");
        }
        Ok(())
    }

    fn name(&mut self) -> Result<&'a str> {
        let word = self.take()?;
        if !word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '%' || c == '_') {
            bail!("the reader of WIT expected a name and found `{word}`");
        }
        Ok(word)
    }

    /// A type, written the same way whatever the spacing was.
    fn of_type(&mut self) -> Result<String> {
        let name = self.name()?;
        if !self.is("<") {
            return Ok(name.to_owned());
        }
        if !["list", "option", "tuple", "result"].contains(&name) {
            bail!("the reader of WIT does not know `{name}<…>`");
        }
        let mut inner = Vec::new();
        while !self.is(">") {
            inner.push(self.of_type()?);
            self.is(",");
        }
        Ok(format!("{name}<{}>", inner.join(", ")))
    }
}

impl Package {
    fn put(&mut self, place: String, what: String) -> Result<()> {
        match self.items.entry(place) {
            Entry::Vacant(free) => free.insert(what),
            Entry::Occupied(taken) => bail!("`{}` is written twice", taken.key()),
        };
        Ok(())
    }

    fn member(&mut self, of: &str, name: &str, what: &str) -> Result<()> {
        self.order
            .entry(of.to_owned())
            .or_default()
            .push(name.to_owned());
        self.put(format!("{of}/{name}"), what.to_owned())
    }

    /// Reads one item of an interface, whose first word was taken.
    fn item(&mut self, words: &mut Words, interface: &str, word: &str) -> Result<()> {
        match word {
            "use" => {
                let from = words.name()?;
                words.expect(".")?;
                words.expect("{")?;
                while !words.is("}") {
                    let name = words.name()?;
                    self.put(format!("{interface}/{name}"), format!("use {from}.{name}"))?;
                    words.is(",");
                }
                words.expect(";")
            }
            "type" => {
                let name = words.name()?;
                words.expect("=")?;
                let of = words.of_type()?;
                self.put(format!("{interface}/{name}"), format!("type {of}"))?;
                words.expect(";")
            }
            "record" | "variant" => {
                let at = format!("{interface}/{}", words.name()?);
                self.put(at.clone(), word.to_owned())?;
                words.expect("{")?;
                while !words.is("}") {
                    let name = words.name()?;
                    let what = if word == "record" {
                        words.expect(":")?;
                        format!("field {}", words.of_type()?)
                    } else if words.is("(") {
                        let of = words.of_type()?;
                        words.expect(")")?;
                        format!("case({of})")
                    } else {
                        "case".to_owned()
                    };
                    self.member(&at, name, &what)?;
                    words.is(",");
                }
                Ok(())
            }
            name => {
                if !words.is(":") {
                    bail!("the reader of WIT does not know `{name}`");
                }
                words.expect("func")?;
                words.expect("(")?;
                let mut arguments = Vec::new();
                while !words.is(")") {
                    let argument = words.name()?;
                    words.expect(":")?;
                    arguments.push(format!("{argument}: {}", words.of_type()?));
                    words.is(",");
                }
                let mut what = format!("func({})", arguments.join(", "));
                if words.is("->") {
                    what = format!("{what} -> {}", words.of_type()?);
                }
                self.put(format!("{interface}/{name}"), what)?;
                words.expect(";")
            }
        }
    }

    pub fn read(text: &str) -> Result<Self> {
        let mut words = Words::read(text)?;
        let mut package = Self::default();
        words.expect("package")?;
        let namespace = words.name()?;
        words.expect(":")?;
        package.name = format!("{namespace}:{}", words.name()?);
        words.expect("@")?;
        let mut number = || -> Result<u64> { Ok(words.take()?.parse()?) };
        let major = number().context("the version of the package is no number")?;
        words.expect(".")?;
        let mut number = || -> Result<u64> { Ok(words.take()?.parse()?) };
        let minor = number().context("the version of the package is no number")?;
        words.expect(".")?;
        let mut number = || -> Result<u64> { Ok(words.take()?.parse()?) };
        let patch = number().context("the version of the package is no number")?;
        package.version = (major, minor, patch);
        words.expect(";")?;
        while words.peek().is_some() {
            let kind = words.take()?;
            if kind != "interface" && kind != "world" {
                bail!("the reader of WIT does not know `{kind}`");
            }
            let at = format!("/{}", words.name()?);
            package.put(at.clone(), kind.to_owned())?;
            words.expect("{")?;
            while !words.is("}") {
                let word = words.take()?;
                if kind == "interface" {
                    package.item(&mut words, &at, word)?;
                } else if word == "import" || word == "export" {
                    let name = words.name()?;
                    package.put(format!("{at}/{word}/{name}"), word.to_owned())?;
                    words.expect(";")?;
                } else {
                    bail!("the reader of WIT does not know `{word}` in a world");
                }
            }
        }
        Ok(package)
    }

    /// Whether this is a new version of `before`: a new major, or before 1.0 a new minor.
    pub fn is_new_version_of(&self, before: &Self) -> bool {
        let (major, minor, _) = self.version;
        let (old_major, old_minor, _) = before.version;
        major > old_major || (major == 0 && old_major == 0 && minor > old_minor)
    }

    /// Whether a world asks a mod for the functions of this interface.
    fn exported(&self, interface: &str) -> bool {
        self.items.iter().any(|(place, what)| {
            what == "export" && place.ends_with(&format!("/export{interface}"))
        })
    }
}

/// The place above a place.
fn parent(place: &str) -> &str {
    place.rsplit_once('/').map_or("", |(parent, _)| parent)
}

/// The differences between two WIT files. `open` holds the places of variants that a reader need
/// not understand completely.
pub fn compare(old: &Package, new: &Package, open: &BTreeSet<String>) -> Vec<Difference> {
    let mut found = BTreeSet::new();
    if old.name != new.name {
        found.insert(Difference::new("/package", Rule::Gone));
    }
    for (place, what) in &old.items {
        match new.items.get(place) {
            // What goes with its parent is said once.
            None if parent(place).is_empty() || new.items.contains_key(parent(place)) => {
                found.insert(Difference::new(place, Rule::Gone));
            }
            Some(now) if now != what => {
                found.insert(Difference::new(place, Rule::AnotherType));
            }
            _ => {}
        }
    }
    for (place, what) in &new.items {
        let above = parent(place);
        if old.items.contains_key(place) {
            continue;
        }
        // A world has `import` and `export` between it and its items.
        let holder = if what == "import" || what == "export" {
            parent(above)
        } else {
            above
        };
        if !holder.is_empty() && !old.items.contains_key(holder) {
            continue;
        }
        let rule = match new.items.get(holder).map(String::as_str) {
            Some("record") => Rule::NewRequiredField,
            Some("variant") if open.contains(holder) => Rule::NewInOpenList,
            Some("variant") => Rule::ValueAdded,
            _ if what == "export" => Rule::NewDemand,
            Some("interface") if what.starts_with("func") && new.exported(holder) => {
                Rule::NewDemand
            }
            _ => Rule::NewItem,
        };
        found.insert(Difference::new(place, rule));
    }
    for (at, before) in &old.order {
        let Some(after) = new.order.get(at) else {
            continue;
        };
        let kept = |list: &[String], other: &[String]| -> Vec<String> {
            list.iter().filter(|n| other.contains(n)).cloned().collect()
        };
        if kept(before, after) != kept(after, before) {
            found.insert(Difference::new(at, Rule::Reordered));
        }
    }
    found.into_iter().collect()
}

#[cfg(test)]
#[path = "wit_tests.rs"]
mod tests;
