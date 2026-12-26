// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! The terrain LOD plan: which blocks a run would write for the chosen worlds, how large and how exact they are, and
//! an estimate of the output and the time. Reads the plugins and writes nothing.

use std::path::PathBuf;

use lodwright_contract::{
    BlockCost, Bounds, Capabilities, Estimate, LevelPlan, LevelRequest, PLAN_CONTRACT, Plan,
    PlannedBlock, TerrainRequest, ToolInfo, WorldPlan, arguments_digest, round_error,
};
use lodwright_core::terrain::{TerrainPlan, plan_world};
use lodwright_core::worldspace::{Inheritance, WorldIndex, Worldspace};

use crate::Error;
use crate::generate::terrain_settings;
use crate::load::load_plugins;

/// What [`plan`] is asked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlanRequest {
    /// The game's data folder.
    pub data: PathBuf,
    /// Plugin names in load order.
    pub plugins: Vec<String>,
    /// The editor id of the one world to plan; every world with terrain without it.
    pub world: Option<String>,
    /// List every block.
    pub blocks: bool,
    /// The worker threads that the estimate assumes; every core of the machine without a number.
    pub threads: Option<u32>,
    /// The settings of the terrain levels; the defaults when there are none.
    pub levels: Vec<LevelRequest>,
    /// Leave out the land of these plugins, as `terrain.exclude_plugins` of a request does.
    pub exclude_land: Vec<String>,
    /// When not empty, only the land of these plugins counts, as with `terrain.only_plugins`.
    pub only_land: Vec<String>,
}

impl PlanRequest {
    /// The digest of these arguments, as a plan carries it.
    #[must_use]
    pub fn digest(&self) -> String {
        arguments_digest(&argument_lines(self, 1))
    }
}

fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// The worker threads the estimate assumes: the number of the request, else every core of the machine.
fn estimate_threads(request: &PlanRequest) -> u32 {
    request.threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map_or(1, |n| u32::try_from(n.get()).unwrap_or(u32::MAX))
    })
}

/// Read the plugins and plan the terrain LOD of the chosen worlds.
///
/// # Errors
/// The errors of [`load_plugins`], `request_invalid` for a land rule with a plugin that is not in the load order,
/// `load_order_invalid`, `world_not_found`, `no_worlds` or `plan_failed`.
pub fn plan(request: &PlanRequest) -> Result<Plan, Error> {
    let mut loaded = load_plugins(&request.data, &request.plugins)?;
    loaded.leave_out_land(&TerrainRequest {
        exclude_plugins: request.exclude_land.clone(),
        only_plugins: request.only_land.clone(),
        ..TerrainRequest::default()
    })?;
    let index = WorldIndex::new(&loaded.plugins)
        .map_err(|e| Error::new("load_order_invalid", e.to_string()))?;
    let settings = terrain_settings(&request.levels);
    let threads = estimate_threads(request);
    let (mut worlds, mut estimates) = (Vec::new(), Vec::new());
    // one world at a time: each assembled world is dropped before the next is built
    for id in select_ids(&index, request.world.as_deref())? {
        let Some(world) = index.build(&loaded.plugins, id, Inheritance::None) else {
            continue;
        };
        let plan = plan_world(&world, &settings)
            .map_err(|e| Error::new("plan_failed", format!("world {}: {e}", world.name())))?;
        let estimate = estimate_of(&plan, threads);
        estimates.push(estimate.clone());
        worlds.push(world_document(&world, &plan, request.blocks, estimate));
    }
    Ok(Plan {
        schema_version: 1,
        contract: PLAN_CONTRACT.to_owned(),
        tool: ToolInfo::new(env!("CARGO_PKG_VERSION")),
        arguments_digest: request.digest(),
        inputs_digest: loaded.inputs_digest,
        capabilities: Capabilities::current(),
        worlds,
        warnings: Vec::new(),
        estimate: Some(Estimate::combine(&estimates, threads)),
    })
}

/// A plan as text: a few lines per world, then one per block when the plan lists them. Every line ends with a line
/// break.
#[must_use]
pub fn text(plan: &Plan) -> String {
    plan.worlds.iter().map(world_text).collect()
}

fn world_text(world: &WorldPlan) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let bounds = world.bounds.as_ref().map_or_else(
        || "no cells".to_owned(),
        |b| format!("x {}..{} y {}..{}", b.west, b.east, b.south, b.north),
    );
    let _ = writeln!(
        out,
        "world {} (form {}): {} cells, {bounds}, max seam error {:.2}",
        world.name, world.form_id, world.cells, world.max_seam_error
    );
    for level in &world.levels {
        let _ = writeln!(
            out,
            "  level {}: {} blocks, {} vertices, {} triangles, max error {:.2}",
            level.level, level.blocks, level.vertices, level.triangles, level.max_error
        );
    }
    let _ = writeln!(out, "  settings: {}", world.settings_path);
    if let Some(estimate) = &world.estimate {
        let _ = writeln!(out, "  estimate: {}", estimate_text(estimate));
    }
    for b in world.blocks.iter().flatten() {
        let _ = writeln!(
            out,
            "  block L{} ({},{}) step {} vertices {} triangles {} error {:.2} {}",
            b.level, b.x, b.y, b.step, b.vertices, b.triangles, b.max_error, b.mesh
        );
    }
    out
}

/// The size and duration in words, as the text plan prints them.
fn estimate_text(e: &Estimate) -> String {
    #[allow(clippy::cast_precision_loss)]
    let mib = e.output_bytes as f64 / (1024.0 * 1024.0);
    format!(
        "terrain output about {mib:.1} MiB, about {} min with {} threads (an estimate; objects and trees are not in the plan)",
        e.expected_seconds.div_ceil(60),
        e.threads
    )
}

/// The worlds `wanted` names (all when `None`), as `FormID`s from the index.
fn select_ids(index: &WorldIndex, wanted: Option<&str>) -> Result<Vec<u32>, Error> {
    let names = || {
        index
            .worlds()
            .map(|(_, name)| name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    if let Some(name) = wanted {
        let found: Vec<u32> = index
            .worlds()
            .filter(|(_, world)| world.eq_ignore_ascii_case(name))
            .map(|(id, _)| id)
            .collect();
        if found.is_empty() {
            return Err(Error::new(
                "world_not_found",
                format!("no worldspace named {name}; found: {}", names()),
            ));
        }
        return Ok(found);
    }
    let all: Vec<u32> = index.worlds().map(|(id, _)| id).collect();
    if all.is_empty() {
        Err(Error::new(
            "no_worlds",
            "the plugins define no worldspace with terrain",
        ))
    } else {
        Ok(all)
    }
}

struct LevelTotals {
    level: u32,
    blocks: usize,
    vertices: usize,
    triangles: usize,
    max_error: f32,
}

fn totals(plan: &TerrainPlan) -> Vec<LevelTotals> {
    let mut out: Vec<LevelTotals> = Vec::new();
    for block in &plan.blocks {
        if out.last().is_none_or(|t| t.level != block.id.level) {
            out.push(LevelTotals {
                level: block.id.level,
                blocks: 0,
                vertices: 0,
                triangles: 0,
                max_error: 0.0,
            });
        }
        let Some(t) = out.last_mut() else { continue };
        t.blocks += 1;
        t.vertices += block.vertices;
        t.triangles += block.triangles;
        t.max_error = t.max_error.max(block.max_error);
    }
    out
}

/// The normalised argument lines the arguments digest covers: the load order (names folded to lower case, order
/// kept), the chosen world, whether blocks are listed, the document version, and the levels and the land
/// rules when the request has any. The data folder is not part of it
/// (the inputs digest covers what is read from there), so a digest does not depend on where a folder is mounted.
fn argument_lines(request: &PlanRequest, version: u32) -> Vec<String> {
    let mut lines: Vec<String> = request
        .plugins
        .iter()
        .map(|p| format!("plugin={}", p.to_ascii_lowercase()))
        .collect();
    lines.push(format!(
        "world={}",
        request
            .world
            .as_deref()
            .map_or_else(String::new, str::to_ascii_lowercase)
    ));
    lines.push(format!("include_blocks={}", request.blocks));
    lines.push(format!("schema_version={version}"));
    lines.extend(request.levels.iter().map(|level| format!("{level:?}")));
    for (rule, plugins) in [
        ("exclude_land", &request.exclude_land),
        ("only_land", &request.only_land),
    ] {
        let line = |p: &String| format!("{rule}={}", p.to_ascii_lowercase());
        lines.extend(plugins.iter().map(line));
    }
    lines
}

/// What the plan's blocks are expected to write and take, with `threads` workers.
fn estimate_of(plan: &TerrainPlan, threads: u32) -> Estimate {
    let costs: Vec<BlockCost> = plan
        .blocks
        .iter()
        .map(|b| BlockCost {
            vertices: count(b.vertices),
            triangles: count(b.triangles),
            diffuse_size: b.diffuse_size,
            normal_size: b.normal_size,
        })
        .collect();
    Estimate::of_blocks(&costs, threads)
}

fn world_document(
    world: &Worldspace,
    plan: &TerrainPlan,
    blocks: bool,
    estimate: Estimate,
) -> WorldPlan {
    WorldPlan {
        estimate: Some(estimate),
        name: world.name().to_owned(),
        form_id: format!("{:08X}", world.form_id()),
        cells: count(world.cell_count()),
        bounds: world.bounds().map(|b| Bounds {
            west: b.min_x,
            south: b.min_y,
            east: b.max_x,
            north: b.max_y,
        }),
        max_seam_error: round_error(world.max_seam_error()),
        settings_path: plan.settings_path.clone(),
        levels: totals(plan)
            .iter()
            .map(|t| LevelPlan {
                level: t.level,
                blocks: count(t.blocks),
                vertices: count(t.vertices),
                triangles: count(t.triangles),
                max_error: round_error(t.max_error),
            })
            .collect(),
        blocks: blocks.then(|| {
            plan.blocks
                .iter()
                .map(|b| PlannedBlock {
                    level: b.id.level,
                    x: b.id.x,
                    y: b.id.y,
                    step: count(b.step),
                    vertices: count(b.vertices),
                    triangles: count(b.triangles),
                    max_error: round_error(b.max_error),
                    mesh: b.mesh_path.clone(),
                    diffuse: b.diffuse_path.clone(),
                    normal: b.normal_path.clone(),
                    texture_size: [b.diffuse_size, b.normal_size],
                    mips: b.mip_levels,
                })
                .collect()
        }),
    }
}
