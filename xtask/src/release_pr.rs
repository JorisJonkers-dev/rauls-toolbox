// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask release-pull-request`: says whether a pull request is the one release-please
//! keeps open. It moves the versions of both products and belongs to no Task, so `pr.yml` leaves
//! the checks of the area and of the claimed Task out for it, and for nothing else.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};
use clap::Args;
use serde::Deserialize;

use crate::git;

/// The settings of release-please, as far as they are read here.
const CONFIG: &str = "release-please-config.json";
/// The versions that release-please last released.
const MANIFEST: &str = ".release-please-manifest.json";
/// The start of the branch that release-please writes; the base branch follows.
const BRANCH: &str = "release-please--branches--";

#[derive(Debug, Deserialize)]
struct Config {
    packages: BTreeMap<String, Package>,
}

#[derive(Debug, Deserialize)]
struct Package {
    #[serde(rename = "version-file")]
    version_file: String,
}

/// The files the release pull request changes: the manifest and the version of each product.
fn release_files(root: &Path) -> Result<BTreeSet<String>> {
    let text = std::fs::read_to_string(root.join(CONFIG))
        .with_context(|| format!("cannot read {CONFIG}"))?;
    let config: Config =
        serde_json::from_str(&text).with_context(|| format!("{CONFIG} is not valid"))?;
    let mut files: BTreeSet<String> = config
        .packages
        .iter()
        .map(|(path, package)| format!("{path}/{}", package.version_file))
        .collect();
    files.insert(MANIFEST.to_owned());
    Ok(files)
}

/// Arguments of `cargo xtask release-pull-request`.
#[derive(Debug, Args)]
pub struct ReleasePrArgs {
    /// The revision the pull request is compared with.
    #[arg(long)]
    base: String,
    /// The login of the pull request's author.
    #[arg(long)]
    author: String,
    /// The branch of the pull request.
    #[arg(long)]
    head_ref: String,
    /// The branch it goes into.
    #[arg(long)]
    base_ref: String,
    /// The repository that holds its branch, as `owner/name`.
    #[arg(long)]
    head_repo: String,
    /// This repository, as `owner/name`.
    #[arg(long)]
    repo: String,
}

/// Whether the pull request is the release pull request. A login that ends in `[bot]` is no
/// person's; the branch is one of this repository, which only its writers and its workflows can
/// push; and nothing but the versions may change.
fn is_release(args: &ReleasePrArgs, changed: &[String], files: &BTreeSet<String>) -> bool {
    args.author.ends_with("[bot]")
        && args.head_repo == args.repo
        && args.head_ref.strip_prefix(BRANCH) == Some(args.base_ref.as_str())
        && !changed.is_empty()
        && changed.iter().all(|path| files.contains(path))
}

/// Runs `cargo xtask release-pull-request`.
pub fn run(args: &ReleasePrArgs) -> Result<()> {
    let root = git::root()?;
    let changed = git::all_changed_paths(&root, &args.base)?;
    println!("{}", is_release(args, &changed, &release_files(&root)?));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::areas::Areas;
    use crate::pull_request::check_title;
    use crate::site_data::version::PRODUCTS;

    fn args() -> ReleasePrArgs {
        ReleasePrArgs {
            base: "main".to_owned(),
            author: "github-actions[bot]".to_owned(),
            head_ref: "release-please--branches--main".to_owned(),
            base_ref: "main".to_owned(),
            head_repo: "o/r".to_owned(),
            repo: "o/r".to_owned(),
        }
    }

    fn root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
    }

    fn json(file: &str) -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(root().join(file)).unwrap()).unwrap()
    }

    #[test]
    fn only_the_release_pull_request_of_a_bot_is_one() {
        let files = release_files(root()).unwrap();
        let changed: Vec<String> = files.iter().cloned().collect();
        assert!(is_release(&args(), &changed, &files));
        let app = ReleasePrArgs {
            author: "some-app[bot]".to_owned(),
            ..args()
        };
        assert!(is_release(&app, &changed, &files));
        for other in [
            ReleasePrArgs {
                author: "sam".to_owned(),
                ..args()
            },
            ReleasePrArgs {
                head_repo: "sam/r".to_owned(),
                ..args()
            },
            ReleasePrArgs {
                head_ref: "task/1-thing".to_owned(),
                ..args()
            },
            ReleasePrArgs {
                base_ref: "other".to_owned(),
                ..args()
            },
        ] {
            assert!(!is_release(&other, &changed, &files), "{other:?}");
        }
        let mut more = changed;
        more.push("xtask/src/main.rs".to_owned());
        assert!(!is_release(&args(), &more, &files));
        assert!(!is_release(&args(), &[], &files));
    }

    #[test]
    fn release_please_can_write_the_version_of_every_product() {
        let config = json(CONFIG);
        let manifest = json(MANIFEST);
        // `simple` writes a file of its own and touches no Cargo.toml and so no lock file.
        assert_eq!(config["release-type"], "simple");
        // `cargo xtask lint` refuses a file named CHANGELOG.md.
        assert_eq!(config["skip-changelog"], true);
        let packages = config["packages"].as_object().unwrap();
        assert_eq!(
            packages.keys().collect::<Vec<_>>(),
            manifest.as_object().unwrap().keys().collect::<Vec<_>>()
        );
        for (path, package) in packages {
            assert!(package.get("release-type").is_none(), "{path}");
            let file = format!("{path}/{}", package["version-file"].as_str().unwrap());
            // release-please does not create the file: it has to be there, and hold the version.
            let text = std::fs::read_to_string(root().join(&file)).unwrap();
            assert_eq!(text.trim(), manifest[path].as_str().unwrap(), "{file}");
        }
        // Every product of the site has its tags.
        for (.., start) in PRODUCTS {
            let component = start.strip_suffix("-v").unwrap();
            assert!(
                packages.values().any(|one| one["component"] == component),
                "{component}"
            );
        }
    }

    #[test]
    fn the_title_of_the_release_pull_request_passes_the_title_check() {
        let config = json(CONFIG);
        let pattern = config["group-pull-request-title-pattern"].as_str().unwrap();
        let areas = Areas::load(root()).unwrap();
        let scopes: Vec<&str> = areas.names().collect();
        assert_eq!(
            check_title(&pattern.replace("${branch}", "main"), &scopes),
            Ok(())
        );
    }
}
