// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: the plugin readers of this crate on the player's own plugins (`docs/testing.md`, "The
//! game-data lane").
//!
//! It reads every `.esm` and `.esp` under the roots of `NVENGINE_GAME_DATA`, `NVENGINE_GAME_DATA_FO3` and
//! `NVENGINE_GAME_DATA_MODS`: the header under each of the three rule sets (and where they disagree), the master
//! list against the plugins that are present, and the whole file with the loot records reader. Only counts, error
//! kinds and times are printed; an error's text is never printed, because the loot reader's text for a bad first
//! record holds bytes of the file. A new reader of plugin files joins by adding one function that records its
//! verdict in `plugin_checks`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::Instant;

use nvdata_esm::container::ContainerError;
use nvdata_esm::loot_records::{MAX_RECORDS_PER_PLUGIN, NameIds, RecordsError, read_records_from};
use nvdata_esm::{Encoding, HeaderError, Plugin, PluginHeader, Rules, read_header_from};
use nvdata_testkit::game_data::{
    self, Findings, Found, RootKind, Roots, Source, guarded, is_empty_file, note_caps, par_map,
};

/// Floor: the fewest plugins of the game root the lane must read. New Vegas has 10.
const FLOOR_PLUGINS: usize = 5;

const RULE_SETS: [(&str, Rules); 3] = [
    ("strict", Rules::STRICT),
    ("tolerant", Rules::TOLERANT),
    ("lodwright", Rules::LODWRIGHT),
];

fn plugins(roots: &Roots) -> &'static (Found, BTreeSet<(RootKind, String)>) {
    static FOUND: OnceLock<(Found, BTreeSet<(RootKind, String)>)> = OnceLock::new();
    FOUND.get_or_init(|| {
        let found = roots.found(&["esm", "esp"]);
        let present = found
            .files
            .iter()
            .map(|file| (file.root, file.name().to_lowercase()))
            .collect();
        (found, present)
    })
}

fn header_error(error: &std::io::Error) -> &'static str {
    match error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<HeaderError>())
    {
        Some(HeaderError::NotAPlugin) => "not_a_plugin",
        Some(HeaderError::Truncated) => "truncated",
        Some(HeaderError::TooLarge) => "too_large",
        Some(HeaderError::MissingHeaderField) => "missing_header_field",
        None => "io",
    }
}

fn records_error(error: &RecordsError) -> &'static str {
    match error {
        RecordsError::Io(_) => "io",
        RecordsError::Header(_) => "header",
        RecordsError::Truncated => "truncated",
        RecordsError::TooMany => "too_many",
        _ => "other",
    }
}

fn read_with(source: &Source, rules: Rules) -> std::io::Result<PluginHeader> {
    let file = File::open(&source.path)?;
    let length = file.metadata()?.len();
    read_header_from(file, length, rules)
}

/// What differs between the headers the three rule sets read from one file, counted by kind.
fn compare_rule_sets(findings: &mut Findings, source: &Source, headers: &[Option<PluginHeader>]) {
    let (strict, tolerant, lodwright) = (&headers[0], &headers[1], &headers[2]);
    let pairs = [
        ("strict_tolerant", strict, tolerant),
        ("strict_lodwright", strict, lodwright),
        ("tolerant_lodwright", tolerant, lodwright),
    ];
    for (name, left, right) in pairs {
        match (left, right) {
            (Some(a), Some(b)) if a == b => findings.count(&format!("agree.rules.{name}"), 1),
            (Some(_), Some(_)) => {
                findings.fail(&format!("disagree.rules.{name}.header_differs"), source, "");
            }
            (None, None) => findings.count(&format!("agree.rules.{name}.both_refuse"), 1),
            _ => findings.fail(&format!("disagree.rules.{name}.one_refuses"), source, ""),
        }
    }
}

fn plugin_checks(source: &Source, present: &BTreeSet<(RootKind, String)>) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "esm", source, |findings| {
        plugin_inner(findings, source, present);
    });
    findings
}

fn plugin_inner(findings: &mut Findings, source: &Source, present: &BTreeSet<(RootKind, String)>) {
    findings.checked(source.root);
    if is_empty_file(findings, "esm", source) {
        return;
    }
    let bytes = source.len();

    let mut headers = Vec::new();
    for (name, rules) in RULE_SETS {
        let started = Instant::now();
        let header = read_with(source, rules);
        findings.time(
            &format!("plugin.header.{name}"),
            source,
            started.elapsed(),
            bytes,
        );
        match header {
            Ok(header) => headers.push(Some(header)),
            Err(error) => {
                findings.fail(
                    &format!("esm.header.{name}.{}", header_error(&error)),
                    source,
                    "",
                );
                headers.push(None);
            }
        }
    }
    compare_rule_sets(findings, source, &headers);

    let Some(header) = headers[0].as_ref() else {
        return;
    };
    // The master list resolves against the plugins present: in the plugin's own root, or in the game's.
    let masters = header.master_names(Encoding::Windows1252);
    let missing = masters
        .iter()
        .filter(|master| {
            let key = master.to_lowercase();
            !present.contains(&(source.root, key.clone()))
                && !present.contains(&(RootKind::Game, key))
        })
        .count();
    if missing > 0 {
        findings.fail(
            "esm.masters.missing",
            source,
            format!("{missing} of {} masters", masters.len()),
        );
    } else {
        findings.count("agree.masters_present", 1);
    }
    findings.count("masters.total", masters.len() as u64);

    let started = Instant::now();
    let records = File::open(&source.path)
        .map_err(RecordsError::Io)
        .and_then(|file| {
            let mut names = NameIds::default();
            let mut budget = MAX_RECORDS_PER_PLUGIN;
            read_records_from(
                file,
                bytes,
                &source.name(),
                &masters,
                &mut names,
                &mut budget,
            )
        });
    findings.time("plugin.records", source, started.elapsed(), bytes);
    match records {
        Ok(records) => findings.count("records.read", records.keys.len() as u64),
        Err(error) => findings.fail(
            &format!("esm.records.{}", records_error(&error)),
            source,
            "",
        ),
    }
}

#[test]
fn game_data_plugin_headers_masters_and_records_read_under_the_rule_sets() {
    let Some(roots) =
        game_data::start("game_data_plugin_headers_masters_and_records_read_under_the_rule_sets")
    else {
        return;
    };
    let (found, present) = plugins(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, |source| plugin_checks(source, present)) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        note_caps(&mut findings, found, any);
    }
    findings.finish(
        "game_data_plugin_headers_masters_and_records_read_under_the_rule_sets",
        &roots,
        FLOOR_PLUGINS,
    );
}

/// Files larger than this are read one at a time, so that the whole-file test does not hold several big plugins
/// (each read and rewritten) in memory at once.
const BIG_PLUGIN_BYTES: u64 = 64 * 1024 * 1024;
static BIG_ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn container_error(error: &ContainerError) -> (&'static str, String) {
    match error {
        ContainerError::TrailingBytes { offset, len } => {
            ("trailing_bytes", format!("at {offset}, {len} bytes"))
        }
        ContainerError::SizeOverrun { offset, size, .. } => {
            ("size_overrun", format!("at {offset}, size {size}"))
        }
        ContainerError::GroupTooSmall { offset, size } => {
            ("group_too_small", format!("at {offset}, size {size}"))
        }
        ContainerError::TooDeep { offset, limit } => {
            ("too_deep", format!("at {offset}, limit {limit}"))
        }
        ContainerError::TooManyNodes { limit } => ("too_many_nodes", format!("limit {limit}")),
        ContainerError::NotAPlugin => ("not_a_plugin", String::new()),
        ContainerError::DeclaredSizeOverLimit {
            offset,
            declared,
            limit,
            ..
        } => (
            "declared_size_over_limit",
            format!("at {offset}, declared {declared}, limit {limit}"),
        ),
        ContainerError::CompressedTooShort { offset, .. } => {
            ("compressed_too_short", format!("at {offset}"))
        }
        ContainerError::Decompress { offset, .. } => ("decompress", format!("at {offset}")),
        ContainerError::Subrecord { record_offset, .. } => {
            ("subrecord", format!("record at {record_offset}"))
        }
        _ => ("other", String::new()),
    }
}

/// One digest per record of the inflated payloads, in order, to compare two reads of a plugin.
fn payload_digests(plugin: &Plugin<'_>) -> Vec<u64> {
    use std::hash::{Hash, Hasher};
    let mut digests = Vec::new();
    nvdata_esm::container::visit_records(plugin.nodes(), &mut |record, _| {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        match record.payload() {
            Ok(bytes) => bytes.hash(&mut hasher),
            Err(_) => 0_u8.hash(&mut hasher),
        }
        digests.push(hasher.finish());
    });
    digests
}

#[allow(clippy::too_many_lines)] // one file, every check, in the order they are made
fn whole_file_inner(findings: &mut Findings, source: &Source) {
    findings.checked(source.root);
    if is_empty_file(findings, "esm", source) {
        return;
    }
    let big = source.len() > BIG_PLUGIN_BYTES;
    let _guard = big.then(|| {
        BIG_ONE_AT_A_TIME
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    });
    let Ok(bytes) = std::fs::read(&source.path) else {
        findings.fail("esm.container.io", source, "");
        return;
    };
    let started = Instant::now();
    let parsed = Plugin::parse(&bytes);
    findings.time(
        "plugin.container.parse",
        source,
        started.elapsed(),
        source.len(),
    );
    let plugin = match parsed {
        Ok(plugin) => plugin,
        Err(error) => {
            let (kind, detail) = container_error(&error);
            findings.fail(&format!("esm.container.parse.{kind}"), source, detail);
            return;
        }
    };
    let counts = plugin.counts();
    findings.count("container.records", counts.records as u64);
    findings.count("container.groups", counts.groups as u64);
    // Every record's data, inflated where it is compressed, within the limits.
    let mut compressed = 0_u64;
    let mut payload_errors: Vec<(&'static str, String)> = Vec::new();
    let mut trailers: BTreeMap<String, u64> = BTreeMap::new();
    nvdata_esm::container::visit_records(plugin.nodes(), &mut |record, _| {
        if record.is_compressed() {
            compressed += 1;
        }
        match record.payload_checked() {
            Ok((_, trailer)) if record.is_compressed() => {
                let text = format!("{trailer:?}");
                let word = text.split([' ', '{']).next().unwrap_or("").to_owned();
                *trailers.entry(word).or_insert(0) += 1;
            }
            Ok(_) => {}
            Err(error) => payload_errors.push(container_error(&error)),
        }
    });
    findings.count("container.records_compressed", compressed);
    for (word, count) in trailers {
        findings.count(
            &format!("container.compressed_trailer.{}", word.to_lowercase()),
            count,
        );
    }
    for (kind, detail) in payload_errors {
        findings.fail(&format!("esm.container.payload.{kind}"), source, detail);
    }
    let started = Instant::now();
    let written = plugin.to_bytes();
    findings.time(
        "plugin.container.write",
        source,
        started.elapsed(),
        source.len(),
    );
    let Ok(written) = written else {
        findings.fail("esm.container.write.error", source, "");
        return;
    };
    if written == bytes {
        findings.count(
            if compressed == 0 {
                "rewrite.byte_exact.no_compressed_records"
            } else {
                "rewrite.byte_exact.with_compressed_records"
            },
            1,
        );
        return;
    }
    if compressed == 0 {
        findings.fail(
            "esm.container.rewrite.differs_without_compressed_records",
            source,
            "",
        );
        return;
    }
    // With compressed records the bytes may differ; the plugin read again must say the same.
    match Plugin::parse(&written) {
        Ok(again)
            if again.counts() == counts && payload_digests(&again) == payload_digests(&plugin) =>
        {
            findings.count("rewrite.same_after_rereading.with_compressed_records", 1);
        }
        Ok(_) => findings.fail("esm.container.rewrite.reread_differs", source, ""),
        Err(error) => {
            let (kind, detail) = container_error(&error);
            findings.fail(
                &format!("esm.container.rewrite.reread_{kind}"),
                source,
                detail,
            );
        }
    }
}

fn whole_file_checks(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "esm.container", source, |findings| {
        whole_file_inner(findings, source);
    });
    findings
}

#[test]
fn game_data_plugins_walk_whole_through_the_container_reader_and_rewrite_without_loss() {
    let name = "game_data_plugins_walk_whole_through_the_container_reader_and_rewrite_without_loss";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let (found, _) = plugins(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, whole_file_checks) {
        findings.merge(part);
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}
