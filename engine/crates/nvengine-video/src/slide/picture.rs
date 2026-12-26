// SPDX-License-Identifier: GPL-3.0-only

//! The pictures of a slide film: read, cut to the size of the film, and mixed with each other.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};

use crate::source::Picture;

/// The largest file of a picture, in bytes.
pub const MOST_BYTES: u64 = 32 * 1024 * 1024;
/// The most pixels that a picture has from side to side, and from top to bottom.
const LARGEST: u32 = 8192;
/// The most pixels of a picture, which take four times as many bytes while it is read.
const MOST_PIXELS: u32 = 32_000_000;

/// A black picture.
pub fn black(size: [u32; 2]) -> Picture {
    let [wide, high] = size.map(|length| length as usize);
    let pixels = [0, 0, 0, 255].repeat(wide * high);
    Picture::new(size, pixels).unwrap_or_else(|| unreachable!("a film has at least one pixel"))
}

/// Reads a JPEG file and fills a picture of this size with it. What does not fit is cut, and `keep` stays in sight.
pub fn read(bytes: &[u8], size: [u32; 2], keep: [f32; 2]) -> Result<Picture, String> {
    // Before anything is read, because what reads it takes as much memory as the file asks for.
    let from = size_of(bytes).ok_or("this is no JPEG picture")?;
    if from.iter().any(|length| *length > LARGEST) || from[0] * from[1] > MOST_PIXELS {
        let [wide, high] = from;
        return Err(format!("the picture is {wide} by {high} pixels large"));
    }
    let file = Image::from_buffer(
        bytes,
        ImageType::Extension("jpg"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::MAIN_WORLD,
    );
    let file = file.map_err(|error| format!("the picture cannot be read: {error}"))?;
    let from = [file.width(), file.height()];
    let pixels = file.data.unwrap_or_default();
    let picture = Picture::new(from, pixels).ok_or("the picture has another kind of pixels")?;
    Ok(fill(picture, size, keep))
}

/// How wide and how high a JPEG file says that it is.
///
/// Such a file is a row of parts, each with `ff`, its kind, its length and its content. The part that begins the picture has its
/// height and width behind one byte: ITU-T T.81, B.1.1 and B.2.2.
fn size_of(file: &[u8]) -> Option<[u32; 2]> {
    let mut rest = file.strip_prefix(&[0xff, 0xd8])?;
    loop {
        rest = rest.strip_prefix(&[0xff])?;
        let (kind, after) = rest.split_first()?;
        if *kind == 0xff {
            // More of them can stand before the kind.
            continue;
        }
        let length = u16::from_be_bytes(*after.first_chunk()?);
        if matches!(kind, 0xc0..=0xcf) && !matches!(kind, 0xc4 | 0xc8 | 0xcc) {
            let [_, _, _, high, low, wide, narrow] = *after.first_chunk()?;
            return Some([[wide, narrow], [high, low]].map(|two| u16::from_be_bytes(two).into()));
        }
        rest = after.get(usize::from(length)..)?;
    }
}

/// For each pixel of a line the pixels that it is made of, each with its share.
type Shares = Vec<Vec<(usize, f32)>>;

/// How a line of `from` pixels becomes one of `to` pixels, when `part` of its pixels are seen from `start` on.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "no line has more pixels than a number of 32 bits holds exactly, and what is cut off is never below 0"
)]
fn shares(from: usize, to: usize, start: f32, part: f32) -> Shares {
    let scale = part / to as f32;
    // Each pixel is made of those around its place, and of more of them when the picture becomes smaller.
    let reach = scale.max(1.0);
    let share = |at: usize| {
        let middle = start + (at as f32 + 0.5) * scale - 0.5;
        let first = (middle - reach).ceil().max(0.0) as usize;
        let last = ((middle + reach).floor().max(0.0) as usize).min(from - 1);
        let near = (first..=last).map(|pixel| {
            let away = (pixel as f32 - middle).abs() / reach;
            (pixel, (1.0 - away).max(0.0))
        });
        let near: Vec<_> = near.filter(|(_, share)| *share > 0.0).collect();
        let all: f32 = near.iter().map(|(_, share)| share).sum();
        if near.is_empty() {
            return vec![(last, 1.0)];
        }
        let near = near.into_iter().map(|(pixel, share)| (pixel, share / all));
        near.collect()
    };
    (0..to).map(share).collect()
}

/// Fills a picture of this size with another one, which keeps its shape.
#[expect(
    clippy::cast_precision_loss,
    reason = "a picture has at most 8192 pixels on a side"
)]
fn fill(picture: Picture, size: [u32; 2], keep: [f32; 2]) -> Picture {
    if picture.size() == size {
        return picture;
    }
    let from = picture.size().map(|length| length as f32);
    let to = size.map(|length| length as f32);
    let scale = (from[0] / to[0]).min(from[1] / to[1]);
    let part = to.map(|length| length * scale);
    let lines = [0, 1].map(|axis| {
        let start = keep[axis] * (from[axis] - part[axis]).max(0.0);
        let [from, to] = [picture.size()[axis], size[axis]].map(|length| length as usize);
        shares(from, to, start, part[axis])
    });
    let wide = picture.size()[0] as usize;
    let [across, down] = lines;
    // First across, so that every line is as long as it has to be.
    let mut narrow = Vec::with_capacity(across.len() * picture.size()[1] as usize);
    for line in picture.pixels().chunks_exact(wide * 4) {
        narrow.extend(across.iter().map(|near| {
            let mut colour = [0.0_f32; 3];
            for (pixel, share) in near {
                for (colour, byte) in colour.iter_mut().zip(&line[pixel * 4..]) {
                    *colour += f32::from(*byte) * share;
                }
            }
            colour
        }));
    }
    let mut pixels = Vec::with_capacity(across.len() * down.len() * 4);
    for near in &down {
        for x in 0..across.len() {
            let mut colour = [0.0_f32; 3];
            for (line, share) in near {
                let there = narrow[line * across.len() + x];
                for (colour, there) in colour.iter_mut().zip(there) {
                    *colour += there * share;
                }
            }
            pixels.extend(colour.map(byte));
            pixels.push(255);
        }
    }
    Picture::new(size, pixels).unwrap_or_else(|| black(size))
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is from 0 to 255"
)]
fn byte(colour: f32) -> u8 {
    colour.round().clamp(0.0, 255.0) as u8
}

/// The picture that is so far on the way from one to the other, from 0 to 1. Both have one size.
pub fn mix(from: &Picture, to: &Picture, way: f32) -> Picture {
    let to_share = u16::from(byte(way.clamp(0.0, 1.0) * 255.0));
    let from_share = 255 - to_share;
    let bytes = from.pixels().iter().zip(to.pixels());
    let pixels = bytes.map(|(from, to)| {
        let sum = u16::from(*from) * from_share + u16::from(*to) * to_share;
        // Rounded, and exact for a sum of two shares of 255.
        (sum + 128 + (sum >> 8)).to_le_bytes()[1]
    });
    Picture::new(to.size(), pixels.collect()).unwrap_or_else(|| to.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture<const N: usize>(size: [u32; 2], greys: [u8; N]) -> Picture {
        let pixels = greys.iter().flat_map(|grey| [*grey, *grey, *grey, 255]);
        Picture::new(size, pixels.collect()).unwrap()
    }

    fn greys(picture: &Picture) -> Vec<u8> {
        picture.pixels().iter().step_by(4).copied().collect()
    }

    #[test]
    fn a_picture_fills_the_film_and_keeps_its_shape_and_its_point() {
        // Twice as wide as the film: one half is cut.
        let wide = picture([4, 2], [0, 100, 200, 250, 0, 100, 200, 250]);
        let left = fill(wide.clone(), [2, 2], [0.0, 0.5]);
        assert_eq!(greys(&left), [0, 100, 0, 100]);
        let right = fill(wide.clone(), [2, 2], [1.0, 0.5]);
        assert_eq!(greys(&right), [200, 250, 200, 250]);
        assert_eq!(fill(wide.clone(), [4, 2], [0.0; 2]), wide);
        // A smaller one is made of every pixel, and a larger one goes from one pixel to the next.
        let half = greys(&fill(picture([4, 4], [80; 16]), [2, 2], [0.5; 2]));
        assert_eq!(half, [80; 4]);
        let twice = greys(&fill(picture([2, 2], [0, 200, 0, 200]), [4, 4], [0.5; 2]));
        assert_eq!(twice[..4], [0, 50, 150, 200]);
    }

    #[test]
    fn a_mix_begins_with_one_picture_and_ends_with_the_other() {
        let [from, to] = [[10, 250], [200, 0]].map(|greys| picture([2, 1], greys));
        assert_eq!(mix(&from, &to, 0.0), from);
        assert_eq!(mix(&from, &to, 1.0), to);
        assert_eq!(mix(&from, &to, 7.0), to);
        let half = greys(&mix(&from, &to, 0.5));
        assert!(
            half[0].abs_diff(105) <= 1 && half[1].abs_diff(125) <= 1,
            "{half:?}"
        );
    }

    #[test]
    fn what_is_no_picture_or_too_large_is_refused() {
        for bytes in [&b""[..], b"no picture", &[0xff, 0xd8, 0xff, 0xe0, 0, 16]] {
            assert!(read(bytes, [16, 9], [0.5; 2]).is_err());
        }
        // A part that says nothing of the size, and one that asks for more memory than there is.
        let mut file = vec![
            0xff, 0xd8, 0xff, 0xe0, 0, 4, 1, 2, 0xff, 0xff, 0xc0, 0, 11, 8,
        ];
        file.extend([0xff, 0xff, 0x20, 0x01, 1, 1, 0x11, 0]);
        assert_eq!(size_of(&file), Some([0x2001, 0xffff]));
        let why = read(&file, [16, 9], [0.5; 2]).unwrap_err();
        assert_eq!(why, "the picture is 8193 by 65535 pixels large");
        // Each side is short enough, and there are too many pixels in all.
        file[14..18].copy_from_slice(&[0x20, 0, 0x20, 0]);
        let why = read(&file, [16, 9], [0.5; 2]).unwrap_err();
        assert_eq!(why, "the picture is 8192 by 8192 pixels large");
    }
}
