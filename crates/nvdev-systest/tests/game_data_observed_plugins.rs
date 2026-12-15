// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: observations of the plugin container in the player's own plugins, read as data (rung 2 of the
//! source ladder, `docs/research-method.md`). Each test serves one observation request under `specs/observations/`
//! and keeps its verdict: a count that would refute the claim fails the lane.
//!
//! Only counts, sizes, numeric format values, group type numbers and four-letter type tags are printed. The
//! names of plugins (they only match masters in memory) and everything inside a record never leave the process.
//! The tests read the plugins of every root that is set, so a mods folder with content is read too.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use nvdata_esm::Plugin;
use nvdata_esm::container::{Group, Node, Record, group_type, record_flags, visit_records};
use nvdata_inflate::Trailer;
use nvdata_records::decode::Coverage;
use nvdata_records::{Game, Schema};
#[path = "observed_counting/mod.rs"]
mod counting;

use counting::{Walk, bump, frame, le16, le32, raw_walk};
use nvdata_testkit::game_data::{
    self, Findings, Found, RootKind, Roots, Source, guarded, is_empty_file, par_map,
};

/// Floor: the fewest plugins of the game root the lane must read. New Vegas has 10.
const FLOOR_PLUGINS: usize = 5;

fn plugins(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["esm", "esp"]))
}

fn tag(sig: [u8; 4]) -> String {
    sig.iter()
        .map(|b| {
            if b.is_ascii_graphic() {
                char::from(*b)
            } else {
                '?'
            }
        })
        .collect()
}

/// The label of a root in a count name.
fn world(root: RootKind) -> &'static str {
    root.label()
}

// ---------------------------------------------------------------------------------------------------------------
// Question 1: the sizes of the record header and the group header, by walking whole files with each candidate.
// ---------------------------------------------------------------------------------------------------------------

#[allow(clippy::too_many_lines)] // one flat list of the measurements of one question
fn header_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_plugins", source, |findings| {
        findings.checked(source.root);
        if is_empty_file(findings, "observed_plugins", source) {
            return;
        }
        let Ok(bytes) = std::fs::read(&source.path) else {
            findings.fail("observed_plugins.io", source, "");
            return;
        };
        let w = world(source.root);
        if bytes.len() < 24 || &bytes[0..4] != b"TES4" {
            findings.count(&format!("{w}.file.not_starting_with_tes4"), 1);
            return;
        }
        // Each candidate pair of header sizes, walked over the whole file after the header record's own size.
        for (record_header, group_header) in [(20_usize, 20_usize), (20, 24), (24, 20), (24, 24)] {
            let mut seen = Walk::default();
            let ok = raw_walk(
                &bytes,
                0,
                bytes.len(),
                record_header,
                group_header,
                0,
                &mut seen,
            );
            findings.count(
                &format!(
                    "{w}.walk.record{record_header}_group{group_header}.{}",
                    if ok {
                        "tiles_whole_file"
                    } else {
                        "does_not_tile"
                    }
                ),
                1,
            );
        }
        // Field facts under the header sizes that tile (checked by the test below to be 24 and 24).
        let mut form_version: BTreeMap<String, u64> = BTreeMap::new();
        let mut vc_bits = [0_u64; 4];
        let mut flag_bits = [0_u64; 32];
        let mut group_fields: [BTreeMap<String, u64>; 4] = Default::default();
        let mut group_types: BTreeMap<String, u64> = BTreeMap::new();
        let mut group_sizes_below_24 = 0_u64;
        let mut stack = vec![(0_usize, bytes.len())];
        while let Some((mut pos, end)) = stack.pop() {
            while pos + 24 <= end {
                if &bytes[pos..pos + 4] == b"GRUP" {
                    let size = le32(&bytes, pos + 4) as usize;
                    if size < 24 || pos + size > end {
                        group_sizes_below_24 += 1;
                        break;
                    }
                    let kind = i32::from_le_bytes([
                        bytes[pos + 12],
                        bytes[pos + 13],
                        bytes[pos + 14],
                        bytes[pos + 15],
                    ]);
                    bump(&mut group_types, kind.to_string());
                    for (i, map) in group_fields.iter_mut().enumerate() {
                        bump(map, le16(&bytes, pos + 16 + 2 * i).to_string());
                    }
                    stack.push((pos + 24, pos + size));
                    pos += size;
                } else {
                    let size = le32(&bytes, pos + 4) as usize;
                    let flags = le32(&bytes, pos + 8);
                    for (bit, count) in flag_bits.iter_mut().enumerate() {
                        if flags & (1 << bit) != 0 {
                            *count += 1;
                        }
                    }
                    bump(&mut form_version, le16(&bytes, pos + 20).to_string());
                    if le32(&bytes, pos + 16) != 0 {
                        vc_bits[0] += 1;
                    }
                    if le16(&bytes, pos + 22) != 0 {
                        vc_bits[1] += 1;
                    }
                    pos += 24 + size;
                }
            }
        }
        // The first record: its form id field (offset 12) and the order of its header fields.
        findings.count(
            &format!("{w}.tes4.form_version_field.{}", le16(&bytes, 20)),
            1,
        );
        findings.count(
            &format!("{w}.tes4.form_id_field_is_zero.{}", le32(&bytes, 12) == 0),
            1,
        );
        for (value, n) in &form_version {
            findings.count(&format!("{w}.record.form_version_field.{value}"), *n);
        }
        findings.count(&format!("{w}.record.version_control_a_nonzero"), vc_bits[0]);
        findings.count(&format!("{w}.record.version_control_b_nonzero"), vc_bits[1]);
        for (bit, n) in flag_bits.iter().enumerate() {
            if *n > 0 {
                findings.count(&format!("{w}.record.flag_bit_set.{bit}"), *n);
            }
        }
        for (kind, n) in &group_types {
            findings.count(&format!("{w}.group.type.{kind}"), *n);
        }
        for (i, map) in group_fields.iter().enumerate() {
            // The four 16-bit fields after the type: how many groups hold zero in each, and, for the first, how
            // many have a day of the month (its low byte) from 1 to 31 as the date stamp of the page says.
            let zero = map.get("0").copied().unwrap_or(0);
            let all: u64 = map.values().sum();
            findings.count(&format!("{w}.group.field16_{i}.zero"), zero);
            findings.count(&format!("{w}.group.field16_{i}.nonzero"), all - zero);
            if i == 0 {
                let day_ok: u64 = map
                    .iter()
                    .filter_map(|(k, n)| k.parse::<u16>().ok().map(|v| (v & 0xFF, *n)))
                    .filter(|(day, _)| (1..=31).contains(day))
                    .map(|(_, n)| n)
                    .sum();
                findings.count(
                    &format!("{w}.group.field16_0.low_byte_is_a_day_1_to_31"),
                    day_ok,
                );
            }
        }
        findings.count(
            &format!("{w}.group.size_below_header"),
            group_sizes_below_24,
        );
    });
    findings
}

/// The header record: the version values, the count and the subrecord shapes.
#[allow(clippy::too_many_lines)] // one flat list of the measurements of one question
fn header_record_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_plugins", source, |findings| {
        // (counted by the first pass)
        if is_empty_file(findings, "observed_plugins", source) {
            return;
        }
        let Ok(bytes) = std::fs::read(&source.path) else {
            findings.fail("observed_plugins.io", source, "");
            return;
        };
        let Ok(plugin) = Plugin::parse(&bytes) else {
            findings.fail("observed_plugins.plugin_refused", source, "");
            return;
        };
        let w = world(source.root);
        let header = plugin.header_record();
        findings.count(
            &format!(
                "{w}.tes4.master_flag.{}",
                header.header.flags & record_flags::MASTER != 0
            ),
            1,
        );
        let extension_is_esm = source.extension() == "esm";
        findings.count(
            &format!(
                "{w}.tes4.extension_esm.{extension_is_esm}.master_flag.{}",
                header.header.flags & record_flags::MASTER != 0
            ),
            1,
        );
        let counts = plugin.counts();
        let nested = (counts.records - 1 + counts.groups) as u64;
        let top = (plugin.nodes().len() - 1) as u64;
        let mut hedr_count = None;
        let mut order = Vec::new();
        let mut masters = 0_u64;
        let mut master_without_data = 0_u64;
        let mut master_data_nonzero = 0_u64;
        let mut master_data_len_not_8 = 0_u64;
        let mut pending_master = false;
        let result = header.visit_subrecords(|sig, data| {
            if order.len() < 12 && !order.contains(&tag(*sig)) {
                order.push(tag(*sig));
            }
            match sig {
                b"HEDR" if data.len() == 12 => {
                    let version = f32::from_le_bytes([data[0], data[1], data[2], data[3]]);
                    hedr_count = Some(u64::from(le32(data, 4)));
                    let next_id = le32(data, 8);
                    findings.count(&format!("{w}.hedr.version.{version:.2}"), 1);
                    findings.count(
                        &format!("{w}.hedr.next_object_id_top_byte.{}", next_id >> 24),
                        1,
                    );
                }
                b"HEDR" => findings.count(&format!("{w}.hedr.length_not_12"), 1),
                b"ONAM" => findings.count(
                    &format!("{w}.onam.length_is_a_multiple_of_4.{}", data.len() % 4 == 0),
                    1,
                ),
                b"MAST" => {
                    if pending_master {
                        master_without_data += 1;
                    }
                    pending_master = true;
                    masters += 1;
                }
                b"DATA" => {
                    if !pending_master || data.len() != 8 {
                        master_data_len_not_8 += 1;
                    } else if data.iter().any(|b| *b != 0) {
                        master_data_nonzero += 1;
                    }
                    pending_master = false;
                }
                _ => {}
            }
        });
        if result.is_err() {
            findings.fail("observed_plugins.header_subrecords", source, "");
        }
        if pending_master {
            master_without_data += 1;
        }
        findings.count(&format!("{w}.master_entries"), masters);
        findings.count(
            &format!("{w}.master_entry_without_data"),
            master_without_data,
        );
        findings.count(&format!("{w}.master_data_nonzero"), master_data_nonzero);
        findings.count(
            &format!("{w}.master_data_not_8_bytes"),
            master_data_len_not_8,
        );
        findings.count(
            &format!("{w}.header_subrecord_order.{}", order.join("-")),
            1,
        );
        if let Some(count) = hedr_count {
            findings.count(
                &format!(
                    "{w}.hedr.count_equals_all_records_and_groups_after_header.{}",
                    count == nested
                ),
                1,
            );
            findings.count(
                &format!(
                    "{w}.hedr.count_equals_top_level_items_after_header.{}",
                    count == top
                ),
                1,
            );
        }
    });
    findings
}

#[test]
fn game_data_observed_plugin_record_and_group_headers_are_24_bytes_in_the_order_the_layouts_state()
{
    let name = "game_data_observed_plugin_record_and_group_headers_are_24_bytes_in_the_order_the_layouts_state";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, header_facts) {
        findings.merge(part);
    }
    for part in par_map(&found.files, header_record_facts) {
        findings.merge(part);
    }
    // The verdicts: with 24 and 24 every plugin tiles, with any other pair none does.
    let mut refuted = Vec::new();
    for kind in ["game", "fo3", "mods"] {
        let yes = findings.counted(&format!("{kind}.walk.record24_group24.tiles_whole_file"));
        let no = findings.counted(&format!("{kind}.walk.record24_group24.does_not_tile"));
        if yes + no == 0 {
            continue;
        }
        if no != 0 {
            refuted.push(format!("{kind}: {no} plugins do not tile with 24 and 24"));
        }
        for other in ["record20_group20", "record20_group24", "record24_group20"] {
            let ok = findings.counted(&format!("{kind}.walk.{other}.tiles_whole_file"));
            if ok != 0 {
                refuted.push(format!("{kind}: {ok} plugins tile with {other}"));
            }
        }
        let bad_hedr = findings.counted(&format!(
            "{kind}.hedr.count_equals_all_records_and_groups_after_header.false"
        ));
        if bad_hedr != 0 {
            refuted.push(format!(
                "{kind}: {bad_hedr} header counts differ from the items"
            ));
        }
    }
    if let Some(any) = found.files.first() {
        for text in refuted {
            findings.fail("observed.refuted.header_sizes", any, text);
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}

// ---------------------------------------------------------------------------------------------------------------
// Questions 2 and 3: the byte order of form ids and the meaning of the top byte, by resolving them.
// ---------------------------------------------------------------------------------------------------------------

/// What a reference should resolve to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Expect {
    /// A record of this type.
    Type([u8; 4]),
    /// Any record.
    Any,
}

/// One reference found in a plugin: the four bytes as stored, and what it ought to name.
struct Reference {
    kind: &'static str,
    raw: [u8; 4],
    expect: Expect,
}

/// A group seen in a plugin, for the label checks.
struct Facts {
    name: String,
    root: RootKind,
    masters: Vec<String>,
    /// Every record: type and the id as stored (little-endian, as the reader gives it).
    records: Vec<([u8; 4], u32, u32)>,
    refs: Vec<Reference>,
    /// The ids of the ONAM list of the header record, as stored.
    overridden: Vec<u32>,
    refused: bool,
}

fn base_name(source: &Source) -> String {
    source.name().to_lowercase()
}

fn collect_refs(record: &Record<'_>, out: &mut Vec<Reference>) {
    let sig = record.header.sig;
    let wanted: &[(&[u8; 4], &'static str, Expect, usize)] = match &sig {
        b"LAND" => &[
            (b"BTXT", "land_base_texture", Expect::Type(*b"LTEX"), 1),
            (b"ATXT", "land_layer_texture", Expect::Type(*b"LTEX"), 1),
            (b"VTEX", "land_texture_list", Expect::Type(*b"LTEX"), 0),
        ],
        b"REFR" | b"ACHR" | b"ACRE" => &[(b"NAME", "placed_base", Expect::Any, 1)],
        b"WRLD" => &[
            (b"WNAM", "world_parent", Expect::Type(*b"WRLD"), 1),
            (b"CNAM", "world_climate", Expect::Type(*b"CLMT"), 1),
        ],
        b"LTEX" => &[(
            b"TNAM",
            "landtexture_texture_set",
            Expect::Type(*b"TXST"),
            1,
        )],
        _ => return,
    };
    let _ = record.visit_subrecords(|sub, data| {
        for (want, kind, expect, single) in wanted {
            if sub == *want {
                if *single == 1 {
                    if data.len() >= 4 {
                        out.push(Reference {
                            kind,
                            raw: [data[0], data[1], data[2], data[3]],
                            expect: *expect,
                        });
                    }
                } else {
                    for chunk in data.as_chunks::<4>().0 {
                        out.push(Reference {
                            kind,
                            raw: *chunk,
                            expect: *expect,
                        });
                    }
                }
            }
        }
    });
}

fn facts_of(source: &Source) -> Option<Facts> {
    let bytes = std::fs::read(&source.path).ok()?;
    let mut facts = Facts {
        name: base_name(source),
        root: source.root,
        masters: Vec::new(),
        records: Vec::new(),
        refs: Vec::new(),
        overridden: Vec::new(),
        refused: false,
    };
    let Ok(plugin) = Plugin::parse(&bytes) else {
        facts.refused = true;
        return Some(facts);
    };
    if let Ok(header) = plugin.header(nvdata_esm::header::Rules::TOLERANT) {
        facts.masters = header
            .masters
            .iter()
            .map(|m| String::from_utf8_lossy(m).to_lowercase())
            .collect();
    }
    if let Ok(extras) = plugin.header_extras() {
        facts.overridden = extras.overridden.iter().map(|id| id.as_u32()).collect();
    }
    let mut skip_header = true;
    visit_records(plugin.nodes(), &mut |record, _| {
        if skip_header {
            skip_header = false;
            return;
        }
        facts.records.push((
            record.header.sig,
            record.header.form_id.as_u32(),
            record.header.flags,
        ));
        collect_refs(record, &mut facts.refs);
    });
    Some(facts)
}

/// The world a root belongs to: the New Vegas root and the mods root load together, Fallout 3 alone.
fn world_of(root: RootKind) -> u8 {
    u8::from(root == RootKind::Fallout3)
}

/// Where the id `id` points from inside `plugin`, as (originating plugin, object index), under the reading that
/// the top byte indexes the master list and an index equal to the count of masters is the plugin itself.
fn origin(plugin: &Facts, id: u32) -> Option<(String, u32)> {
    let top = (id >> 24) as usize;
    let low = id & 0x00FF_FFFF;
    match top.cmp(&plugin.masters.len()) {
        std::cmp::Ordering::Less => Some((plugin.masters[top].clone(), low)),
        std::cmp::Ordering::Equal => Some((plugin.name.clone(), low)),
        std::cmp::Ordering::Greater => None,
    }
}

/// The records every plugin defines as its own: (world, plugin, object index) to type.
fn natives(all: &[Facts]) -> HashMap<(u8, String, u32), [u8; 4]> {
    let mut map = HashMap::new();
    for plugin in all {
        for (sig, id, _) in &plugin.records {
            if (id >> 24) as usize == plugin.masters.len() {
                map.insert(
                    (world_of(plugin.root), plugin.name.clone(), id & 0x00FF_FFFF),
                    *sig,
                );
            }
        }
    }
    map
}

fn load_all(found: &Found) -> Vec<Facts> {
    par_map(&found.files, facts_of)
        .into_iter()
        .flatten()
        .collect()
}

#[derive(Default)]
struct Resolution {
    total: u64,
    null: u64,
    resolved_any: u64,
    resolved_expected: u64,
}

#[test]
fn game_data_observed_form_ids_in_land_and_reference_fields_are_little_endian() {
    let name = "game_data_observed_form_ids_in_land_and_reference_fields_are_little_endian";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let all = load_all(found);
    let native = natives(&all);
    let mut findings = Findings::new();
    let mut table: BTreeMap<String, Resolution> = BTreeMap::new();
    for plugin in &all {
        findings.checked(plugin.root);
        if plugin.refused {
            if let Some(any) = found.files.first() {
                findings.fail("observed_form_ids.plugin_refused", any, "");
            }
            continue;
        }
        let w = world(plugin.root);
        let world_id = world_of(plugin.root);
        for reference in &plugin.refs {
            for (reading, id) in [
                ("little_endian", u32::from_le_bytes(reference.raw)),
                ("big_endian", u32::from_be_bytes(reference.raw)),
            ] {
                let entry = table
                    .entry(format!("{w}.{}.{reading}", reference.kind))
                    .or_default();
                entry.total += 1;
                if id == 0 {
                    entry.null += 1;
                    continue;
                }
                let Some((from, low)) = origin(plugin, id) else {
                    continue;
                };
                if let Some(sig) = native.get(&(world_id, from, low)) {
                    entry.resolved_any += 1;
                    if reference.expect == Expect::Any || reference.expect == Expect::Type(*sig) {
                        entry.resolved_expected += 1;
                    }
                }
            }
        }
    }
    for (key, r) in &table {
        findings.count(&format!("{key}.total"), r.total);
        findings.count(&format!("{key}.null"), r.null);
        findings.count(&format!("{key}.resolves_to_a_record"), r.resolved_any);
        findings.count(
            &format!("{key}.resolves_to_the_expected_type"),
            r.resolved_expected,
        );
    }
    // The verdict: for every field kind that occurs, the little-endian reading resolves more references to the
    // expected type than the big-endian one, and the big-endian one resolves none of the land texture fields.
    if let Some(any) = found.files.first() {
        for (key, r) in &table {
            let Some(prefix) = key.strip_suffix(".little_endian") else {
                continue;
            };
            let big = &table[&format!("{prefix}.big_endian")];
            if r.total - r.null > 0 && r.resolved_expected <= big.resolved_expected {
                findings.fail("observed.refuted.form_id_little_endian", any, prefix);
            }
            if prefix.contains(".land_") && big.resolved_expected != 0 {
                findings.fail(
                    "observed.refuted.land_form_id_big_endian_resolves_none",
                    any,
                    prefix,
                );
            }
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}

#[test]
#[allow(clippy::too_many_lines)] // one flat list of the measurements of one question
fn game_data_observed_form_id_top_byte_indexes_the_master_list_and_the_plugin_follows_its_masters()
{
    let name = "game_data_observed_form_id_top_byte_indexes_the_master_list_and_the_plugin_follows_its_masters";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let all = load_all(found);
    let native = natives(&all);
    let mut findings = Findings::new();
    for plugin in &all {
        findings.checked(plugin.root);
        let w = world(plugin.root);
        let world_id = world_of(plugin.root);
        let n = plugin.masters.len();
        findings.count(&format!("{w}.masters.count.{n}.plugins"), 1);
        let mut unnamed_here = 0_u64;
        // Every record header id: below, equal to, above the count of masters.
        for (sig, id, flags) in &plugin.records {
            let top = (*id >> 24) as usize;
            let class = match top.cmp(&n) {
                std::cmp::Ordering::Less => "below_master_count",
                std::cmp::Ordering::Equal => "equal_to_master_count",
                std::cmp::Ordering::Greater => "above_master_count",
            };
            findings.count(&format!("{w}.record_id.top_byte.{class}"), 1);
            if top > n {
                findings.count(&format!("{w}.record_id.above.record_type.{}", tag(*sig)), 1);
                findings.count(&format!("{w}.record_id.above.top_byte.{top:02x}"), 1);
                findings.count(
                    &format!(
                        "{w}.record_id.above.object_index_below_0x1000.{}",
                        id & 0x00FF_FFFF < 0x1000
                    ),
                    1,
                );
            }
            if top < n {
                // An override: the record the index names must be one the master defines.
                let key = (world_id, plugin.masters[top].clone(), id & 0x00FF_FFFF);
                let defined = native.contains_key(&key);
                findings.count(
                    &format!("{w}.record_id.below.names_a_record_of_that_master.{defined}"),
                    1,
                );
                if !defined {
                    unnamed_here += 1;
                    findings.count(
                        &format!(
                            "{w}.record_id.below.unnamed_by_master.flag_deleted.{}",
                            flags & record_flags::DELETED != 0
                        ),
                        1,
                    );
                    findings.count(
                        &format!(
                            "{w}.record_id.below.unnamed_by_master.object_index_below_0x1000.{}",
                            id & 0x00FF_FFFF < 0x1000
                        ),
                        1,
                    );
                    findings.count(
                        &format!(
                            "{w}.record_id.below.unnamed_by_master.record_type.{}",
                            tag(*sig)
                        ),
                        1,
                    );
                    let elsewhere = native
                        .keys()
                        .any(|(wd, _, low)| *wd == world_id && *low == id & 0x00FF_FFFF);
                    findings.count(
                        &format!("{w}.record_id.below.unnamed_by_master.object_index_is_native_in_some_plugin.{elsewhere}"),
                        1,
                    );
                }
                if top == 0 {
                    findings.count(
                        &format!(
                            "{w}.record_id.top_byte_00_with_masters.in_first_master.{defined}"
                        ),
                        1,
                    );
                    if !defined {
                        let elsewhere =
                            plugin.masters.iter().skip(1).any(|m| {
                                native.contains_key(&(world_id, m.clone(), id & 0x00FF_FFFF))
                            });
                        findings.count(
                            &format!("{w}.record_id.top_byte_00_not_in_first_master.in_another_master.{elsewhere}"),
                            1,
                        );
                    }
                }
            }
        }
        if unnamed_here > 0 {
            findings.count(
                &format!("{w}.record_id.below.unnamed_by_master.plugins_with_such_records"),
                1,
            );
            findings.count(
                &format!("{w}.record_id.below.unnamed_by_master.plugin_master_count_is.{n}"),
                1,
            );
            findings.count(
                &format!(
                    "{w}.record_id.below.unnamed_by_master.is_the_largest_plugin_by_record_count.{}",
                    plugin.records.len() == all.iter().filter(|p| p.root == plugin.root).map(|p| p.records.len()).max().unwrap_or(0)
                ),
                1,
            );
        }
        // The ONAM list of the header record against the records of the plugin.
        if !plugin.overridden.is_empty() {
            let own: HashMap<u32, [u8; 4]> = plugin
                .records
                .iter()
                .map(|(sig, id, _)| (*id, *sig))
                .collect();
            for id in &plugin.overridden {
                let class = match own.get(id) {
                    Some(sig) => format!("is_a_record_of_this_plugin.record_type.{}", tag(*sig)),
                    None => "is_not_a_record_of_this_plugin".to_owned(),
                };
                findings.count(&format!("{w}.onam.id.{class}"), 1);
                findings.count(
                    &format!(
                        "{w}.onam.id.top_byte_below_master_count.{}",
                        (*id >> 24) as usize
                    ),
                    1,
                );
            }
            let listed: std::collections::HashSet<u32> =
                plugin.overridden.iter().copied().collect();
            let overrides: Vec<&u32> = plugin
                .records
                .iter()
                .filter(|(_, id, _)| ((*id >> 24) as usize) < n)
                .map(|(_, id, _)| id)
                .collect();
            findings.count(
                &format!("{w}.onam.override_records_of_plugins_with_onam"),
                overrides.len() as u64,
            );
            findings.count(
                &format!("{w}.onam.override_records_listed_in_onam"),
                overrides.iter().filter(|id| listed.contains(id)).count() as u64,
            );
        }
        // Every reference stored as little-endian: the same classes and whether the index reading resolves it.
        for reference in &plugin.refs {
            let id = u32::from_le_bytes(reference.raw);
            if id == 0 {
                continue;
            }
            let top = (id >> 24) as usize;
            let class = match top.cmp(&n) {
                std::cmp::Ordering::Less => "below_master_count",
                std::cmp::Ordering::Equal => "equal_to_master_count",
                std::cmp::Ordering::Greater => "above_master_count",
            };
            let resolved = origin(plugin, id)
                .is_some_and(|(from, low)| native.contains_key(&(world_id, from, low)));
            findings.count(
                &format!("{w}.reference.top_byte.{class}.resolves_by_index_reading.{resolved}"),
                1,
            );
            if !resolved {
                findings.count(
                    &format!(
                        "{w}.reference.top_byte.{class}.unresolved.object_index_below_0x1000.{}",
                        id & 0x00FF_FFFF < 0x1000
                    ),
                    1,
                );
            }
            if top == 0 && n > 0 {
                findings.count(
                    &format!(
                        "{w}.reference.top_byte_00_with_masters.resolves_in_first_master.{resolved}"
                    ),
                    1,
                );
            }
        }
    }
    // The verdict: the index reading names a record of the master for at least 95 in 100 of the ids below the
    // count (the rest are listed above, not explained), and ids above the count are under 1 in 10000.
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3", "mods"] {
            let below = findings.counted(&format!("{kind}.record_id.top_byte.below_master_count"));
            let named = findings.counted(&format!(
                "{kind}.record_id.below.names_a_record_of_that_master.true"
            ));
            let equal =
                findings.counted(&format!("{kind}.record_id.top_byte.equal_to_master_count"));
            let above = findings.counted(&format!("{kind}.record_id.top_byte.above_master_count"));
            if below > 0 && named * 100 < below * 95 {
                findings.fail("observed.refuted.top_byte_index_reading", any, kind);
            }
            if findings.counted(&format!("{kind}.onam.id.is_not_a_record_of_this_plugin")) != 0 {
                findings.fail(
                    "observed.refuted.onam_names_records_of_the_plugin",
                    any,
                    kind,
                );
            }
            if above * 10_000 > below + equal + above {
                findings.fail(
                    "observed.refuted.top_byte_above_master_count_is_rare",
                    any,
                    kind,
                );
            }
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}

// ---------------------------------------------------------------------------------------------------------------
// Question 1 (group types and labels) and the container claims that a count decides.
// ---------------------------------------------------------------------------------------------------------------

#[derive(Default)]
struct LabelTally {
    counts: BTreeMap<String, u64>,
}

impl LabelTally {
    fn add(&mut self, key: &str) {
        bump(&mut self.counts, key);
    }
}

fn floor_div(value: i32, by: i32) -> i32 {
    value.div_euclid(by)
}

fn cell_grid(record: &Record<'_>) -> Option<(i32, i32)> {
    let mut grid = None;
    let _ = record.visit_subrecords(|sig, data| {
        if sig == b"XCLC" && data.len() >= 8 {
            grid = Some((
                i32::from_le_bytes([data[0], data[1], data[2], data[3]]),
                i32::from_le_bytes([data[4], data[5], data[6], data[7]]),
            ));
        }
    });
    grid
}

#[allow(clippy::too_many_lines)] // one flat list of the measurements of one question
fn walk_groups(
    nodes: &[Node<'_>],
    parent: Option<&Group<'_>>,
    ids_by_form: &HashMap<u32, [u8; 4]>,
    tally: &mut LabelTally,
) {
    let mut previous: Option<&Record<'_>> = None;
    for node in nodes {
        match node {
            Node::Record(record) => previous = Some(record),
            Node::Group(group) => {
                let kind = group.header.group_type;
                let label = group.header.label;
                let le = u32::from_le_bytes(label);
                let be = u32::from_be_bytes(label);
                match kind {
                    group_type::TOP => {
                        let printable = label
                            .iter()
                            .all(|b| b.is_ascii_uppercase() || *b == b'_' || b.is_ascii_digit());
                        tally.add(&format!("type0.label_is_four_type_characters.{printable}"));
                    }
                    group_type::WORLD_CHILDREN
                    | group_type::CELL_CHILDREN
                    | group_type::TOPIC_CHILDREN => {
                        let expect = match kind {
                            group_type::WORLD_CHILDREN => *b"WRLD",
                            group_type::CELL_CHILDREN => *b"CELL",
                            _ => *b"DIAL",
                        };
                        let (sig_ok, le_ok, be_ok) = previous.map_or((false, false, false), |r| {
                            (
                                r.header.sig == expect,
                                r.header.form_id.as_u32() == le,
                                r.header.form_id.as_u32() == be,
                            )
                        });
                        tally.add(&format!(
                            "type{kind}.follows_record_of_expected_type.{sig_ok}"
                        ));
                        tally.add(&format!(
                            "type{kind}.label_equals_preceding_record_id.little_endian.{le_ok}"
                        ));
                        tally.add(&format!(
                            "type{kind}.label_equals_preceding_record_id.big_endian.{be_ok}"
                        ));
                        let _ = ids_by_form;
                    }
                    group_type::CELL_PERSISTENT_CHILDREN
                    | group_type::CELL_TEMPORARY_CHILDREN
                    | group_type::CELL_VISIBLE_DISTANT_CHILDREN => {
                        let same = parent.is_some_and(|p| {
                            p.header.group_type == group_type::CELL_CHILDREN
                                && p.header.label == label
                        });
                        tally.add(&format!(
                            "type{kind}.label_equals_enclosing_cell_children_label.{same}"
                        ));
                    }
                    group_type::INTERIOR_CELL_SUBBLOCK => {
                        // The block and the sub-block come from the object index in decimal, last digit and the digit before.
                        let sub = i32::from_le_bytes(label);
                        let block = parent.map(|p| i32::from_le_bytes(p.header.label));
                        for child in &group.children {
                            if let Node::Record(cell) = child
                                && &cell.header.sig == b"CELL"
                            {
                                let index =
                                    i32::try_from(cell.header.form_id.as_u32() & 0x00FF_FFFF)
                                        .unwrap_or(0);
                                tally.add(&format!(
                                    "type3.cell_in_sub_block_of_its_decimal_digit.{}",
                                    (index / 10) % 10 == sub
                                ));
                                tally.add(&format!(
                                    "type2.cell_in_block_of_its_last_decimal_digit.{}",
                                    block == Some(index % 10)
                                ));
                            }
                        }
                    }
                    group_type::EXTERIOR_CELL_SUBBLOCK => {
                        let y_first = (
                            i16::from_le_bytes([label[0], label[1]]),
                            i16::from_le_bytes([label[2], label[3]]),
                        );
                        let parent_label = parent.map(|p| p.header.label);
                        for child in &group.children {
                            if let Node::Record(cell) = child
                                && &cell.header.sig == b"CELL"
                            {
                                if let Some((x, y)) = cell_grid(cell) {
                                    let (sy, sx) = (floor_div(y, 8), floor_div(x, 8));
                                    tally.add(&format!(
                                        "type5.label_is_y_then_x_of_the_8_by_8_sub_block.{}",
                                        i32::from(y_first.0) == sy && i32::from(y_first.1) == sx
                                    ));
                                    tally.add(&format!(
                                        "type5.label_is_x_then_y_of_the_8_by_8_sub_block.{}",
                                        i32::from(y_first.1) == sy && i32::from(y_first.0) == sx
                                    ));
                                    if let Some(pl) = parent_label {
                                        let b = (
                                            i32::from(i16::from_le_bytes([pl[0], pl[1]])),
                                            i32::from(i16::from_le_bytes([pl[2], pl[3]])),
                                        );
                                        tally.add(&format!(
                                            "type4.label_is_y_then_x_of_the_32_by_32_block.{}",
                                            b == (floor_div(y, 32), floor_div(x, 32))
                                        ));
                                    }
                                } else {
                                    tally.add("type5.cell_without_grid_field");
                                }
                            }
                        }
                    }
                    _ => {}
                }
                walk_groups(&group.children, Some(group), ids_by_form, tally);
            }
        }
    }
}

fn label_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_labels", source, |findings| {
        findings.checked(source.root);
        if is_empty_file(findings, "observed_labels", source) {
            return;
        }
        let Ok(bytes) = std::fs::read(&source.path) else {
            findings.fail("observed_labels.io", source, "");
            return;
        };
        let Ok(plugin) = Plugin::parse(&bytes) else {
            findings.fail("observed_labels.plugin_refused", source, "");
            return;
        };
        let mut tally = LabelTally::default();
        walk_groups(plugin.nodes(), None, &HashMap::new(), &mut tally);
        let w = world(source.root);
        for (key, n) in tally.counts {
            findings.count(&format!("{w}.group_label.{key}"), n);
        }
    });
    findings
}

#[test]
fn game_data_observed_group_types_and_the_reading_of_their_labels() {
    let name = "game_data_observed_group_types_and_the_reading_of_their_labels";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, label_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3", "mods"] {
            for key in [
                format!("{kind}.group_label.type0.label_is_four_type_characters.false"),
                format!(
                    "{kind}.group_label.type1.label_equals_preceding_record_id.little_endian.false"
                ),
                format!(
                    "{kind}.group_label.type6.label_equals_preceding_record_id.little_endian.false"
                ),
                format!(
                    "{kind}.group_label.type7.label_equals_preceding_record_id.little_endian.false"
                ),
                format!(
                    "{kind}.group_label.type8.label_equals_enclosing_cell_children_label.false"
                ),
                format!(
                    "{kind}.group_label.type9.label_equals_enclosing_cell_children_label.false"
                ),
                format!(
                    "{kind}.group_label.type10.label_equals_enclosing_cell_children_label.false"
                ),
            ] {
                let n = findings.counted(&key);
                if n != 0 {
                    findings.fail(
                        "observed.refuted.group_label_reading",
                        any,
                        format!("{key} {n}"),
                    );
                }
            }
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}

// ---------------------------------------------------------------------------------------------------------------
// Question 6 (plugins): every compressed record inflates to its stated size; the trailers and header bytes seen.
// ---------------------------------------------------------------------------------------------------------------

fn compression_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_inflate", source, |findings| {
        findings.checked(source.root);
        if is_empty_file(findings, "observed_inflate", source) {
            return;
        }
        let Ok(bytes) = std::fs::read(&source.path) else {
            findings.fail("observed_inflate.io", source, "");
            return;
        };
        let Ok(plugin) = Plugin::parse(&bytes) else {
            findings.fail("observed_inflate.plugin_refused", source, "");
            return;
        };
        let w = world(source.root);
        visit_records(plugin.nodes(), &mut |record, _| {
            if !record.is_compressed() {
                findings.count(&format!("{w}.records.not_compressed"), 1);
                return;
            }
            findings.count(&format!("{w}.records.compressed"), 1);
            let raw = &record.raw;
            if raw.len() >= 6 {
                findings.count(
                    &format!(
                        "{w}.records.compressed.zlib_first_two_bytes.{:02x}{:02x}",
                        raw[4], raw[5]
                    ),
                    1,
                );
            }
            match record.payload_checked() {
                Ok((out, trailer)) => {
                    let stated = u64::from(le32(raw, 0));
                    findings.count(
                        &format!(
                            "{w}.records.compressed.inflated_length_equals_stated.{}",
                            out.len() as u64 == stated
                        ),
                        1,
                    );
                    let kind = match trailer {
                        Trailer::Verified => "adler_present_and_correct",
                        Trailer::Missing => "adler_missing",
                        Trailer::Mismatch { .. } => "adler_present_and_wrong",
                        Trailer::Extra { .. } => "adler_correct_and_extra_bytes_follow",
                        _ => "other",
                    };
                    findings.count(&format!("{w}.records.compressed.trailer.{kind}"), 1);
                }
                Err(_) => findings.count(&format!("{w}.records.compressed.inflate_failed"), 1),
            }
        });
    });
    findings
}

#[test]
fn game_data_observed_compressed_records_inflate_to_their_stated_size() {
    let name = "game_data_observed_compressed_records_inflate_to_their_stated_size";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, compression_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3", "mods"] {
            for key in [
                format!("{kind}.records.compressed.inflate_failed"),
                format!("{kind}.records.compressed.inflated_length_equals_stated.false"),
            ] {
                let n = findings.counted(&key);
                if n != 0 {
                    findings.fail(
                        "observed.refuted.compressed_record_size",
                        any,
                        format!("{key} {n}"),
                    );
                }
            }
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}

// ---------------------------------------------------------------------------------------------------------------
// Subrecord framing: the extended-size marker.
// ---------------------------------------------------------------------------------------------------------------

fn framing_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_framing", source, |findings| {
        findings.checked(source.root);
        if is_empty_file(findings, "observed_framing", source) {
            return;
        }
        let Ok(bytes) = std::fs::read(&source.path) else {
            findings.fail("observed_framing.io", source, "");
            return;
        };
        let Ok(plugin) = Plugin::parse(&bytes) else {
            findings.fail("observed_framing.plugin_refused", source, "");
            return;
        };
        let w = world(source.root);
        visit_records(plugin.nodes(), &mut |record, _| {
            let Ok(payload) = record.payload() else {
                findings.count(&format!("{w}.records.payload_not_read"), 1);
                return;
            };
            let (subs, extended, marker_ok, tiles) = frame(&payload);
            findings.count(&format!("{w}.subrecords"), subs);
            findings.count(&format!("{w}.subrecords.extended_size_marker"), extended);
            findings.count(
                &format!("{w}.subrecords.extended_size_marker.next_size_is_zero"),
                marker_ok,
            );
            findings.count(
                &format!("{w}.records.subrecords_tile_the_data_exactly.{tiles}"),
                1,
            );
            if extended > 0 {
                findings.count(
                    &format!(
                        "{w}.records.with_extended_size_marker.record_type.{}",
                        tag(record.header.sig)
                    ),
                    1,
                );
            }
        });
    });
    findings
}

#[test]
fn game_data_observed_subrecords_tile_every_record_and_the_extended_size_marker_precedes_a_zero_size()
 {
    let name = "game_data_observed_subrecords_tile_every_record_and_the_extended_size_marker_precedes_a_zero_size";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, framing_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3", "mods"] {
            let bad = findings.counted(&format!(
                "{kind}.records.subrecords_tile_the_data_exactly.false"
            ));
            let markers = findings.counted(&format!("{kind}.subrecords.extended_size_marker"));
            let ok = findings.counted(&format!(
                "{kind}.subrecords.extended_size_marker.next_size_is_zero"
            ));
            if bad != 0 || ok != markers {
                findings.fail("observed.refuted.subrecord_framing", any, kind);
            }
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}

// ---------------------------------------------------------------------------------------------------------------
// Question 9: the Fallout 3 layouts against the New Vegas layouts, by what each decodes of the other's records.
// ---------------------------------------------------------------------------------------------------------------

fn schema(game: Game) -> &'static Schema {
    static NEW_VEGAS: OnceLock<Schema> = OnceLock::new();
    static FALLOUT_3: OnceLock<Schema> = OnceLock::new();
    let cell = if game == Game::Fallout3 {
        &FALLOUT_3
    } else {
        &NEW_VEGAS
    };
    cell.get_or_init(|| Schema::builtin(game).expect("the shipped layouts load"))
}

fn decode_with_both(source: &Source) -> Option<(Coverage, Coverage)> {
    let bytes = std::fs::read(&source.path).ok()?;
    let plugin = Plugin::parse(&bytes).ok()?;
    let mut fnv = Coverage::default();
    let mut fo3 = Coverage::default();
    visit_records(plugin.nodes(), &mut |record, _| {
        if schema(Game::FalloutNewVegas)
            .records
            .contains_key(&record.header.sig)
        {
            fnv.add_record(schema(Game::FalloutNewVegas), record);
        }
        if schema(Game::Fallout3)
            .records
            .contains_key(&record.header.sig)
        {
            fo3.add_record(schema(Game::Fallout3), record);
        }
    });
    Some((fnv, fo3))
}

#[test]
fn game_data_observed_fallout_3_layouts_differ_from_new_vegas_layouts_in_the_record_types_the_spec_names()
 {
    let name = "game_data_observed_fallout_3_layouts_differ_from_new_vegas_layouts_in_the_record_types_the_spec_names";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    let mut totals: BTreeMap<(RootKind, bool), Coverage> = BTreeMap::new();
    for (source, result) in found
        .files
        .iter()
        .zip(par_map(&found.files, decode_with_both))
    {
        findings.checked(source.root);
        let Some((fnv, fo3)) = result else {
            continue;
        };
        totals.entry((source.root, false)).or_default().merge(&fnv);
        totals.entry((source.root, true)).or_default().merge(&fo3);
    }
    for root in [RootKind::Game, RootKind::Fallout3] {
        let (Some(by_fnv), Some(by_fo3)) = (totals.get(&(root, false)), totals.get(&(root, true)))
        else {
            continue;
        };
        let w = world(root);
        let mut worse_for_fo3_layouts = Vec::new();
        let mut worse_for_fnv_layouts = Vec::new();
        for (sig, a) in &by_fnv.by_record {
            let Some(b) = by_fo3.by_record.get(sig) else {
                continue;
            };
            findings.count(
                &format!(
                    "{w}.record_type.{}.decoded_in_full_by_new_vegas_layouts",
                    tag(*sig)
                ),
                a.ok,
            );
            findings.count(
                &format!(
                    "{w}.record_type.{}.decoded_in_full_by_fallout_3_layouts",
                    tag(*sig)
                ),
                b.ok,
            );
            if a.ok > b.ok {
                worse_for_fo3_layouts.push(tag(*sig));
            }
            if b.ok > a.ok {
                worse_for_fnv_layouts.push(tag(*sig));
            }
        }
        // The verdict: no record type outside the four the spec names decodes differently under the two layouts.
        for sig in worse_for_fo3_layouts.iter().chain(&worse_for_fnv_layouts) {
            if !["CONT", "DOBJ", "PACK", "REGN"].contains(&sig.as_str())
                && let Some(any) = found.files.first()
            {
                findings.fail(
                    "observed.refuted.fallout_3_layouts_differ_only_in_four_types",
                    any,
                    sig,
                );
            }
        }
        findings.count(
            &format!(
                "{w}.record_types.where_fallout_3_layouts_decode_fewer_in_full.{}",
                worse_for_fo3_layouts.join("-")
            ),
            1,
        );
        findings.count(
            &format!(
                "{w}.record_types.where_new_vegas_layouts_decode_fewer_in_full.{}",
                worse_for_fnv_layouts.join("-")
            ),
            1,
        );
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}

// ---------------------------------------------------------------------------------------------------------------
// Script variables and globals: which type values the files hold.
// ---------------------------------------------------------------------------------------------------------------

fn variable_type_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(
        &mut findings,
        "observed_variable_types",
        source,
        |findings| {
            findings.checked(source.root);
            if is_empty_file(findings, "observed_variable_types", source) {
                return;
            }
            let Ok(bytes) = std::fs::read(&source.path) else {
                findings.fail("observed_variable_types.io", source, "");
                return;
            };
            let Ok(plugin) = Plugin::parse(&bytes) else {
                findings.fail("observed_variable_types.plugin_refused", source, "");
                return;
            };
            let w = world(source.root);
            visit_records(plugin.nodes(), &mut |record, _| {
                let sig = record.header.sig;
                if sig != *b"SCPT" && sig != *b"GLOB" && sig != *b"QUST" && sig != *b"INFO" {
                    return;
                }
                let _ = record.visit_subrecords(|sub, data| {
                    if sub == b"SLSD" {
                        if data.len() == 24 {
                            findings
                                .count(&format!("{w}.script_variable.type_byte.{}", data[16]), 1);
                        } else {
                            findings.count(&format!("{w}.script_variable.data_length_not_24"), 1);
                        }
                    }
                    if sig == *b"GLOB" && sub == b"FNAM" && data.len() == 1 {
                        findings.count(
                            &format!("{w}.global.type_letter.{}", char::from(data[0])),
                            1,
                        );
                    }
                });
            });
        },
    );
    findings
}

#[test]
fn game_data_observed_script_variables_hold_two_type_values_and_globals_three_letters() {
    let name = "game_data_observed_script_variables_hold_two_type_values_and_globals_three_letters";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, variable_type_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3"] {
            let other: u64 = (2..=255)
                .map(|v| findings.counted(&format!("{kind}.script_variable.type_byte.{v}")))
                .sum();
            let bad_len = findings.counted(&format!("{kind}.script_variable.data_length_not_24"));
            if other != 0 || bad_len != 0 {
                findings.fail("observed.refuted.script_variable_types", any, kind);
            }
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}
