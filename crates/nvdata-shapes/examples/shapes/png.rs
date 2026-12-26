// SPDX-License-Identifier: GPL-3.0-only
//! The smallest writer of a picture file: colours as they are, without packing.

/// A file of a picture with three bytes for each pixel.
pub fn write(width: usize, height: usize, rgb: &[u8]) -> Vec<u8> {
    let mut rows = Vec::new();
    for row in rgb.chunks(width * 3) {
        rows.push(0);
        rows.extend(row);
    }
    let mut packed = vec![0x78, 0x01];
    let blocks = rows.chunks(0xffff).count();
    for (number, block) in rows.chunks(0xffff).enumerate() {
        let long = u16::try_from(block.len()).unwrap_or(u16::MAX);
        packed.push(u8::from(number + 1 == blocks));
        packed.extend(long.to_le_bytes());
        packed.extend((!long).to_le_bytes());
        packed.extend(block);
    }
    let (mut one, mut two) = (1_u32, 0_u32);
    for byte in &rows {
        one = (one + u32::from(*byte)) % 65_521;
        two = (two + one) % 65_521;
    }
    packed.extend((two << 16 | one).to_be_bytes());
    let size = |side: usize| u32::try_from(side).unwrap_or(0).to_be_bytes();
    let head = [&size(width)[..], &size(height), &[8, 2, 0, 0, 0]].concat();
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, data) in [(b"IHDR", &head), (b"IDAT", &packed), (b"IEND", &Vec::new())] {
        file.extend(size(data.len()));
        let checked = [&kind[..], data].concat();
        file.extend(&checked);
        file.extend(check(&checked).to_be_bytes());
    }
    file
}

fn check(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
            sum >> 1 ^ (0xedb8_8320 * (sum & 1))
        })
    })
}
