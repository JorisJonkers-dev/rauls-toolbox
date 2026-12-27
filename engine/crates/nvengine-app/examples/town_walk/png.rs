// SPDX-License-Identifier: GPL-3.0-only

//! A picture, and the file of one.

use std::io::Write as _;
use std::path::Path;

use flate2::write::ZlibEncoder;
use flate2::{Compression, Crc};

/// Pixels from left to right and from top to bottom, each with red, green and blue as a screen gets them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub size: [u32; 2],
    pub pixels: Vec<[u8; 3]>,
}

impl Image {
    /// A picture of one colour.
    pub fn plain(size: [u32; 2], colour: [u8; 3]) -> Self {
        let pixels = vec![colour; size[0] as usize * size[1] as usize];
        Self { size, pixels }
    }

    /// Where a pixel is in the list.
    fn at(&self, [x, y]: [u32; 2]) -> usize {
        y as usize * self.size[0] as usize + x as usize
    }

    /// Lays another picture on this one, with its upper left corner here. What does not fit is left out.
    pub fn lay(&mut self, other: &Self, [left, top]: [u32; 2]) {
        let wide = other.size[0].min(self.size[0].saturating_sub(left)) as usize;
        if wide == 0 {
            return;
        }
        for y in 0..other.size[1].min(self.size[1].saturating_sub(top)) {
            let (from, to) = (other.at([0, y]), self.at([left, top + y]));
            self.pixels[to..to + wide].copy_from_slice(&other.pixels[from..from + wide]);
        }
    }

    /// The same picture so many times smaller, each pixel the mean of those that it takes the place of.
    pub fn smaller(&self, times: u32) -> Self {
        let size = self.size.map(|side| side / times);
        let mean = |[x, y]: [u32; 2]| {
            let mut sum = [0_u32; 3];
            for part in 0..times * times {
                let at = [x * times + part % times, y * times + part / times];
                let pixel = self.pixels[self.at(at)];
                for (sum, colour) in sum.iter_mut().zip(pixel) {
                    *sum += u32::from(colour);
                }
            }
            sum.map(|sum| u8::try_from(sum / (times * times)).unwrap_or(u8::MAX))
        };
        let places = (0..size[1]).flat_map(|y| (0..size[0]).map(move |x| [x, y]));
        let pixels = places.map(mean).collect();
        Self { size, pixels }
    }

    /// Writes it as a PNG file.
    pub fn write(&self, file: &Path) -> std::io::Result<()> {
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(file, self.png()?)?;
        println!("{}", file.display());
        Ok(())
    }

    /// The bytes of a PNG file.
    fn png(&self) -> std::io::Result<Vec<u8>> {
        let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut part = |name: &[u8; 4], data: &[u8]| {
            let mut sum = Crc::new();
            sum.update(name);
            sum.update(data);
            let length = u32::try_from(data.len()).expect("a picture is small");
            for bytes in [
                &length.to_be_bytes()[..],
                name,
                data,
                &sum.sum().to_be_bytes(),
            ] {
                file.extend(bytes);
            }
        };
        // Eight bits for each of three colours.
        let size = self.size.map(u32::to_be_bytes).concat();
        part(b"IHDR", &[size.as_slice(), &[8, 2, 0, 0, 0]].concat());
        let mut packed = ZlibEncoder::new(Vec::new(), Compression::new(5));
        for row in self.pixels.chunks(self.size[0] as usize) {
            // Each pixel is written as the difference to the one before it, which packs well.
            let mut line = vec![1];
            let mut before = [0; 3];
            for pixel in row {
                let colours = pixel.iter().zip(before);
                line.extend(colours.map(|(now, before)| now.wrapping_sub(before)));
                before = *pixel;
            }
            packed.write_all(&line)?;
        }
        part(b"IDAT", &packed.finish()?);
        part(b"IEND", &[]);
        Ok(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smaller_picture_has_the_mean_of_the_pixels() {
        let mut image = Image::plain([4, 2], [10, 20, 30]);
        image.lay(&Image::plain([9, 1], [30, 20, 10]), [2, 1]);
        let small = image.smaller(2);
        assert_eq!(small.size, [2, 1]);
        assert_eq!(small.pixels, [[10, 20, 30], [20, 20, 20]]);
    }
}
