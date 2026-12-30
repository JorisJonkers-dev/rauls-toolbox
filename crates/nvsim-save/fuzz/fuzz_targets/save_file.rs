// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvbase_digest::Sha256;
use nvsim_save::{Part, SaveError, SaveFile, SectionId};

/// Reads the file without what is damaged, one section after the other as the errors name them. What was left out is in
/// the save, and the save is one that can be read.
fn leave_out(bytes: &[u8], mut error: SaveError) {
    let mut without: Vec<SectionId> = Vec::new();
    while without.len() < 4 {
        let SaveError::Damaged {
            part: Part::Section(id),
            ..
        } = error
        else {
            return;
        };
        assert!(!without.contains(&id), "{id} is refused twice");
        without.push(id);
        match SaveFile::read_without(bytes, &without) {
            Ok(save) => {
                let left_out = save.left_out().expect("a list that was just made");
                for id in &without {
                    assert!(left_out.iter().any(|section| section.owner() == id));
                    assert!(save.section(id).is_none() || *id == SectionId::DAMAGED);
                }
                let written = save.to_bytes().expect("a small save");
                assert!(SaveFile::read(&written).as_ref() == Ok(&save));
                return;
            }
            Err(next) => error = next,
        }
    }
}

// The first byte picks the mode. Even: the rest is a file. Odd: the next two bytes are the length of a head, which gets
// the frame of a file and the right digest, and what follows it are the bodies of the sections. The file has the present
// version then, or version 1 for every second odd number.
fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = Vec::new();
    if pick % 2 == 0 {
        bytes.extend_from_slice(rest);
    } else {
        let Some((length, rest)) = rest.split_first_chunk() else {
            return;
        };
        let length = usize::from(u16::from_le_bytes(*length)).min(rest.len());
        let (head, bodies) = rest.split_at(length);
        let version: u32 = if pick % 4 == 1 { 2 } else { 1 };
        bytes.extend_from_slice(b"NVENSAVE");
        bytes.extend_from_slice(&version.to_le_bytes());
        bytes.extend_from_slice(&u32::try_from(length).unwrap_or(0).to_le_bytes());
        bytes.extend_from_slice(head);
        let digest = Sha256::of(&bytes);
        bytes.extend_from_slice(digest.as_bytes());
        bytes.extend_from_slice(bodies);
    }
    match SaveFile::read(&bytes) {
        Ok(save) => {
            let written = save.to_bytes().expect("it was read");
            if bytes[8] == 1 {
                assert!(SaveFile::read(&written).as_ref() == Ok(&save));
            } else {
                assert!(written == bytes);
            }
        }
        Err(error) => {
            assert!(!error.to_string().is_empty());
            leave_out(&bytes, error);
        }
    }
});
