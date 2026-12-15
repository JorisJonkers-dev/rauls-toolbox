// SPDX-License-Identifier: GPL-3.0-only
//! The rules every registered job meets: help, a feature page that shows its command, and schemas.

use std::path::PathBuf;

use raul_jobs::{Env, registry};

fn docs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/features")
}

#[test]
fn every_job_has_help_a_feature_page_that_names_its_command_and_schemas() {
    let registry = registry(&Env::default()).unwrap();
    assert!(registry.specs().count() > 0);
    for spec in registry.specs() {
        let command = spec.command();
        assert!(
            !spec.summary.trim().is_empty() && !spec.help.trim().is_empty(),
            "{command}: help"
        );
        let page = std::fs::read_to_string(docs().join(format!("{}.md", spec.page)))
            .unwrap_or_else(|_| {
                panic!(
                    "{command}: the page docs/features/{}.md does not exist",
                    spec.page
                )
            });
        assert!(
            page.contains(&format!("raul {command}")),
            "{command}: its page {} does not show the command",
            spec.page
        );
        for schema in [&spec.request_schema, &spec.outcome_schema] {
            assert_eq!(schema["type"], "object", "{command}: schema");
        }
        for param in &spec.params {
            assert!(
                !param.help.trim().is_empty(),
                "{command}: {} has no help",
                param.name
            );
        }
    }
}
