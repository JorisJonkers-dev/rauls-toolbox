// SPDX-License-Identifier: GPL-3.0-only

//! What the engine offers to code mods.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use nvdata_script::Function;
use nvsim_core::Permission;
use semver::{Version, VersionReq};

use crate::interface::Interface;
use crate::manifest::{Manifest, plain};
use crate::permission::{TEST, reads};
use crate::text::{list, shown};

/// A kind of event, a kind of row or a hook that mods can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offered {
    /// The name that a manifest writes.
    pub name: &'static str,
    /// The permission without which a mod does not get it.
    pub permission: Permission,
}

/// Something that a manifest asks for and this engine does not have, or not for this mod. As text it
/// is fit to be shown, whatever the manifest holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Misfit {
    /// The engine does not have the package, or in another version.
    Interface {
        /// The package.
        package: String,
        /// The version the mod was built for.
        wanted: VersionReq,
        /// The versions whose mods the engine runs, the oldest first. None when it has no such
        /// package.
        found: Vec<Version>,
    },
    /// The engine does not have this event, projection or hook.
    NotOffered {
        /// Which of the three.
        what: &'static str,
        /// The name.
        name: String,
    },
    /// An event, a projection or a hook needs a permission that the manifest does not list.
    NeedsPermission {
        /// Which of the three.
        what: &'static str,
        /// The name.
        name: String,
        /// The permission.
        permission: Permission,
    },
    /// The program is a test: it asks for [`TEST`], and here are no tests.
    IsATest,
}

impl fmt::Display for Misfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Interface {
                package,
                wanted,
                found,
            } => {
                let package = shown(package);
                match &found[..] {
                    [] => write!(f, "this engine has no interface `{package}`"),
                    found => write!(
                        f,
                        "the mod was built for version {} of `{package}`; this engine has {}",
                        plain(wanted),
                        list(found)
                    ),
                }
            }
            Self::NotOffered { what, name } => {
                write!(f, "this engine has no {what} `{}`", shown(name))
            }
            Self::NeedsPermission {
                what,
                name,
                permission,
            } => write!(
                f,
                "the {what} `{}` needs the permission `{permission}`, which `permissions` does not \
                 list",
                shown(name)
            ),
            Self::IsATest => write!(
                f,
                "it asks for `{TEST}`, so it is a test of a mod, and only a command for tests can run \
                 it"
            ),
        }
    }
}

/// Everything that this engine offers to code mods.
///
/// It exists so that a manifest is checked before the game starts, by the engine and by a tool
/// that only wants to say whether a mod fits. Whoever starts the host fills it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The packages of the interface, each with the versions whose mods run here, the oldest first.
    pub packages: BTreeMap<String, Vec<Version>>,
    /// The rows of the function table that have a body. A mod can call those that read, and those
    /// that write; one that does both is refused.
    pub rows: Vec<Function>,
    /// The kinds of events.
    pub events: Vec<Offered>,
    /// The kinds of rows.
    pub projections: Vec<Offered>,
    /// The hooks.
    pub hooks: Vec<Offered>,
    /// The functions of a program that tests a mod. Only a command that runs tests fills them in, and a
    /// program that asks for [`TEST`] is refused as long as there are none. They answer at once and can
    /// do anything ([`EngineRows::test`](crate::EngineRows::test)), so no game has any.
    ///
    /// An argument and a value of the type `any` can be everything that a mod can say, and `rest` can
    /// follow the arguments.
    pub tests: Vec<Function>,
}

impl Default for Offer {
    /// The interface of the SDK, and nothing that a mod could ask for.
    fn default() -> Self {
        let versions = Interface::ALL.map(Interface::version).to_vec();
        Self {
            packages: BTreeMap::from([(nvengine_modsdk::PACKAGE.to_owned(), versions)]),
            rows: Vec::new(),
            events: Vec::new(),
            projections: Vec::new(),
            hooks: Vec::new(),
            tests: Vec::new(),
        }
    }
}

impl Offer {
    /// What stands between this manifest and this engine: an interface that the engine does not
    /// have, a name that it does not know, a wish without its permission, and that it is a test.
    #[must_use]
    pub fn misfits(&self, manifest: &Manifest) -> Vec<Misfit> {
        let packages = manifest.requires.iter().filter_map(|(package, wanted)| {
            let found = self.packages.get(package).map_or(&[][..], Vec::as_slice);
            let fits = found.iter().any(|found| wanted.matches(found));
            (!fits).then(|| Misfit::Interface {
                package: package.clone(),
                wanted: wanted.clone(),
                found: found.to_vec(),
            })
        });
        let wishes = self.wishes(manifest).filter_map(|(what, name, offered)| {
            let name = name.clone();
            let Some(offered) = offered else {
                return Some(Misfit::NotOffered { what, name });
            };
            let permission = offered.permission;
            let asked = manifest.permissions.contains(&permission);
            (!asked).then_some(Misfit::NeedsPermission {
                what,
                name,
                permission,
            })
        });
        let is_a_test = manifest.permissions.contains(&TEST);
        let is_a_test = (is_a_test && self.tests.is_empty()).then_some(Misfit::IsATest);
        packages.chain(wishes).chain(is_a_test).collect()
    }

    /// The events, projections and hooks that a manifest names, with what the engine has for each.
    fn wishes<'a>(
        &'a self,
        manifest: &'a Manifest,
    ) -> impl Iterator<Item = (&'static str, &'a String, Option<&'a Offered>)> {
        let events = manifest.subscriptions.iter().map(|wish| &wish.kind);
        let projections = manifest.projections.iter().map(|wish| &wish.kind);
        (events.map(|name| ("event", &self.events, name)))
            .chain(projections.map(|name| ("projection", &self.projections, name)))
            .chain((manifest.hooks.iter()).map(|name| ("hook", &self.hooks, name)))
            .map(|(what, offered, name)| (what, name, offered.iter().find(|one| one.name == *name)))
    }

    /// The permissions behind everything that a mod gets to know: what it reads, and what its events,
    /// projections and hooks tell it.
    pub(crate) fn behind(&self, manifest: &Manifest) -> BTreeSet<Permission> {
        let told = self.wishes(manifest).filter_map(|(.., offered)| offered);
        let told = told.map(|offered| offered.permission);
        let read = manifest.permissions.iter().copied();
        let read = read.filter(|permission| reads(*permission));
        told.chain(read).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::parse_manifest;
    use crate::manifest::tests::with;
    use nvsim_core::Level;

    fn offer() -> Offer {
        let offered = |name, permission| vec![Offered { name, permission }];
        let read = Permission::new("world", Level::Read);
        Offer {
            events: offered("moved", read),
            projections: offered("references", read),
            hooks: offered("weight", Permission::new("actors", Level::Write)),
            ..Offer::default()
        }
    }

    fn problems(more: &str) -> Vec<String> {
        let manifest = parse_manifest(&with(more)).unwrap();
        let problems = offer().misfits(&manifest);
        problems.iter().map(ToString::to_string).collect()
    }

    const WISHES: &str = "hooks = [\"weight\"]\n[[subscription]]\nkind = \"moved\"\n\
                          [[projection]]\nkind = \"references\"\n";

    #[test]
    fn a_wish_with_its_permission_fits() {
        let permissions = "permissions = [\"world.read\", \"actors.write\"]\n";
        assert_eq!(problems(&format!("{permissions}{WISHES}")), [""; 0]);
    }

    #[test]
    fn events_projections_and_hooks_need_their_permission_like_everything_else() {
        assert_eq!(
            problems(&format!("permissions = [\"world.write\"]\n{WISHES}")),
            [
                "the event `moved` needs the permission `world.read`, which `permissions` does not list",
                "the projection `references` needs the permission `world.read`, which `permissions` \
                 does not list",
                "the hook `weight` needs the permission `actors.write`, which `permissions` does not list",
            ]
        );
    }

    #[test]
    fn a_name_that_the_engine_does_not_have_is_named() {
        assert_eq!(
            problems("hooks = [\"references\"]\n[[subscription]]\nkind = \"weight\"\n"),
            [
                "this engine has no event `weight`",
                "this engine has no hook `references`"
            ]
        );
    }

    #[test]
    fn a_test_fits_only_where_tests_run() {
        let manifest = parse_manifest(&with("permissions = [\"test.run\"]\n")).unwrap();
        let mut offer = offer();
        assert_eq!(offer.misfits(&manifest), [Misfit::IsATest]);
        let made_up = Function::new(
            "example",
            "MadeUp".to_owned(),
            nvdata_script::ValueType::Any,
            nvdata_script::Source::Synthetic,
            String::new(),
        );
        offer.tests.push(made_up);
        assert_eq!(offer.misfits(&manifest), []);
    }

    #[test]
    fn an_interface_package_has_to_be_there_in_a_version_that_fits() {
        let mut offer = offer();
        offer
            .packages
            .insert("made-up:one".to_owned(), vec![Version::new(1, 4, 2)]);
        let both = vec![Version::new(0, 2, 5), Version::new(0, 3, 1)];
        offer.packages.insert("made-up:zero".to_owned(), both);
        let fits = |package: &str, wanted: &str| {
            let text = with(&format!("[requires]\n\"{package}\" = \"{wanted}\"\n"));
            offer.misfits(&parse_manifest(&text).unwrap()).is_empty()
        };
        for (package, wanted, runs) in [
            ("made-up:one", "1.4", true),
            ("made-up:one", "1.2.7", true),
            ("made-up:one", "1.5", false),
            ("made-up:one", "2.0", false),
            ("made-up:zero", "0.3", true),
            ("made-up:zero", "0.2", true),
            // While the first number is 0, the second one has to be the same.
            ("made-up:zero", "0.1", false),
            ("made-up:zero", "0.4", false),
            ("made-up:none", "1.0", false),
        ] {
            assert_eq!(fits(package, wanted), runs, "{package} {wanted}");
        }
        let text = with("[requires]\n\"made-up:zero\" = \"0.1\"\n");
        let misfits = offer.misfits(&parse_manifest(&text).unwrap());
        assert_eq!(
            misfits[0].to_string(),
            "the mod was built for version 0.1 of `made-up:zero`; this engine has 0.2.5 and 0.3.1"
        );
    }
}
