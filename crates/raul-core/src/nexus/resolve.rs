// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Finds the file a Mod list means when it names a Nexus mod but not a file (or names a file without its size).
//!
//! The mod's file list is asked from Nexus (one request per mod, kept for the mods that share it) and the file is
//! chosen by what the list records, in this order: the file id, the upload time, the archive's name, the version,
//! and last the mod's main file with the newest upload. The choice comes back with the reason, so a person can see
//! why that file was taken.

use std::collections::HashMap;

use super::client::{FileEntry, NexusApi, NexusError, RateLimit};
use super::download::{Stop, Wanted};

/// What a list entry records about the file it wants.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ask {
    /// The game's Nexus name.
    pub game: String,
    /// The mod's id.
    pub mod_id: u64,
    /// The mod's name in the list, which tells two files of one Nexus mod apart.
    pub name: String,
    /// The file id, when the list has it.
    pub file_id: Option<u64>,
    /// The archive's name, when the list has it.
    pub file_name: Option<String>,
    /// The version the list records.
    pub version: Option<String>,
    /// The upload time (Unix seconds).
    pub uploaded: Option<u64>,
    /// The archive's size in bytes.
    pub size: Option<u64>,
    /// The archive's md5.
    pub md5: Option<String>,
}

/// A file that was chosen, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// What to fetch.
    pub wanted: Wanted,
    /// The version Nexus shows for the file.
    pub version: String,
    /// Why this file: what of the list's record it matches.
    pub why: String,
}

/// Why a mod's file could not be chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Miss {
    /// Nexus answered, and the mod has no file to take (or no such mod): the person gets it by hand.
    ByHand(String),
    /// The run cannot go on: the request limit, or a key that Nexus does not accept.
    Stop(Stop),
}

/// The file lists asked so far, by game and mod.
pub type Seen = HashMap<(String, u64), Vec<FileEntry>>;

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// A file name without its archive extension.
fn stem(name: &str) -> &str {
    let name = name.trim();
    match name.rsplit_once('.') {
        Some((s, ext)) if (1..=5).contains(&ext.len()) => s,
        _ => name,
    }
}

fn plain_version(v: &str) -> String {
    v.trim().trim_start_matches(['v', 'V']).to_ascii_lowercase()
}

fn is_main(f: &FileEntry) -> bool {
    f.category_name
        .as_deref()
        .is_some_and(|c| c.eq_ignore_ascii_case("MAIN"))
}

fn newest<'a>(files: &[&'a FileEntry]) -> Option<&'a FileEntry> {
    files
        .iter()
        .max_by_key(|f| (f.uploaded_timestamp.unwrap_or(0), f.file_id))
        .copied()
}

/// The file of `live` that has the version the list records, with the reason: the only one, else the one with the
/// mod's name, else the newest main file. `None` when no file has that version.
fn by_version<'a>(
    live: &[&'a FileEntry],
    ask: &Ask,
    version: &str,
) -> Option<(&'a FileEntry, String)> {
    let want = plain_version(version);
    let hits: Vec<&FileEntry> = live
        .iter()
        .copied()
        .filter(|f| plain_version(&f.version) == want)
        .collect();
    if hits.len() == 1 {
        return Some((
            hits[0],
            format!("it is version {version}, which the list records"),
        ));
    }
    if hits.len() > 1 {
        let own: Vec<&FileEntry> = hits
            .iter()
            .copied()
            .filter(|f| {
                !ask.name.is_empty() && (same(&f.name, &ask.name) || same(&f.file_name, &ask.name))
            })
            .collect();
        if let Some(f) = newest(&own) {
            return Some((
                f,
                format!(
                    "it is version {version} and has the mod's name ({})",
                    ask.name
                ),
            ));
        }
        let mains: Vec<&FileEntry> = hits.iter().copied().filter(|f| is_main(f)).collect();
        let pool = if mains.is_empty() { &hits } else { &mains };
        if let Some(f) = newest(pool) {
            return Some((
                f,
                format!(
                    "{} files are version {version}; took the {}newest",
                    hits.len(),
                    if mains.is_empty() {
                        ""
                    } else {
                        "main file, the "
                    }
                ),
            ));
        }
    }
    None
}

/// The file of `files` the list means, with the reason, or why there is none.
///
/// # Errors
/// Plain text, when the mod has no file to take.
pub fn pick<'a>(files: &'a [FileEntry], ask: &Ask) -> Result<(&'a FileEntry, String), String> {
    // A removed file has no category.
    let live: Vec<&FileEntry> = files.iter().filter(|f| f.category_name.is_some()).collect();
    if live.is_empty() {
        return Err("the mod has no files on Nexus".into());
    }
    if let Some(id) = ask.file_id
        && let Some(f) = live.iter().find(|f| f.file_id == id)
    {
        return Ok((f, "the list names this file".into()));
    }
    if let Some(at) = ask.uploaded {
        let hits: Vec<&FileEntry> = live
            .iter()
            .copied()
            .filter(|f| f.uploaded_timestamp == Some(at))
            .collect();
        if let Some(f) = newest(&hits) {
            return Ok((f, "it was uploaded at the time the list records".into()));
        }
    }
    if let Some(name) = ask.file_name.as_deref().filter(|n| !n.trim().is_empty()) {
        let hits: Vec<&FileEntry> = live
            .iter()
            .copied()
            .filter(|f| {
                same(&f.file_name, name)
                    || same(&f.name, name)
                    || same(stem(&f.file_name), stem(name))
            })
            .collect();
        if let Some(f) = newest(&hits) {
            return Ok((
                f,
                format!("its file name is the one the list records ({name})"),
            ));
        }
    }
    // A file named and not found, with nothing else to tell files apart by, is not guessed: the newest main file would
    // be taken for every entry of a mod that has several files.
    if let Some(name) = ask.file_name.as_deref().filter(|n| !n.trim().is_empty())
        && ask.file_id.is_none()
        && ask.uploaded.is_none()
        && ask.version.as_deref().is_none_or(|v| v.trim().is_empty())
    {
        return Err(format!("the mod has no file named {name}"));
    }
    let mut missed = String::new();
    if let Some(version) = ask.version.as_deref().filter(|v| !v.trim().is_empty()) {
        if let Some(found) = by_version(&live, ask, version) {
            return Ok(found);
        }
        missed = format!("Nexus lists no file of version {version}; ");
    }
    let mains: Vec<&FileEntry> = live.iter().copied().filter(|f| is_main(f)).collect();
    if let Some(f) = newest(&mains) {
        return Ok((
            f,
            format!(
                "{missed}took the main file with the newest upload (version {})",
                f.version
            ),
        ));
    }
    Err(format!("{missed}the mod has no main file to take"))
}

/// The error of a file list as a stop, or as the person's own hand download.
fn miss_of(e: NexusError) -> Miss {
    match e {
        NexusError::RateLimited(limit) => Miss::Stop(Stop::RateLimited(limit.describe())),
        NexusError::Unauthorized => Miss::Stop(Stop::PremiumEnded),
        NexusError::NotFound => {
            Miss::ByHand("Nexus has no such mod (it may be removed or hidden)".into())
        }
        other => Miss::ByHand(format!("Nexus did not give the mod's files: {other}")),
    }
}

/// Whether the request budget Nexus last reported is used up.
fn used_up(limit: Option<RateLimit>) -> Option<RateLimit> {
    limit.filter(|l| l.hourly_remaining == Some(0) || l.daily_remaining == Some(0))
}

/// Chooses the file `ask` means. The mod's files are asked from Nexus once per mod, kept in `seen`.
///
/// # Errors
/// [`Miss::ByHand`] when the mod has no file to take, [`Miss::Stop`] when the request limit is used up or the key is
/// no longer accepted.
pub fn resolve(api: &dyn NexusApi, ask: &Ask, seen: &mut Seen) -> Result<Resolved, Miss> {
    let key = (ask.game.clone(), ask.mod_id);
    if !seen.contains_key(&key) {
        if let Some(limit) = used_up(api.rate_limit()) {
            return Err(Miss::Stop(Stop::RateLimited(limit.describe())));
        }
        let files = api.file_list(&ask.game, ask.mod_id).map_err(miss_of)?;
        seen.insert(key.clone(), files);
    }
    let files = &seen[&key];
    let (file, why) = pick(files, ask).map_err(Miss::ByHand)?;
    let name = if file.file_name.trim().is_empty() {
        file.name.clone()
    } else {
        file.file_name.clone()
    };
    let (size, approx) = match (ask.size, file.size_kb) {
        (Some(bytes), _) => (bytes, false),
        (None, Some(kb)) => (kb * 1024, true),
        (None, None) => (0, true),
    };
    let md5 = ask
        .md5
        .clone()
        .or_else(|| file.md5.clone())
        .map(|m| m.to_ascii_lowercase());
    Ok(Resolved {
        wanted: Wanted {
            game: ask.game.clone(),
            mod_id: ask.mod_id,
            file_id: file.file_id,
            name,
            size,
            size_approx: approx,
            md5,
        },
        version: file.version.clone(),
        why,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus::client::{DownloadLink, Md5Match, ModInfo, NxmGrant, Validated};
    use std::cell::{Cell, RefCell};

    fn f(id: u64, name: &str, version: &str, cat: &str, at: u64) -> FileEntry {
        FileEntry {
            file_id: id,
            name: name.into(),
            file_name: format!("{name}-{id}.7z"),
            version: version.into(),
            category_name: Some(cat.into()),
            size_kb: Some(10),
            uploaded_timestamp: Some(at),
            md5: Some("D41D8CD98F00B204E9800998ECF8427E".into()),
        }
    }

    fn ask() -> Ask {
        Ask {
            game: "newvegas".into(),
            mod_id: 7,
            name: "Thing".into(),
            ..Ask::default()
        }
    }

    fn files() -> &'static [FileEntry] {
        Box::leak(Box::new([
            f(1, "Thing", "1.0", "OLD_VERSION", 100),
            f(2, "Thing", "1.1", "MAIN", 200),
            f(3, "Thing", "2.0", "MAIN", 300),
            f(4, "Thing Extras", "2.0", "OPTIONAL", 310),
            FileEntry {
                category_name: None,
                ..f(5, "Gone", "9", "MAIN", 999)
            },
        ]))
    }

    #[test]
    fn the_recorded_version_picks_the_file() {
        let (file, why) = pick(
            files(),
            &Ask {
                version: Some("v1.1".into()),
                ..ask()
            },
        )
        .unwrap();
        assert_eq!(file.file_id, 2);
        assert!(why.contains("version v1.1"), "{why}");
    }

    #[test]
    fn two_files_of_one_version_are_told_apart_by_the_mods_name_then_by_main() {
        let want = Ask {
            version: Some("2.0".into()),
            name: "Thing Extras".into(),
            ..ask()
        };
        assert_eq!(pick(files(), &want).unwrap().0.file_id, 4);
        let want = Ask {
            version: Some("2.0".into()),
            name: "Other".into(),
            ..ask()
        };
        let (file, why) = pick(files(), &want).unwrap();
        assert_eq!(file.file_id, 3);
        assert!(why.contains("2 files are version 2.0"), "{why}");
    }

    #[test]
    fn the_recorded_file_name_picks_the_file() {
        let want = Ask {
            file_name: Some("thing-2.7z".into()),
            version: Some("9".into()),
            ..ask()
        };
        let (file, why) = pick(files(), &want).unwrap();
        assert_eq!(file.file_id, 2);
        assert!(why.contains("file name"), "{why}");
    }

    #[test]
    fn a_name_that_no_file_has_is_not_guessed_when_nothing_else_tells_files_apart() {
        let want = Ask {
            file_name: Some("nothing-like-it.7z".into()),
            ..ask()
        };
        assert!(pick(files(), &want).unwrap_err().contains("no file named"));
    }

    #[test]
    fn the_file_id_and_the_upload_time_pick_the_file() {
        assert_eq!(
            pick(
                files(),
                &Ask {
                    file_id: Some(3),
                    ..ask()
                }
            )
            .unwrap()
            .0
            .file_id,
            3
        );
        assert_eq!(
            pick(
                files(),
                &Ask {
                    uploaded: Some(200),
                    ..ask()
                }
            )
            .unwrap()
            .0
            .file_id,
            2
        );
    }

    #[test]
    fn without_a_match_the_newest_main_file_is_taken_and_the_miss_is_said() {
        let (file, why) = pick(files(), &ask()).unwrap();
        assert_eq!(file.file_id, 3);
        assert!(why.contains("main file"), "{why}");
        let (file, why) = pick(
            files(),
            &Ask {
                version: Some("0.1".into()),
                ..ask()
            },
        )
        .unwrap();
        assert_eq!(file.file_id, 3);
        assert!(why.contains("no file of version 0.1"), "{why}");
    }

    #[test]
    fn a_mod_without_a_main_file_or_files_has_nothing_to_take() {
        let only_optional = vec![f(4, "x", "1", "OPTIONAL", 1)];
        assert!(
            pick(&only_optional, &ask())
                .unwrap_err()
                .contains("no main file")
        );
        assert!(pick(&[], &ask()).unwrap_err().contains("no files"));
    }

    struct Api {
        files: Result<Vec<FileEntry>, NexusError>,
        calls: Cell<u32>,
        limit: Option<RateLimit>,
        answers: RefCell<()>,
    }

    impl Api {
        fn ok() -> Api {
            Api {
                files: Ok(files().to_vec()),
                calls: Cell::new(0),
                limit: None,
                answers: RefCell::new(()),
            }
        }
    }

    impl NexusApi for Api {
        fn validate(&self) -> Result<Validated, NexusError> {
            unreachable!()
        }
        fn mod_info(&self, _: &str, _: u64) -> Result<ModInfo, NexusError> {
            unreachable!()
        }
        fn file_list(&self, _: &str, _: u64) -> Result<Vec<FileEntry>, NexusError> {
            self.calls.set(self.calls.get() + 1);
            let _ = &self.answers;
            self.files.clone()
        }
        fn md5_lookup(&self, _: &str, _: &str) -> Result<Vec<Md5Match>, NexusError> {
            unreachable!()
        }
        fn download_link(
            &self,
            _: &str,
            _: u64,
            _: u64,
            _: Option<&NxmGrant>,
        ) -> Result<DownloadLink, NexusError> {
            unreachable!()
        }
        fn rate_limit(&self) -> Option<RateLimit> {
            self.limit
        }
    }

    #[test]
    fn a_resolved_file_has_its_name_size_and_md5_from_nexus_and_the_files_of_a_mod_are_asked_once()
    {
        let api = Api::ok();
        let mut seen = Seen::new();
        let a = Ask {
            version: Some("1.1".into()),
            ..ask()
        };
        let r = resolve(&api, &a, &mut seen).unwrap();
        assert_eq!(
            (r.wanted.file_id, r.wanted.name.as_str()),
            (2, "Thing-2.7z")
        );
        assert_eq!((r.wanted.size, r.wanted.size_approx), (10 * 1024, true));
        assert_eq!(
            r.wanted.md5.as_deref(),
            Some("d41d8cd98f00b204e9800998ecf8427e")
        );
        assert_eq!(r.version, "1.1");
        resolve(&api, &ask(), &mut seen).unwrap();
        assert_eq!(api.calls.get(), 1);
        let sized = Ask {
            size: Some(5),
            md5: Some("AB".into()),
            ..a
        };
        let r = resolve(&api, &sized, &mut seen).unwrap();
        assert_eq!((r.wanted.size, r.wanted.size_approx), (5, false));
        assert_eq!(r.wanted.md5.as_deref(), Some("ab"));
    }

    #[test]
    fn a_mod_nexus_does_not_know_goes_by_hand_and_an_empty_budget_or_refused_key_stops() {
        let mut seen = Seen::new();
        let gone = Api {
            files: Err(NexusError::NotFound),
            ..Api::ok()
        };
        assert!(
            matches!(resolve(&gone, &ask(), &mut seen), Err(Miss::ByHand(w)) if w.contains("no such mod"))
        );
        let refused = Api {
            files: Err(NexusError::Unauthorized),
            ..Api::ok()
        };
        assert_eq!(
            resolve(&refused, &ask(), &mut seen),
            Err(Miss::Stop(Stop::PremiumEnded))
        );
        let slow = Api {
            files: Err(NexusError::RateLimited(RateLimit {
                hourly_remaining: Some(0),
                daily_remaining: Some(1),
            })),
            ..Api::ok()
        };
        assert!(matches!(
            resolve(&slow, &ask(), &mut seen),
            Err(Miss::Stop(Stop::RateLimited(_)))
        ));
        let spent = Api {
            limit: Some(RateLimit {
                hourly_remaining: Some(0),
                daily_remaining: Some(9),
            }),
            ..Api::ok()
        };
        assert!(matches!(
            resolve(&spent, &ask(), &mut seen),
            Err(Miss::Stop(Stop::RateLimited(_)))
        ));
        assert_eq!(
            spent.calls.get(),
            0,
            "no request once the budget is used up"
        );
        let other = Api {
            files: Err(NexusError::Transport("boom".into())),
            ..Api::ok()
        };
        assert!(
            matches!(resolve(&other, &ask(), &mut seen), Err(Miss::ByHand(w)) if w.contains("boom"))
        );
    }
}
