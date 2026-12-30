// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the files of far land. The first byte picks the kind of file and the rest is the file: names of files,
//! one on each line, the settings of a worldspace, a list of trees behind a list of kinds, a block of land, or a block of
//! things. Arbitrary bytes never panic, and what is read holds to what the crate says of it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdata_lod::block::{FarBlock, PartKind};
use nvdata_lod::files::FarFiles;
use nvdata_lod::kinds::TreeKinds;
use nvdata_lod::names::{BlockId, FarFile, parse};
use nvdata_lod::settings::LodSettings;
use nvdata_lod::trees::{TreeList, parse_block, write_block};

/// Longer names would only slow the run down.
const NAMES: usize = 64;

fuzz_target!(|data: &[u8]| {
    let Some((pick, file)) = data.split_first() else {
        return;
    };
    match pick % 5 {
        0 => names(&String::from_utf8_lossy(file)),
        1 => {
            if let Ok(settings) = LodSettings::parse(file) {
                assert_eq!(settings.to_bytes(), file);
            }
        }
        2 => trees(file),
        3 => {
            let id = BlockId {
                level: 4,
                x: 0,
                y: 0,
            };
            if let Ok(block) = FarBlock::land(file, id) {
                let land = block
                    .parts
                    .iter()
                    .filter(|part| part.kind == PartKind::Land);
                assert!(land.clone().count() > 0);
                assert!(land.flat_map(|part| part.high).all(f32::is_finite));
            }
        }
        _ => {
            if let Ok(block) = FarBlock::things(file) {
                assert!(!block.parts.is_empty());
                let _ = block.bytes(&[PartKind::Things, PartKind::Lights]);
            }
        }
    }
});

fn names(text: &str) {
    let all = FarFiles::among(text.lines().take(NAMES));
    for (name, files) in all.iter() {
        let mut files = files.clone();
        let corner = files.corner(None);
        for stray in files.take_strays(corner) {
            let path = stray.path(name).expect("the name was in a path");
            assert_eq!(parse(&path), Some((name, stray)));
        }
        assert_eq!(files.take_strays(corner), []);
        for id in &files.land {
            assert!(id.is_on(corner));
            for finer in id.finer().into_iter().flatten() {
                assert_eq!(BlockId::around([finer.x, finer.y], id.level, corner), *id);
                assert!(FarFile::Land(finer).path(name).is_ok());
            }
        }
    }
}

/// The first byte says how many bytes of the rest are the list of the kinds.
fn trees(file: &[u8]) {
    let Some((length, rest)) = file.split_first() else {
        return;
    };
    let (kinds, list) = rest.split_at(usize::from(*length).min(rest.len()));
    let kinds = TreeKinds::read(kinds).unwrap_or_default();
    if let Ok(read) = TreeList::read(list) {
        assert_eq!(read.to_bytes(), list);
        let block = read.block();
        assert_eq!(
            parse_block(list).as_ref().map(|again| again.len()),
            Ok(block.len())
        );
        let found = kinds.trees(block);
        assert_eq!(found.trees.len() + found.left_out, block.len());
        assert!(
            found
                .trees
                .iter()
                .all(|tree| tree.width > 0.0 && tree.height.is_finite())
        );
        assert_eq!(
            parse_block(&write_block(block)).map(|again| again.len()),
            Ok(block.len())
        );
    }
}
