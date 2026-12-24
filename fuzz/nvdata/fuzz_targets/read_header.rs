// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;

/// Bytes of the record header and of a field header, as `nvdata-esm` reads them.
const RECORD_HEADER_LEN: usize = 24;
const FIELD_HEADER_LEN: usize = 6;

// The first byte picks the mode: an odd byte puts the plugin signature in front of the rest, so that the input
// reaches the field loop and the signature is not written into a seed (the guard refuses game file signatures).
fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = Vec::new();
    if pick % 2 == 1 {
        bytes.extend_from_slice(b"TES4");
    }
    bytes.extend_from_slice(rest);
    if let Ok(header) = nvdata_esm::read_header(&bytes) {
        // Every master is a field of its own, so the count the header reports fits the bytes it was read from.
        assert!(RECORD_HEADER_LEN + header.masters.len() * FIELD_HEADER_LEN <= bytes.len());
        let _ = header.master_names(nvdata_esm::Encoding::Utf8Lossy);
        let _ = header.master_names(nvdata_esm::Encoding::Windows1252);
        // What the strict rules accept, the tolerant ones read the same. The version is compared by its bits, because
        // it can be NaN, which is not equal to itself; the rest as text, for the same reason.
        let tolerant = nvdata_esm::read_header_with(&bytes, nvdata_esm::Rules::TOLERANT)
            .expect("the tolerant rules accept what the strict ones do");
        let bits = |h: &nvdata_esm::PluginHeader| h.version.map(f32::to_bits);
        assert_eq!(bits(&tolerant), bits(&header));
        assert_eq!(format!("{tolerant:?}"), format!("{header:?}"));
    }
    let _ = nvdata_esm::read_header_with(&bytes, nvdata_esm::Rules::LODWRIGHT);
});
