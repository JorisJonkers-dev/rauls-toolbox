// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvdata_menu::{Limits, MenuDoc, NoIncludes};
use nvsim_menu::{Setup, TileId, TileTree, TreeLimits};

const PARTS: usize = 400;

/// The tile that a byte picks, counted down from the menu.
fn pick(tree: &TileTree, byte: u8) -> TileId {
    let mut tiles = vec![tree.menu()];
    let mut at = 0;
    while let Some(tile) = tiles.get(at).copied() {
        tiles.extend(tree.children(tile));
        at += 1;
    }
    tiles[usize::from(byte) % tiles.len()]
}

// The input is a menu file, a byte 0, a path, a byte 0, and then three bytes for each thing that is done with the tiles:
// what, with which tile, and a number. The limits are small, so that the fuzzer reaches them.
fuzz_target!(|data: &[u8]| {
    let mut pieces = data.splitn(3, |byte| *byte == 0);
    let menu = pieces.next().unwrap_or_default();
    let path = String::from_utf8_lossy(pieces.next().unwrap_or_default());
    let acts = pieces.next().unwrap_or_default();
    let limits = Limits {
        file_bytes: 4096,
        elements: 200,
        depth: 12,
        ..Limits::default()
    };
    let Ok(doc) = MenuDoc::read("menu", menu, &mut NoIncludes, &limits) else {
        return;
    };
    let setup = Setup {
        limits: TreeLimits {
            parts: PARTS,
            rows: 5,
            depth: 16,
            rounds: 3,
            steps: 100,
        },
        ..Setup::default()
    };
    let Ok(mut tree) = TileTree::build(&doc, &setup) else {
        return;
    };
    let last = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .to_owned();
    for act in acts.chunks_exact(3).take(60) {
        let tile = pick(&tree, act[1]);
        let number = f32::from(act[2]) - 100.0;
        match act[0] % 11 {
            0 => drop(tree.write(&path, number.into())),
            1 => drop(tree.read(&path)),
            2 => drop(tree.row(&last, tile, None)),
            3 => drop(tree.row(&last, tile, Some(&path))),
            4 => drop(tree.insert(tile, &doc)),
            5 => drop(tree.remove(tile)),
            6 => drop(tree.set(tile, &last, number.into())),
            7 => drop(tree.click(tile)),
            8 => tree.point(tree.at(number, number)),
            9 => tree.next_frame(),
            _ => drop(tree.picture_size(tile, number, 1.0)),
        }
        tree.settle();
        // A trait that others read and nobody gave comes on top, so there is one more for each step at most.
        assert!(tree.parts() <= 2 * PARTS);
        for tile in tree.back_to_front() {
            let seen = tree.seen(tile).expect("a tile that is seen");
            let rect = seen.rect;
            assert!(!(rect.x + rect.y + rect.width + rect.height + seen.depth).is_nan());
            if let Some(path) = tree.path(tile) {
                assert_eq!(tree.find(&path), Some(tile));
            }
        }
    }
    let mut rounds = 0;
    while tree.settle().unfinished {
        rounds += 1;
        assert!(rounds <= 2 * PARTS, "it never settles");
    }
});
