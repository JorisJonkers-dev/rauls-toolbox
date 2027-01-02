// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: observations of texture files and of the settings files of distant terrain, in the player's own
//! archives and folders, read as data (rung 2 of the source ladder, `docs/research-method.md`). Each test serves one
//! observation request under `specs/observations/` and keeps its verdict.
//!
//! The header of every texture entry of every archive is read here by counting the bytes the pages describe, and
//! the reader of `nvdata-dds` (both headers, every layout, every mip level decoded) is run next to it, so the two can be
//! compared, and its refusals are counted by error kind. Only counts, header numbers and four-letter format tags are
//! printed; no path and no byte of content leaves the process.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::BufReader;
use std::sync::OnceLock;

use nvdata_bsa::lod_reader::Archive;
use nvdata_esm::Plugin;
use nvdata_esm::container::{Node, group_type};
#[path = "observed_counting/mod.rs"]
mod counting;

use counting::{bump, header_facts, le32, settings_classes};
use nvdata_testkit::game_data::{self, Findings, Found, RootKind, Roots, Source, guarded, par_map};

/// Floor: the fewest archives of the game root the lane must read. New Vegas has 21.
const FLOOR_ARCHIVES: usize = 10;
/// The most bytes one extracted entry may have.
const EXTRACT_CAP: u64 = 256 * 1024 * 1024;

fn archives(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["bsa"]))
}

/// The kind of a refusal of the texture reader: a fixed word per variant, never the text of the error (it may carry
/// numbers of the file). A variant the match does not name counts as `other`.
fn refusal_kind(error: &nvdata_dds::DdsError) -> &'static str {
    use nvdata_dds::DdsError;
    match error {
        DdsError::Truncated { .. } => "truncated",
        DdsError::BadHeader { .. } => "bad_header",
        DdsError::UnsupportedDxgiFormat(_) => "unsupported_dxgi_format",
        DdsError::UnsupportedFormat(_) => "unsupported_format",
        DdsError::UnsupportedShape(_) => "unsupported_shape",
        DdsError::UnsupportedPixelLayout { .. } => "unsupported_pixel_layout",
        DdsError::BadMipCount { .. } => "bad_mip_count",
        DdsError::BadDimensions { .. } => "bad_dimensions",
        _ => "other",
    }
}

fn texture_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_textures", source, |findings| {
        findings.checked(source.root);
        if source.is_empty() {
            return;
        }
        let w = source.root.label();
        let Ok(file) = File::open(&source.path) else {
            findings.fail("observed_textures.io", source, "");
            return;
        };
        let mut reader = BufReader::new(file);
        let Ok(archive) = Archive::open(&mut reader) else {
            return;
        };
        let mut table = BTreeMap::new();
        for entry in archive.entries() {
            if !entry.path().to_ascii_lowercase().ends_with(".dds") {
                continue;
            }
            let Ok(data) = archive.extract(&mut reader, entry, EXTRACT_CAP) else {
                bump(&mut table, "entry_not_extracted");
                continue;
            };
            if data.is_empty() {
                bump(&mut table, "entry_of_no_bytes");
                continue;
            }
            let interface = entry
                .path()
                .strip_prefix("textures\\")
                .is_some_and(|rest| rest.starts_with("interface\\"));
            header_facts(&data, interface, &mut table);
            match nvdata_dds::Texture::read(&data) {
                Ok(texture) => {
                    let header = texture.header();
                    bump(&mut table, "reader_of_nvdata_dds.reads_the_header");
                    let layout = match header.layout {
                        nvdata_dds::Layout::Block(_) => "block_compressed",
                        nvdata_dds::Layout::Masked(masks) => match masks.bits {
                            8 => "uncompressed_8_bit",
                            16 => "uncompressed_16_bit",
                            24 => "uncompressed_24_bit",
                            _ => "uncompressed_32_bit",
                        },
                    };
                    bump(&mut table, format!("reader_of_nvdata_dds.reads.{layout}"));
                    // every level of what it read must decode, whatever the layout
                    let sides = if texture.sides() == nvdata_dds::Sides::Six {
                        6
                    } else {
                        1
                    };
                    let levels = |side| texture.decode(side).map(|levels| levels.len());
                    let all: Result<Vec<usize>, _> = (0..sides).map(levels).collect();
                    match all {
                        Ok(all) if all.iter().all(|one| *one == header.mip_count as usize) => {}
                        Ok(_) => bump(&mut table, "reader_of_nvdata_dds.decodes_wrong_level_count"),
                        Err(_) => {
                            bump(&mut table, "reader_of_nvdata_dds.reads_but_does_not_decode");
                        }
                    }
                }
                Err(error) => bump(
                    &mut table,
                    format!("reader_of_nvdata_dds.refuses.{}", refusal_kind(&error)),
                ),
            }
        }
        for (key, n) in table {
            findings.count(&format!("{w}.dds.{key}"), n);
        }
    });
    findings
}

#[test]
fn game_data_observed_textures_use_the_dds_header_and_the_formats_the_page_names() {
    let name = "game_data_observed_textures_use_the_dds_header_and_the_formats_the_page_names";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, texture_facts) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3"] {
            for key in [
                format!("{kind}.dds.not_a_dds_header"),
                format!("{kind}.dds.header_size_field.0"),
                format!("{kind}.dds.reader_of_nvdata_dds.reads_but_does_not_decode"),
                format!("{kind}.dds.reader_of_nvdata_dds.decodes_wrong_level_count"),
            ] {
                let n = findings.counted(&key);
                if n != 0 {
                    findings.fail("observed.refuted.dds_header", any, format!("{key} {n}"));
                }
            }
            if findings.counted(&format!("{kind}.dds.textures")) == 0 {
                findings.fail("observed.no_textures_found", any, kind);
            }
        }
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}

// ---------------------------------------------------------------------------------------------------------------
// Settings files of distant terrain: what exists, by extension and size.
// ---------------------------------------------------------------------------------------------------------------

fn lod_facts(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "observed_lod_settings", source, |findings| {
        findings.checked(source.root);
        if source.is_empty() {
            return;
        }
        let w = source.root.label();
        let Ok(file) = File::open(&source.path) else {
            findings.fail("observed_lod_settings.io", source, "");
            return;
        };
        let mut reader = BufReader::new(file);
        let Ok(archive) = Archive::open(&mut reader) else {
            return;
        };
        let mut table = BTreeMap::new();
        for entry in archive.entries() {
            let path = entry.path();
            let extension = path.rsplit_once('.').map_or("", |(_, e)| e);
            bump(&mut table, format!("entries.extension.{extension}"));
            let in_settings_folder = path
                .split(['\\', '/'])
                .any(|part| part.eq_ignore_ascii_case("lodsettings"));
            if in_settings_folder {
                bump(
                    &mut table,
                    format!("entries_in_a_folder_named_lodsettings.extension.{extension}"),
                );
            }
            if extension == "dlodsettings"
                && let Ok(data) = archive.extract(&mut reader, entry, EXTRACT_CAP)
            {
                bump(&mut table, format!("dlodsettings.length.{}", data.len()));
                settings_classes(&data, &mut table);
            }
            if extension == "lod" {
                bump(&mut table, "entries_with_extension_lod");
                if let Ok(data) = archive.extract(&mut reader, entry, EXTRACT_CAP) {
                    bump(
                        &mut table,
                        format!("entries_with_extension_lod.length.{}", data.len()),
                    );
                }
            }
        }
        for (key, n) in table {
            findings.count(&format!("{w}.{key}"), n);
        }
    });
    findings
}

#[test]
fn game_data_observed_distant_terrain_settings_are_not_files_of_the_skyrim_layout() {
    let name = "game_data_observed_distant_terrain_settings_are_not_files_of_the_skyrim_layout";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = archives(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, lod_facts) {
        findings.merge(part);
    }
    // Loose files of every root with the extension lod, and files of the settings folder, by extension.
    let loose = roots.found(&["lod"]);
    for (root, count) in loose.per_root() {
        findings.count(
            &format!("{}.loose_files_with_extension_lod", root.label()),
            count as u64,
        );
    }
    if let Some(any) = found.files.first() {
        for kind in ["game", "fo3"] {
            let lod = findings.counted(&format!("{kind}.entries_with_extension_lod"));
            let loose_lod = findings.counted(&format!("{kind}.loose_files_with_extension_lod"));
            let sixteen = findings.counted(&format!("{kind}.dlodsettings.length.16"));
            let settings = findings.counted(&format!(
                "{kind}.entries_in_a_folder_named_lodsettings.extension.dlodsettings"
            ));
            let of_24 = findings.counted(&format!("{kind}.dlodsettings.length.24"));
            if lod + loose_lod + sixteen != 0 || settings == 0 || of_24 != settings {
                findings.fail(
                    "observed.refuted.settings_files_differ_from_the_other_games_layout",
                    any,
                    format!("{kind} {lod} {loose_lod} {sixteen} {settings} {of_24}"),
                );
            }
        }
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}

// ---------------------------------------------------------------------------------------------------------------
// specs/observations/lod-settings-field-layout.md: one layout of eight fields for every dlodsettings file.
// ---------------------------------------------------------------------------------------------------------------

/// The levels of detail the request names: the powers of two from 4 to 32.
const LOD_LEVELS: [u32; 4] = [4, 8, 16, 32];

/// The eight numbers of a settings file, read here byte by byte (the layout is what is under test, so the reader
/// of `nvdata-lod` is not used): lowest level, highest level, width, south-west x and y, north-east x and y, last.
fn settings_numbers(data: &[u8; 24]) -> [i64; 8] {
    let word = |at: usize| i64::from(le32(data, at));
    let half = |at: usize| i64::from(i16::from_le_bytes([data[at], data[at + 1]]));
    [
        word(0),
        word(4),
        word(8),
        half(12),
        half(14),
        half(16),
        half(18),
        word(20),
    ]
}

/// The worldspace, level and south-west cell named by a block of far land (`blocks` false) or of far things.
fn lod_block(path: &str, blocks: bool) -> Option<(&str, u32, i64, i64)> {
    let rest = path
        .strip_prefix("meshes/landscape/lod/")?
        .strip_suffix(".nif")?;
    let (world, mut file) = rest.split_once('/')?;
    if blocks {
        file = file.strip_prefix("blocks/")?;
    }
    let file = file.strip_prefix(world)?.strip_prefix(".level")?;
    let (level, place) = file.split_once('.')?;
    let place = place.strip_prefix("high.").unwrap_or(place);
    let (x, y) = place.strip_prefix('x')?.split_once(".y")?;
    Some((world, level.parse().ok()?, x.parse().ok()?, y.parse().ok()?))
}

/// What the plugins of one root say of its worldspaces: by editor id (kept in memory only) the smallest and the
/// largest exterior cell of every worldspace of that name.
fn exterior_ranges(found: &[&Source]) -> HashMap<String, Vec<(i64, i64)>> {
    let mut names: HashMap<(String, u32), String> = HashMap::new();
    let mut cells: HashMap<(String, u32), Vec<(i64, i64)>> = HashMap::new();
    for source in found {
        let bytes = std::fs::read(&source.path).expect("a plugin that the walk found");
        let plugin = Plugin::parse(&bytes).expect("a plugin of the game");
        let masters: Vec<String> = plugin
            .header(nvdata_esm::header::Rules::TOLERANT)
            .expect("a plugin header")
            .masters
            .iter()
            .map(|m| String::from_utf8_lossy(m).to_lowercase())
            .collect();
        let own = source.name().to_lowercase();
        let origin = |id: u32| {
            let from = masters.get((id >> 24) as usize).unwrap_or(&own);
            (from.clone(), id & 0x00FF_FFFF)
        };
        let mut pending: Vec<(&Node<'_>, Option<u32>)> =
            plugin.nodes().iter().map(|node| (node, None)).collect();
        while let Some((node, world)) = pending.pop() {
            match node {
                Node::Group(group) => {
                    let world = if group.header.group_type == group_type::WORLD_CHILDREN {
                        Some(u32::from_le_bytes(group.header.label))
                    } else {
                        world
                    };
                    // The cell that holds the persistent references stands directly in the worldspace and is no
                    // exterior cell: only cells of sub-blocks count.
                    let sub_block = group.header.group_type == group_type::EXTERIOR_CELL_SUBBLOCK;
                    for child in &group.children {
                        match child {
                            Node::Record(cell) if sub_block && &cell.header.sig == b"CELL" => {
                                let Some(world) = world else { continue };
                                let _ = cell.visit_subrecords(|sig, data| {
                                    if sig == b"XCLC" && data.len() >= 8 {
                                        let at = |i| i64::from(le32(data, i).cast_signed());
                                        cells
                                            .entry(origin(world))
                                            .or_default()
                                            .push((at(0), at(4)));
                                    }
                                });
                            }
                            _ => pending.push((child, world)),
                        }
                    }
                }
                Node::Record(record) if &record.header.sig == b"WRLD" => {
                    let id = origin(record.header.form_id.as_u32());
                    let _ = record.visit_subrecords(|sig, data| {
                        if sig == b"EDID" {
                            let name = data.split(|b| *b == 0).next().unwrap_or_default();
                            let name = String::from_utf8_lossy(name).to_lowercase();
                            names.insert(id.clone(), name);
                        }
                    });
                }
                Node::Record(_) => {}
            }
        }
    }
    let mut ranges: HashMap<String, Vec<(i64, i64)>> = HashMap::new();
    for (id, name) in names {
        let cells = cells.get(&id).cloned().unwrap_or_default();
        ranges.entry(name).or_default().extend(cells);
    }
    ranges
}

#[test]
#[allow(clippy::too_many_lines)] // one flat list of the measurements of one question
fn game_data_observed_distant_terrain_settings_follow_one_layout_of_eight_numbers() {
    let name = "game_data_observed_distant_terrain_settings_follow_one_layout_of_eight_numbers";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let mut findings = Findings::new();
    let plugins = roots.found(&["esm", "esp"]);
    let files = roots.found(&["bsa", "dlodsettings", "nif"]);
    for kind in [RootKind::Game, RootKind::Fallout3] {
        let Some((_, folder)) = roots.all().into_iter().find(|(k, _)| *k == kind) else {
            continue;
        };
        let w = kind.label();
        let mut settings: BTreeSet<(String, Vec<u8>)> = BTreeSet::new();
        let mut paths: BTreeSet<String> = BTreeSet::new();
        let mut take = |path: &str, data: &mut dyn FnMut() -> Vec<u8>| {
            if let Some(world) = path
                .strip_prefix("lodsettings/")
                .and_then(|p| p.strip_suffix(".dlodsettings"))
            {
                settings.insert((world.to_owned(), data()));
            } else if path.starts_with("meshes/landscape/lod/") {
                paths.insert(path.to_owned());
            }
        };
        for source in files.files.iter().filter(|f| f.root == kind) {
            findings.checked(kind);
            if source.extension() == "bsa" {
                let mut reader = BufReader::new(File::open(&source.path).expect("an archive"));
                let archive = Archive::open(&mut reader).expect("an archive of the game");
                for entry in archive.entries() {
                    let path = entry.path().to_ascii_lowercase().replace('\\', "/");
                    take(&path, &mut || {
                        archive
                            .extract(&mut reader, entry, EXTRACT_CAP)
                            .expect("an entry of the game")
                    });
                }
            } else if let Ok(path) = source.path.strip_prefix(folder) {
                let path = path.to_string_lossy().to_ascii_lowercase();
                take(&path, &mut || {
                    std::fs::read(&source.path).expect("a loose file")
                });
            }
        }
        let of_root: Vec<&Source> = plugins.files.iter().filter(|f| f.root == kind).collect();
        let ranges = exterior_ranges(&of_root);
        let mut table = BTreeMap::new();
        for (world, data) in &settings {
            let Ok(data) = <&[u8; 24]>::try_from(data.as_slice()) else {
                bump(&mut table, "files_not_of_24_bytes");
                continue;
            };
            let [low, high, width, west, south, east, north, last] = settings_numbers(data);
            bump(&mut table, "files_read");
            bump(
                &mut table,
                format!(
                    "width_equals_x_difference_plus_one.{}",
                    width == east - west + 1
                ),
            );
            bump(
                &mut table,
                format!(
                    "width_equals_y_difference_plus_one.{}",
                    width == north - south + 1
                ),
            );
            // What the counts above showed in place of that: the north-east numbers stand one past the last cell,
            // the width is a power of two that holds the larger side, and the highest level is mostly a quarter of it.
            let side =
                u64::try_from((east - west).max(north - south)).map_or(0, u64::next_power_of_two);
            let rules = [
                (
                    "width_is_the_power_of_two_that_holds_the_larger_difference",
                    i64::try_from(side) == Ok(width),
                ),
                (
                    "highest_level_is_a_quarter_of_the_width_and_at_least_4",
                    high == (width / 4).max(4),
                ),
            ];
            for (rule, holds) in rules {
                bump(&mut table, format!("{rule}.{holds}"));
            }
            bump(&mut table, format!("first_number.{low}"));
            bump(&mut table, format!("level_pair.{low}.{high}"));
            bump(&mut table, format!("last_number.{last}"));
            let named: BTreeSet<i64> = LOD_LEVELS
                .into_iter()
                .map(i64::from)
                .filter(|level| (low..=high).contains(level))
                .collect();
            let land: Vec<_> = paths
                .iter()
                .filter_map(|p| lod_block(p, false))
                .filter(|(owner, ..)| owner == world)
                .collect();
            let things: Vec<_> = paths
                .iter()
                .filter_map(|p| lod_block(p, true))
                .filter(|(owner, ..)| owner == world)
                .collect();
            let thing_levels: BTreeSet<u32> = things.iter().map(|b| b.1).collect();
            for level in &thing_levels {
                bump(&mut table, format!("object_block_level.{level}.files"));
            }
            if !thing_levels.is_empty() {
                let same = thing_levels.iter().copied().map(i64::from).eq([last]);
                bump(
                    &mut table,
                    format!("last_number_is_the_one_object_block_level.{same}"),
                );
            }
            let levels: BTreeSet<i64> = land.iter().map(|b| i64::from(b.1)).collect();
            if levels.is_empty() {
                bump(&mut table, "files_without_terrain_blocks");
            } else {
                bump(
                    &mut table,
                    format!("named_levels_are_the_block_levels.{}", levels == named),
                );
                for level in named.difference(&levels) {
                    bump(&mut table, format!("named_level_without_block.{level}"));
                }
                for level in levels.difference(&named) {
                    bump(&mut table, format!("block_level_not_named.{level}"));
                }
            }
            for (_, level, x, y) in land {
                let level = i64::from(level);
                let inside =
                    x >= west && y >= south && x + level - 1 <= east && y + level - 1 <= north;
                let outside =
                    x > east || y > north || x + level - 1 < west || y + level - 1 < south;
                let place = match (inside, outside) {
                    (true, _) => "wholly_inside",
                    (_, true) => "wholly_outside",
                    _ => "across_an_edge",
                };
                bump(&mut table, format!("terrain_block.{place}"));
                let in_square = x >= west
                    && y >= south
                    && x + level <= west + width
                    && y + level <= south + width;
                bump(
                    &mut table,
                    format!("terrain_block.in_the_square_of_the_width.{in_square}"),
                );
                let touches = x < east && y < north && x + level > west && y + level > south;
                bump(
                    &mut table,
                    format!("terrain_block.holds_ground_before_the_north_east.{touches}"),
                );
                bump(
                    &mut table,
                    format!(
                        "terrain_block.steps_from_south_west_corner.{}",
                        (x - west).rem_euclid(level) == 0 && (y - south).rem_euclid(level) == 0
                    ),
                );
                bump(
                    &mut table,
                    format!(
                        "terrain_block.multiple_of_its_level.{}",
                        x.rem_euclid(level) == 0 && y.rem_euclid(level) == 0
                    ),
                );
            }
            match ranges.get(world) {
                None => bump(&mut table, "files_without_a_worldspace_of_the_name"),
                Some(cells) if cells.is_empty() => {
                    bump(&mut table, "files_whose_worldspace_has_no_exterior_cell");
                }
                Some(cells) => {
                    let outside = cells
                        .iter()
                        .filter(|(x, y)| *x < west || *x > east || *y < south || *y > north)
                        .count() as u64;
                    bump(
                        &mut table,
                        format!("worldspace_with_cells_outside_the_corners.{}", outside > 0),
                    );
                    *table
                        .entry("cells.outside_the_corners".to_owned())
                        .or_insert(0) += outside;
                    *table.entry("cells.counted".to_owned()).or_insert(0) += cells.len() as u64;
                    let xs = || cells.iter().map(|c| c.0);
                    let ys = || cells.iter().map(|c| c.1);
                    let same = (xs().min(), ys().min(), xs().max(), ys().max())
                        == (Some(west), Some(south), Some(east), Some(north));
                    bump(&mut table, format!("corners_are_the_cell_range.{same}"));
                    let past = (
                        xs().min(),
                        ys().min(),
                        xs().max().map(|x| x + 1),
                        ys().max().map(|y| y + 1),
                    ) == (Some(west), Some(south), Some(east), Some(north));
                    bump(
                        &mut table,
                        format!("north_east_is_one_past_the_cell_range.{past}"),
                    );
                    let outside_past = cells
                        .iter()
                        .filter(|(x, y)| *x < west || *x >= east || *y < south || *y >= north)
                        .count() as u64;
                    bump(
                        &mut table,
                        format!(
                            "worldspace_with_cells_not_before_the_north_east.{}",
                            outside_past > 0
                        ),
                    );
                    *table
                        .entry("cells.not_before_the_north_east".to_owned())
                        .or_insert(0) += outside_past;
                }
            }
        }
        // The verdict on the layout as the observation states it now.
        let refuting = table.iter().filter(|(key, _)| {
            [
                "width_is_the_power_of_two_that_holds_the_larger_difference.false",
                "named_levels_are_the_block_levels.false",
                "last_number_is_the_one_object_block_level.false",
                "files_not_of_24_bytes",
            ]
            .contains(&key.as_str())
        });
        if let Some(any) = files.files.iter().find(|f| f.root == kind) {
            for (key, n) in refuting {
                findings.fail(
                    "observed.refuted.lod_settings_layout",
                    any,
                    format!("{key} {n}"),
                );
            }
        }
        for (key, n) in table {
            findings.count(&format!("{w}.settings.{key}"), n);
        }
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}
