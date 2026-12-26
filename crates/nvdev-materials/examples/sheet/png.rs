// SPDX-License-Identifier: GPL-3.0-only

//! A picture as a file.

/// The most bytes that one piece of data has when it is not packed.
const PIECE: usize = 0xffff;

/// A PNG file of these pixels, row by row from the top. Its data are not packed, which takes nothing but room.
pub fn png(width: usize, pixels: &[[u8; 3]]) -> Vec<u8> {
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut part = |name: &[u8], data: &[u8]| {
        let length = u32::try_from(data.len()).expect("a picture is small");
        let named = [name, data].concat();
        file.extend(length.to_be_bytes());
        file.extend(&named);
        file.extend(crc(&named).to_be_bytes());
    };
    let side = |pixels: usize| {
        u32::try_from(pixels)
            .expect("a picture is small")
            .to_be_bytes()
    };
    let sizes = [side(width), side(pixels.len() / width)].concat();
    // Eight bits for each of three colours.
    part(b"IHDR", &[sizes.as_slice(), &[8, 2, 0, 0, 0]].concat());
    // Every row begins with the word that nothing is taken from the one above.
    let rows = pixels.chunks(width);
    let rows = rows.flat_map(|row| std::iter::once(&0).chain(row.as_flattened()));
    let rows: Vec<u8> = rows.copied().collect();
    let mut data = vec![0x78, 0x01];
    let last = rows.len().div_ceil(PIECE) - 1;
    for (number, piece) in rows.chunks(PIECE).enumerate() {
        let length = u16::try_from(piece.len()).expect("a piece is not longer");
        data.push(u8::from(number == last));
        data.extend(length.to_le_bytes());
        data.extend((!length).to_le_bytes());
        data.extend(piece);
    }
    data.extend(adler(&rows).to_be_bytes());
    part(b"IDAT", &data);
    part(b"IEND", &[]);
    file
}

/// The check at the end of a part of the file.
fn crc(data: &[u8]) -> u32 {
    let bit = |sum: u32, _| (sum >> 1) ^ (0xedb8_8320 * (sum & 1));
    let byte = |sum: u32, byte: &u8| (0..8).fold(sum ^ u32::from(*byte), bit);
    !data.iter().fold(u32::MAX, byte)
}

/// The check at the end of the packed data.
fn adler(data: &[u8]) -> u32 {
    let (low, high) = data.iter().fold((1, 0), |(low, high), byte| {
        let low = (low + u32::from(*byte)) % 65_521;
        (low, (high + low) % 65_521)
    });
    high << 16 | low
}
