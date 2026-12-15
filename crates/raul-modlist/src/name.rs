// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! What an archive's file name says (ADR-0023, "Manual is the floor"): the mod's name, its Nexus mod id, its version, its
//! upload time, the " (1)" a browser adds to a second copy and the extension. Nexus names a download
//! `<name>-<mod id>-<version>-<upload time>.<ext>` (the version's dots become dashes: `Name-12345-1-6-1-1700000000.7z`),
//! its collections `<name> <mod id> <version> <date>T<time>Z <random>.<ext>`; a site or an author names it as they like
//! (`Mod_8.95.7z`, `Mod v1.2b.7z`, `Mod_1_6_1.7z`). Nothing here reads a disk.

use std::cmp::Ordering;

/// The extensions of the archives raul takes in, lower case, without the dot.
pub const ARCHIVE_EXTENSIONS: [&str; 4] = ["7z", "zip", "rar", "fomod"];

/// The endings of a file a browser or a download manager is still writing, lower case.
pub const PARTIAL_ENDINGS: [&str; 9] = [
    ".part",
    ".crdownload",
    ".download",
    ".partial",
    ".opdownload",
    ".aria2",
    ".tmp",
    ".raul-part",
    ".!ut",
];

/// A name taken apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedName {
    /// The mod's name as written, without its id, version, time and copy mark.
    pub base: String,
    /// [`ParsedName::base`] as compared: lower case, with spaces as underscores.
    pub key: String,
    /// The Nexus mod id, when the name carries one.
    pub mod_id: Option<u64>,
    /// The version, its parts joined by dots (`1.6.1`), as written otherwise (`v1.2b`, `AK2`).
    pub version: Option<String>,
    /// The upload time in Unix seconds, when the name carries one.
    pub stamp: Option<u64>,
    /// The number of the " (2)" a browser adds to a second copy.
    pub copy: Option<u32>,
    /// The extension, lower case, without the dot; empty when the name has no archive extension.
    pub ext: String,
}

/// A name as compared: lower case, spaces as underscores (a browser keeps what a site wrote, either way), and without
/// the " (1)" a browser adds to a second copy.
#[must_use]
pub fn normalize(name: &str) -> String {
    let lower = name.to_lowercase();
    let (stem, ext) = split_ext(&lower);
    let (stem, _) = strip_copy(stem);
    underscored(&format!("{stem}{ext}"))
}

/// Spaces as underscores, and a run of them as one.
fn underscored(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = false;
    for c in text.chars() {
        let sep = c == ' ' || c == '_';
        if sep && last {
            continue;
        }
        out.push(if sep { '_' } else { c });
        last = sep;
    }
    out.trim_matches('_').to_owned()
}

/// The stem and the extension (with its dot) when the name ends in an archive extension, else the whole name.
fn split_ext(name: &str) -> (&str, &str) {
    if let Some(dot) = name.rfind('.') {
        let ext = &name[dot + 1..];
        if ARCHIVE_EXTENSIONS
            .iter()
            .any(|e| e.eq_ignore_ascii_case(ext))
        {
            return (&name[..dot], &name[dot..]);
        }
    }
    (name, "")
}

/// The stem without a trailing " (2)", and the 2.
fn strip_copy(stem: &str) -> (&str, Option<u32>) {
    let trimmed = stem.trim_end();
    if let Some(inner) = trimmed.strip_suffix(')')
        && let Some((head, n)) = inner.rsplit_once('(')
        && !n.is_empty()
        && n.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = n.parse()
    {
        return (head.trim_end(), Some(n));
    }
    (stem, None)
}

/// Whether the name is one an archive has (`.7z`, `.zip`, `.rar`, `.fomod`) and not a hidden, temporary or partial file.
#[must_use]
pub fn is_archive(name: &str) -> bool {
    if name.starts_with('.') || name.starts_with("~$") || is_partial(name) {
        return false;
    }
    let lower = name.to_lowercase();
    ARCHIVE_EXTENSIONS
        .iter()
        .any(|e| lower.ends_with(&format!(".{e}")))
}

/// Whether the name is one of a download that is not finished: a browser's or a download manager's temporary file
/// (`.part`, `.crdownload`, `.download`, ...), also with the archive's own extension before it (`Mod.7z.part`).
#[must_use]
pub fn is_partial(name: &str) -> bool {
    let lower = name.to_lowercase();
    PARTIAL_ENDINGS.iter().any(|e| lower.ends_with(e))
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// A Nexus upload time: ten digits, between 2000 and 2100.
fn is_stamp(token: &str) -> Option<u64> {
    if token.len() == 10 && is_digits(token) {
        let n: u64 = token.parse().ok()?;
        (946_684_800..=4_102_444_800).contains(&n).then_some(n)
    } else {
        None
    }
}

/// The Unix seconds of a UTC date and time.
fn unix(year: i64, month: i64, day: i64, hour: i64, minute: i64) -> u64 {
    // Days from civil, after Howard Hinnant.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400 + hour * 3_600 + minute * 60).unwrap_or(0)
}

/// `2026-08-30T23-33Z` as Unix seconds.
fn collection_time(token: &str) -> Option<u64> {
    let stamp = token.strip_suffix('Z')?;
    let (date, time) = stamp.split_once('T')?;
    let date: Vec<&str> = date.split('-').collect();
    let time: Vec<&str> = time.split('-').collect();
    let ([year, month, day], [hour, minute]) = (date.as_slice(), time.as_slice()) else {
        return None;
    };
    if ![year, month, day, hour, minute]
        .iter()
        .all(|part| is_digits(part))
        || year.len() != 4
    {
        return None;
    }
    let number = |part: &str| part.parse::<i64>().ok();
    Some(unix(
        number(year)?,
        number(month)?,
        number(day)?,
        number(hour)?,
        number(minute)?,
    ))
}

/// A version as a name writes it: `v` and a number with dots, and perhaps a letter (`8.95`, `v1.2b`, `948.1`).
fn is_version_token(token: &str) -> bool {
    // A pre-release tail (`1.0rc2`, `2.1beta`, `3.0alpha1`) is part of the version.
    let lower = token.to_lowercase();
    let token = ["rc", "beta", "alpha", "pre"]
        .iter()
        .find_map(|tag| {
            lower.rfind(tag).and_then(|at| {
                let after = &lower[at + tag.len()..];
                let head = &token[..at];
                (at > 0
                    && head.ends_with(|c: char| c.is_ascii_digit())
                    && after.chars().all(|c| c.is_ascii_digit()))
                .then_some(head)
            })
        })
        .unwrap_or(token);
    let t = token
        .strip_prefix(['v', 'V'])
        .unwrap_or(token)
        .trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let letters = token.len()
        - token
            .trim_end_matches(|c: char| c.is_ascii_alphabetic())
            .len();
    !t.is_empty()
        && letters <= 1
        && t.split('.').all(is_digits)
        && !t.starts_with('.')
        && !t.ends_with('.')
}

/// The numbers and letters after the Nexus mod id: the version, and the upload time when the last token is one.
fn nexus_tail(tail: &[&str]) -> Option<(Option<String>, Option<u64>)> {
    if tail.is_empty()
        || tail.len() > 8
        || !tail.iter().all(|t| {
            !t.is_empty()
                && t.len() <= 12
                && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.')
        })
    {
        return None;
    }
    let (parts, stamp) = match tail.split_last() {
        Some((last, rest)) if !rest.is_empty() => match is_stamp(last) {
            Some(s) => (rest, Some(s)),
            None => (tail, None),
        },
        _ => (tail, None),
    };
    Some((Some(parts.join(".")), stamp))
}

/// `Name 79005 1.5 2026-08-30T23-33Z rN7Ei2On`: how a Nexus collection names a file.
fn collection_style(stem: &str) -> Option<(String, u64, String, u64)> {
    let tokens: Vec<&str> = stem.split(' ').collect();
    let n = tokens.len();
    if n < 5 {
        return None;
    }
    let random = tokens[n - 1];
    if random.len() < 6 || !random.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    let time = collection_time(tokens[n - 2])?;
    let version = tokens[n - 3];
    let id = tokens[n - 4];
    if !is_digits(id) || !version.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((
        tokens[..n - 4].join(" "),
        id.parse().ok()?,
        version.to_owned(),
        time,
    ))
}

/// `Name-12345-1-6-1-1700000000`: how Nexus names a download.
fn nexus_style(stem: &str) -> Option<(String, u64, Option<String>, Option<u64>)> {
    let tokens: Vec<&str> = stem.split('-').collect();
    for i in 1..tokens.len() {
        let t = tokens[i];
        if (2..=7).contains(&t.len())
            && is_digits(t)
            && let Some((version, stamp)) = nexus_tail(&tokens[i + 1..])
        {
            return Some((tokens[..i].join("-"), t.parse().ok()?, version, stamp));
        }
    }
    None
}

/// A name that no site wrote: the version is whatever number-like words end it (`Mod_8.95`, `Mod 948.1`, `Mod_1_6_1`,
/// `Mod v1.2b`), after a trailing `[site]` or `(note)`.
fn plain_style(stem: &str) -> (String, Option<String>) {
    let mut rest = stem.trim_end();
    loop {
        let before = rest.len();
        for (open, close) in [('[', ']'), ('(', ')')] {
            if let Some((head, _)) = rest.strip_suffix(close).and_then(|s| s.rsplit_once(open)) {
                rest = head.trim_end();
            }
        }
        if rest.len() == before {
            break;
        }
    }
    let mut version: Vec<&str> = Vec::new();
    while let Some(at) = rest.rfind([' ', '_', '-']) {
        let token = &rest[at + 1..];
        let head = rest[..at].trim_end_matches([' ', '_', '-']);
        if head.is_empty() || !is_version_token(token) {
            break;
        }
        version.push(token);
        rest = head;
    }
    version.reverse();
    let version = (!version.is_empty()).then(|| version.join("."));
    (rest.trim().to_owned(), version)
}

/// Takes a file name apart.
#[must_use]
pub fn parse_name(name: &str) -> ParsedName {
    let (stem, ext) = split_ext(name);
    let (stem, copy) = strip_copy(stem);
    let mut parsed = ParsedName {
        base: String::new(),
        key: String::new(),
        mod_id: None,
        version: None,
        stamp: None,
        copy,
        ext: ext.trim_start_matches('.').to_lowercase(),
    };
    if let Some((base, id, version, time)) = collection_style(stem) {
        parsed.base = base;
        parsed.mod_id = Some(id);
        parsed.version = Some(version);
        parsed.stamp = Some(time);
    } else if let Some((base, id, version, stamp)) = nexus_style(stem) {
        parsed.base = base;
        parsed.mod_id = Some(id);
        parsed.version = version;
        parsed.stamp = stamp;
    } else {
        let (base, version) = plain_style(stem);
        parsed.base = base;
        parsed.version = version;
    }
    // A mod that writes its version into its name ("Main File 2.7.3") is the same mod under the next one.
    let mut words: Vec<&str> = parsed.base.split(' ').collect();
    while words.len() > 1
        && words
            .last()
            .is_some_and(|w| w.contains('.') && is_version_token(w))
    {
        words.pop();
    }
    parsed.key = underscored(&words.join(" ").to_lowercase());
    parsed
}

/// The key a name is told apart from other mods' by, without its version: `None` when what is left is too short to tell
/// one mod from another (fewer than four letters).
#[must_use]
pub fn base_key(name: &str) -> Option<String> {
    let parsed = parse_name(name);
    (parsed.key.chars().filter(|c| c.is_alphabetic()).count() >= 4).then_some(parsed.key)
}

/// One run of a version: a number or some letters.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// Letters sort below numbers, so `1.0a` is below `1.0.1`.
    Letters(String),
    Number(u64),
}

fn parts(version: &str) -> Vec<Part> {
    let lower = version.to_lowercase();
    let text = lower
        .strip_prefix('v')
        .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or(&lower);
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            let mut n = String::new();
            while let Some(&d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                n.push(d);
                chars.next();
            }
            out.push(Part::Number(n.parse().unwrap_or(u64::MAX)));
        } else if c.is_alphabetic() {
            let mut l = String::new();
            while let Some(&d) = chars.peek().filter(|d| d.is_alphabetic()) {
                l.push(d);
                chars.next();
            }
            out.push(Part::Letters(l));
        } else {
            chars.next();
        }
    }
    out
}

/// Which of two versions is newer: numbers by value, a longer version above its own prefix (`1.2b` above `1.2`), and
/// `1_6_1`, `1-6-1`, `1.6.1` and `v1.6.1` the same.
#[must_use]
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    parts(a).cmp(&parts(b))
}
