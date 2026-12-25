// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! The `plan` and `heightmap` commands.

use std::io::Write;

use lodwright_api::heightmap::{self, HeightmapRequest};
use lodwright_api::peak_memory_mib;
use lodwright_api::terrain_plan::{self, PlanRequest};
use lodwright_contract::{ResultDoc, Status};

use crate::failure::Failure;
use crate::options::{Format, Options};

/// What the library is asked for the arguments of `plan`.
fn plan_request(options: &Options) -> PlanRequest {
    PlanRequest {
        data: options.data.clone(),
        plugins: options.plugins.clone(),
        world: options.world.clone(),
        blocks: options.blocks,
        threads: (options.threads > 0).then(|| u32::try_from(options.threads).unwrap_or(u32::MAX)),
        levels: Vec::new(),
    }
}

/// The arguments digest of `options`.
pub fn arguments_digest_of(options: &Options) -> String {
    plan_request(options).digest()
}

fn print(out: &mut dyn Write, text: &str) -> Result<(), Failure> {
    out.write_all(text.as_bytes())
        .map_err(|e| Failure::new("output_failed", format!("cannot write output: {e}")))
}

/// `plan`: read the plugins, plan the terrain LOD of the chosen worlds, print the plan.
pub fn plan(options: &Options, out: &mut dyn Write) -> Result<(), Failure> {
    let document = terrain_plan::plan(&plan_request(options))?;
    let text = match options.format {
        Format::Text => terrain_plan::text(&document),
        Format::Json => {
            serde_json::to_string(&document)
                .map_err(|e| Failure::new("output_failed", e.to_string()))?
                + "\n"
        }
    };
    print(out, &text)
}

/// The failure document of a command that failed with `failure` (for `--json`).
pub fn failed_document(options: &Options, failure: &Failure) -> ResultDoc {
    let mut doc = ResultDoc::new(
        env!("CARGO_PKG_VERSION"),
        Status::Failed,
        failure.code,
        &crate::failure::reason(failure),
    );
    if !options.plugins.is_empty() {
        doc.arguments_digest = Some(arguments_digest_of(options));
    }
    doc.peak_memory_mib = peak_memory_mib();
    doc
}

/// `heightmap`: write a 16-bit PGM of one world's height raster.
pub fn heightmap(options: &Options, out: &mut dyn Write) -> Result<(), Failure> {
    let target = options
        .out
        .clone()
        .ok_or_else(|| Failure::new("out_required", "--out <file.pgm> is required"))?;
    let done = heightmap::heightmap(&HeightmapRequest {
        data: options.data.clone(),
        plugins: options.plugins.clone(),
        world: options.world.clone(),
        level: options.level,
        out: target,
        allow_in_repo: options.allow_in_repo,
    })?;
    print(out, &(done.text() + "\n"))
}
