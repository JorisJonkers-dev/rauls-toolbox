// SPDX-License-Identifier: GPL-3.0-only

//! The picture with the letters of a font of the game. `nvdata-font` reads it.

mod large;

use bevy::image::Image;
use nvdata_font::Sheet;
use wgpu_types::TextureFormat;

use super::shade::shaded;
use super::{ConvertCtx, Converter};
use crate::texture::{Edges, TextureKind, image};

/// What a colour is mixed with where nobody knows what is behind it.
const BEHIND: f32 = 0.5;
/// The light of a stored number is that number to this power, near enough for a picture.
const GAMMA: f32 = 2.2;

/// How solid something has to be here to look as the games show it, by its brightness and by how solid it is in a file.
///
/// The games mix the numbers of a picture as they are stored, and this engine mixes the light that they stand for
/// `[hypothesis]` (claim C58 of `specs/menus/menu-files.md`). So a shade that is half solid is much darker there. What it
/// should be depends a little on what is behind, and this is right for a middle grey.
#[must_use]
pub fn solid_in_light(bright: f32, solid: f32) -> f32 {
    let light = |stored: f32| stored.clamp(0.0, 1.0).powf(GAMMA);
    let apart = light(bright) - light(BEHIND);
    // Nothing changes when it is as bright as what is behind it.
    if apart.abs() < 0.02 {
        return solid;
    }
    let mixed = BEHIND + (bright - BEHIND) * solid;
    ((light(mixed) - light(BEHIND)) / apart).clamp(0.0, 1.0)
}

/// Reads the `.tex` files of fonts, as one picture for all letters.
///
/// A letter is cut out of it and drawn larger or smaller. So a pixel that nobody sees gets the colour beside it, and the
/// picture does not go on beyond its edges. The dark edge around a letter is as strong as in the games ([`solid_in_light`]).
/// For letters that are drawn much larger there is [`TextureKind::LargeLetters`].
#[derive(Debug, Clone, Copy)]
pub struct LettersConverter;

impl Converter for LettersConverter {
    const EXTENSION: &'static str = "tex";
    type Out = Image;

    fn convert(bytes: &[u8], ctx: &ConvertCtx<TextureKind>) -> Result<Image, String> {
        let (format, kind) = match ctx.kind {
            TextureKind::Colour
            | TextureKind::ColourTo(_)
            | TextureKind::LargeLetters
            | TextureKind::Shaded => {
                let edges = Edges {
                    across: false,
                    down: false,
                };
                (TextureFormat::Rgba8UnormSrgb, TextureKind::ColourTo(edges))
            }
            _ => return Err("the picture with letters is only a colour".to_owned()),
        };
        let sheet = Sheet::read(bytes).map_err(|error| error.to_string())?;
        let mut pixels = sheet.without_dark_edges();
        if ctx.kind == TextureKind::LargeLetters {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "the longest side that is read is 8192"
            )]
            let times = large::TIMES as u32;
            let [width, height] = [sheet.width, sheet.height].map(|side| side * times);
            let pixels = large::enlarged(&pixels, sheet.width as usize);
            return Ok(image(kind, width, height, 1, format, pixels));
        }
        for pixel in pixels.as_chunks_mut::<4>().0 {
            let solid = solid_in_light(f32::from(pixel[0]) / 255.0, f32::from(pixel[3]) / 255.0);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is from 0 to 255"
            )]
            let solid = (solid * 255.0).round() as u8;
            pixel[3] = solid;
        }
        if ctx.kind == TextureKind::Shaded {
            pixels = shaded(pixels, sheet.width as usize);
        }
        Ok(image(kind, sheet.width, sheet.height, 1, format, pixels))
    }
}

#[cfg(test)]
mod tests {
    use bevy::image::{ImageAddressMode, ImageSampler};
    use nvdata_testkit::FontMaker;

    use super::*;

    fn convert(bytes: &[u8], kind: TextureKind) -> Result<Image, String> {
        LettersConverter::convert(bytes, &ConvertCtx::new(kind))
    }

    #[test]
    fn the_letters_are_one_picture_that_does_not_repeat() {
        let sheet = FontMaker::new("made_up").sheet();
        let image = convert(&sheet, TextureKind::Colour).unwrap();
        assert_eq!(image.size().to_array(), [512, 512]);
        let ImageSampler::Descriptor(sampler) = &image.sampler else {
            panic!("it has a sampler of its own");
        };
        assert_eq!(sampler.address_mode_u, ImageAddressMode::ClampToEdge);
        assert_eq!(image.data.map(|data| data.len()), Some(sheet.len() - 8));
    }

    #[test]
    fn for_a_title_they_have_more_pixels() {
        let sheet = FontMaker::new("made_up").sheet();
        let image = convert(&sheet, TextureKind::LargeLetters).unwrap();
        assert_eq!(image.size().to_array(), [1536, 1536]);
        assert_eq!(
            image.data.map(|data| data.len()),
            Some(9 * (sheet.len() - 8))
        );
    }

    #[test]
    fn over_a_place_they_have_a_shade_and_as_many_pixels() {
        let sheet = FontMaker::new("made_up").sheet();
        let [plain, shaded] = [TextureKind::Colour, TextureKind::Shaded]
            .map(|kind| convert(&sheet, kind).unwrap().data.unwrap());
        let seen = |all: &[u8]| all.chunks(4).filter(|pixel| pixel[3] > 0).count();
        assert_eq!(plain.len(), shaded.len());
        assert!(seen(&shaded) > seen(&plain));
    }

    #[test]
    fn a_dark_edge_is_as_dark_as_when_the_numbers_are_mixed() {
        // Black that is half solid leaves half of the number of what is behind it.
        for behind in [0.3_f32, 0.5, 1.0] {
            let light = behind.powf(GAMMA) * (1.0 - solid_in_light(0.0, 0.5));
            assert!((light.powf(1.0 / GAMMA) - behind / 2.0).abs() < 0.001);
        }
        for bright in [0.0, 0.3, 0.5, 0.8, 1.0] {
            assert!(solid_in_light(bright, 0.0).abs() < 0.001);
            assert!((solid_in_light(bright, 1.0) - 1.0).abs() < 0.001);
        }
        // A light letter needs a little less.
        assert!((0.35..0.5).contains(&solid_in_light(1.0, 0.5)));
        assert!((solid_in_light(0.5, 0.5) - 0.5).abs() < 0.001);
    }

    #[test]
    fn a_damaged_one_is_refused_with_a_reason() {
        let sheet = FontMaker::new("made_up").sheet();
        let why = convert(&sheet[..100], TextureKind::Colour).unwrap_err();
        assert_eq!(why, "it has 100 bytes and needs 1048584");
        assert!(convert(&sheet, TextureKind::Values).is_err());
    }
}
