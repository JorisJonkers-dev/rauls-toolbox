// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the four readers of the files of a face.
//!
//! The first byte picks the kind, the rest is the file. What reads is finite, names only what is there, and is the same
//! when it is written and read again.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdata_face::ctl::Controls;
use nvdata_face::egm::Shapes;
use nvdata_face::egt::Colours;
use nvdata_face::tri::{FaceMesh, Texture};

/// Reads, forgets what follows the end, writes and reads again.
macro_rules! there_and_back {
    ($kind:ty, $bytes:expr) => {{
        let Ok(mut first) = <$kind>::read($bytes) else {
            return;
        };
        assert!(first.trailing <= $bytes.len());
        first.trailing = 0;
        let file = first.write().expect("what was read can be written");
        assert_eq!(<$kind>::read(&file).as_ref(), Ok(&first));
        first
    }};
}

fn all_there(corners: &[u32], of: usize) {
    assert!(corners.iter().all(|&corner| (corner as usize) < of));
}

fuzz_target!(|data: &[u8]| {
    let Some((&kind, bytes)) = data.split_first() else {
        return;
    };
    match kind % 4 {
        0 => {
            let mesh = there_and_back!(FaceMesh, bytes);
            let vertices = mesh.vertices.len();
            all_there(mesh.triangles.as_flattened(), vertices);
            all_there(mesh.quads.as_flattened(), vertices);
            for one in &mesh.expressions {
                assert!((0..vertices).all(|vertex| one.moves.of(vertex).is_some()));
            }
            for target in &mesh.targets {
                all_there(
                    &target.vertices.iter().map(|one| one.0).collect::<Vec<_>>(),
                    vertices,
                );
            }
            if let Texture::OfCorners {
                points,
                triangles,
                quads,
            } = &mesh.texture
            {
                all_there(triangles.as_flattened(), points.len());
                all_there(quads.as_flattened(), points.len());
            }
        }
        1 => {
            let shapes = there_and_back!(Shapes, bytes);
            for mode in shapes.symmetric.iter().chain(&shapes.asymmetric) {
                let last = shapes
                    .vertices
                    .checked_sub(1)
                    .and_then(|last| mode.of(last));
                assert!(last.into_iter().flatten().all(f32::is_finite));
            }
        }
        2 => {
            let colours = there_and_back!(Colours, bytes);
            for mode in colours.symmetric.iter().chain(&colours.asymmetric) {
                assert!(mode.of(colours.rows * colours.columns).is_none());
            }
        }
        _ => {
            there_and_back!(Controls, bytes);
        }
    }
});
