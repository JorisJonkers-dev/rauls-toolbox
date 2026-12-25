// SPDX-License-Identifier: GPL-3.0-only

//! A collection of Nexus Mods as a list. No test asks a server.

#[cfg(test)]
use std::sync::Arc;

use nvbase_fetch::{FetchError, FetchRequest, ScriptedFetcher, Step};
use nvbase_jobs::Failure;
use raul_core::nexus::{KeySource, Secret};

use super::*;
use crate::NexusKeys;

/// The key of the person in every test. It is never seen in what a job says.
pub(super) const KEY: &str = "made-up-key-of-nobody";

/// A person who saved a key.
#[derive(Debug)]
pub(super) struct Saved;

impl NexusKeys for Saved {
    fn find(&self) -> Result<Option<(Secret, KeySource)>, Failure> {
        Ok(Some((Secret::new(KEY).unwrap(), KeySource::Env)))
    }

    fn set(&self, _: Secret) -> Result<(), Failure> {
        unreachable!("no command of a list saves a key")
    }

    fn clear(&self) -> Result<bool, Failure> {
        unreachable!("no command of a list removes a key")
    }
}

impl World {
    /// The person saved a key, and the net answers with `script`. Returns what was asked.
    pub(super) fn online(
        &mut self,
        script: impl IntoIterator<Item = Step>,
    ) -> Arc<ScriptedFetcher> {
        let fetcher = Arc::new(ScriptedFetcher::new(script));
        self.env.nexus_keys = Some(Arc::new(Saved));
        self.env.fetcher = Some(fetcher.clone());
        fetcher
    }
}

fn answer(slug: &str) -> Step {
    let file = |id: u64, name: &str, optional: bool| {
        json!({"fileId": id, "optional": optional, "version": "1.0", "file": {
            "name": format!("{name}-1-0.zip"), "size": 1, "sizeInBytes": "1024", "uri": "", "modId": id,
            "mod": {"name": name}}})
    };
    let found = json!({"data": {"collectionRevision": {
        "revisionNumber": 3, "modCount": 2, "totalSize": "2048", "downloadLink": "",
        "collection": {"name": "Tiny", "slug": slug},
        "modFiles": [file(11, "Signs", false), file(12, "Fog", true)]}}});
    Step::file(found.to_string())
}

const NEXUS: [&str; 2] = ["modlist", "nexus"];
const LINK: &str = "https://www.nexusmods.com/newvegas/collections/tiny";

/// Whether the request has the key in a header, and nowhere else.
pub(super) fn key_in_a_header(asked: &FetchRequest) -> bool {
    let header = asked.headers.iter().any(|header| header.value() == KEY);
    let body = asked.body.as_ref().map_or("", |body| body.text());
    header && !asked.url.as_str().contains(KEY) && !body.contains(KEY)
}

#[test]
fn a_collection_is_shown_and_saved_as_a_list_that_the_other_commands_take() {
    let mut world = world_with("");
    let asked = world.online([
        answer("tiny"),
        answer("tiny"),
        answer("tiny"),
        answer("tiny"),
    ]);
    let shown = world.ok(&NEXUS, json!({"link": LINK}));
    assert_eq!(
        shown.text,
        "Tiny, revision 3: 2 Mods, 2.0 KiB\n   1. Signs 1.0\n   2. Fog 1.0 (optional)"
    );
    assert!(
        world
            .refused(&["modlist", "show"], json!({"list": "tiny"}))
            .contains("tiny")
    );

    let save = json!({"link": LINK, "save": true});
    let plan = world.plan(&NEXUS, save.clone());
    assert_eq!(
        plan.changes,
        ["save the collection `Tiny`, revision 3, as the list `tiny`"]
    );
    let done = world.ok(&NEXUS, save);
    let list = world.ok(&["modlist", "show"], json!({"list": "tiny"}));
    assert!(
        list.text
            .contains("Tiny (tiny): 2 Mods, 1 of them switched off"),
        "{}",
        list.text
    );

    let all = world.ok(
        &NEXUS,
        json!({"link": LINK, "save": true, "all_enabled": true}),
    );
    assert_eq!(all.value["id"], "tiny-all");

    // The key goes to Nexus in a header, and into nothing that a person or a program reads.
    assert!(asked.asked().iter().all(key_in_a_header));
    let seen = format!(
        "{shown:?}{plan:?}{done:?}{all:?}{:?}{:?}",
        world.env,
        asked.asked()
    );
    assert!(!seen.contains(KEY));
    let schema = format!("{:?}", world.job(&NEXUS).spec());
    assert!(!schema.contains(KEY));
    let saved = std::fs::read_to_string(world.root().join("config/collections/tiny.toml"));
    assert!(!saved.unwrap().contains(KEY));
}

#[test]
fn a_link_to_something_else_asks_nobody_and_a_failure_does_not_repeat_the_key() {
    let mut world = world_with("");
    let asked = world.online([
        Step::Fails(FetchError::Refused(401)),
        Step::Fails(FetchError::Offline(format!("no route for {KEY}"))),
        Step::file(json!({"errors": [{"message": format!("not for {KEY}")}]}).to_string()),
    ]);
    let why = world.refused(&NEXUS, json!({"link": "https://example.invalid/tiny"}));
    assert!(why.contains("/newvegas/collections/"), "{why}");
    assert_eq!(asked.asked().len(), 0);
    let why = world.refused(&NEXUS, json!({"link": LINK}));
    assert!(why.contains("does not accept this API key"), "{why}");
    for _ in 0..2 {
        let why = world.refused(&NEXUS, json!({"link": LINK}));
        assert!(!why.contains(KEY), "{why}");
    }
}

#[test]
fn the_name_of_a_collection_never_becomes_a_path_and_a_list_of_raul_stays() {
    for slug in ["../../outside", "essentials"] {
        let mut world = world_with("");
        world.online([answer(slug)]);
        let why = world.refused(&NEXUS, json!({"link": LINK, "save": true}));
        assert!(why.contains("not saved"), "{why}");
    }
}
