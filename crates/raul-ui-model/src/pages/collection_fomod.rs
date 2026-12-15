// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The FOMOD choices a collection recommends for a Mod (ADR-0034), as the install dialog uses them: read from what
//! `raul modlist show --json` printed, laid over a page of the installer (the recommended options ticked, the locked
//! ones fixed with their reason, the options a locked one rules out disabled with the same reason), and compared with
//! what the person chose, so a Mod installed otherwise is marked "custom choices".
//!
//! Options and groups are matched by name, exactly or without regard to case, as the command line matches them. An
//! option the installer no longer has is never guessed: the page says so and the person chooses.

use crate::wizard::{FomodQuestion, GroupRule, OptionKind};
use serde_json::Value;
use std::collections::BTreeMap;

/// One recommended option.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecOption {
    /// Its name.
    pub name: String,
    /// What it does for the collection.
    pub why: Option<String>,
    /// The collection breaks without it.
    pub locked: bool,
    /// Why it is locked.
    pub reason: Option<String>,
}

/// The options recommended for one group.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecGroup {
    /// The question id, `step/group` (` #n` for a repeated pair).
    pub id: String,
    /// The group's name.
    pub group: String,
    /// The options.
    pub options: Vec<RecOption>,
}

/// What a collection recommends for one Mod's installer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Recommended {
    /// The collection author's word on the Mod.
    pub message: Option<String>,
    /// The groups, in the collection's order.
    pub groups: Vec<RecGroup>,
}

/// Which way the person goes from the prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Use {
    /// The recommended options; a page they cover fully is answered without showing it.
    #[default]
    Recommended,
    /// The installer's pages, with the recommended options ticked.
    Mine,
}

/// An option of a page that cannot be changed, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixed {
    /// The question id.
    pub id: String,
    /// The option.
    pub option: String,
    /// Why.
    pub reason: String,
    /// `false`: locked on. `true`: ruled out by a locked option, so off.
    pub conflict: bool,
}

/// A recommended option the page's group no longer has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stale {
    /// The group's name.
    pub group: String,
    /// The options it lacks.
    pub missing: Vec<String>,
}

/// How a page of the installer stands against the recommendation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PageRules {
    /// What to tick in each group the collection answers and the installer still matches.
    pub ticked: BTreeMap<String, Vec<String>>,
    /// The options that cannot be changed.
    pub fixed: Vec<Fixed>,
    /// The recommended options the page lacks.
    pub stale: Vec<Stale>,
    /// The groups of the page the collection does not answer.
    pub uncovered: Vec<String>,
}

impl PageRules {
    /// Whether the recommendation answers every group of the page, so "Use recommended" needs no question.
    pub fn complete(&self) -> bool {
        self.stale.is_empty() && self.uncovered.is_empty()
    }

    /// Why `option` of question `id` cannot be changed, and whether it is ruled out (else locked on).
    pub fn fixed(&self, id: &str, option: &str) -> Option<&Fixed> {
        self.fixed.iter().find(|f| f.id == id && f.option == option)
    }
}

fn same(a: &str, b: &str) -> bool {
    a == b || a.trim().eq_ignore_ascii_case(b.trim())
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|s| !s.trim().is_empty())
}

/// The recommendation of one Mod's `fomod` table (as `raul modlist show --json` prints it).
pub fn recommended_of(fomod: &Value) -> Recommended {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let groups = fomod
        .get("choices")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |a| {
            a.iter()
                .map(|c| {
                    let step = text(c, "step").unwrap_or_default();
                    let group = text(c, "group").unwrap_or_default();
                    let base = format!("{step}/{group}");
                    let n = seen.entry(base.clone()).or_insert(0);
                    *n += 1;
                    let id = if *n == 1 {
                        base
                    } else {
                        format!("{base} #{n}")
                    };
                    let options =
                        c.get("options")
                            .and_then(Value::as_array)
                            .map_or_else(Vec::new, |o| {
                                o.iter()
                                    .map(|o| RecOption {
                                        name: text(o, "name").unwrap_or_default(),
                                        why: text(o, "why"),
                                        locked: o.get("locked").and_then(Value::as_bool)
                                            == Some(true),
                                        reason: text(o, "reason"),
                                    })
                                    .collect()
                            });
                    RecGroup { id, group, options }
                })
                .collect()
        });
    Recommended {
        message: text(fomod, "message"),
        groups,
    }
}

/// The recommendation of each Mod of a list that has one, by Mod id, from what `raul modlist show --json` printed.
pub fn parse_choices(stdout: &str) -> BTreeMap<String, Recommended> {
    let Ok(v) = serde_json::from_str::<Value>(stdout.trim()) else {
        return BTreeMap::new();
    };
    v.get("mods")
        .and_then(Value::as_array)
        .map_or_else(BTreeMap::new, |mods| {
            mods.iter()
                .filter_map(|m| Some((text(m, "id")?, recommended_of(m.get("fomod")?))))
                .collect()
        })
}

/// The ids of the Mods `raul modlist plan --json` says were installed with choices the collection does not recommend.
pub fn parse_custom(stdout: &str) -> Vec<String> {
    serde_json::from_str::<Value>(stdout.trim())
        .ok()
        .and_then(|v| v.get("custom_choices").cloned())
        .and_then(|c| serde_json::from_value(c).ok())
        .unwrap_or_default()
}

impl Recommended {
    /// The recommended answers by question id.
    pub fn answers(&self) -> BTreeMap<String, Vec<String>> {
        self.groups
            .iter()
            .map(|g| {
                (
                    g.id.clone(),
                    g.options.iter().map(|o| o.name.clone()).collect(),
                )
            })
            .collect()
    }

    /// The group recommended for question `id`.
    pub fn group(&self, id: &str) -> Option<&RecGroup> {
        self.groups
            .iter()
            .find(|g| g.id == id)
            .or_else(|| self.groups.iter().find(|g| same(&g.id, id)))
    }

    /// The recommendation laid over one page of the installer.
    pub fn page(&self, questions: &[FomodQuestion]) -> PageRules {
        let mut rules = PageRules::default();
        for q in questions {
            let Some(g) = self.group(&q.id) else {
                rules.uncovered.push(q.id.clone());
                continue;
            };
            let usable = |name: &str| {
                q.options
                    .iter()
                    .find(|o| same(&o.name, name))
                    .filter(|o| o.kind != Some(OptionKind::NotUsable))
            };
            let mut ticked = Vec::new();
            let mut missing = Vec::new();
            for o in &g.options {
                match usable(&o.name) {
                    Some(hit) => {
                        ticked.push(hit.name.clone());
                        if o.locked {
                            let reason = o.reason.clone().unwrap_or_default();
                            rules.fixed.push(Fixed {
                                id: q.id.clone(),
                                option: hit.name.clone(),
                                reason: reason.clone(),
                                conflict: false,
                            });
                            if matches!(
                                q.rule,
                                GroupRule::SelectExactlyOne | GroupRule::SelectAtMostOne
                            ) {
                                for other in q.options.iter().filter(|x| x.name != hit.name) {
                                    rules.fixed.push(Fixed {
                                        id: q.id.clone(),
                                        option: other.name.clone(),
                                        reason: reason.clone(),
                                        conflict: true,
                                    });
                                }
                            }
                        }
                    }
                    None => missing.push(o.name.clone()),
                }
            }
            if missing.is_empty() {
                rules.ticked.insert(q.id.clone(), ticked);
            } else {
                rules.stale.push(Stale {
                    group: q.group.clone(),
                    missing,
                });
                // What still matches is ticked; the person completes the group.
                rules.ticked.insert(q.id.clone(), ticked);
            }
        }
        rules
    }

    /// Whether `answers` leave the recommended set in a group the collection answers (order and case aside).
    pub fn is_custom(&self, answers: &BTreeMap<String, Vec<String>>) -> bool {
        let norm = |v: &[String]| {
            let mut v: Vec<String> = v.iter().map(|s| s.trim().to_lowercase()).collect();
            v.sort();
            v
        };
        self.groups.iter().any(|g| {
            let want: Vec<String> = g.options.iter().map(|o| o.name.clone()).collect();
            answers
                .iter()
                .find(|(k, _)| same(k, &g.id))
                .is_some_and(|(_, given)| norm(given) != norm(&want))
        })
    }

    /// Each recommended option with its explainer and lock, as `(group, option, why, locked reason)`.
    pub fn explainers(&self) -> Vec<(String, String, Option<String>, Option<String>)> {
        self.groups
            .iter()
            .flat_map(|g| {
                g.options.iter().map(|o| {
                    (
                        g.group.clone(),
                        o.name.clone(),
                        o.why.clone(),
                        o.locked.then(|| o.reason.clone().unwrap_or_default()),
                    )
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wizard::FomodOption;

    const SHOW: &str = r#"{"id":"tiny","mods":[
      {"id":"alpha","name":"Alpha","fomod":{"message":"Keep these.","choices":[
        {"step":"Textures","group":"Size","options":[{"name":"2K","why":"Matches the LOD.","locked":true,"reason":"The LOD uses them."}]},
        {"step":"Extras","group":"Bits","options":[{"name":"Patch"},{"name":"Glow"}]}]}},
      {"id":"beta","name":"Beta"}]}"#;

    fn q(id: &str, rule: GroupRule, options: &[&str]) -> FomodQuestion {
        FomodQuestion {
            id: id.into(),
            step: id.split('/').next().unwrap().into(),
            group: id.rsplit('/').next().unwrap().into(),
            rule,
            min: 0,
            max: options.len(),
            options: options
                .iter()
                .map(|n| FomodOption {
                    name: (*n).into(),
                    description: String::new(),
                    kind: None,
                })
                .collect(),
        }
    }

    #[test]
    fn the_choices_of_each_mod_are_read_from_the_list() {
        let all = parse_choices(SHOW);
        assert_eq!(all.len(), 1, "a Mod with no installer has none");
        let a = &all["alpha"];
        assert_eq!(a.message.as_deref(), Some("Keep these."));
        assert_eq!(a.groups[0].id, "Textures/Size");
        assert!(a.groups[0].options[0].locked);
        assert_eq!(a.answers()["Extras/Bits"], ["Patch", "Glow"]);
        let ex = a.explainers();
        assert_eq!(ex[0].2.as_deref(), Some("Matches the LOD."));
        assert_eq!(ex[0].3.as_deref(), Some("The LOD uses them."));
        assert!(parse_choices("not json").is_empty());
    }

    #[test]
    fn a_page_ticks_the_recommended_options_and_fixes_the_locked_one_and_its_rivals() {
        let a = &parse_choices(SHOW)["alpha"];
        let rules = a.page(&[q(
            "Textures/Size",
            GroupRule::SelectExactlyOne,
            &["4K", "2k"],
        )]);
        assert!(rules.complete());
        assert_eq!(
            rules.ticked["Textures/Size"],
            ["2k"],
            "the installer's spelling"
        );
        let locked = rules.fixed("Textures/Size", "2k").unwrap();
        assert!(!locked.conflict);
        let rival = rules.fixed("Textures/Size", "4K").unwrap();
        assert!(rival.conflict);
        assert_eq!(rival.reason, "The LOD uses them.");
    }

    #[test]
    fn a_missing_option_or_a_new_group_leaves_the_page_to_the_person() {
        let a = &parse_choices(SHOW)["alpha"];
        let rules = a.page(&[
            q("Extras/Bits", GroupRule::SelectAny, &["Patch", "Glow v2"]),
            q("Extras/Sounds", GroupRule::SelectAny, &["Loud"]),
        ]);
        assert!(!rules.complete());
        assert_eq!(
            rules.stale,
            [Stale {
                group: "Bits".into(),
                missing: vec!["Glow".into()]
            }]
        );
        assert_eq!(rules.uncovered, ["Extras/Sounds"]);
        assert_eq!(rules.ticked["Extras/Bits"], ["Patch"]);
    }

    #[test]
    fn other_answers_are_custom_and_the_plan_names_the_custom_mods() {
        let a = &parse_choices(SHOW)["alpha"];
        let mut answers = a.answers();
        assert!(!a.is_custom(&answers));
        answers.insert("Extras/Bits".into(), vec!["Patch".into()]);
        assert!(a.is_custom(&answers));
        assert_eq!(
            parse_custom(r#"{"items":[],"custom_choices":["alpha"]}"#),
            ["alpha"]
        );
        assert!(parse_custom(r#"{"items":[]}"#).is_empty());
    }
}
