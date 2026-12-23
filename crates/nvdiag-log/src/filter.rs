// SPDX-License-Identifier: GPL-3.0-only
//! Which events go into the file of a run.

use std::fmt;
use std::str::FromStr;

use tracing::Level;
use tracing_subscriber::filter::{LevelFilter, Targets};

/// A level for everything, and other levels for some modules: `info,nvsim_script=debug,nvengine_render=warn`.
#[derive(Debug, Clone, PartialEq)]
pub struct WriteFilter {
    targets: Targets,
    most: LevelFilter,
}

/// A part of a filter that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterError {
    /// The part, as it was written.
    pub directive: String,
    /// What is wrong with it.
    pub reason: &'static str,
}

impl fmt::Display for FilterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}`: {}", self.directive, self.reason)
    }
}

impl std::error::Error for FilterError {}

/// A level by its name. `LevelFilter` also reads numbers, and an empty word as `error`, which nobody means here.
fn level(word: &str) -> Option<LevelFilter> {
    let named = !word.is_empty() && word.chars().all(|c| c.is_ascii_alphabetic());
    named.then(|| word.parse().ok())?
}

impl WriteFilter {
    /// The same level for every module.
    #[must_use]
    pub fn level(level: LevelFilter) -> Self {
        Self {
            targets: Targets::new().with_default(level),
            most: level,
        }
    }

    /// Whether an event of this module and level goes into the file.
    #[must_use]
    pub fn takes(&self, target: &str, level: Level) -> bool {
        self.targets.would_enable(target, &level)
    }

    /// The most detailed level that any module has.
    #[must_use]
    pub fn most(&self) -> LevelFilter {
        self.most
    }
}

impl FromStr for WriteFilter {
    type Err = FilterError;

    /// Reads parts separated by commas: a level, or a module and its level. Without a level of its own, everything
    /// else stays at `info`.
    fn from_str(text: &str) -> Result<Self, FilterError> {
        let mut rest = LevelFilter::INFO;
        let mut modules = Vec::new();
        for part in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let fail = |reason| FilterError {
                directive: part.to_owned(),
                reason,
            };
            if part.contains('[') {
                return Err(fail("a filter by span is not supported yet"));
            }
            match part.split_once('=') {
                None => {
                    rest = level(part).ok_or_else(|| {
                        fail("expected off, error, warn, info, debug, trace, or a module and `=`")
                    })?;
                }
                Some((module, word)) => {
                    let module = module.trim();
                    if module.is_empty() {
                        return Err(fail("the module before `=` is missing"));
                    }
                    let level = level(word.trim()).ok_or_else(|| {
                        fail("expected off, error, warn, info, debug or trace after `=`")
                    })?;
                    modules.push((module.to_owned(), level));
                }
            }
        }
        let most = modules.iter().map(|(_, level)| *level).fold(rest, Ord::max);
        Ok(Self {
            targets: Targets::new().with_targets(modules).with_default(rest),
            most,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdiag_testkit::{covers, ids};

    #[test]
    fn a_module_has_its_own_level_and_the_rest_the_general_one() {
        covers(&[ids::log::run::RUN_LOG_FILTER]);
        let filter: WriteFilter = "warn, nvsim_script=debug,nvsim_script::vm=off"
            .parse()
            .unwrap();
        for (target, level, taken) in [
            ("nvsim_script", Level::DEBUG, true),
            ("nvsim_script::table", Level::DEBUG, true),
            ("nvsim_script", Level::TRACE, false),
            ("nvsim_script::vm", Level::ERROR, false),
            ("other", Level::WARN, true),
            ("other", Level::INFO, false),
        ] {
            assert_eq!(filter.takes(target, level), taken, "{target} {level}");
        }
        assert_eq!(filter.most(), LevelFilter::DEBUG);
        let filter: WriteFilter = "a=trace".parse().unwrap();
        assert!(filter.takes("b", Level::INFO) && !filter.takes("b", Level::DEBUG));
        assert_eq!(
            WriteFilter::level(LevelFilter::OFF).most(),
            LevelFilter::OFF
        );
    }

    #[test]
    fn a_part_that_cannot_be_read_is_named() {
        for (text, part) in [
            ("info,nvsim=loud", "nvsim=loud"),
            ("inof", "inof"),
            ("=debug", "=debug"),
            ("nvsim=", "nvsim="),
            ("a=3", "a=3"),
            ("a[span]=debug", "a[span]=debug"),
        ] {
            let error = text.parse::<WriteFilter>().unwrap_err();
            assert_eq!(error.directive, part);
            assert!(error.to_string().contains(part));
        }
    }
}
