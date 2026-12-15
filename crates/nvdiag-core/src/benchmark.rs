// SPDX-License-Identifier: GPL-3.0-only

//! Comparing a benchmark report with a baseline.
//!
//! A metric's value in a report is the mean of its samples. The budget says, per metric, how
//! much worse than the baseline the candidate may get, as a share of the baseline.

use std::collections::BTreeMap;

use nvdiag_contract::benchmark::BenchmarkReport;

/// Which way a metric gets better.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Better {
    /// A smaller value is better, such as a frame time.
    Lower,
    /// A larger value is better, such as a frame rate.
    Higher,
}

/// How much one metric may regress.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limit {
    /// The largest accepted regression, relative to the baseline: `0.1` is ten percent.
    pub relative: f64,
    /// Which way the metric gets better.
    pub better: Better,
}

/// The metrics to compare and how much each may regress.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Budget {
    limits: BTreeMap<String, Limit>,
}

impl Budget {
    /// An empty budget: nothing is compared.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a metric whose smaller values are better, with the share it may regress by.
    #[must_use]
    pub fn lower_is_better(self, metric: &str, relative: f64) -> Self {
        self.with(metric, relative, Better::Lower)
    }

    /// Adds a metric whose larger values are better, with the share it may regress by.
    #[must_use]
    pub fn higher_is_better(self, metric: &str, relative: f64) -> Self {
        self.with(metric, relative, Better::Higher)
    }

    fn with(mut self, metric: &str, relative: f64, better: Better) -> Self {
        self.limits
            .insert(metric.to_owned(), Limit { relative, better });
        self
    }

    /// The limit of a metric.
    #[must_use]
    pub fn limit(&self, metric: &str) -> Option<&Limit> {
        self.limits.get(metric)
    }
}

/// What the comparison says about one metric.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The metric did not get worse, or got worse by no more than the limit.
    Within,
    /// The metric got better than the baseline.
    Improved,
    /// The metric got worse than the limit allows.
    Regressed,
    /// One of the reports has no usable value for the metric.
    Missing,
    /// The two reports measure the metric in different units.
    UnitMismatch,
}

/// The verdict on one budgeted metric.
#[derive(Debug, Clone, PartialEq)]
pub struct MetricVerdict {
    /// The name of the metric.
    pub metric: String,
    /// The verdict.
    pub verdict: Verdict,
    /// The baseline value, when the baseline has one.
    pub baseline: Option<f64>,
    /// The candidate value, when the candidate has one.
    pub candidate: Option<f64>,
    /// How much worse the candidate is, relative to the baseline; negative when it is better.
    /// Present when both values are present and the units agree.
    pub regression: Option<f64>,
}

/// The mean value of a metric in a report, with its unit.
fn mean_of<'a>(report: &'a BenchmarkReport, metric: &str) -> Option<(f64, &'a str)> {
    let mut unit = None;
    let mut sum = 0.0;
    let mut count = 0_u32;
    for sample in report
        .samples
        .iter()
        .filter(|sample| sample.metric == metric && sample.value.is_finite())
    {
        unit.get_or_insert(sample.unit.as_str());
        sum += sample.value;
        count += 1;
    }
    let mean = sum / f64::from(count);
    mean.is_finite().then_some((mean, unit?))
}

/// How much worse `candidate` is than `baseline`, relative to the baseline.
fn regression(baseline: f64, candidate: f64, better: Better) -> f64 {
    let worse_by = match better {
        Better::Lower => candidate - baseline,
        Better::Higher => baseline - candidate,
    };
    if baseline == 0.0 {
        return if worse_by == 0.0 {
            0.0
        } else {
            f64::INFINITY.copysign(worse_by)
        };
    }
    worse_by / baseline.abs()
}

/// Compares a candidate report with a baseline, metric by metric, for the metrics of the budget
/// in the budget's (sorted) order.
#[must_use]
pub fn compare(
    baseline: &BenchmarkReport,
    candidate: &BenchmarkReport,
    budget: &Budget,
) -> Vec<MetricVerdict> {
    budget
        .limits
        .iter()
        .map(|(metric, limit)| {
            let base = mean_of(baseline, metric);
            let cand = mean_of(candidate, metric);
            let mut verdict = MetricVerdict {
                metric: metric.clone(),
                verdict: Verdict::Missing,
                baseline: base.map(|(value, _)| value),
                candidate: cand.map(|(value, _)| value),
                regression: None,
            };
            if let (Some((b, base_unit)), Some((c, cand_unit))) = (base, cand) {
                if base_unit == cand_unit {
                    let change = regression(b, c, limit.better);
                    verdict.regression = Some(change);
                    verdict.verdict = if change > limit.relative {
                        Verdict::Regressed
                    } else if change < 0.0 {
                        Verdict::Improved
                    } else {
                        Verdict::Within
                    };
                } else {
                    verdict.verdict = Verdict::UnitMismatch;
                }
            }
            verdict
        })
        .collect()
}

/// Whether no metric regressed and none is missing or in another unit.
#[must_use]
pub fn is_accepted(verdicts: &[MetricVerdict]) -> bool {
    verdicts
        .iter()
        .all(|v| matches!(v.verdict, Verdict::Within | Verdict::Improved))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdiag_contract::benchmark::Sample;

    fn report(values: &[(&str, &str, f64)]) -> BenchmarkReport {
        let mut report = BenchmarkReport::new("r", "s", "e", "1");
        report.samples = values
            .iter()
            .map(|(metric, unit, value)| Sample {
                metric: (*metric).to_owned(),
                unit: (*unit).to_owned(),
                value: *value,
                started: String::new(),
                duration_ms: 1,
            })
            .collect();
        report
    }

    fn one(base: f64, cand: f64, budget: &Budget) -> MetricVerdict {
        let verdicts = compare(
            &report(&[("t", "ms", base)]),
            &report(&[("t", "ms", cand)]),
            budget,
        );
        assert_eq!(verdicts.len(), 1);
        verdicts.into_iter().next().unwrap()
    }

    #[test]
    fn a_small_slowdown_is_within_and_a_large_one_regressed() {
        let budget = Budget::new().lower_is_better("t", 0.1);
        assert_eq!(one(100.0, 105.0, &budget).verdict, Verdict::Within);
        assert_eq!(one(100.0, 110.0, &budget).verdict, Verdict::Within);
        assert_eq!(one(100.0, 111.0, &budget).verdict, Verdict::Regressed);
    }

    #[test]
    fn a_speedup_is_an_improvement() {
        let budget = Budget::new().lower_is_better("t", 0.1);
        assert_eq!(one(100.0, 90.0, &budget).verdict, Verdict::Improved);
        assert!(one(100.0, 90.0, &budget).regression.unwrap() < 0.0);
    }

    #[test]
    fn for_a_higher_is_better_metric_a_drop_is_the_regression() {
        let budget = Budget::new().higher_is_better("t", 0.1);
        assert_eq!(one(100.0, 80.0, &budget).verdict, Verdict::Regressed);
        assert_eq!(one(100.0, 120.0, &budget).verdict, Verdict::Improved);
    }

    #[test]
    fn a_zero_baseline_regresses_on_any_worsening_and_nothing_else() {
        let budget = Budget::new().lower_is_better("t", 0.5);
        assert_eq!(one(0.0, 0.0, &budget).verdict, Verdict::Within);
        assert_eq!(one(0.0, 1.0, &budget).verdict, Verdict::Regressed);
        assert_eq!(one(0.0, -1.0, &budget).verdict, Verdict::Improved);
    }

    #[test]
    fn samples_of_one_metric_are_averaged() {
        let budget = Budget::new().lower_is_better("t", 0.0);
        let verdicts = compare(
            &report(&[("t", "ms", 10.0), ("t", "ms", 30.0)]),
            &report(&[("t", "ms", 20.0)]),
            &budget,
        );
        assert_eq!(verdicts[0].baseline, Some(20.0));
        assert_eq!(verdicts[0].verdict, Verdict::Within);
    }

    #[test]
    fn a_metric_absent_from_a_report_is_missing() {
        let budget = Budget::new().lower_is_better("t", 0.1);
        let empty = report(&[]);
        let full = report(&[("t", "ms", 1.0)]);
        assert_eq!(compare(&empty, &full, &budget)[0].verdict, Verdict::Missing);
        assert_eq!(compare(&full, &empty, &budget)[0].verdict, Verdict::Missing);
        assert!(!is_accepted(&compare(&full, &empty, &budget)));
    }

    #[test]
    fn a_metric_in_two_units_is_a_mismatch() {
        let budget = Budget::new().lower_is_better("t", 0.1);
        let verdicts = compare(
            &report(&[("t", "ms", 1.0)]),
            &report(&[("t", "s", 1.0)]),
            &budget,
        );
        assert_eq!(verdicts[0].verdict, Verdict::UnitMismatch);
        assert_eq!(verdicts[0].regression, None);
    }

    #[test]
    fn only_budgeted_metrics_are_compared_in_sorted_order() {
        let budget = Budget::new()
            .lower_is_better("b", 0.1)
            .lower_is_better("a", 0.1);
        let both = report(&[("a", "ms", 1.0), ("b", "ms", 1.0), ("c", "ms", 1.0)]);
        let names: Vec<_> = compare(&both, &both, &budget)
            .into_iter()
            .map(|v| v.metric)
            .collect();
        assert_eq!(names, ["a", "b"]);
    }

    #[test]
    fn a_report_is_accepted_when_nothing_regressed() {
        let budget = Budget::new().lower_is_better("t", 0.1);
        assert!(is_accepted(&compare(
            &report(&[("t", "ms", 1.0)]),
            &report(&[("t", "ms", 1.0)]),
            &budget
        )));
        assert!(is_accepted(&[]));
    }
}
