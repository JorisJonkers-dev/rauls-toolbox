// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Nexus collections (ADR-0027): a link to a collection revision, the GraphQL read that fetches it, and the Mod list
//! it becomes.
//!
//! The read goes through the same [`Transport`] as the REST client, as a POST of one line of JSON. Only the fields
//! confirmed against the live schema are asked for (see the ADR's notes). Tests use a fake transport; nothing here
//! reaches Nexus on its own.

use raul_modlist::{Game, ModEntry, ModList, PluginOrder, SCHEMA, Source, Target};
use serde::Deserialize;

use super::client::{Header, NexusError, Request, Transport};
use super::key::Secret;
use super::redact::redact;

/// The GraphQL endpoint of Nexus Mods.
pub const ENDPOINT: &str = "https://api.nexusmods.com/v2/graphql";

/// The one game domain collections are accepted for.
pub const GAME_DOMAIN: &str = "newvegas";

/// The refusal for a link to another game or to something that is not a collection.
pub const NOT_A_LINK: &str = "This is not a link to a New Vegas collection on Nexus Mods";

/// A collection named by its link: its slug and the revision, `None` for the latest published one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionLink {
    /// The slug, as the link has it.
    pub slug: String,
    /// The revision number, when the link names one.
    pub revision: Option<u32>,
}

/// One mod file of a collection revision, with what the collection says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionFile {
    /// The Nexus file id.
    pub file_id: u64,
    /// The Nexus mod id.
    pub mod_id: u64,
    /// The Mod's name on Nexus (the folder name it gets in the Instance).
    pub mod_name: String,
    /// The archive's name.
    pub name: String,
    /// The archive's size in bytes.
    pub size: u64,
    /// The file's version, as the collection pins it.
    pub version: String,
    /// Whether the collection marks the file optional (off by default).
    pub optional: bool,
}

/// One revision of a collection: its name, its number and its mod files in the collection's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionRevision {
    /// The slug the revision belongs to.
    pub slug: String,
    /// The collection's name.
    pub name: String,
    /// The revision number.
    pub revision: u32,
    /// How many mods the collection names.
    pub mod_count: u32,
    /// The total size of the files in bytes, as Nexus sums them.
    pub total_size: u64,
    /// The mod files, in the collection's order.
    pub files: Vec<CollectionFile>,
}

/// Why a collection could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectionError {
    /// The text is not a link to a New Vegas collection.
    NotALink,
    /// Nexus answered, but not with a collection (the message says why).
    Nexus(String),
    /// The API call itself failed.
    Api(NexusError),
}

/// Reads a collection link, such as `https://www.nexusmods.com/newvegas/collections/<slug>`, optionally with
/// `/revisions/<n>`, or `nexusmods.com/games/newvegas/collections/<slug>`.
///
/// # Errors
/// [`CollectionError::NotALink`] when the text is not such a link for New Vegas.
pub fn parse_link(text: &str) -> Result<CollectionLink, CollectionError> {
    let text = text.trim();
    let rest = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .unwrap_or(text);
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let mut parts = rest.trim_end_matches('/').split('/');
    let host = parts.next().unwrap_or_default();
    if !host.to_ascii_lowercase().ends_with("nexusmods.com") {
        return Err(CollectionError::NotALink);
    }
    let path: Vec<&str> = parts.collect();
    // The game is named after `games/` on the newer links, and first on the older ones.
    let path = path.strip_prefix(&["games"]).unwrap_or(&path);
    let [game, after @ ..] = path else {
        return Err(CollectionError::NotALink);
    };
    let game = *game;
    if game != GAME_DOMAIN {
        return Err(CollectionError::NotALink);
    }
    let (slug, revision) = match after {
        ["collections", slug] => (*slug, None),
        ["collections", slug, "revisions", number] => (*slug, Some(*number)),
        _ => return Err(CollectionError::NotALink),
    };
    let valid_slug = !slug.is_empty()
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !valid_slug {
        return Err(CollectionError::NotALink);
    }
    let revision = revision
        .map(|n| {
            n.parse::<u32>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or(CollectionError::NotALink)
        })
        .transpose()?;
    Ok(CollectionLink {
        slug: slug.to_owned(),
        revision,
    })
}

/// The GraphQL document that reads a revision. A null revision is the latest published one.
pub const QUERY: &str = "query CollectionRevision($slug: String!, $revision: Int, $domain: String!) { \
    collectionRevision(slug: $slug, revision: $revision, domainName: $domain, viewAdultContent: false) { \
    revisionNumber modCount totalSize downloadLink collection { name slug } \
    modFiles { fileId optional version file { name size sizeInBytes uri modId mod { name } } } } }";

/// The request body for `link`: the query and its variables, as one line of JSON.
#[must_use]
pub fn body_for(link: &CollectionLink) -> String {
    serde_json::json!({
        "query": QUERY,
        "variables": {
            "slug": link.slug,
            "revision": link.revision,
            "domain": GAME_DOMAIN,
        }
    })
    .to_string()
}

#[derive(Deserialize)]
struct Answer {
    data: Option<Data>,
    #[serde(default)]
    errors: Vec<Problem>,
}

#[derive(Deserialize)]
struct Problem {
    message: String,
}

#[derive(Deserialize)]
struct Data {
    #[serde(rename = "collectionRevision")]
    revision: Option<Revision>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Revision {
    #[serde(rename = "revisionNumber")]
    number: u32,
    mod_count: u32,
    total_size: Option<serde_json::Value>,
    collection: Option<CollectionName>,
    #[serde(default)]
    mod_files: Vec<ModFile>,
}

#[derive(Deserialize)]
struct CollectionName {
    name: String,
    slug: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModFile {
    file_id: u64,
    #[serde(default)]
    optional: bool,
    #[serde(default)]
    version: String,
    file: Option<FileInfo>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileInfo {
    name: String,
    size: Option<u64>,
    size_in_bytes: Option<serde_json::Value>,
    mod_id: u64,
    #[serde(rename = "mod")]
    mod_info: Option<ModInfo>,
}

#[derive(Deserialize)]
struct ModInfo {
    name: String,
}

/// A `BigInt` comes as a string; a plain number is taken as it is.
fn big(value: &serde_json::Value) -> Option<u64> {
    match value {
        serde_json::Value::Number(n) => n.as_u64(),
        serde_json::Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

/// Reads what the GraphQL answer says about a revision.
///
/// # Errors
/// [`CollectionError::Nexus`] when the answer names an error or holds no revision, and
/// [`CollectionError::Api`] when it is not the JSON it should be.
pub fn parse_answer(
    body: &str,
    key: Option<&Secret>,
) -> Result<CollectionRevision, CollectionError> {
    let answer: Answer = serde_json::from_str(body).map_err(|_| {
        CollectionError::Api(NexusError::Malformed(
            "the collection answer is not JSON".into(),
        ))
    })?;
    let clean = |text: &str| match key {
        Some(key) => redact(text, Some(key)),
        None => text.to_owned(),
    };
    let Some(revision) = answer.data.and_then(|d| d.revision) else {
        let why = answer.errors.first().map_or_else(
            || "Nexus has no such collection revision".to_owned(),
            |e| e.message.clone(),
        );
        return Err(CollectionError::Nexus(clean(&why)));
    };
    let collection = revision
        .collection
        .ok_or_else(|| CollectionError::Nexus("the revision names no collection".into()))?;
    let files = revision
        .mod_files
        .into_iter()
        .filter_map(|m| {
            let file = m.file?;
            let size = file
                .size_in_bytes
                .as_ref()
                .and_then(big)
                .or(file.size)
                .unwrap_or(0);
            Some(CollectionFile {
                file_id: m.file_id,
                mod_id: file.mod_id,
                mod_name: file.mod_info.map_or_else(|| file.name.clone(), |m| m.name),
                name: file.name,
                size,
                version: m.version,
                optional: m.optional,
            })
        })
        .collect();
    Ok(CollectionRevision {
        slug: collection.slug,
        name: collection.name,
        revision: revision.number,
        mod_count: revision.mod_count,
        total_size: revision.total_size.as_ref().and_then(big).unwrap_or(0),
        files,
    })
}

/// Fetches a collection revision through `transport`. The key, when one is saved, is sent as the `apikey` header;
/// the collection itself is readable without it.
///
/// # Errors
/// [`CollectionError::Api`] when no answer came or Nexus refused the call, and [`CollectionError::Nexus`] when the
/// answer names no revision.
pub fn fetch(
    transport: &dyn Transport,
    key: Option<&Secret>,
    link: &CollectionLink,
    app_version: &str,
) -> Result<CollectionRevision, CollectionError> {
    let header = |name: &str, value: &str, secret| Header {
        name: name.to_owned(),
        value: value.to_owned(),
        secret,
    };
    let mut headers = vec![
        header("Content-Type", "application/json", false),
        header("Accept", "application/json", false),
        header("Application-Name", "raul", false),
        header("Application-Version", app_version, false),
    ];
    if let Some(key) = key {
        headers.push(header("apikey", key.expose(), true));
    }
    let request = Request {
        url: ENDPOINT.to_owned(),
        headers,
        body: Some(body_for(link)),
    };
    let response = transport
        .send(&request)
        .map_err(|e| CollectionError::Api(NexusError::Transport(redact(&e.0, key))))?;
    match response.status {
        200 => parse_answer(&response.body, key),
        401 => Err(CollectionError::Api(NexusError::Unauthorized)),
        429 => Err(CollectionError::Api(NexusError::RateLimited(
            super::client::RateLimit::from_headers(&response.headers),
        ))),
        status => Err(CollectionError::Api(NexusError::Http {
            status,
            message: redact(&response.body.chars().take(200).collect::<String>(), key),
        })),
    }
}

/// Whether a file of the collection is the Tale of Two Wastelands, which makes the list need TTW.
fn needs_ttw(files: &[CollectionFile]) -> bool {
    files.iter().any(|f| {
        let name = f.mod_name.to_ascii_lowercase();
        name.contains("tale of two wastelands") || name == "ttw"
    })
}

/// The Mod list a revision becomes (ADR-0027): one entry per mod file in the collection's order, Nexus sources with
/// their file ids, names and sizes. Optional files are listed and switched off with the reason. The target is TTW
/// when one of the files is Tale of Two Wastelands, else vanilla. Nothing is downloaded here.
#[must_use]
pub fn to_modlist(revision: &CollectionRevision) -> ModList {
    let mods = revision
        .files
        .iter()
        .map(|f| ModEntry {
            id: format!("nexus-{}-{}", f.mod_id, f.file_id),
            name: f.mod_name.clone(),
            group: None,
            enabled: !f.optional,
            why_off: f
                .optional
                .then(|| "the collection marks it optional".to_owned()),
            version: (!f.version.is_empty()).then(|| f.version.clone()),
            plugins: Vec::new(),
            hide: Vec::new(),
            source: Source::Nexus {
                game: GAME_DOMAIN.to_owned(),
                mod_id: f.mod_id,
                file: Some(f.file_id),
                file_name: Some(f.name.clone()),
                file_pattern: None,
                size: Some(f.size),
                md5: None,
                uploaded: None,
            },
            how: None,
            note: None,
            // A collection's FOMOD choices are not in the fields Nexus's schema was checked for (ADR-0027).
            fomod: None,
        })
        .collect();
    ModList {
        schema: SCHEMA.to_owned(),
        id: revision.slug.clone(),
        name: revision.name.clone(),
        description: None,
        game: Game::Fnv,
        target: if needs_ttw(&revision.files) {
            Target::Ttw
        } else {
            Target::Vanilla
        },
        plugins: PluginOrder::Loot,
        requires: Vec::new(),
        groups: Vec::new(),
        mods,
        picks: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus::client::{Response, TransportError};
    use std::cell::RefCell;

    /// Answers every request with the status and body it was given, and keeps the requests it was sent.
    struct Fake {
        answer: Result<(u16, String), String>,
        sent: RefCell<Vec<Request>>,
    }

    impl Fake {
        fn answering(status: u16, body: &str) -> Fake {
            Fake {
                answer: Ok((status, body.to_owned())),
                sent: RefCell::new(Vec::new()),
            }
        }
    }

    impl Transport for Fake {
        fn send(&self, request: &Request) -> Result<Response, TransportError> {
            self.sent.borrow_mut().push(request.clone());
            match &self.answer {
                Ok((status, body)) => Ok(Response {
                    status: *status,
                    headers: Vec::new(),
                    body: body.clone(),
                }),
                Err(why) => Err(TransportError(why.clone())),
            }
        }
    }

    /// A synthetic revision with two mods: one required, one optional, the second is the TTW.
    const SYNTHETIC: &str = r#"{"data":{"collectionRevision":{
        "revisionNumber":3,"modCount":2,"totalSize":"3072","downloadLink":"x",
        "collection":{"name":"Tiny","slug":"tiny-one"},
        "modFiles":[
          {"fileId":11,"optional":false,"version":"1.0","file":{"name":"Alpha-1.7z","size":1,"sizeInBytes":"1024","uri":"Alpha-1.7z","modId":101,"mod":{"name":"Alpha"}}},
          {"fileId":12,"optional":true,"version":"","file":{"name":"Beta.zip","size":2,"sizeInBytes":"2048","uri":"Beta.zip","modId":102,"mod":{"name":"Tale of Two Wastelands"}}}
        ]}}}"#;

    fn link(text: &str) -> CollectionLink {
        parse_link(text).expect("a New Vegas collection link")
    }

    #[test]
    fn a_collection_link_gives_its_slug_and_no_revision_when_it_names_none() {
        assert_eq!(
            link("https://www.nexusmods.com/newvegas/collections/tiny-one"),
            CollectionLink {
                slug: "tiny-one".into(),
                revision: None
            }
        );
    }

    #[test]
    fn a_link_with_a_revision_and_the_games_path_both_parse() {
        assert_eq!(
            link("nexusmods.com/games/newvegas/collections/tiny-one/revisions/7/?x=1"),
            CollectionLink {
                slug: "tiny-one".into(),
                revision: Some(7)
            }
        );
    }

    #[test]
    fn a_link_to_another_game_or_a_mod_is_refused_with_the_plain_reason() {
        for text in [
            "https://www.nexusmods.com/skyrimspecialedition/collections/tiny-one",
            "https://www.nexusmods.com/newvegas/mods/42",
            "https://example.com/newvegas/collections/tiny-one",
            "https://www.nexusmods.com/newvegas/collections/Tiny_One",
            "https://www.nexusmods.com/newvegas/collections/tiny-one/revisions/0",
            "not a link",
        ] {
            assert_eq!(parse_link(text), Err(CollectionError::NotALink), "{text}");
        }
        assert_eq!(
            NOT_A_LINK,
            "This is not a link to a New Vegas collection on Nexus Mods"
        );
    }

    #[test]
    fn the_query_asks_the_fields_confirmed_against_the_schema() {
        for field in [
            "revisionNumber",
            "modCount",
            "totalSize",
            "downloadLink",
            "fileId",
            "optional",
            "version",
            "sizeInBytes",
            "uri",
            "modId",
        ] {
            assert!(QUERY.contains(field), "{field} is asked for");
        }
    }

    #[test]
    fn the_request_is_a_post_to_the_endpoint_with_the_variables_and_no_key_without_one() {
        let fake = Fake::answering(200, SYNTHETIC);
        let rev = fetch(
            &fake,
            None,
            &link("https://www.nexusmods.com/newvegas/collections/tiny-one"),
            "1.0",
        )
        .expect("reads");
        assert_eq!(rev.revision, 3);
        let sent = fake.sent.borrow();
        let request = &sent[0];
        assert_eq!(request.url, ENDPOINT);
        let body: serde_json::Value =
            serde_json::from_str(request.body.as_deref().expect("a POST")).expect("JSON");
        assert_eq!(body["variables"]["slug"], "tiny-one");
        assert!(body["variables"]["revision"].is_null());
        assert_eq!(body["variables"]["domain"], "newvegas");
        assert!(request.header("apikey").is_none());
    }

    #[test]
    fn a_saved_key_goes_in_the_header_and_never_in_the_body() {
        let key = Secret::new("abcdef-secret-key-123").expect("a key");
        let fake = Fake::answering(200, SYNTHETIC);
        fetch(
            &fake,
            Some(&key),
            &link("https://www.nexusmods.com/newvegas/collections/tiny-one"),
            "1.0",
        )
        .expect("reads");
        let sent = fake.sent.borrow();
        assert_eq!(sent[0].header("apikey"), Some("abcdef-secret-key-123"));
        assert!(
            !sent[0]
                .body
                .as_deref()
                .unwrap_or_default()
                .contains("abcdef")
        );
    }

    #[test]
    fn a_revision_reads_its_files_in_the_collections_order_with_their_sizes() {
        let rev = parse_answer(SYNTHETIC, None).expect("reads");
        assert_eq!(rev.name, "Tiny");
        assert_eq!(rev.total_size, 3072);
        assert_eq!(rev.files.len(), 2);
        assert_eq!(rev.files[0].file_id, 11);
        assert_eq!(rev.files[0].mod_name, "Alpha");
        assert_eq!(rev.files[0].size, 1024);
        assert!(rev.files[1].optional);
    }

    #[test]
    fn an_answer_without_a_revision_says_what_nexus_said() {
        let body = r#"{"data":null,"errors":[{"message":"Collection not found"}]}"#;
        assert_eq!(
            parse_answer(body, None),
            Err(CollectionError::Nexus("Collection not found".into()))
        );
        assert!(matches!(
            parse_answer(r#"{"data":{"collectionRevision":null}}"#, None),
            Err(CollectionError::Nexus(_))
        ));
    }

    #[test]
    fn an_answer_that_is_not_json_is_malformed() {
        assert!(matches!(
            parse_answer("<html>", None),
            Err(CollectionError::Api(NexusError::Malformed(_)))
        ));
    }

    #[test]
    fn refusals_map_to_the_rest_client_errors() {
        let l = link("https://www.nexusmods.com/newvegas/collections/tiny-one");
        let answer = |status| fetch(&Fake::answering(status, "{}"), None, &l, "1.0");
        assert_eq!(
            answer(401),
            Err(CollectionError::Api(NexusError::Unauthorized))
        );
        assert!(matches!(
            answer(429),
            Err(CollectionError::Api(NexusError::RateLimited(_)))
        ));
        assert!(matches!(
            answer(500),
            Err(CollectionError::Api(NexusError::Http { status: 500, .. }))
        ));
    }

    #[test]
    fn a_failed_call_is_a_transport_error_with_the_key_removed() {
        let key = Secret::new("abcdef-secret-key-123").expect("a key");
        let fake = Fake {
            answer: Err("no route, key abcdef-secret-key-123".into()),
            sent: RefCell::new(Vec::new()),
        };
        let l = link("https://www.nexusmods.com/newvegas/collections/tiny-one");
        match fetch(&fake, Some(&key), &l, "1.0") {
            Err(CollectionError::Api(NexusError::Transport(text))) => {
                assert!(!text.contains("abcdef-secret-key-123"), "{text}");
            }
            other => panic!("expected a transport error, got {other:?}"),
        }
    }

    #[test]
    fn the_list_has_one_nexus_entry_per_file_and_optional_ones_are_off_with_the_reason() {
        let rev = parse_answer(SYNTHETIC, None).expect("reads");
        let list = to_modlist(&rev);
        assert_eq!(list.id, "tiny-one");
        assert_eq!(list.mods.len(), 2);
        assert!(list.mods[0].enabled);
        assert!(!list.mods[1].enabled);
        assert_eq!(
            list.mods[1].why_off.as_deref(),
            Some("the collection marks it optional")
        );
        assert!(matches!(
            &list.mods[0].source,
            Source::Nexus {
                mod_id: 101,
                file: Some(11),
                size: Some(1024),
                md5: None,
                ..
            }
        ));
        assert_eq!(list.target, Target::Ttw);
        assert!(list.problems().is_empty(), "{:?}", list.problems());
    }

    #[test]
    fn a_collection_without_tale_of_two_wastelands_targets_vanilla() {
        let rev = CollectionRevision {
            slug: "plain".into(),
            name: "Plain".into(),
            revision: 1,
            mod_count: 1,
            total_size: 0,
            files: vec![CollectionFile {
                file_id: 1,
                mod_id: 2,
                mod_name: "Alpha".into(),
                name: "a.7z".into(),
                size: 1,
                version: String::new(),
                optional: false,
            }],
        };
        let list = to_modlist(&rev);
        assert_eq!(list.target, Target::Vanilla);
        assert!(list.mods[0].version.is_none());
    }

    #[test]
    fn a_file_without_its_mod_name_is_named_by_the_archive() {
        let body = r#"{"data":{"collectionRevision":{"revisionNumber":1,"modCount":1,"totalSize":null,
            "collection":{"name":"X","slug":"x"},
            "modFiles":[{"fileId":5,"file":{"name":"Only.7z","size":4,"modId":9}}]}}}"#;
        let rev = parse_answer(body, None).expect("reads");
        assert_eq!(rev.files[0].mod_name, "Only.7z");
        assert_eq!(rev.files[0].size, 4);
        assert_eq!(rev.total_size, 0);
    }
}
