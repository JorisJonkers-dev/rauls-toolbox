// SPDX-License-Identifier: GPL-3.0-only

//! How far a picture is from the exact one. All numbers are in steps of a screen, of which each colour has 255.

use nvengine_render_wgpu::Picture;

/// The edge of a beam is where the exact fog changes by so many steps from the pixels on one side to those on the other.
const EDGE: f32 = 4.0;

/// The red, green and blue of a picture, row by row.
pub struct Light {
    width: usize,
    pub pixels: Vec<[u8; 3]>,
}

impl Light {
    pub fn of(picture: &Picture, [width, _]: [u32; 2]) -> Self {
        let pixels = picture
            .pixels()
            .map(|(_, [red, green, blue, _])| [red, green, blue]);
        Self {
            width: width as usize,
            pixels: pixels.collect(),
        }
    }

    /// This picture less another one, as the middle of the three colours.
    fn less(&self, other: &Self) -> Vec<f32> {
        let both = self.pixels.iter().zip(&other.pixels);
        both.map(|(one, other)| {
            let parts = one.iter().zip(other);
            parts
                .map(|(one, other)| f32::from(*one) - f32::from(*other))
                .sum::<f32>()
                / 3.0
        })
        .collect()
    }
}

/// The pictures of one moment that a way is compared with.
pub struct Exact {
    pub without: Light,
    pub exact: Light,
}

/// How far a way is from the exact picture.
#[derive(Debug, Clone, Copy, Default)]
pub struct Errors {
    /// The average where there is fog.
    pub mean: f32,
    /// The average at the edges of the beams.
    pub at_edges: f32,
    /// One pixel of a hundred with fog is farther away than this.
    pub worst: f32,
    /// How much the error of a pixel changes from one picture to the next, on average.
    pub grain: f32,
}

impl Errors {
    /// Compares pictures that follow each other, each with those of its own moment.
    pub fn of(ways: &[Light], exact: &[Exact]) -> Self {
        let mut errors = Self::default();
        let mut before: Option<Vec<f32>> = None;
        let count = |number: usize| u16::try_from(number).map_or(f32::MAX, f32::from);
        for (way, Exact { without, exact }) in ways.iter().zip(exact) {
            let off = way.less(exact);
            let fog = exact.less(without);
            let edge = edges(&fog, way.width);
            let has_fog: Vec<bool> = fog.iter().map(|fog| *fog != 0.0).collect();
            errors.mean += mean(&off, &has_fog);
            errors.at_edges += mean(&off, &edge);
            errors.worst += worst(&off, &has_fog);
            if let Some(before) = before.replace(off.clone()) {
                let change = off.iter().zip(&before).map(|(now, before)| now - before);
                errors.grain += mean(&change.collect::<Vec<_>>(), &has_fog);
            }
        }
        let all = count(ways.len());
        Self {
            mean: errors.mean / all,
            at_edges: errors.at_edges / all,
            worst: errors.worst / all,
            grain: errors.grain / (all - 1.0).max(1.0),
        }
    }
}

/// Where the fog changes much within two pixels to each side.
fn edges(fog: &[f32], width: usize) -> Vec<bool> {
    let at = |place: Option<usize>| place.and_then(|place| fog.get(place)).copied();
    let change = |place: usize, away: usize| {
        let [before, after] = [place.checked_sub(away), Some(place + away)].map(at);
        before
            .zip(after)
            .map_or(0.0, |(before, after)| (after - before).abs())
    };
    let is_edge = |place| change(place, 2).max(change(place, 2 * width)) >= EDGE;
    (0..fog.len()).map(is_edge).collect()
}

/// The average distance from nothing of those that are meant.
#[allow(
    clippy::cast_precision_loss,
    reason = "a picture has few million pixels"
)]
fn mean(values: &[f32], is_meant: &[bool]) -> f32 {
    let meant = values
        .iter()
        .zip(is_meant)
        .filter(|(_, is_meant)| **is_meant);
    let (sum, count) = meant.fold((0.0, 0_usize), |(sum, count), (value, _)| {
        (sum + f64::from(value.abs()), count + 1)
    });
    #[allow(clippy::cast_possible_truncation, reason = "it is a small number")]
    let mean = (sum / count.max(1) as f64) as f32;
    mean
}

/// The distance that one of a hundred is above.
fn worst(values: &[f32], is_meant: &[bool]) -> f32 {
    let meant = values
        .iter()
        .zip(is_meant)
        .filter(|(_, is_meant)| **is_meant);
    let mut meant: Vec<f32> = meant.map(|(value, _)| value.abs()).collect();
    meant.sort_by(f32::total_cmp);
    meant
        .get(meant.len() * 99 / 100)
        .copied()
        .unwrap_or_default()
}
