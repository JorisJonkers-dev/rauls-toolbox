// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist nexus <link> [--json] [--save] [--all-enabled]` (ADR-0027): reads a Nexus collection by its link and
//! says what it holds. Nothing is downloaded or installed here; `--save` writes the collection as a Mod list into the
//! Toolbox's collection folder, where `modlist list` and `modlist install` find it. `--all-enabled` saves every Mod
//! switched on (the "New profile with everything enabled" choice).

use std::io::Write;
use std::path::PathBuf;

use raul_core::context::Context;
use raul_core::nexus::collection::{self, CollectionError, CollectionRevision};
use raul_core::nexus::curl::CurlTransport;
use raul_modlist::ModList;
use serde_json::json;

const USAGE_LINE: &str = "modlist nexus takes `<link> [--json] [--save] [--all-enabled]`";

/// The folder the saved collections live in: `collections` under the configuration folder.
fn folder(ctx: &Context) -> Option<PathBuf> {
    ctx.config_folder().map(|f| f.join("collections"))
}

#[derive(Default)]
struct Flags {
    link: Option<String>,
    json: bool,
    save: bool,
    all_enabled: bool,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags::default();
    for a in args {
        match a.as_str() {
            "--json" => f.json = true,
            "--save" => f.save = true,
            "--all-enabled" => f.all_enabled = true,
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other if f.link.is_none() => f.link = Some(other.to_owned()),
            other => return Err(format!("unexpected {other}")),
        }
    }
    Ok(f)
}

/// The list as saved: every Mod on when `all_enabled`, else the collection's own switches.
#[must_use]
pub fn saved_list(revision: &CollectionRevision, all_enabled: bool) -> ModList {
    let mut list = collection::to_modlist(revision);
    if all_enabled {
        list.id = format!("{}-all", list.id);
        list.name = format!("{} (all enabled)", list.name);
        for m in &mut list.mods {
            m.enabled = true;
            m.why_off = None;
        }
    }
    list
}

/// The `--json` document of a read: what the collection holds, in the collection's order.
#[must_use]
pub fn summary(revision: &CollectionRevision, list: &ModList) -> serde_json::Value {
    json!({
        "slug": revision.slug,
        "name": revision.name,
        "revision": revision.revision,
        "mods": revision.mod_count,
        "total_size": revision.total_size,
        "target": list.target,
        "files": revision.files.iter().map(|f| json!({
            "file_id": f.file_id,
            "mod": f.mod_name,
            "name": f.name,
            "size": f.size,
            "version": f.version,
            "optional": f.optional,
        })).collect::<Vec<_>>(),
    })
}

/// `raul modlist nexus ...`.
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let Some(text) = flags.link.as_deref() else {
        return crate::usage(err, &format!("modlist nexus needs a link\n{USAGE_LINE}"));
    };
    let Ok(link) = collection::parse_link(text) else {
        let _ = writeln!(
            err,
            "raul modlist nexus: refused: {}",
            collection::NOT_A_LINK
        );
        return crate::REFUSED;
    };
    let key = crate::modlist_fill::stored_key(ctx);
    let revision = match collection::fetch(
        &CurlTransport::default(),
        key.as_ref(),
        &link,
        env!("CARGO_PKG_VERSION"),
    ) {
        Ok(r) => r,
        Err(why) => {
            let _ = writeln!(err, "raul modlist nexus: refused: {}", describe(&why));
            return crate::REFUSED;
        }
    };
    let list = saved_list(&revision, flags.all_enabled);
    let mut doc = summary(&revision, &list);
    if flags.save {
        let Some(dir) = folder(ctx) else {
            let _ = writeln!(
                err,
                "raul modlist nexus: refused: no configuration folder to save into"
            );
            return crate::REFUSED;
        };
        let path = dir.join(format!("{}.toml", list.id));
        let written =
            std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, list.to_text()));
        if let Err(e) = written {
            let _ = writeln!(err, "raul modlist nexus: refused: {e}");
            return crate::REFUSED;
        }
        doc["saved"] = json!(path.display().to_string());
    }
    if flags.json {
        return crate::write_or_fail(out, err, &format!("{doc}\n"));
    }
    let text = format!(
        "{}: revision {}, {} mods, {} bytes\n",
        revision.name, revision.revision, revision.mod_count, revision.total_size
    );
    crate::write_or_fail(out, err, &text)
}

/// The plain reason a read was refused, for the text and the GUI.
#[must_use]
pub fn describe(why: &CollectionError) -> String {
    match why {
        CollectionError::NotALink => collection::NOT_A_LINK.to_owned(),
        CollectionError::Nexus(text) => text.clone(),
        CollectionError::Api(e) => e.to_string(),
    }
}

/// The saved collections, as Mod lists `modlist list` shows beside the bundled ones.
#[must_use]
pub fn saved_lists(ctx: &Context) -> Vec<ModList> {
    let Some(dir) = folder(ctx) else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut lists: Vec<ModList> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .filter_map(|text| ModList::parse(&text).ok())
        .collect();
    lists.sort_by(|a, b| a.id.cmp(&b.id));
    lists
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_core::nexus::collection::{CollectionFile, CollectionRevision};

    fn revision() -> CollectionRevision {
        CollectionRevision {
            slug: "tiny".into(),
            name: "Tiny".into(),
            revision: 2,
            mod_count: 2,
            total_size: 3,
            files: vec![
                CollectionFile {
                    file_id: 1,
                    mod_id: 10,
                    mod_name: "Alpha".into(),
                    name: "a.7z".into(),
                    size: 1,
                    version: "1".into(),
                    optional: false,
                },
                CollectionFile {
                    file_id: 2,
                    mod_id: 11,
                    mod_name: "Beta".into(),
                    name: "b.7z".into(),
                    size: 2,
                    version: String::new(),
                    optional: true,
                },
            ],
        }
    }

    #[test]
    fn the_list_keeps_the_collections_switches_unless_everything_is_asked_on() {
        let kept = saved_list(&revision(), false);
        assert_eq!(kept.id, "tiny");
        assert!(!kept.mods[1].enabled);
        let all = saved_list(&revision(), true);
        assert_eq!(all.id, "tiny-all");
        assert!(all.mods.iter().all(|m| m.enabled && m.why_off.is_none()));
        assert_eq!(all.problems(), Vec::<String>::new());
    }

    #[test]
    fn the_summary_names_each_file_with_its_size_and_switch() {
        let rev = revision();
        let doc = summary(&rev, &saved_list(&rev, false));
        assert_eq!(doc["revision"], 2);
        assert_eq!(doc["files"][1]["optional"], true);
        assert_eq!(doc["files"][0]["mod"], "Alpha");
        assert_eq!(doc["target"], "vanilla");
    }

    #[test]
    fn a_refusal_is_said_in_plain_words() {
        assert_eq!(describe(&CollectionError::NotALink), collection::NOT_A_LINK);
        assert_eq!(describe(&CollectionError::Nexus("gone".into())), "gone");
    }

    #[test]
    fn options_are_read_and_an_unknown_one_is_refused() {
        let f = parse(&[
            "x".to_owned(),
            "--save".to_owned(),
            "--all-enabled".to_owned(),
        ])
        .expect("parses");
        assert!(f.save && f.all_enabled && !f.json);
        assert!(parse(&["x".to_owned(), "--fast".to_owned()]).is_err());
    }

    #[test]
    fn a_saved_collection_reads_back_as_the_same_mod_list() {
        let list = saved_list(&revision(), false);
        let text = list.to_text();
        let back =
            raul_modlist::ModList::parse(&text).expect("the saved text parses as a Mod list");
        assert_eq!(back, list);
    }
}
