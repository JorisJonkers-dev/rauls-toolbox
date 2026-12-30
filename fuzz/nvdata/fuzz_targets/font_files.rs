// SPDX-License-Identifier: GPL-3.0-only
#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdata_font::{FILE_BYTES, Font, Set, Sheet};

/// How wide a letter is that the font lacks.
fn lacking(_: char) -> f32 {
    6.0
}

/// Every letter of the text stands in one line, once and in its order, and the parts of a line follow each other.
fn check(font: &Font, text: &str, most: f32) {
    let lines = font.lines(text, Some(most), &lacking);
    assert!(!lines.is_empty());
    let mut end = 0;
    for line in lines {
        assert!(line.text.start >= end && line.width.is_finite());
        assert!(text[end..line.text.start].chars().all(char::is_whitespace));
        end = line.text.end;
        for set in font.set(&text[line.text], &lacking) {
            let (Set::Letter { left, .. } | Set::Lacking { left, .. }) = set;
            assert!(left.is_finite());
        }
    }
    assert!(text[end..].chars().all(char::is_whitespace));
}

// An even first byte is followed by a picture. An odd one is followed by the head of a table without its name, letters of
// 56 bytes that fill the rest of it one after the other, at most four, and a text.
fuzz_target!(|data: &[u8]| {
    let Some((&kind, data)) = data.split_first() else {
        return;
    };
    if kind % 2 == 0 {
        if let Ok(sheet) = Sheet::read(data) {
            assert_eq!(
                sheet.pixels.len(),
                sheet.width as usize * sheet.height as usize * 4
            );
            if sheet.pixels.len() < 1 << 16 {
                assert_eq!(sheet.without_dark_edges().len(), sheet.pixels.len());
            }
        }
        return;
    }
    let _ = Font::read(data);
    let Some((head, rest)) = data.split_first_chunk::<12>() else {
        return;
    };
    let (letters, text) = rest.split_at(rest.len().min(56 * 4));
    let mut file = head.to_vec();
    file.push(b'x');
    file.resize(296, 0);
    if !letters.is_empty() {
        file.extend(letters.iter().cycle().take(FILE_BYTES - file.len()));
    }
    if let Ok(font) = Font::read(&file) {
        assert!(font.baseline().is_finite() && font.baseline() > 0.0);
        check(&font, &String::from_utf8_lossy(text), 100.0);
    }
});
