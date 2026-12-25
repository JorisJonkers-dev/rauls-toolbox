// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! The `lodwright-verify` document: what a verification and a comparison with a reference found, counted, rounded and
//! put in order.

use lodwright_contract::{
    Channels, CorrelationBlock, CorrelationLevel, CorrelationReport, CorrelationSummary, FarAtlas,
    FarMetricsLevel, FarMetricsReport, ObjectBlock, ObjectReport, TerrainBlock, TerrainLevel,
    TerrainReport, VerifyDoc, VerifyFinding, WaterBlock, WaterLevel, WaterProfileLevel,
    WaterReport,
};

/// The `lodwright-verify` document of a verification.
pub(super) fn verify_document(verification: &lodwright_gen::Verification) -> VerifyDoc {
    let findings = |list: &[lodwright_gen::Finding]| -> Vec<VerifyFinding> {
        list.iter()
            .map(|f| VerifyFinding {
                path: f.path.clone(),
                problem: f.problem.clone(),
            })
            .collect()
    };
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let mut doc = VerifyDoc::new();
    doc.ok = verification.errors.is_empty();
    doc.terrain_blocks = count(verification.terrain_blocks);
    doc.object_blocks = count(verification.object_blocks);
    doc.tree_blocks = count(verification.tree_blocks);
    doc.textures = count(verification.textures);
    doc.settings = count(verification.settings);
    doc.errors = findings(&verification.errors);
    doc.differences = findings(&verification.differences);
    doc
}

/// The `IoU` under which a block is counted in the water summary when `--water-iou` is not given (the G5 goal).
const DEFAULT_WATER_IOU: f64 = 0.95;

/// Three decimals, as the documents print measurements.
fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// Add the per-block water and object reports, and with a threshold a difference per block under it.
pub(super) fn add_block_reports(
    doc: &mut VerifyDoc,
    blocks: &lodwright_gen::BlockComparison,
    threshold: Option<f64>,
) {
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let limit = threshold.unwrap_or(DEFAULT_WATER_IOU);
    let per_block: Vec<WaterBlock> = blocks
        .water
        .iter()
        .map(|w| WaterBlock {
            path: w.path.clone(),
            iou: round3(w.iou),
        })
        .collect();
    let under = |w: &&lodwright_gen::WaterOverlap| w.iou < limit;
    if let Some(t) = threshold {
        for w in blocks.water.iter().filter(under) {
            doc.differences.push(VerifyFinding {
                path: w.path.clone(),
                problem: format!("water IoU {:.3} is under {t}", w.iou),
            });
        }
        doc.differences
            .sort_by(|a, b| (&a.path, &a.problem).cmp(&(&b.path, &b.problem)));
    }
    #[allow(clippy::cast_precision_loss, reason = "block counts are small")]
    let mean = (!blocks.water.is_empty()).then(|| {
        round3(blocks.water.iter().map(|w| w.iou).sum::<f64>() / blocks.water.len() as f64)
    });
    // per level, from the block's file name (`<world>.level<L>.x<X>.y<Y>.nif`)
    let mut levels: std::collections::BTreeMap<u32, Vec<f64>> = std::collections::BTreeMap::new();
    for w in &blocks.water {
        let level = w
            .path
            .rsplit(['/', '\\'])
            .next()
            .and_then(|name| name.split('.').find_map(|part| part.strip_prefix("level")))
            .and_then(|l| l.parse::<u32>().ok());
        if let Some(level) = level {
            levels.entry(level).or_default().push(w.iou);
        }
    }
    #[allow(clippy::cast_precision_loss, reason = "block counts are small")]
    let per_level: Vec<WaterLevel> = levels
        .into_iter()
        .map(|(level, ious)| WaterLevel {
            level,
            blocks: count(ious.len()),
            under_threshold: count(ious.iter().filter(|i| **i < limit).count()),
            lowest: round3(ious.iter().copied().fold(f64::INFINITY, f64::min)),
            mean: round3(ious.iter().sum::<f64>() / ious.len() as f64),
        })
        .collect();
    let profile = water_profile_levels(blocks);
    doc.water = Some(WaterReport {
        per_level,
        profile,
        blocks: count(blocks.water.len()),
        threshold: limit,
        under_threshold: count(blocks.water.iter().filter(under).count()),
        lowest: blocks
            .water
            .iter()
            .map(|w| w.iou)
            .reduce(f64::min)
            .map(round3),
        mean,
        per_block,
    });
    let per_block: Vec<ObjectBlock> = blocks
        .objects
        .iter()
        .map(|o| ObjectBlock {
            path: o.path.clone(),
            vertices: count(o.vertices),
            reference_vertices: count(o.reference_vertices),
            triangles: count(o.triangles),
            reference_triangles: count(o.reference_triangles),
            unmatched_vertices: count(o.unmatched_vertices),
            exact: o.exact(),
        })
        .collect();
    doc.objects = Some(ObjectReport {
        blocks: count(per_block.len()),
        exact: count(per_block.iter().filter(|o| o.exact).count()),
        per_block,
    });
}

/// Add the error of the object blocks per level and the use of each atlas; nothing when there is neither.
#[allow(clippy::cast_precision_loss, reason = "block counts are small")]
pub(super) fn add_far_metrics(doc: &mut VerifyDoc, blocks: &lodwright_gen::BlockComparison) {
    if blocks.far_errors.is_empty() && blocks.atlases.is_empty() {
        return;
    }
    let mut levels: std::collections::BTreeMap<u32, Vec<lodwright_gen::ShapeError>> =
        std::collections::BTreeMap::new();
    for b in &blocks.far_errors {
        if let Some(level) = level_of(&b.path) {
            levels.entry(level).or_default().push(b.error);
        }
    }
    let per_level = levels
        .into_iter()
        .map(|(level, list)| {
            let n = list.len() as f64;
            let largest = |f: fn(&lodwright_gen::ShapeError) -> f64| {
                round3(list.iter().map(f).fold(0.0, f64::max))
            };
            let mean = |f: fn(&lodwright_gen::ShapeError) -> f64| {
                round3(list.iter().map(f).sum::<f64>() / n)
            };
            let uv: Vec<f64> = list.iter().filter_map(|e| e.uv).collect();
            FarMetricsLevel {
                level,
                blocks: u64::try_from(list.len()).unwrap_or(u64::MAX),
                position_max: largest(|e| e.position_max),
                position_mean: mean(|e| e.position_mean),
                uv_max: (!uv.is_empty()).then(|| round3(uv.iter().copied().fold(0.0, f64::max))),
                uv_mean: (!uv.is_empty()).then(|| round3(uv.iter().sum::<f64>() / uv.len() as f64)),
                silhouette_max: largest(|e| e.silhouette),
                silhouette_mean: mean(|e| e.silhouette),
            }
        })
        .collect();
    let atlases = blocks
        .atlases
        .iter()
        .map(|a| FarAtlas {
            path: a.path.clone(),
            width: a.width,
            height: a.height,
            used: round3(a.used),
            wasted: round3(1.0 - a.used),
        })
        .collect();
    doc.far_metrics = Some(FarMetricsReport { per_level, atlases });
}

/// The `level<L>` of a block mesh's file name (`<world>.level<L>.x<X>.y<Y>.nif`).
fn level_of(path: &str) -> Option<u32> {
    path.rsplit(['/', '\\'])
        .next()
        .and_then(|name| name.split('.').find_map(|part| part.strip_prefix("level")))
        .and_then(|l| l.parse::<u32>().ok())
}

/// The shape of the water per level: means over the blocks with water.
fn water_profile_levels(blocks: &lodwright_gen::BlockComparison) -> Vec<WaterProfileLevel> {
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let mut shapes: std::collections::BTreeMap<u32, Vec<lodwright_gen::WaterProfile>> =
        std::collections::BTreeMap::new();
    for w in &blocks.water {
        if let Some(level) = level_of(&w.path) {
            shapes.entry(level).or_default().push(w.profile);
        }
    }
    #[allow(clippy::cast_precision_loss, reason = "block counts are small")]
    shapes
        .into_iter()
        .map(|(level, list)| {
            let n = list.len() as f64;
            let mean = |f: fn(&lodwright_gen::WaterProfile) -> f64| {
                round3(list.iter().map(f).sum::<f64>() / n)
            };
            let agreements: Vec<f64> = list.iter().filter_map(|p| p.height_agreement).collect();
            WaterProfileLevel {
                level,
                blocks: count(list.len()),
                depth_mine: mean(|p| p.depth_mine),
                depth_theirs: mean(|p| p.depth_theirs),
                wall_mine: mean(|p| p.wall_mine),
                wall_theirs: mean(|p| p.wall_theirs),
                vertices_mine: round3(list.iter().map(|p| p.vertices_mine).sum::<f64>() / n),
                vertices_theirs: round3(list.iter().map(|p| p.vertices_theirs).sum::<f64>() / n),
                height_agreement: (!agreements.is_empty())
                    .then(|| round3(agreements.iter().sum::<f64>() / agreements.len() as f64)),
            }
        })
        .collect()
}

/// The largest height difference over which a terrain block counts in the summary when `--height-tolerance` is not
/// given, in game units.
const DEFAULT_HEIGHT_TOLERANCE: f64 = 1.0;

/// Add the terrain height report, and with a tolerance a difference per block over it.
pub(super) fn add_terrain_report(
    doc: &mut VerifyDoc,
    blocks: &lodwright_gen::BlockComparison,
    tolerance: Option<f64>,
) {
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let limit = tolerance.unwrap_or(DEFAULT_HEIGHT_TOLERANCE);
    // compared as reported (three decimals): a difference of exactly the tolerance is not over it, whatever the last bits of the
    // interpolation say
    let over = |t: &&lodwright_gen::TerrainHeightDifference| round3(t.max) > limit;
    if let Some(t) = tolerance {
        for b in blocks.terrain.iter().filter(over) {
            doc.differences.push(VerifyFinding {
                path: b.path.clone(),
                problem: format!(
                    "terrain height differs by up to {:.3} units (mean {:.3}), over {t}",
                    b.max, b.mean
                ),
            });
        }
        doc.differences
            .sort_by(|a, b| (&a.path, &a.problem).cmp(&(&b.path, &b.problem)));
    }
    let mut levels: std::collections::BTreeMap<u32, Vec<&lodwright_gen::TerrainHeightDifference>> =
        std::collections::BTreeMap::new();
    for b in &blocks.terrain {
        if let Some(level) = level_of(&b.path) {
            levels.entry(level).or_default().push(b);
        }
    }
    #[allow(clippy::cast_precision_loss, reason = "block counts are small")]
    let per_level: Vec<TerrainLevel> = levels
        .into_iter()
        .map(|(level, list)| TerrainLevel {
            level,
            blocks: count(list.len()),
            over_tolerance: count(list.iter().filter(|b| round3(b.max) > limit).count()),
            max: round3(list.iter().map(|b| b.max).fold(0.0, f64::max)),
            mean: round3(list.iter().map(|b| b.mean).sum::<f64>() / list.len() as f64),
        })
        .collect();
    #[allow(clippy::cast_precision_loss, reason = "block counts are small")]
    let mean = (!blocks.terrain.is_empty()).then(|| {
        round3(blocks.terrain.iter().map(|b| b.mean).sum::<f64>() / blocks.terrain.len() as f64)
    });
    doc.terrain = Some(TerrainReport {
        blocks: count(blocks.terrain.len()),
        tolerance: limit,
        over_tolerance: count(blocks.terrain.iter().filter(over).count()),
        max: blocks
            .terrain
            .iter()
            .map(|b| b.max)
            .reduce(f64::max)
            .map(round3),
        mean,
        per_block: blocks
            .terrain
            .iter()
            .map(|b| TerrainBlock {
                path: b.path.clone(),
                max: round3(b.max),
                mean: round3(b.mean),
            })
            .collect(),
        per_level,
    });
}

fn channels(values: [f64; 3]) -> Channels {
    Channels {
        r: round3(values[0]),
        g: round3(values[1]),
        b: round3(values[2]),
    }
}

/// Mean and lowest per channel of `sets`, unrounded inputs; `None` for no block.
#[allow(clippy::cast_precision_loss, reason = "block counts are small")]
fn correlation_summary(sets: &[[f64; 3]]) -> Option<CorrelationSummary> {
    if sets.is_empty() {
        return None;
    }
    let per = |f: &dyn Fn(&mut dyn Iterator<Item = f64>) -> f64| {
        channels(std::array::from_fn(|c| f(&mut sets.iter().map(|s| s[c]))))
    };
    Some(CorrelationSummary {
        blocks: u64::try_from(sets.len()).unwrap_or(u64::MAX),
        mean: per(&|i| i.sum::<f64>() / sets.len() as f64),
        lowest: per(&|i| i.fold(f64::INFINITY, f64::min)),
    })
}

/// The diffuse and the normal-map correlations of one level.
type CorrelationSets = (Vec<[f64; 3]>, Vec<[f64; 3]>);

/// Add the per-channel correlation of the terrain textures with the reference's.
pub(super) fn add_correlation_report(
    doc: &mut VerifyDoc,
    textures: &[lodwright_gen::TextureCorrelation],
) {
    let diffuse: Vec<[f64; 3]> = textures.iter().map(|t| t.diffuse).collect();
    let normals: Vec<[f64; 3]> = textures.iter().filter_map(|t| t.normals).collect();
    let mut levels: std::collections::BTreeMap<u32, CorrelationSets> =
        std::collections::BTreeMap::new();
    for t in textures {
        if let Some(level) = level_of(&t.path) {
            let entry = levels.entry(level).or_default();
            entry.0.push(t.diffuse);
            entry.1.extend(t.normals);
        }
    }
    let per_level = levels
        .into_iter()
        .filter_map(|(level, (d, n))| {
            Some(CorrelationLevel {
                level,
                diffuse: correlation_summary(&d)?,
                normals: correlation_summary(&n),
            })
        })
        .collect();
    doc.correlation = Some(CorrelationReport {
        blocks: u64::try_from(textures.len()).unwrap_or(u64::MAX),
        diffuse: correlation_summary(&diffuse),
        normals: correlation_summary(&normals),
        per_block: textures
            .iter()
            .map(|t| CorrelationBlock {
                path: t.path.clone(),
                diffuse: channels(t.diffuse),
                normals: t.normals.map(channels),
            })
            .collect(),
        per_level,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lodwright_gen::{BlockComparison, TerrainHeightDifference, WaterOverlap, WaterProfile};

    #[test]
    fn each_level_counts_its_blocks_under_the_limit_and_means_over_its_blocks() {
        let path = |x: u32| format!("made.level4.x{x}.y0.nif");
        let water = |x, iou, vertices| WaterOverlap {
            path: path(x),
            iou,
            profile: WaterProfile {
                depth_mine: 0.0,
                depth_theirs: 0.0,
                wall_mine: 0.0,
                wall_theirs: 0.0,
                height_agreement: None,
                vertices_mine: vertices,
                vertices_theirs: vertices * 2.0,
            },
        };
        let terrain = |x, mean| TerrainHeightDifference {
            path: path(x),
            max: mean,
            mean,
        };
        let blocks = BlockComparison {
            water: vec![
                water(0, 0.5, 10.0),
                water(1, 0.99, 20.0),
                water(2, 1.0, 40.0),
            ],
            terrain: vec![terrain(0, 2.0), terrain(1, 4.0)],
            ..BlockComparison::default()
        };
        let mut doc = VerifyDoc::new();
        add_block_reports(&mut doc, &blocks, None);
        add_terrain_report(&mut doc, &blocks, None);
        let water = doc.water.expect("there is water");
        assert_eq!(water.per_level[0].under_threshold, 1);
        let profile = &water.profile[0];
        assert_eq!(
            [profile.vertices_mine, profile.vertices_theirs].map(|n| n.to_string()),
            ["23.333", "46.667"]
        );
        let terrain = doc.terrain.expect("there is terrain");
        assert_eq!(terrain.per_level[0].mean.to_string(), "3");
    }
}
