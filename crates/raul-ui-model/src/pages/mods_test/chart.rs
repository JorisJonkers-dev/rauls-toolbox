// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The numbers behind the benchmark history chart of the Benchmarks page, without any drawing: the scale of the frame rate axis,
//! the point the keyboard is on, and what a point says in words.

/// How many runs the chart draws at most; the older runs stay in the history and are reached by the fold under it.
pub const CHART_RUNS: usize = 12;

/// The most grid lines the axis draws, however tall the chart is.
pub const MAX_TICKS: usize = 6;

/// The grid lines of an axis that holds `min..=max`: at most `max_ticks` (but at least two) values, evenly spaced at a
/// round step (1, 2 or 5 times a power of ten), the first at or below `min` and the last at or above `max`. A single
/// value or a flat series gets a range around it. Never below 0 when the data is not.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]
pub fn nice_ticks(min: f64, max: f64, max_ticks: usize) -> Vec<f64> {
    let (mut lo, mut hi) = (min.min(max), min.max(max));
    let max_ticks = max_ticks.max(2);
    if hi - lo < 1e-9 {
        let pad = (lo.abs() * 0.1).max(1.0);
        let floor = if lo >= 0.0 {
            (lo - pad).max(0.0)
        } else {
            lo - pad
        };
        (lo, hi) = (floor, hi + pad);
    }
    let raw = (hi - lo) / (max_ticks - 1) as f64;
    let power = 10f64.powf(raw.log10().floor());
    let mut step = [1.0, 2.0, 5.0, 10.0]
        .iter()
        .map(|m| m * power)
        .find(|s| *s >= raw * (1.0 - 1e-9))
        .unwrap_or(10.0 * power);
    for _ in 0..40 {
        let first = (lo / step + 1e-9).floor();
        let last = (hi / step - 1e-9).ceil();
        let count = (last - first) as usize + 1;
        if count <= max_ticks {
            return (0..count).map(|i| (first + i as f64) * step).collect();
        }
        // The next round step: 1 -> 2 -> 5 -> 10.
        let mantissa = (step / 10f64.powf(step.log10().floor())).round();
        step *= if mantissa < 2.0 {
            2.0
        } else if mantissa < 5.0 {
            2.5
        } else {
            2.0
        };
    }
    vec![lo, hi]
}

/// The frame rate axis: the round values from `floor` to `ceil`, as many as fit.
#[derive(Debug, Clone, PartialEq)]
pub struct Scale {
    /// The lowest line.
    pub floor: f64,
    /// The highest line.
    pub ceil: f64,
    ticks: Vec<f64>,
}

impl Scale {
    /// The scale that holds `values` (the lowest 1 % low to the highest average), with at most `max_ticks` lines at round
    /// steps; `None` without any finite value. It starts at 0 only when the data is near it.
    pub fn of(values: impl IntoIterator<Item = f64>, max_ticks: usize) -> Option<Scale> {
        let (lo, hi) = values
            .into_iter()
            .filter(|v| v.is_finite())
            .fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
        if lo > hi {
            return None;
        }
        let ticks = nice_ticks(lo, hi, max_ticks);
        Some(Scale {
            floor: ticks[0],
            ceil: ticks[ticks.len() - 1],
            ticks,
        })
    }

    /// The value of every line of the axis, lowest first.
    pub fn ticks(&self) -> &[f64] {
        &self.ticks
    }

    /// Where `value` sits between the floor (0) and the ceiling (1), clamped.
    #[allow(clippy::cast_possible_truncation)]
    pub fn fraction(&self, value: f64) -> f32 {
        (((value - self.floor) / (self.ceil - self.floor)).clamp(0.0, 1.0)) as f32
    }
}

/// The point after `current` (or before it when `forward` is false) among `len` points; the first point when the keyboard
/// was on none, and the ends stay where they are. `None` without points.
pub fn step_focus(current: Option<usize>, len: usize, forward: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match (current, forward) {
        (None, true) => 0,
        (None, false) => len - 1,
        (Some(i), true) => (i + 1).min(len - 1),
        (Some(i), false) => i.saturating_sub(1).min(len - 1),
    })
}

/// What a point says: "73 fps average, 49 fps 1 % low, 27 Nov", with the change of setup before it when there was one.
pub fn point_text(average: f64, low: f64, date: &str, change: Option<&str>) -> String {
    let base = format!("{average:.0} fps average, {low:.0} fps 1 % low, {date}");
    match change {
        Some(change) => format!("{base}. Before it: {change}"),
        None => base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_nice(ticks: &[f64]) {
        let step = ticks[1] - ticks[0];
        let power = 10f64.powf(step.log10().floor());
        let m = (step / power).round();
        assert!(
            [1.0, 2.0, 5.0, 10.0].contains(&m),
            "step {step} is not round"
        );
        for w in ticks.windows(2) {
            assert!((w[1] - w[0] - step).abs() < 1e-6, "{ticks:?} is not even");
        }
    }

    #[test]
    fn a_range_gets_four_to_six_round_lines_that_hold_it() {
        for (lo, hi) in [(23.0, 177.0), (58.0, 62.0), (0.0, 1000.0), (44.0, 74.0)] {
            let ticks = nice_ticks(lo, hi, MAX_TICKS);
            assert!((4..=6).contains(&ticks.len()), "{lo}-{hi}: {ticks:?}");
            assert!(ticks[0] <= lo && ticks[ticks.len() - 1] >= hi, "{ticks:?}");
            assert_nice(&ticks);
        }
        assert_eq!(nice_ticks(23.0, 177.0, 6), [0.0, 50.0, 100.0, 150.0, 200.0]);
        assert_eq!(nice_ticks(58.0, 62.0, 6), [58.0, 59.0, 60.0, 61.0, 62.0]);
        assert_eq!(
            nice_ticks(0.0, 1000.0, 6),
            [0.0, 200.0, 400.0, 600.0, 800.0, 1000.0]
        );
        assert_eq!(
            nice_ticks(120.0, 140.0, 6),
            [120.0, 125.0, 130.0, 135.0, 140.0]
        );
    }

    #[test]
    fn a_single_value_or_a_flat_series_gets_a_range_around_it() {
        let ticks = nice_ticks(60.0, 60.0, 6);
        assert!(
            ticks[0] < 60.0 && ticks[ticks.len() - 1] > 60.0,
            "{ticks:?}"
        );
        assert!(ticks.len() >= 3 && ticks.len() <= 6);
        assert_nice(&ticks);
        let low = nice_ticks(0.0, 0.0, 6);
        assert!(low[0] >= 0.0 && low[low.len() - 1] > 0.0, "{low:?}");
        let tiny = nice_ticks(2.0, 2.0, 6);
        assert!(tiny[0] >= 0.0 && tiny[tiny.len() - 1] > 2.0, "{tiny:?}");
        assert_eq!(
            nice_ticks(9.0, 3.0, 6),
            nice_ticks(3.0, 9.0, 6),
            "order does not matter"
        );
    }

    #[test]
    fn a_short_chart_gets_fewer_lines() {
        for n in 0..=6 {
            let ticks = nice_ticks(23.0, 177.0, n);
            assert!(
                ticks.len() >= 2 && ticks.len() <= n.max(2),
                "{n}: {ticks:?}"
            );
            assert!(ticks[0] <= 23.0 && ticks[ticks.len() - 1] >= 177.0);
        }
        assert_eq!(nice_ticks(23.0, 177.0, 2), [0.0, 200.0]);
    }

    #[test]
    fn the_scale_fits_the_data_and_need_not_start_at_zero() {
        let s = Scale::of([68.0, 74.0, 44.0], 6).unwrap();
        assert_eq!((s.floor, s.ceil), (40.0, 80.0));
        assert_eq!(s.ticks(), [40.0, 50.0, 60.0, 70.0, 80.0]);
        assert!((s.fraction(60.0) - 0.5).abs() < 1e-6);
        assert!(s.fraction(0.0).abs() < 1e-6 && (s.fraction(500.0) - 1.0).abs() < 1e-6);
        let flat = Scale::of([60.0], 6).unwrap();
        assert!(flat.floor < 60.0 && flat.ceil > 60.0);
        let low = Scale::of([2.0, 3.0], 6).unwrap();
        assert!(low.floor >= 0.0, "never below nothing");
        assert_eq!(Scale::of([], 6), None);
        assert_eq!(Scale::of([f64::NAN], 6), None);
    }

    #[test]
    fn the_keyboard_walks_the_points_and_stops_at_the_ends() {
        assert_eq!(step_focus(None, 0, true), None);
        assert_eq!(step_focus(None, 3, true), Some(0));
        assert_eq!(step_focus(None, 3, false), Some(2));
        assert_eq!(step_focus(Some(0), 3, true), Some(1));
        assert_eq!(step_focus(Some(2), 3, true), Some(2));
        assert_eq!(step_focus(Some(0), 3, false), Some(0));
        assert_eq!(step_focus(Some(9), 3, false), Some(2));
    }

    #[test]
    fn a_point_reads_as_a_sentence() {
        assert_eq!(
            point_text(73.4, 48.6, "27 Nov", None),
            "73 fps average, 49 fps 1 % low, 27 Nov"
        );
        assert!(point_text(1.0, 1.0, "1 Jan", Some("Added X")).ends_with("Before it: Added X"));
    }
}
