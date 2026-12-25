// SPDX-License-Identifier: GPL-3.0-only

//! In which order mods run.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use nvsim_core::ModId;
use semver::{Version, VersionReq};

use crate::manifest::{Manifest, plain};

/// Why a mod has no place in the order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderProblem {
    /// A mod before it in the Profile has the same id.
    Twice,
    /// It needs a mod that is not in the Profile.
    Missing {
        /// The mod that is missing.
        needs: ModId,
        /// The version that is wanted of it.
        wanted: VersionReq,
    },
    /// It needs another version of a mod than the one in the Profile.
    WrongVersion {
        /// The mod it needs.
        needs: ModId,
        /// The version that is wanted of it.
        wanted: VersionReq,
        /// The version in the Profile.
        found: Version,
    },
    /// It changes the game and needs a mod that only shows something. In a session players may
    /// have different ones of those, so the game cannot depend on them (D31).
    DisplayMod {
        /// The mod that only shows something.
        needs: ModId,
    },
    /// It needs a mod that is refused itself.
    NotLoaded {
        /// The mod it needs.
        needs: ModId,
    },
    /// These mods need each other: each one the next, and the last one the first.
    Circle(Vec<ModId>),
}

impl fmt::Display for OrderProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Twice => f.write_str("another mod with this id comes before it"),
            Self::Missing { needs, wanted } => write!(
                f,
                "it needs the mod `{needs}` in version {}, which is not there",
                plain(wanted)
            ),
            Self::WrongVersion {
                needs,
                wanted,
                found,
            } => write!(
                f,
                "it needs the mod `{needs}` in version {}, and {found} is there",
                plain(wanted)
            ),
            Self::DisplayMod { needs } => write!(
                f,
                "it changes the game and needs `{needs}`, which only shows something and may be \
                 missing for another player"
            ),
            Self::NotLoaded { needs } => {
                write!(f, "it needs the mod `{needs}`, which was not loaded")
            }
            Self::Circle(circle) => {
                f.write_str("the mods need each other: ")?;
                for id in circle {
                    write!(f, "`{id}` needs ")?;
                }
                match circle.first() {
                    Some(first) => write!(f, "`{first}`"),
                    None => Ok(()),
                }
            }
        }
    }
}

/// The mods that can run, in their order, and why the others cannot. A mod is named by its place in
/// the list that [`order`] was given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Order {
    /// The mods in the order in which they run.
    pub mods: Vec<usize>,
    /// The mods that have no place, in the order of the Profile, each with every reason.
    pub refused: BTreeMap<usize, Vec<OrderProblem>>,
}

/// Puts mods in their order. `profile` holds them in the order of the Profile.
///
/// A mod comes after all mods that it needs. Apart from that the order of the Profile holds. Events,
/// hooks and commands follow the same order.
///
/// It is a function of the manifests alone, so a tool can refuse a Profile with it before the game
/// starts.
#[must_use]
pub fn order<'a>(profile: impl IntoIterator<Item = &'a Manifest>) -> Order {
    let profile: Vec<&Manifest> = profile.into_iter().collect();
    let mut order = Order::default();
    let mut places = BTreeMap::new();
    for (place, manifest) in profile.iter().enumerate() {
        if places.contains_key(&manifest.id) {
            order.refused.insert(place, vec![OrderProblem::Twice]);
        } else {
            places.insert(&manifest.id, place);
        }
    }
    for (place, manifest) in profile.iter().enumerate() {
        let problems = problems(manifest, |id| places.get(id).map(|place| profile[*place]));
        if !problems.is_empty() {
            order.refused.entry(place).or_default().extend(problems);
        }
    }

    let needs = |place: usize| {
        let ids = profile[place].depends.keys();
        ids.filter_map(|id| places.get(id).copied())
    };
    let mut waiting: Vec<usize> = (0..profile.len()).collect();
    waiting.retain(|place| !order.refused.contains_key(place));
    let mut done = BTreeSet::new();
    while let Some(first) = waiting.first().copied() {
        let ready = |place: &usize| needs(*place).all(|other| done.contains(&other));
        if let Some(at) = waiting.iter().position(ready) {
            let next = waiting.remove(at);
            order.mods.push(next);
            done.insert(next);
            continue;
        }
        let without = waiting.iter().enumerate().find_map(|(at, place)| {
            let refused = needs(*place).find(|other| order.refused.contains_key(other))?;
            Some((at, refused))
        });
        if let Some((at, refused)) = without {
            let needs = profile[refused].id.clone();
            let problem = OrderProblem::NotLoaded { needs };
            order.refused.insert(waiting.remove(at), vec![problem]);
            continue;
        }
        // Every mod that waits needs another one that waits, so following them comes round.
        let mut path = vec![first];
        let circle = loop {
            let last = path[path.len() - 1];
            let Some(next) = needs(last).find(|other| waiting.contains(other)) else {
                break &path[..];
            };
            if let Some(start) = path.iter().position(|place| *place == next) {
                break &path[start..];
            }
            path.push(next);
        };
        let ids: Vec<ModId> = circle
            .iter()
            .map(|place| profile[*place].id.clone())
            .collect();
        for place in circle {
            order
                .refused
                .insert(*place, vec![OrderProblem::Circle(ids.clone())]);
        }
        waiting.retain(|place| !circle.contains(place));
    }
    order
}

/// What is wrong with the mods that `manifest` needs, where `find` gives the one with an id.
fn problems<'a>(
    manifest: &Manifest,
    find: impl Fn(&ModId) -> Option<&'a Manifest>,
) -> Vec<OrderProblem> {
    let depends = manifest.depends.iter();
    let problems = depends.filter_map(|(needs, wanted)| {
        let (needs, wanted) = (needs.clone(), wanted.clone());
        let Some(other) = find(&needs) else {
            return Some(OrderProblem::Missing { needs, wanted });
        };
        if !wanted.matches(&other.version) {
            let found = other.version.clone();
            return Some(OrderProblem::WrongVersion {
                needs,
                wanted,
                found,
            });
        }
        let on_display = !manifest.only_shows() && other.only_shows();
        on_display.then_some(OrderProblem::DisplayMod { needs })
    });
    problems.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::parse_manifest;
    use crate::manifest::tests::with;

    /// A mod with this id, version and permission, which needs these mods.
    fn a_mod(id: &str, version: &str, permission: &str, needs: &[(&str, &str)]) -> Manifest {
        let needs = needs
            .iter()
            .map(|(id, wanted)| format!("{id} = \"{wanted}\"\n"));
        let more = format!(
            "permissions = [\"{permission}\"]\n[depends]\n{}",
            needs.collect::<String>()
        );
        let text = with(&more).replace("made-up-mod", id);
        parse_manifest(&text.replace("\"1.0.0\"", &format!("\"{version}\""))).unwrap()
    }

    /// A mod of version 1.0.0 that changes the game.
    fn needing(id: &str, needs: &[&str]) -> Manifest {
        let needs: Vec<_> = needs.iter().map(|id| (*id, "1.0")).collect();
        a_mod(id, "1.0.0", "world.write", &needs)
    }

    fn ids(profile: &[Manifest], order: &Order) -> Vec<String> {
        let ids = order
            .mods
            .iter()
            .map(|place| profile[*place].id.to_string());
        ids.collect()
    }

    /// The words for every refused mod, with its id in front.
    fn refused(profile: &[Manifest], order: &Order) -> Vec<String> {
        let refused = order.refused.iter().flat_map(|(place, problems)| {
            let id = &profile[*place].id;
            problems
                .iter()
                .map(move |problem| format!("{id}: {problem}"))
        });
        refused.collect()
    }

    #[test]
    fn a_mod_comes_after_what_it_needs_and_the_profile_settles_the_rest() {
        let profile = [
            needing("doors", &["library"]),
            needing("beds", &[]),
            needing("lamps", &["doors", "helpers"]),
            needing("helpers", &["library"]),
            needing("library", &[]),
            needing("anvils", &[]),
        ];
        let found = order(&profile);
        assert_eq!(
            ids(&profile, &found),
            ["beds", "library", "doors", "helpers", "lamps", "anvils"]
        );
        assert!(found.refused.is_empty());
    }

    #[test]
    fn the_names_of_mods_do_not_decide() {
        let profile = [
            needing("zebra", &[]),
            needing("ant", &[]),
            needing("mole", &[]),
        ];
        assert_eq!(ids(&profile, &order(&profile)), ["zebra", "ant", "mole"]);
    }

    #[test]
    fn a_missing_mod_and_a_wrong_version_are_refused_by_name() {
        let profile = [
            a_mod("old", "0.3.9", "world.write", &[]),
            needing("alone", &["nobody"]),
            a_mod(
                "both",
                "1.0.0",
                "world.write",
                &[("nobody", "2.1"), ("old", "0.4")],
            ),
            needing("behind", &["alone"]),
            needing("far-behind", &["behind"]),
            needing("free", &[]),
        ];
        let found = order(&profile);
        assert_eq!(ids(&profile, &found), ["old", "free"]);
        assert_eq!(
            refused(&profile, &found),
            [
                "alone: it needs the mod `nobody` in version 1.0, which is not there",
                "both: it needs the mod `nobody` in version 2.1, which is not there",
                "both: it needs the mod `old` in version 0.4, and 0.3.9 is there",
                "behind: it needs the mod `alone`, which was not loaded",
                "far-behind: it needs the mod `behind`, which was not loaded",
            ]
        );
    }

    #[test]
    fn a_circle_is_refused_with_its_mods_and_what_stands_behind_it_too() {
        let profile = [
            needing("behind", &["b"]),
            needing("a", &["b"]),
            needing("b", &["c"]),
            needing("c", &["a"]),
            needing("itself", &["itself"]),
            needing("free", &[]),
        ];
        let found = order(&profile);
        assert_eq!(ids(&profile, &found), ["free"]);
        let circle = "the mods need each other: `b` needs `c` needs `a` needs `b`";
        assert_eq!(
            refused(&profile, &found),
            [
                "behind: it needs the mod `b`, which was not loaded".to_owned(),
                format!("a: {circle}"),
                format!("b: {circle}"),
                format!("c: {circle}"),
                "itself: the mods need each other: `itself` needs `itself`".to_owned(),
            ]
        );
    }

    #[test]
    fn the_second_mod_with_an_id_is_refused_and_the_first_runs() {
        let profile = [
            needing("same", &[]),
            needing("same", &[]),
            needing("user", &["same"]),
        ];
        let found = order(&profile);
        assert_eq!(found.mods, [0, 2]);
        let words = "same: another mod with this id comes before it";
        assert_eq!(refused(&profile, &found), [words]);
    }

    #[test]
    fn a_mod_that_changes_the_game_cannot_need_one_that_only_shows() {
        let window = a_mod("window", "1.0.0", "ui.show", &[]);
        let needs = [("window", "1.0")];
        let changes = a_mod("changes", "1.0.0", "world.write", &needs);
        let other_window = a_mod("other-window", "1.0.0", "world.read", &needs);
        let profile = [window, changes, other_window];
        let found = order(&profile);
        assert_eq!(ids(&profile, &found), ["window", "other-window"]);
        let words = refused(&profile, &found);
        assert!(words[0].starts_with("changes: it changes the game and needs `window`"));
    }
}
