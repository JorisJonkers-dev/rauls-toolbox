// SPDX-License-Identifier: GPL-3.0-only

//! `raul version`: what this build of Raul is. `raul --version` prints the same line.

use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_core::build_info::{Build, label_for};
use raul_job::{Entry, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::family::Family;

/// What `version` is asked: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct VersionRequest {}

/// The jobs of this family.
pub(crate) fn family() -> Result<Family, SpecError> {
    let spec = JobSpec::of::<VersionRequest, Build>(
        &["version"],
        "Show the version of Raul.",
        "Shows the version of this program. A local development build says that it is one, and names the commit that it was \
         built from. With --json the answer has the version, whether it is a development build, and the commit. It reads \
         only.",
        "raul-commands",
    )
    .finish()?;
    Ok(Family::new().job(Arc::new(Entry::new(
        spec,
        |_: VersionRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            Outcome::<_, Failure>::Completed(Build::this())
        },
        |build| {
            let label = label_for(&build.raul, build.development, &build.commit);
            format!("raul {label}")
        },
        |_| Verdict::Clean,
    ))))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::instance::tests::World;

    #[test]
    fn it_says_the_version_and_as_json_also_the_kind_of_build_and_the_commit() {
        let done = World::empty().ok(&["version"], json!({}));
        let label = raul_core::build_info::label();
        assert_eq!(done.text, format!("raul {label}"));
        assert_eq!(done.value["raul"], env!("CARGO_PKG_VERSION"));
        assert_eq!(
            done.value["development"],
            raul_core::build_info::development()
        );
        assert_eq!(done.value["commit"], raul_core::build_info::commit());
    }
}
