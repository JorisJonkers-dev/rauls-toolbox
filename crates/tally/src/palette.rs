// SPDX-License-Identifier: GPL-3.0-only
//! The colours of the progress pictures: a card with its line, two text colours and the four stages, for a light and
//! for a dark page.
//!
//! The stages have an order, so they are steps of one colour. What is proven has the vivid colour of Raul's own window,
//! tested and built are quieter steps of it, and what is still to build is the empty track of the bar. Only what is
//! proven has to stand out from the card; the number and the name of every stage stand beside its colour. The tests
//! compute that every text can be read, and that two stages next to each other can be told apart, also with a colour
//! blindness and without any colour. The site has the same stages (`apps/raul-ui/src/site/site.css`).

use crate::stage::Stage;

/// The page a picture is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 2] = [Theme::Light, Theme::Dark];

    /// The word in the name of a file.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    /// The fill of a stage.
    #[must_use]
    pub fn stage(self, stage: Stage) -> &'static str {
        match (self, stage) {
            (Theme::Light, Stage::NotBuilt) => "#E8EEF4",
            (Theme::Light, Stage::Built) => "#86CCC3",
            (Theme::Light, Stage::Tested) => "#3AA499",
            (Theme::Light, Stage::Proven) => "#087A70",
            (Theme::Dark, Stage::NotBuilt) => "#2A313B",
            (Theme::Dark, Stage::Built) => "#1B645D",
            (Theme::Dark, Stage::Tested) => "#27998D",
            (Theme::Dark, Stage::Proven) => "#3DD6C6",
        }
    }

    /// The card that a picture is drawn on.
    #[must_use]
    pub fn card(self) -> &'static str {
        match self {
            Theme::Light => "#FFFFFF",
            Theme::Dark => "#14181D",
        }
    }

    /// The edge of a card, and the thin lines on it.
    #[must_use]
    pub fn line(self) -> &'static str {
        match self {
            Theme::Light => "#D8DEE6",
            Theme::Dark => "#2B323C",
        }
    }

    /// Names and numbers.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Theme::Light => "#1A1E24",
            Theme::Dark => "#EEF1F4",
        }
    }

    /// What stands beside them: a line about a track, the names of the stages, dates.
    #[must_use]
    pub fn quiet(self) -> &'static str {
        match self {
            Theme::Light => "#5A6470",
            Theme::Dark => "#A3ACB7",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};

    type Rgb = [f64; 3];
    type Matrix = [Rgb; 3];

    /// What someone with each kind of colour blindness sees, as a matrix on linear RGB at full strength (Machado,
    /// Oliveira and Fernandes, "A Physiologically-based Model for Simulation of Color Vision Deficiency", 2009).
    const SIGHT: [(&str, Matrix); 4] = [
        (
            "full colour",
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        ),
        (
            "protanopia",
            [
                [0.152_286, 1.052_583, -0.204_868],
                [0.114_503, 0.786_281, 0.099_216],
                [-0.003_882, -0.048_116, 1.051_998],
            ],
        ),
        (
            "deuteranopia",
            [
                [0.367_322, 0.860_646, -0.227_968],
                [0.280_085, 0.672_501, 0.047_413],
                [-0.011_820, 0.042_940, 0.968_881],
            ],
        ),
        (
            "tritanopia",
            [
                [1.255_528, -0.076_749, -0.178_779],
                [-0.078_411, 0.930_809, 0.147_602],
                [0.004_733, 0.691_367, 0.303_900],
            ],
        ),
    ];

    fn linear(hex: &str) -> Rgb {
        [1, 3, 5].map(|i| {
            let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).expect("a colour")) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        })
    }

    fn times(m: &Matrix, c: Rgb) -> Rgb {
        m.map(|row| (row[0] * c[0] + row[1] * c[1] + row[2] * c[2]).clamp(0.0, 1.0))
    }

    fn luminance(c: Rgb) -> f64 {
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }

    /// The contrast ratio of WCAG 2, from 1 to 21.
    fn contrast(a: &str, b: &str) -> f64 {
        let (a, b) = (luminance(linear(a)), luminance(linear(b)));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// CIE L*a*b* under D65: the lightness from 0 to 100, and the two colour axes.
    fn lab(rgb: Rgb) -> Rgb {
        let curve = |t: f64| {
            if t > 216.0 / 24389.0 {
                t.cbrt()
            } else {
                (24389.0 / 27.0 * t + 16.0) / 116.0
            }
        };
        let x = curve((0.412_456 * rgb[0] + 0.357_576 * rgb[1] + 0.180_438 * rgb[2]) / 0.950_47);
        let y = curve(luminance(rgb));
        let z = curve((0.019_334 * rgb[0] + 0.119_192 * rgb[1] + 0.950_304 * rgb[2]) / 1.088_83);
        [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
    }

    /// The colour difference of CIE 1976; about 2.3 is the least a person sees with the two side by side.
    fn distance(a: Rgb, b: Rgb) -> f64 {
        let (a, b) = (lab(a), lab(b));
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
    }

    #[test]
    fn every_text_and_what_is_proven_stand_out_from_the_card() {
        covers(&[ids::pictures::look::CONTRAST]);
        for theme in Theme::ALL {
            for (colour, least) in [
                (theme.text(), 4.5),
                (theme.quiet(), 4.5),
                (theme.stage(Stage::Proven), 3.0),
            ] {
                let c = contrast(colour, theme.card());
                assert!(c >= least, "{theme:?} {colour}: {c:.2}");
            }
        }
    }

    #[test]
    fn stages_next_to_each_other_can_be_told_apart_with_every_kind_of_sight() {
        covers(&[ids::pictures::look::SIGHT]);
        for theme in Theme::ALL {
            // Two stages are next to each other in a bar when the ones between them are empty, so every pair counts.
            for (i, a) in Stage::ALL.into_iter().enumerate() {
                for b in &Stage::ALL[i + 1..] {
                    let (x, y) = (linear(theme.stage(a)), linear(theme.stage(*b)));
                    for (sight, matrix) in &SIGHT {
                        let d = distance(times(matrix, x), times(matrix, y));
                        assert!(d >= 15.0, "{theme:?} {a:?} and {b:?}, {sight}: {d:.1}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_stages_keep_their_order_without_any_colour() {
        covers(&[ids::pictures::look::SIGHT]);
        for theme in Theme::ALL {
            let light = Stage::ALL.map(|s| lab(linear(theme.stage(s)))[0]);
            for pair in light.windows(2) {
                let step = match theme {
                    Theme::Light => pair[0] - pair[1],
                    Theme::Dark => pair[1] - pair[0],
                };
                assert!(step >= 10.0, "{theme:?}: {light:?}");
            }
        }
    }
}
