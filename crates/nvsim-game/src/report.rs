// SPDX-License-Identifier: GPL-3.0-only

//! What a load says.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::{FormKey, LoadOrder, PluginKey};
use nvsim_core::FormKind;
use nvsim_save::{SaveFile, SectionId};

/// What was not as the save was left when it was loaded, for the load screen and the run log. Nothing that it names is
/// lost: all of it is in every later save.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoadReport {
    /// The plugins that the save was made with and that are not there now, each with the number of its forms that the
    /// save has something about. That sleeps until the plugin is back.
    ///
    /// The state of a form that its plugin no longer has sleeps too. It is not counted, because nothing is missing.
    pub missing: BTreeMap<PluginKey, usize>,
    /// The sections that no part of this program knows.
    pub unknown: Vec<SectionId>,
    /// The sections that were damaged and that this load went on without. Their parts start from what the plugins say.
    pub left_out: Vec<SectionId>,
    /// The sections that an older program wrote, each with the version that it had.
    pub brought_up: BTreeMap<SectionId, u32>,
    /// The forms that play changed and that their plugins have changed too since the save was made, in the order of
    /// the forms. The changes of play stay in force. The next save knows what the plugins say now, so this is told once
    /// for every update.
    pub outdated: Vec<FormKey>,
    /// The kinds of form that no part of this program can change and that play changed. Those changes sleep.
    pub unread: BTreeSet<FormKind>,
}

impl LoadReport {
    /// Whether everything was as the save was left.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// One line for everything in it. It names plugins, sections and ids, and nothing that a record says.
    pub fn lines(&self) -> impl Iterator<Item = String> {
        let missing = self.missing.iter().map(|(plugin, forms)| match forms {
            0 => format!("{plugin} is missing, and nothing in the save needs it"),
            _ => format!(
                "{plugin} is missing: what the save has about {forms} of its forms sleeps until it is back"
            ),
        });
        let unknown = self.unknown.iter().map(|id| {
            format!("no part of this program knows the section `{id}`, which is kept as it is")
        });
        let brought_up = self.brought_up.iter().map(|(id, version)| {
            format!("the section `{id}` was brought up from version {version}")
        });
        let left_out = self.left_out.iter().map(|id| {
            format!(
                "the section `{id}` is damaged: the game goes on without it, and its bytes are kept"
            )
        });
        let outdated = self.outdated.iter().map(|form| {
            format!(
                "{form} was changed in play, and its plugin has another one now: the change of play stays"
            )
        });
        let unread = self.unread.iter().map(|kind| {
            format!(
                "no part of this program can read what play changed of the {kind} forms, which is kept as it is"
            )
        });
        let lines = left_out.chain(missing).chain(unknown).chain(unread);
        lines.chain(outdated).chain(brought_up)
    }

    /// Notes the plugins that are missing: those that the save names, and those of the forms in `asleep`.
    pub(crate) fn note_missing(
        &mut self,
        save: &SaveFile,
        asleep: &BTreeSet<FormKey>,
        order: &LoadOrder,
    ) {
        let there: BTreeSet<&PluginKey> = order.iter().collect();
        let gone = |plugin: &&PluginKey| !there.contains(*plugin);
        for plugin in save.header.plugins.iter().filter(gone) {
            self.missing.entry(plugin.clone()).or_default();
        }
        for plugin in asleep.iter().map(|form| &form.plugin).filter(gone) {
            *self.missing.entry(plugin.clone()).or_default() += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Simulation;
    use crate::testing::{lab, room, simulation};
    use nvsim_save::Section;
    use nvsim_testkit::{Plugin, Plugins, id, object, placed};

    const BASE: Plugin<'_> = ("Base.esm", &[], &[]);

    /// A game with these plugins after the load of a save, with what the load said.
    fn loaded(plugins: &[Plugin<'_>], save: &SaveFile) -> (Simulation, LoadReport) {
        let mut simulation = simulation(&Plugins::new(plugins));
        let report = simulation.load(save.clone()).unwrap();
        (simulation, report)
    }

    fn missing(report: &LoadReport) -> Vec<(String, usize)> {
        let missing = report.missing.iter();
        missing
            .map(|(plugin, forms)| (plugin.to_string(), *forms))
            .collect()
    }

    #[test]
    fn a_load_names_the_plugins_that_are_gone_and_counts_what_sleeps() {
        let room = [room()];
        let base = ("Base.esm", &[][..], &room[..]);
        let lamps = [
            object(8),
            placed(0x20, 7, [2.0; 3]),
            placed(0x21, 7, [2.0; 3]),
        ];
        let lamps = ("Lamps.esp", &[][..], &lamps[..]);
        let rugs = ("Rugs.esp", &[][..], &[placed(0x20, 7, [2.0; 3])][..]);
        let mut whole = simulation(&Plugins::new(&[base, lamps, rugs]));
        // Both lamps are moved, one of them twice, and two more are made. That is the object and two references.
        for (seq, command) in (1..).zip([
            lab::moved(id(1, 0x20), [3.0; 3]),
            lab::moved(id(1, 0x20), [4.0; 3]),
            lab::moved(id(1, 0x21), [3.0; 3]),
            lab::made(id(1, 8), [5.0; 3]),
            lab::made(id(1, 8), [6.0; 3]),
        ]) {
            lab::send(&mut whole, seq, command);
        }
        whole.sim_mut().run(1, |_| ());
        let save = whole.save().unwrap();
        let (_, report) = loaded(&[rugs, lamps, base], &save);
        assert!(report.is_empty(), "{report:?}");
        assert_eq!(report.lines().count(), 0);

        // Without both, twice in a row. The second save was made without them, and one of them is in no need of it.
        let (without, report) = loaded(&[base], &save);
        let (three, none) = (("Lamps.esp".to_owned(), 3), ("Rugs.esp".to_owned(), 0));
        assert_eq!(missing(&report), [three.clone(), none]);
        let lines: Vec<_> = report.lines().collect();
        let expected = [
            "Lamps.esp is missing: what the save has about 3 of its forms sleeps until it is back",
            "Rugs.esp is missing, and nothing in the save needs it",
        ];
        assert_eq!(lines, expected);
        let save = without.save().unwrap();
        let (_, report) = loaded(&[base], &save);
        assert_eq!(missing(&report), [three]);
        assert!(loaded(&[base, lamps], &save).1.is_empty());
    }

    #[test]
    fn a_form_that_its_plugin_no_longer_has_does_not_make_the_plugin_missing() {
        let lamps = |records| ("Lamps.esp", &[][..], records);
        let two = [placed(0x20, 7, [2.0; 3]), placed(0x21, 7, [2.0; 3])];
        let mut whole = simulation(&Plugins::new(&[lamps(&two[..])]));
        lab::send(&mut whole, 1, lab::moved(id(0, 0x21), [3.0; 3]));
        whole.sim_mut().run(1, |_| ());
        let (_, report) = loaded(&[lamps(&two[..1])], &whole.save().unwrap());
        assert!(report.is_empty(), "{report:?}");
    }

    #[test]
    fn a_load_names_the_sections_that_nobody_knows() {
        let mut save = simulation(&Plugins::new(&[BASE])).save().unwrap();
        for name in ["weather", "alchemy"] {
            save.insert(Section::new(SectionId::new(name), 9, b"rain".to_vec()));
        }
        let (game, report) = loaded(&[BASE], &save);
        let names = ["alchemy", "weather"].map(SectionId::new);
        assert_eq!(report.unknown, names);
        let said = "no part of this program knows the section `alchemy`, which is kept as it is";
        assert_eq!(report.lines().next().unwrap(), said);
        // They are there in the next save, so the next load names them again.
        assert_eq!(loaded(&[BASE], &game.save().unwrap()).1, report);
    }
}
