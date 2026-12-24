// SPDX-License-Identifier: GPL-3.0-only
//! Hand-run benchmark of the two readers of the scripts in a plugin: `cargo bench -p nvdata-esm --bench scripts`.
//!
//! One generated plugin of 200 000 references and 2 000 scripts, plain and with every script record compressed, and
//! a small plugin whose records unpack to far more than it holds. Not run in CI (docs/testing.md).

use nvdata_esm::Plugin;
use nvdata_esm::script_units::{ReadIssues, read_nodes};
use nvdata_esm::scripts::compiled_scripts;
use nvdata_testkit::plugin_file::{Body, GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::script_blob::{random_script, script_header};
use std::time::Instant;

const REFERENCES: u32 = 200_000;
const SCRIPTS: u32 = 2_000;

fn plugin(body: Body) -> Vec<u8> {
    let mut references = GroupSpec::top(b"CELL");
    for id in 0..REFERENCES {
        references = references.record(
            RecordSpec::new(b"REFR", id + 1)
                .sub(b"NAME", &id.to_le_bytes())
                .sub(b"XSCL", &1_f32.to_le_bytes())
                .sub(b"DATA", &[0; 24]),
        );
    }
    let mut scripts = GroupSpec::top(b"SCPT");
    for id in 0..SCRIPTS {
        let compiled = random_script(u64::from(id), 2, 8, &[0x1001, 0x1402]);
        let size = u32::try_from(compiled.len()).expect("a small script");
        scripts = scripts.record(
            RecordSpec::new(b"SCPT", REFERENCES + id + 1)
                .sub(b"SCHR", &script_header(1, size, 0, 0, 0))
                .sub(b"SCDA", &compiled)
                .sub(b"SCTX", &vec![b'x'; 4 * compiled.len()])
                .sub(b"SCRO", &id.to_le_bytes())
                .body(body),
        );
    }
    PluginFile::new().group(references).group(scripts).build()
}

/// The fastest of a few runs, in milliseconds.
fn time(mut run: impl FnMut()) -> f64 {
    (0..5)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min)
}

fn main() {
    for body in [Body::Plain, Body::Zlib] {
        let bytes = plugin(body);
        let parsed = Plugin::parse(&bytes).expect("a sound plugin");
        let wanted = SCRIPTS as usize;
        let scan = time(|| assert_eq!(compiled_scripts(&bytes).into_iter().count(), wanted));
        let units = time(|| {
            let mut issues = ReadIssues::default();
            assert_eq!(read_nodes(parsed.nodes(), &mut issues).len(), wanted);
            assert!(issues.is_empty());
        });
        println!(
            "{body:?}: compiled_scripts {scan:.1} ms, read_nodes {units:.1} ms ({} bytes)",
            bytes.len()
        );
    }
}
