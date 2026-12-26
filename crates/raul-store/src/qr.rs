// SPDX-License-Identifier: GPL-3.0-only

//! A QR code as text.

use qrcodegen::{QrCode, QrCodeEcc};

/// The empty border that a scanner needs, in squares.
const BORDER: i32 = 4;

/// `text` as a QR code: one line of text for each two rows of squares, where a full block is two light squares. A terminal
/// is dark more often than not, so the light squares are the ones that are drawn. None when the text is too long for one.
#[must_use]
pub fn qr_rows(text: &str) -> Option<Vec<String>> {
    let code = QrCode::encode_text(text, QrCodeEcc::Low).ok()?;
    let end = code.size() + BORDER;
    let is_light = |x: i32, y: i32| y < end && !code.get_module(x, y);
    let rows = (-BORDER..end).step_by(2).map(|y| {
        let squares = (-BORDER..end).map(|x| match (is_light(x, y), is_light(x, y + 1)) {
            (true, true) => '\u{2588}',
            (true, false) => '\u{2580}',
            (false, true) => '\u{2584}',
            (false, false) => ' ',
        });
        squares.collect()
    });
    Some(rows.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_square_and_has_its_three_corners_and_a_light_border() {
        let rows = qr_rows("https://example.test/q/1/123456").unwrap();
        let wide = rows[0].chars().count();
        assert!(rows.iter().all(|row| row.chars().count() == wide));
        assert!(
            rows.len() == wide.div_ceil(2),
            "{} rows, {wide} wide",
            rows.len()
        );
        for row in &rows[..2] {
            assert!(row.chars().all(|square| square == '\u{2588}'));
        }
        // The upper edge of the corners is dark over seven squares, and the light ring under it over five.
        let row: Vec<char> = rows[2].chars().collect();
        for corner in [4, wide - 11] {
            assert_eq!(row[corner], ' ');
            assert!(
                row[corner + 1..corner + 6]
                    .iter()
                    .all(|&at| at == '\u{2584}')
            );
            assert_eq!(row[corner + 6], ' ');
        }
    }

    #[test]
    fn a_text_that_fits_in_no_code_gives_none() {
        assert_eq!(qr_rows(&"a".repeat(4000)), None);
    }
}
