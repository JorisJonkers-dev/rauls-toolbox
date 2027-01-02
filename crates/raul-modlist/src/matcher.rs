// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The one matcher that says which downloaded archive is which file of a list (ADR-0023, "Manual is the floor"). The
//! install plan and the pick-up of the Downloads folders both ask it, so a file is recognised the same way in both.
//!
//! The matcher is pure: it takes the files the list wants, the files a folder holds (name and size), a way to read a
//! file's md5 on demand and a way to ask Nexus which file has an md5, and says which file is for which entry and why
//! ([`By`]). The rules, strongest first:
//!
//! 1. **md5**: the list gives the file's md5 and the file has it (only files of the listed size are read).
//! 2. **name**: the file has the name the list gives (case, spaces against underscores and a browser's " (1)" aside);
//!    its size and md5 have to agree with the list's.
//! 3. **pattern**: the file fits the entry's `file_pattern`; of several, the newest version.
//! 4. **mod id**: the file carries the entry's Nexus mod id; of several, the newest version, then the latest upload.
//! 5. **base name**: the same mod under another version, when no size or md5 says otherwise.
//! 6. **size**: the size alone names one entry.
//! 7. **Nexus md5 lookup**: Nexus names the file's md5 as the entry's file (asked last, and only for files nothing
//!    above placed).
//!
//! One file never satisfies two entries and one entry takes one file: the pairs are taken strongest first.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use crate::name::{ParsedName, compare_versions, is_archive, normalize, parse_name};
use crate::pattern::Pattern;
use crate::watch::{Candidate, Wanted};

/// How a file was recognised.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum By {
    /// The md5 of the content is the list's.
    Md5,
    /// The Nexus md5 lookup named the Mod.
    Lookup,
    /// The file name (and the size and md5, wherever the list has them, agree).
    Name,
    /// The entry's file pattern.
    Pattern,
    /// The Nexus mod id in the file's name, the newest file of it.
    ModId,
    /// The name without its version named exactly one entry that has no size or md5 to check: a newer or older
    /// release of the file the list names.
    Version,
    /// The size alone named exactly one entry.
    Size,
}

impl By {
    /// The word printed.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            By::Md5 => "md5",
            By::Lookup => "nexus md5 lookup",
            By::Name => "name",
            By::Pattern => "file pattern",
            By::ModId => "nexus mod id (newest file)",
            By::Version => "name (another version)",
            By::Size => "size",
        }
    }

    /// The word a program reads (the `by` of the JSON).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            By::Md5 => "md5",
            By::Lookup => "lookup",
            By::Name => "name",
            By::Pattern => "pattern",
            By::ModId => "mod-id",
            By::Version => "version",
            By::Size => "size",
        }
    }

    /// The reason from its code; `None` for a word that is none.
    #[must_use]
    pub fn from_code(code: &str) -> Option<By> {
        [
            By::Md5,
            By::Lookup,
            By::Name,
            By::Pattern,
            By::ModId,
            By::Version,
            By::Size,
        ]
        .into_iter()
        .find(|b| b.code() == code)
    }
}

impl serde::Serialize for By {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.code())
    }
}

/// A Nexus file found by its md5.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NexusRef {
    /// The game domain.
    pub game: String,
    /// The mod id.
    pub mod_id: u64,
    /// The file id.
    pub file_id: u64,
}

/// The seam for the Nexus md5 lookup (`md5_search`). The command wires the Nexus client in; a test wires a fake.
pub trait Md5Lookup {
    /// Whether a lookup is wired; when not, the matcher does not hash a file for it.
    fn active(&self) -> bool {
        true
    }
    /// Whether another request to Nexus may be made (a run asks for a few files at most, the rest is left for the next
    /// run; an answer already known costs none).
    fn budget_left(&self) -> bool {
        true
    }
    /// The Nexus file with this md5.
    fn by_md5(&self, md5: &str) -> Option<NexusRef>;
}

/// A lookup that finds nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoLookup;

impl Md5Lookup for NoLookup {
    fn active(&self) -> bool {
        false
    }
    fn by_md5(&self, _: &str) -> Option<NexusRef> {
        None
    }
}

/// A file that is for an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// The entry's id.
    pub id: String,
    /// The index of the file in the files given.
    pub file: usize,
    /// How it was recognised.
    pub by: By,
}

/// A file whose name fits an entry but whose content does not: not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The entry's id.
    pub id: String,
    /// The index of the file.
    pub file: usize,
    /// Why.
    pub why: String,
}

/// What the matcher learned of an entry's file that the list does not say: the md5 and size of what a lookup found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Learned {
    /// The entry's id.
    pub id: String,
    /// The md5 (lower case hex).
    pub md5: String,
    /// The size in bytes.
    pub size: u64,
}

/// What the matcher decided.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    /// The files for entries, in the order of the entries.
    pub matches: Vec<Match>,
    /// Entries that no file was found for, whose name was fitted by a file that does not have the list's size or md5.
    pub refused: Vec<Refusal>,
    /// The md5 and size of files a lookup identified, for the list's data to keep.
    pub learned: Vec<Learned>,
}

impl Outcome {
    /// The match of the entry `id`.
    #[must_use]
    pub fn of(&self, id: &str) -> Option<&Match> {
        self.matches.iter().find(|m| m.id == id)
    }
}

/// One way a file could be an entry's, before the pairs are chosen.
struct Pair {
    rank: By,
    want: usize,
    /// The place among the files this entry's rule offered, best first.
    place: usize,
    file: usize,
}

/// The md5 of a file read at most once.
struct Hashes<'a> {
    read: &'a mut dyn FnMut(usize) -> Option<String>,
    known: BTreeMap<usize, Option<String>>,
}

impl Hashes<'_> {
    fn get(&mut self, file: usize) -> Option<String> {
        if let Some(h) = self.known.get(&file) {
            return h.clone();
        }
        let h = (self.read)(file).map(|h| h.to_lowercase());
        self.known.insert(file, h.clone());
        h
    }
}

/// Which file is for which entry. `hash` reads the md5 of the file with that index (called at most once for each, and
/// only when a decision needs it); `lookup` asks Nexus which file an md5 is.
pub fn assign(
    wants: &[Wanted],
    files: &[Candidate],
    hash: &mut dyn FnMut(usize) -> Option<String>,
    lookup: &dyn Md5Lookup,
) -> Outcome {
    let mut hashes = Hashes {
        read: hash,
        known: BTreeMap::new(),
    };
    let usable: Vec<usize> = (0..files.len())
        .filter(|&i| is_archive(&files[i].name))
        .collect();
    let ctx = Context::new(wants, files, &usable);
    let mut pairs = Vec::new();
    let mut refused: BTreeMap<usize, Refusal> = BTreeMap::new();
    for (w, want) in wants.iter().enumerate() {
        by_name(&ctx, w, want, &mut hashes, &mut pairs, &mut refused);
        by_md5(&ctx, w, want, &mut hashes, &mut pairs);
        by_pattern(&ctx, w, want, &mut pairs);
        by_mod_id(&ctx, w, want, &mut pairs);
        by_base(&ctx, w, want, &mut pairs);
        by_size(&ctx, w, want, &mut pairs);
    }
    pairs.sort_by_key(|p| (p.rank, p.want, p.place));
    let mut taken_want = BTreeSet::new();
    let mut taken_file = BTreeSet::new();
    let mut out = Outcome::default();
    let mut chosen: BTreeMap<usize, Match> = BTreeMap::new();
    for p in &pairs {
        if taken_want.contains(&p.want) || taken_file.contains(&p.file) {
            continue;
        }
        taken_want.insert(p.want);
        taken_file.insert(p.file);
        chosen.insert(
            p.want,
            Match {
                id: wants[p.want].id.clone(),
                file: p.file,
                by: p.rank,
            },
        );
    }
    if lookup.active() {
        look_up(
            &ctx,
            &mut hashes,
            lookup,
            &mut taken_want,
            &mut taken_file,
            &mut chosen,
            &mut out.learned,
        );
    }
    out.matches = chosen.into_values().collect();
    out.refused = refused
        .into_iter()
        .filter(|(w, _)| !taken_want.contains(w))
        .map(|(_, r)| r)
        .collect();
    out
}

/// What is known of the entries and the files, worked out once.
struct Context<'a> {
    wants: &'a [Wanted],
    files: &'a [Candidate],
    usable: &'a [usize],
    parsed: Vec<ParsedName>,
    normal: Vec<String>,
    /// How many entries have each Nexus mod id.
    mod_ids: BTreeMap<u64, usize>,
    /// How many entries have each base name.
    bases: BTreeMap<String, usize>,
}

impl<'a> Context<'a> {
    fn new(wants: &'a [Wanted], files: &'a [Candidate], usable: &'a [usize]) -> Context<'a> {
        let mut mod_ids = BTreeMap::new();
        let mut bases = BTreeMap::new();
        for w in wants {
            if let Some((_, id, _)) = &w.nexus {
                *mod_ids.entry(*id).or_insert(0) += 1;
            }
            if let Some(key) = want_base(w) {
                *bases.entry(key).or_insert(0) += 1;
            }
        }
        Context {
            wants,
            files,
            usable,
            parsed: files.iter().map(|f| parse_name(&f.name)).collect(),
            normal: files.iter().map(|f| normalize(&f.name)).collect(),
            mod_ids,
            bases,
        }
    }
}

/// The base name an entry's file name gives, when it is long enough to tell mods apart.
fn want_base(w: &Wanted) -> Option<String> {
    w.file_name.as_deref().and_then(crate::name::base_key)
}

/// The newest first: the version, then the upload time, then the name.
fn newest_first(ctx: &Context<'_>, a: usize, b: usize, uploaded: Option<u64>) -> Ordering {
    let (pa, pb) = (&ctx.parsed[a], &ctx.parsed[b]);
    let exact = |p: &ParsedName| uploaded.is_some() && p.stamp == uploaded;
    exact(pb)
        .cmp(&exact(pa))
        .then_with(|| match (&pa.version, &pb.version) {
            (Some(x), Some(y)) => compare_versions(y, x),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        })
        .then_with(|| pb.stamp.cmp(&pa.stamp))
        .then_with(|| pa.copy.cmp(&pb.copy))
        .then_with(|| ctx.files[a].name.cmp(&ctx.files[b].name))
}

fn push_ranked(pairs: &mut Vec<Pair>, rank: By, want: usize, files: &[usize]) {
    for (place, &file) in files.iter().enumerate() {
        pairs.push(Pair {
            rank,
            want,
            place,
            file,
        });
    }
}

fn by_name(
    ctx: &Context<'_>,
    w: usize,
    want: &Wanted,
    hashes: &mut Hashes<'_>,
    pairs: &mut Vec<Pair>,
    refused: &mut BTreeMap<usize, Refusal>,
) {
    let Some(name) = &want.file_name else {
        return;
    };
    let target = normalize(name);
    let mut same: Vec<usize> = ctx
        .usable
        .iter()
        .copied()
        .filter(|&i| ctx.normal[i] == target)
        .collect();
    // The very spelling first, then the file without a copy mark, then the lower copy number.
    same.sort_by_key(|&i| {
        (
            ctx.files[i].name != *name,
            ctx.parsed[i].copy.is_some(),
            ctx.parsed[i].copy,
            ctx.files[i].name.clone(),
        )
    });
    let mut good = Vec::new();
    for i in same {
        let file = &ctx.files[i];
        if let Some(size) = want.size.filter(|s| *s != file.size) {
            refused.entry(w).or_insert_with(|| Refusal {
                id: want.id.clone(),
                file: i,
                why: format!(
                    "{} is {}, the list says {size}",
                    file.name,
                    nvmod_core::plural(file.size, "byte")
                ),
            });
        } else if let Some(wanted) = &want.md5 {
            match hashes.get(i) {
                Some(got) if got == *wanted => good.push(i),
                Some(got) => {
                    refused.entry(w).or_insert_with(|| Refusal {
                        id: want.id.clone(),
                        file: i,
                        why: format!("md5 {got} is not the list's {wanted}"),
                    });
                }
                None => {
                    refused.entry(w).or_insert_with(|| Refusal {
                        id: want.id.clone(),
                        file: i,
                        why: "the file could not be read to check its md5".to_owned(),
                    });
                }
            }
        } else {
            good.push(i);
        }
    }
    push_ranked(pairs, By::Name, w, &good);
}

/// The files that could be this entry's by what their names say, for the md5 rule to read when the list has no size.
fn plausible(ctx: &Context<'_>, want: &Wanted) -> Vec<usize> {
    let pattern = want.pattern.as_deref().and_then(Pattern::new);
    let target = want.file_name.as_deref().map(normalize);
    let base = want_base(want);
    ctx.usable
        .iter()
        .copied()
        .filter(|&i| {
            target.as_deref() == Some(ctx.normal[i].as_str())
                || pattern
                    .as_ref()
                    .is_some_and(|p| p.fits(&ctx.files[i].name).is_some())
                || want
                    .nexus
                    .as_ref()
                    .is_some_and(|(_, id, _)| ctx.parsed[i].mod_id == Some(*id))
                || base.as_deref() == Some(ctx.parsed[i].key.as_str())
        })
        .collect()
}

fn by_md5(
    ctx: &Context<'_>,
    w: usize,
    want: &Wanted,
    hashes: &mut Hashes<'_>,
    pairs: &mut Vec<Pair>,
) {
    let Some(md5) = &want.md5 else {
        return;
    };
    // Only the files that can be it are read: those of the listed size, else those a name points to.
    let candidates: Vec<usize> = match want.size {
        Some(size) => ctx
            .usable
            .iter()
            .copied()
            .filter(|&i| ctx.files[i].size == size)
            .collect(),
        None => plausible(ctx, want),
    };
    let mut hit: Vec<usize> = candidates
        .iter()
        .copied()
        .filter(|&i| hashes.get(i).as_deref() == Some(md5.as_str()))
        .collect();
    // With no size to narrow it and no name that pointed to the file, the other files are read (once each, and kept
    // by the caller's cache), so a renamed file is still found by its content.
    if hit.is_empty() && want.size.is_none() {
        hit = ctx
            .usable
            .iter()
            .copied()
            .filter(|i| !candidates.contains(i))
            .filter(|&i| hashes.get(i).as_deref() == Some(md5.as_str()))
            .collect();
    }
    let target = want.file_name.as_deref().map(normalize);
    hit.sort_by_key(|&i| {
        (
            target.as_deref() != Some(ctx.normal[i].as_str()),
            ctx.parsed[i].copy,
            ctx.files[i].name.clone(),
        )
    });
    push_ranked(pairs, By::Md5, w, &hit);
}

fn by_pattern(ctx: &Context<'_>, w: usize, want: &Wanted, pairs: &mut Vec<Pair>) {
    let Some(pattern) = want.pattern.as_deref().and_then(Pattern::new) else {
        return;
    };
    let mut fit: Vec<(usize, Option<String>)> = ctx
        .usable
        .iter()
        .copied()
        .filter_map(|i| pattern.fits(&ctx.files[i].name).map(|v| (i, v)))
        .collect();
    fit.sort_by(|(a, va), (b, vb)| {
        // The version the pattern took, else the one the name tells.
        let (ta, tb) = (
            va.clone().or_else(|| ctx.parsed[*a].version.clone()),
            vb.clone().or_else(|| ctx.parsed[*b].version.clone()),
        );
        match (ta, tb) {
            (Some(x), Some(y)) => compare_versions(&y, &x),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        }
        .then_with(|| newest_first(ctx, *a, *b, None))
    });
    let files: Vec<usize> = fit.into_iter().map(|(i, _)| i).collect();
    push_ranked(pairs, By::Pattern, w, &files);
}

fn by_mod_id(ctx: &Context<'_>, w: usize, want: &Wanted, pairs: &mut Vec<Pair>) {
    let Some((_, id, _)) = &want.nexus else {
        return;
    };
    // A mod page that holds several files of the list says nothing about which one a file is, unless the name does.
    let shared = ctx.mod_ids.get(id).copied().unwrap_or(0) > 1;
    let base = want_base(want);
    let mut found: Vec<usize> = ctx
        .usable
        .iter()
        .copied()
        .filter(|&i| ctx.parsed[i].mod_id == Some(*id))
        .filter(|&i| {
            !shared || (base.is_some() && base.as_deref() == Some(ctx.parsed[i].key.as_str()))
        })
        .collect();
    found.sort_by(|&a, &b| newest_first(ctx, a, b, want.uploaded));
    push_ranked(pairs, By::ModId, w, &found);
}

fn by_base(ctx: &Context<'_>, w: usize, want: &Wanted, pairs: &mut Vec<Pair>) {
    if want.size.is_some() || want.md5.is_some() {
        return;
    }
    let Some(base) = want_base(want) else {
        return;
    };
    if ctx.bases.get(&base) != Some(&1) {
        return;
    }
    let want_id = want.nexus.as_ref().map(|(_, id, _)| *id);
    let mut found: Vec<usize> = ctx
        .usable
        .iter()
        .copied()
        .filter(|&i| ctx.parsed[i].key == base)
        .filter(|&i| match (want_id, ctx.parsed[i].mod_id) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        })
        .collect();
    found.sort_by(|&a, &b| newest_first(ctx, a, b, None));
    push_ranked(pairs, By::Version, w, &found);
}

fn by_size(ctx: &Context<'_>, w: usize, want: &Wanted, pairs: &mut Vec<Pair>) {
    let Some(size) = want.size else {
        return;
    };
    // A list that gives the md5 is answered by the md5 rule; the size alone is for the entries that do not.
    if want.md5.is_some() || ctx.wants.iter().filter(|o| o.size == Some(size)).count() != 1 {
        return;
    }
    let mut found: Vec<usize> = ctx
        .usable
        .iter()
        .copied()
        .filter(|&i| ctx.files[i].size == size)
        .collect();
    found.sort_by(|&a, &b| newest_first(ctx, a, b, None));
    // Two files of the same size are not told apart by it.
    if found.len() == 1 {
        push_ranked(pairs, By::Size, w, &found);
    }
}

/// Asks Nexus about the files nothing placed, for the entries that came from Nexus and have no md5 in the list.
fn look_up(
    ctx: &Context<'_>,
    hashes: &mut Hashes<'_>,
    lookup: &dyn Md5Lookup,
    taken_want: &mut BTreeSet<usize>,
    taken_file: &mut BTreeSet<usize>,
    chosen: &mut BTreeMap<usize, Match>,
    learned: &mut Vec<Learned>,
) {
    let open: Vec<usize> = (0..ctx.wants.len())
        .filter(|w| !taken_want.contains(w))
        .filter(|&w| ctx.wants[w].nexus.is_some() && ctx.wants[w].md5.is_none())
        .collect();
    if open.is_empty() {
        return;
    }
    // With sizes in the list only the files of those sizes can be asked about; without, every file left.
    let sizes: BTreeSet<u64> = open.iter().filter_map(|&w| ctx.wants[w].size).collect();
    let all_sized = open.iter().all(|&w| ctx.wants[w].size.is_some());
    let mut files: Vec<usize> = ctx
        .usable
        .iter()
        .copied()
        .filter(|i| !taken_file.contains(i))
        .filter(|&i| !all_sized || sizes.contains(&ctx.files[i].size))
        .collect();
    files.sort_by(|&a, &b| ctx.files[a].name.cmp(&ctx.files[b].name));
    for i in files {
        if !lookup.budget_left() {
            break;
        }
        let Some(md5) = hashes.get(i) else {
            continue;
        };
        let Some(found) = lookup.by_md5(&md5) else {
            continue;
        };
        let Some(&w) = open.iter().find(|&&w| {
            !taken_want.contains(&w)
                && ctx.wants[w].nexus.as_ref().is_some_and(|(g, m, f)| {
                    *g == found.game && *m == found.mod_id && f.is_none_or(|f| f == found.file_id)
                })
        }) else {
            continue;
        };
        taken_want.insert(w);
        taken_file.insert(i);
        learned.push(Learned {
            id: ctx.wants[w].id.clone(),
            md5,
            size: ctx.files[i].size,
        });
        chosen.insert(
            w,
            Match {
                id: ctx.wants[w].id.clone(),
                file: i,
                by: By::Lookup,
            },
        );
    }
}
