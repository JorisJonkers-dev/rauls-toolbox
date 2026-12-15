// SPDX-License-Identifier: GPL-3.0-only

//! Adler-32, the checksum in the trailer of a zlib stream.
//!
//! Written for this crate from the definition (RFC 1950, section 8.2, <https://www.rfc-editor.org/rfc/rfc1950>):
//! `NVForever` calls the `adler2` crate here, and this workspace has no direct dependency on it.

/// The largest prime below 2^16.
const MODULUS: u32 = 65_521;
/// The most bytes that can be added before the sums must be reduced, so that they cannot overflow 32 bits.
const CHUNK: usize = 5_552;

/// The Adler-32 checksum of `data`.
#[must_use]
pub fn adler32(data: &[u8]) -> u32 {
    let (mut low, mut high) = (1_u32, 0_u32);
    for chunk in data.chunks(CHUNK) {
        for &byte in chunk {
            low += u32::from(byte);
            high += low;
        }
        low %= MODULUS;
        high %= MODULUS;
    }
    (high << 16) | low
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_example_and_the_empty_input() {
        // The value for "Wikipedia" is the example of the checksum's public description.
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn long_runs_of_the_largest_byte_do_not_overflow() {
        // 0xFF everywhere is the fastest growth of both sums; compare with a reduction after every byte.
        let data = vec![0xFF_u8; 100_000];
        let (mut low, mut high) = (1_u32, 0_u32);
        for &byte in &data {
            low = (low + u32::from(byte)) % MODULUS;
            high = (high + low) % MODULUS;
        }
        assert_eq!(adler32(&data), (high << 16) | low);
    }
}
