// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-formats
//! Decoding text files that mods and tools wrote in different encodings.

/// Windows-1252 for the bytes 0x80 to 0x9F (the rest of the table is Latin-1). Undefined bytes map to the control
/// character of the same value, as Windows does.
const CP1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{81}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{8D}', '\u{017D}', '\u{8F}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{9D}', '\u{017E}', '\u{0178}',
];

/// Decode as UTF-8 when valid, else as Windows-1252 (the recommendation for `plugins.txt`, which MO2 writes in the
/// system code page). A leading byte order mark is dropped.
#[must_use]
pub fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes
            .iter()
            .map(|&b| match b {
                0x80..=0x9F => CP1252_HIGH[usize::from(b - 0x80)],
                other => char::from(other),
            })
            .collect(),
    }
}

/// Decode as Windows-1252 always, with no byte order mark handling and no UTF-8 sniffing: the text inside a plugin or
/// a compiled script has no code page of its own, so a byte means what the table says it means. Every byte has a
/// character, so decoding never fails and [`encode_windows_1252`] gives the bytes back.
#[must_use]
pub fn decode_windows_1252(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9F => CP1252_HIGH[usize::from(b - 0x80)],
            other => char::from(other),
        })
        .collect()
}

/// Decode a zero-terminated string as Windows-1252: stops at the first NUL, or at the end of the bytes when there is
/// none.
#[must_use]
pub fn decode_windows_1252_z(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    decode_windows_1252(&bytes[..end])
}

/// Encode as Windows-1252, the code page `plugins.txt` is written in; `None` when a character has no place in it.
#[must_use]
pub fn encode_windows_1252(text: &str) -> Option<Vec<u8>> {
    text.chars()
        .map(|c| {
            let code = u32::from(c);
            if code < 0x80 || (0xA0..=0xFF).contains(&code) {
                u8::try_from(code).ok()
            } else {
                CP1252_HIGH
                    .iter()
                    .position(|&h| h == c)
                    .and_then(|i| u8::try_from(0x80 + i).ok())
            }
        })
        .collect()
}

/// The lines of `text`, split on `\n` with a trailing `\r` removed.
pub fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{covers, ids};

    #[test]
    fn utf8_passes_through_and_the_bom_is_dropped() {
        assert_eq!(decode("Caf\u{e9}.esp".as_bytes()), "Caf\u{e9}.esp");
        assert_eq!(decode(b"\xEF\xBB\xBFa"), "a");
    }

    #[test]
    fn invalid_utf8_is_read_as_windows_1252() {
        covers(&[ids::formats::data_files::TEXT_CODE_PAGES]);
        assert_eq!(
            decode(b"Caf\xE9 \x80 \x93x\x94"),
            "Caf\u{e9} \u{20ac} \u{201c}x\u{201d}"
        );
        assert_eq!(decode(b"\x81"), "\u{81}");
    }

    #[test]
    fn encoding_is_the_inverse_of_decoding_and_refuses_what_the_code_page_lacks() {
        covers(&[ids::formats::data_files::TEXT_CODE_PAGES]);
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(
            encode_windows_1252(&decode(&all)),
            Some(all.clone()),
            "every byte round-trips"
        );
        assert_eq!(
            encode_windows_1252("Caf\u{e9}.esp"),
            Some(b"Caf\xE9.esp".to_vec())
        );
        assert_eq!(encode_windows_1252("\u{6f22}"), None);
    }

    #[test]
    fn windows_1252_decoding_never_sniffs_utf8_and_round_trips_every_byte() {
        // Two bytes that are valid UTF-8 for one character stay two characters here.
        assert_eq!(decode_windows_1252(b"\xC3\xA9"), "\u{c3}\u{a9}");
        assert_eq!(decode_windows_1252(b"\xEF\xBB\xBFa"), "\u{ef}\u{bb}\u{bf}a");
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(encode_windows_1252(&decode_windows_1252(&all)), Some(all));
    }

    #[test]
    fn a_zero_terminated_string_stops_at_the_first_nul() {
        assert_eq!(decode_windows_1252_z(b"ab\0cd"), "ab");
        assert_eq!(decode_windows_1252_z(b"ab"), "ab");
        assert_eq!(decode_windows_1252_z(b"\0"), "");
        assert_eq!(decode_windows_1252_z(b""), "");
    }

    #[test]
    fn lines_split_on_lf_and_drop_cr() {
        assert_eq!(
            lines("a\r\nb\nc\r\n").collect::<Vec<_>>(),
            ["a", "b", "c", ""]
        );
    }
}
