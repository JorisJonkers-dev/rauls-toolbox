// SPDX-License-Identifier: GPL-3.0-only

//! [`Idles`]: which animation the files give somebody who sits or lies.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_conditions::{Condition, Doubt, Operand};
use nvsim_core::Forms;

use crate::forms::idle::Idle;

/// The functions `GetSleeping` and `GetSitting`: `[documented]`, the table of the functions on the page about conditions
/// (`CTDA`) of the fopdoc wiki, <https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html>.
const ON_FURNITURE: [u16; 2] = [49, 159];

/// Whether this holds for nobody who is on his feet: both functions give 0 for him.
fn asks_for_furniture(condition: &Condition) -> bool {
    let is_so_on_foot = match condition.value {
        Operand::Number(number) => condition.comparison.holds(0.0, number),
        Operand::Global(_) => true,
    };
    ON_FURNITURE.contains(&condition.function) && !is_so_on_foot
}

/// An animation that somebody could have had, and of which nobody can say whether he has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoseLeftOut {
    /// The animation, or the group.
    pub idle: FormId,
    /// Why nobody can say.
    pub doubt: Doubt,
}

/// The tree of the animations that people play by themselves: claims C1 to C5 of `specs/actors/idles-of-a-person.md`.
///
/// It is not the whole one yet: only the groups at the top that ask for somebody who sits or lies. Others ask that somebody does
/// not, such as a salute.
#[derive(Debug, Default)]
pub struct Idles {
    /// Those at the top.
    top: Vec<FormId>,
    /// What is in every group, in the order of the group.
    inside: BTreeMap<FormId, Vec<FormId>>,
}

impl Idles {
    /// The tree of these plugins.
    #[must_use]
    pub fn of(forms: Forms<'_>) -> Self {
        let mut top = Vec::new();
        let mut inside: BTreeMap<FormId, Vec<(FormId, Option<FormId>)>> = BTreeMap::new();
        for id in forms.ids_of::<Idle>() {
            let Some(idle) = forms.get::<Idle>(id) else {
                continue;
            };
            match idle.parent {
                Some(parent) => inside.entry(parent).or_default().push((id, idle.previous)),
                None if idle.conditions.iter().any(asks_for_furniture) => top.push(id),
                None => {}
            }
        }
        let inside = inside.into_iter();
        Self {
            top,
            inside: inside.map(|(id, all)| (id, in_order(&all))).collect(),
        }
    }

    /// The first animation that somebody can play now, with its file. `holds` says it for the conditions of one record.
    ///
    /// One of which nobody can say it is not played, and stands in `left_out`: something that comes later is better than
    /// nothing, and can be told apart from it.
    pub fn pick(
        &self,
        forms: Forms<'_>,
        mut holds: impl FnMut(&[Condition]) -> Result<bool, Doubt>,
        left_out: &mut Vec<PoseLeftOut>,
    ) -> Option<(FormId, Arc<str>)> {
        // The next one is at the end. Every record is in one group at most, so none comes twice.
        let mut waiting: Vec<_> = self.top.iter().rev().copied().collect();
        while let Some(id) = waiting.pop() {
            let Some(idle) = forms.get::<Idle>(id) else {
                continue;
            };
            match holds(&idle.conditions) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(doubt) => {
                    left_out.push(PoseLeftOut { idle: id, doubt });
                    continue;
                }
            }
            if let Some(file) = &idle.file {
                return Some((id, Arc::clone(file)));
            }
            let inside = self.inside.get(&id).into_iter().flatten();
            waiting.extend(inside.rev().copied());
        }
        None
    }

    /// The file of every animation that somebody can ever play by this tree, for whoever reads them before he does.
    #[must_use]
    pub fn files(&self, forms: Forms<'_>) -> BTreeSet<Arc<str>> {
        let mut files = BTreeSet::new();
        let mut waiting = self.top.clone();
        while let Some(id) = waiting.pop() {
            files.extend(forms.get::<Idle>(id).and_then(|idle| idle.file.clone()));
            waiting.extend(self.inside.get(&id).into_iter().flatten());
        }
        files
    }
}

/// The animations of a group, each behind the one that it names. Several can name the same one, or none, when several
/// plugins add to a group: then the last one of the load order comes first, with all that follow it. One that names
/// something else is at the end.
fn in_order(group: &[(FormId, Option<FormId>)]) -> Vec<FormId> {
    let mut after: BTreeMap<Option<FormId>, Vec<FormId>> = BTreeMap::new();
    for (id, previous) in group {
        after.entry(*previous).or_default().push(*id);
    }
    let mut order = Vec::with_capacity(group.len());
    let mut waiting = after.remove(&None).unwrap_or_default();
    while let Some(id) = waiting.pop() {
        order.push(id);
        waiting.extend(after.remove(&Some(id)).unwrap_or_default());
    }
    order.extend(after.into_values().flatten());
    order
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_conditions::Unanswered;
    use nvsim_core::FormTable;
    use nvsim_testkit::id;

    use super::*;
    use crate::made::cells::{plugins, table};
    use crate::made::people::{condition, idle};

    /// The two functions, and one that nobody can answer.
    const SITS: u16 = 159;
    const LIES: u16 = 49;
    const UNKNOWN: u16 = 200;

    fn game(records: &[RecordSpec]) -> FormTable {
        table(&plugins(Vec::new(), records), crate::forms::register)
    }

    /// What somebody plays for whom these functions give 1, and what was left out.
    fn picked(table: &FormTable, yes: &[u16]) -> (Option<(u32, String)>, Vec<u32>) {
        let forms = Forms::new(table);
        let holds = |conditions: &[Condition]| {
            for (place, condition) in (1..).zip(conditions) {
                let function = condition.function;
                if function == UNKNOWN {
                    let why = Unanswered::UnknownFunction;
                    return Err(Doubt {
                        place,
                        function,
                        why,
                    });
                }
                if !yes.contains(&function) {
                    return Ok(false);
                }
            }
            Ok(true)
        };
        let mut left_out = Vec::new();
        let picked = Idles::of(forms).pick(forms, holds, &mut left_out);
        let picked = picked.map(|(id, file)| (id.local().get(), file.to_string()));
        let left_out = left_out.iter().map(|it| it.idle.local().get());
        (picked, left_out.collect())
    }

    fn asks(record: RecordSpec, function: u16) -> RecordSpec {
        record.sub(b"CTDA", &condition(function, 1.0))
    }

    #[test]
    fn c4_the_first_animation_whose_groups_and_conditions_hold_is_played() {
        let game = game(&[
            asks(idle(0x10, None, None, "made"), SITS),
            // A group that holds and has nothing in it, and one that has.
            idle(0x11, Some(0x10), None, "made"),
            idle(0x12, Some(0x10), Some(0x11), "made"),
            asks(idle(0x13, Some(0x12), None, "made\\gun.kf"), LIES),
            idle(0x14, Some(0x12), Some(0x13), "made\\Chair.KF"),
            idle(0x15, Some(0x12), Some(0x14), "made\\late.kf"),
        ]);
        let chair = (0x14, "meshes\\made\\Chair.KF".to_owned());
        assert_eq!(picked(&game, &[SITS]), (Some(chair), vec![]));
        let gun = (0x13, "meshes\\made\\gun.kf".to_owned());
        assert_eq!(picked(&game, &[SITS, LIES]), (Some(gun), vec![]));
        assert_eq!(picked(&game, &[LIES]), (None, vec![]));
        let forms = Forms::new(&game);
        let files = Idles::of(forms).files(forms);
        let files: Vec<_> = files.iter().map(|file| &file[12..]).collect();
        assert_eq!(files, ["Chair.KF", "gun.kf", "late.kf"]);
    }

    #[test]
    fn what_nobody_can_answer_is_not_played_and_named() {
        let game = game(&[
            asks(idle(0x10, None, None, "made"), SITS),
            asks(idle(0x11, Some(0x10), None, "made"), UNKNOWN),
            idle(0x12, Some(0x11), None, "made\\never.kf"),
            idle(0x13, Some(0x10), Some(0x11), "made\\chair.kf"),
        ]);
        let chair = (0x13, "meshes\\made\\chair.kf".to_owned());
        assert_eq!(picked(&game, &[SITS]), (Some(chair), vec![0x11]));
    }

    #[test]
    fn an_animation_that_does_not_ask_for_furniture_is_none_for_it() {
        let game = game(&[
            asks(idle(0x10, None, None, "made\\dance.kf"), 7),
            idle(0x11, None, None, "made\\wave.kf"),
            // One for whoever is not on a seat already. The upper three bits of the first byte say how it is compared.
            idle(0x12, None, None, "made\\salute.kf").sub(b"CTDA", &{
                let mut is_not = condition(SITS, 3.0);
                is_not[0] = 1 << 5;
                is_not
            }),
        ]);
        let forms = Forms::new(&game);
        assert_eq!(Idles::of(forms).files(forms).len(), 0);
        assert_eq!(picked(&game, &[SITS, 7]), (None, vec![]));
    }

    #[test]
    fn c3_a_group_goes_by_what_comes_before_and_the_last_plugin_first() {
        // The fourth was put to the front later, and the fifth names something of another group.
        let group = [(1, 0), (2, 3), (3, 1), (4, 0), (5, 9)];
        let order = |group: &[(u32, u32)]| {
            let named = |local| (local > 0).then(|| id(0, local));
            let group = group
                .iter()
                .map(|(own, before)| (id(0, *own), named(*before)));
            let order = in_order(&group.collect::<Vec<_>>());
            order.iter().map(|it| it.local().get()).collect::<Vec<_>>()
        };
        assert_eq!(order(&group), [4, 1, 3, 2, 5]);
        // Two that name each other end it too.
        assert_eq!(order(&[(1, 2), (2, 1)]).len(), 2);
    }
}
