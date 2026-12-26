// SPDX-License-Identifier: GPL-3.0-only

//! The tones of a photograph in the modern menus, and the picture of the moon.
//!
//! One colour over a whole photograph makes it flat: its shadows and its lights look alike. Here each step of its light has a
//! colour of its own instead: black, a deep one, a middle one, a light one and nearly white.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use nvengine_ui::{Colour, Moon, TONE_AT, Tones};

/// Gives the light of a photograph these tones.
pub fn tone(picture: &mut Image, tones: &Tones) {
    let table = table(tones);
    let Some(all) = picture.data.as_mut() else {
        return;
    };
    let (pixels, _) = all.as_chunks_mut::<4>();
    for [red, green, blue, _] in pixels {
        let light = [*red, *green, *blue].map(u32::from);
        // How bright each colour looks to the eye.
        let light = (299 * light[0] + 587 * light[1] + 114 * light[2]) / 1000;
        [*red, *green, *blue] = table[usize::try_from(light).unwrap_or_default().min(255)];
    }
}

/// The colour for each step of the light.
fn table(tones: &Tones) -> [[u8; 3]; 256] {
    let mut table = [[0; 3]; 256];
    for (light, colour) in (0_u8..=255).zip(&mut table) {
        let light = f32::from(light) / 255.0;
        let after = TONE_AT.iter().position(|at| light <= *at);
        let after = after.unwrap_or(TONE_AT.len() - 1).max(1);
        let [from, to] = [TONE_AT[after - 1], TONE_AT[after]];
        let way = ((light - from) / (to - from)).clamp(0.0, 1.0);
        let [Colour(one), Colour(other)] = [tones[after - 1], tones[after]];
        *colour = [0, 1, 2].map(|part| between(one[part], other[part], way));
    }
    table
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is between two bytes"
)]
fn between(from: u8, to: u8, way: f32) -> u8 {
    let [from, to] = [from, to].map(f32::from);
    (from + way * (to - from)).round() as u8
}

/// The dark side of the moon, and the lit one.
const MOON: [[u8; 3]; 2] = [[0x36, 0x34, 0x32], [0xED, 0xE6, 0xD8]];

/// The moon as it is lit: a disc whose lit part ends at half an ellipse.
pub fn moon(moon: Moon) -> Image {
    const SIDE: u32 = 128;
    /// How many points of a pixel are looked at in each direction, so its edge is smooth.
    const POINTS: u32 = 4;
    let lit = f32::from(moon.lit.min(100)) / 100.0;
    let mut all = Vec::new();
    for pixel in 0..SIDE * SIDE {
        let (mut inside, mut bright) = (0_u32, 0_u32);
        for point in 0..POINTS * POINTS {
            let place = |pixel: u32, point: u32| {
                let steps = pixel * POINTS + point;
                let steps = f32::from(u16::try_from(steps).unwrap_or(u16::MAX)) + 0.5;
                2.0 * steps / f32::from(u16::try_from(SIDE * POINTS).unwrap_or(u16::MAX)) - 1.0
            };
            let x = place(pixel % SIDE, point % POINTS);
            let y = place(pixel / SIDE, point / POINTS);
            let edge = 1.0 - y * y;
            if x * x > edge {
                continue;
            }
            inside += 1;
            let x = if moon.grows { x } else { -x };
            bright += u32::from(x > edge.sqrt() * (1.0 - 2.0 * lit));
        }
        #[expect(clippy::cast_precision_loss, reason = "both are small")]
        let share = |some: u32, of: u32| some as f32 / of.max(1) as f32;
        let way = share(bright, inside);
        let [dark, light] = MOON;
        all.extend([0, 1, 2].map(|part| between(dark[part], light[part], way)));
        all.push(between(0, 255, share(inside, POINTS * POINTS)));
    }
    let size = Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        all,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

#[cfg(test)]
mod tests {
    use nvengine_ui::{DisplayColour, GameLook};

    use super::*;

    #[test]
    fn a_photograph_goes_from_its_darkest_tone_over_the_others_to_its_lightest() {
        let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
        let tones = theme.tones.unwrap();
        let table = table(&tones);
        let of = |colour: Colour| [colour.0[0], colour.0[1], colour.0[2]];
        assert_eq!([table[0], table[255]], [of(tones[0]), of(tones[4])]);
        // It never gets darker where the photograph is lighter.
        let light = |colour: [u8; 3]| colour.map(u32::from).iter().sum::<u32>();
        assert!(table.is_sorted_by_key(|colour| light(*colour)));
        // It has more than one colour: its shadows are none of the middle one made darker.
        let share = |[red, _, blue]: [u8; 3]| f32::from(blue) / f32::from(red);
        assert!(share(table[40]) > share(table[148]) * 1.05);
        assert!(share(table[250]) > share(table[148]) * 2.0);
    }

    #[test]
    fn the_moon_has_its_light_on_the_side_that_grows() {
        let light = |lit: u8, grows: bool, x: usize| {
            let image = moon(Moon { lit, grows });
            let data = image.data.unwrap();
            let at = (64 * 128 + x) * 4;
            (data[at], data[at + 3])
        };
        let [[dark, ..], [bright, ..]] = MOON;
        // One fifth of it is lit.
        assert_eq!(light(20, true, 120), (bright, 255));
        assert_eq!(light(20, true, 64), (dark, 255));
        assert_eq!(light(20, false, 8), (bright, 255));
        assert_eq!(light(20, false, 120), (dark, 255));
        assert_eq!([8, 120].map(|x| light(100, true, x).0), [bright; 2]);
        assert_eq!([8, 120].map(|x| light(0, true, x).0), [dark; 2]);
        // Outside of the disc there is nothing.
        let image = moon(Moon {
            lit: 100,
            grows: true,
        });
        assert_eq!(image.data.unwrap()[3], 0);
    }
}
