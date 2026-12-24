// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvbase_digest::Sha256;
use nvsim_save::SaveFile;

// The first byte picks the mode. Even: the rest is a file. Odd: the next two bytes are the length of a head, which gets
// the frame of a file and the right digest, and what follows it are the bodies of the sections.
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
        bytes.extend_from_slice(b"NVENSAVE\x01\0\0\0");
        bytes.extend_from_slice(&u32::try_from(length).unwrap_or(0).to_le_bytes());
        bytes.extend_from_slice(head);
        let digest = Sha256::of(&bytes);
        bytes.extend_from_slice(digest.as_bytes());
        bytes.extend_from_slice(bodies);
    }
    match SaveFile::read(&bytes) {
        Ok(save) => assert!(save.to_bytes().as_deref() == Ok(&bytes[..])),
        Err(error) => assert!(!error.to_string().is_empty()),
    }
});
