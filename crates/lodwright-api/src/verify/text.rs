// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! A `lodwright-verify` document as text.

use std::fmt::Write as _;

use lodwright_contract::{Channels, CorrelationReport, CorrelationSummary, VerifyDoc};

/// The document as text: the counts, one line per finding, then the summaries of the comparison with a reference.
/// Every line ends with a line break.
#[must_use]
pub fn text(doc: &VerifyDoc) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{} terrain blocks, {} object blocks, {} tree blocks, {} textures, {} settings files: {} errors, {} differences",
        doc.terrain_blocks,
        doc.object_blocks,
        doc.tree_blocks,
        doc.textures,
        doc.settings,
        doc.errors.len(),
        doc.differences.len()
    );
    for f in doc.errors.iter().chain(&doc.differences) {
        let _ = writeln!(out, "{}: {}", f.path, f.problem);
    }
    print_block_reports(doc, &mut out);
    out
}

/// `r/g/b` of a per-channel number, three decimals each.
fn rgb(c: &Channels) -> String {
    format!("{:.3}/{:.3}/{:.3}", c.r, c.g, c.b)
}

fn print_correlation_line(out: &mut String, label: &str, kind: &str, s: &CorrelationSummary) {
    let _ = writeln!(
        out,
        "{label}: {kind} {} blocks, mean r/g/b {}, lowest {}",
        s.blocks,
        rgb(&s.mean),
        rgb(&s.lowest)
    );
}

/// The summary lines of the texture correlation: all blocks, then one per level.
fn print_correlation(c: &CorrelationReport, out: &mut String) {
    for (kind, summary) in [("diffuse", &c.diffuse), ("normals", &c.normals)] {
        if let Some(s) = summary {
            print_correlation_line(out, "texture correlation", kind, s);
        }
    }
    for l in &c.per_level {
        let label = format!("texture correlation level {}", l.level);
        print_correlation_line(out, &label, "diffuse", &l.diffuse);
        if let Some(n) = &l.normals {
            print_correlation_line(out, &label, "normals", n);
        }
    }
}

/// The summary lines of the block reports, and one line per object block that is not exact.
fn print_block_reports(doc: &VerifyDoc, out: &mut String) {
    if let Some(w) = &doc.water {
        let number = |v: Option<f64>| v.map_or_else(|| "-".to_owned(), |v| format!("{v:.3}"));
        let _ = writeln!(
            out,
            "water: {} blocks with water, {} under {}, lowest {}, mean {}",
            w.blocks,
            w.under_threshold,
            w.threshold,
            number(w.lowest),
            number(w.mean)
        );
        for l in &w.per_level {
            let _ = writeln!(
                out,
                "water level {}: {} blocks, {} under {}, lowest {:.3}, mean {:.3}",
                l.level, l.blocks, l.under_threshold, w.threshold, l.lowest, l.mean
            );
        }
        for p in &w.profile {
            let agreement = p
                .height_agreement
                .map_or_else(|| "-".to_owned(), |v| format!("{v:.3}"));
            let _ = writeln!(
                out,
                "water profile level {}: {} blocks, depth {:.1} (reference {:.1}), wall area {:.0} (reference {:.0}), vertices {:.1} (reference {:.1}), height agreement {}",
                p.level,
                p.blocks,
                p.depth_mine,
                p.depth_theirs,
                p.wall_mine,
                p.wall_theirs,
                p.vertices_mine,
                p.vertices_theirs,
                agreement
            );
        }
    }
    if let Some(t) = &doc.terrain {
        let number = |v: Option<f64>| v.map_or_else(|| "-".to_owned(), |v| format!("{v:.3}"));
        let _ = writeln!(
            out,
            "terrain: {} blocks compared, {} over {}, largest {}, mean {}",
            t.blocks,
            t.over_tolerance,
            t.tolerance,
            number(t.max),
            number(t.mean)
        );
        for l in &t.per_level {
            let _ = writeln!(
                out,
                "terrain level {}: {} blocks, {} over {}, largest {:.3}, mean {:.3}",
                l.level, l.blocks, l.over_tolerance, t.tolerance, l.max, l.mean
            );
        }
    }
    if let Some(c) = &doc.correlation {
        print_correlation(c, out);
    }
    for k in &doc.known {
        let _ = writeln!(
            out,
            "{}: known: {} ({}; expected gone in {})",
            k.path, k.problem, k.reason, k.release
        );
    }
    for path in &doc.stale {
        let _ = writeln!(
            out,
            "{path}: stale: listed as a known difference but no longer differs"
        );
    }
    if let Some(o) = &doc.objects {
        let _ = writeln!(out, "object blocks: {} of {} exact", o.exact, o.blocks);
        for b in o.per_block.iter().filter(|b| !b.exact) {
            let _ = writeln!(
                out,
                "{}: not exact: {} vertices (reference {}), {} triangles (reference {}), {} vertices without a reference vertex within 0.05",
                b.path,
                b.vertices,
                b.reference_vertices,
                b.triangles,
                b.reference_triangles,
                b.unmatched_vertices
            );
        }
    }
    print_far_metrics(doc, out);
}

/// The far-object error per level and the use of each atlas, when the report has them.
fn print_far_metrics(doc: &VerifyDoc, out: &mut String) {
    if let Some(m) = &doc.far_metrics {
        for l in &m.per_level {
            let uv = l
                .uv_mean
                .map_or_else(|| "unknown".to_owned(), |u| u.to_string());
            let _ = writeln!(
                out,
                "far objects level {}: {} blocks, position error max {} mean {}, UV error mean {uv}, silhouette error max {} mean {}",
                l.level,
                l.blocks,
                l.position_max,
                l.position_mean,
                l.silhouette_max,
                l.silhouette_mean
            );
        }
        for a in &m.atlases {
            let _ = writeln!(
                out,
                "{}: {}x{}, {} used, {} wasted",
                a.path, a.width, a.height, a.used, a.wasted
            );
        }
    }
}
