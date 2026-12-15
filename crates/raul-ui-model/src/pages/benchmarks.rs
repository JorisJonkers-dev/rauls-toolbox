// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of the Benchmarks page of the Play group (demo: "Benchmarks", US-TESTS-06): whether a run goes
//! on, and why the last run could not start or finish. The history and the chart are the window's; the run itself is a
//! job of the window ([`raul_ui_service::benchmark`]).

/// What the Benchmarks page shows about its run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    /// A benchmark runs; the card shows the running panel and offers Cancel.
    pub running: bool,
    /// Why the last benchmark could not run or finish, until the next one starts. The card shows it under the chart.
    pub error: Option<String>,
}
