// SPDX-License-Identifier: GPL-3.0-only

//! Works out what a save holds, beside the game that goes on.

use std::num::NonZeroU32;
use std::sync::Arc;

use nvdata_resolve::LoadOrder;
use nvsim_core::{FormTable, Overrides, RestoredOverrides, Start, Stores};
use nvsim_save::{Damage, Part, SaveError, SaveFile, SaveSection as _, SectionId, SessionKeys};
use nvsim_time::FirstDay;
use nvsim_time::stores::rate::{rate_in, take_rate};

use super::{Changed, Core, put_changed};
use crate::ground::Index;
use crate::parts::{Kept, Met};
use crate::reads::Still;
use crate::simulation::first_stores;
use crate::{GameRules, LoadReport};

/// Turns a save into the state of a game with the same plugins.
///
/// It exists because that takes more than a second in a large game. It holds nothing of the game that runs, so another thread
/// can do it while that one goes on, and then [`Simulation::take_up`](crate::Simulation::take_up) puts the state in its place.
#[derive(Debug)]
pub struct Loader {
    pub(crate) order: LoadOrder,
    pub(crate) table: Arc<FormTable>,
    /// The day on which a new game begins here. One that is loaded began on that of its save.
    pub(crate) first_day: FirstDay,
    /// The rules in which the games differ. One that is loaded goes on with these.
    pub(crate) rules: GameRules,
    /// For every domain the function that fills its stores, for a load.
    pub(crate) stores: Vec<fn(&mut Start<'_>)>,
    /// What every domain keeps in a save.
    pub(crate) sections: Vec<Kept>,
}

/// The state of a save, for a game with the plugins of the [`Loader`] that made it.
#[derive(Debug)]
pub struct Loaded {
    /// What has no place now, as sections. Its header is still that of the save.
    pub(super) save: SaveFile,
    pub(super) core: Core,
    pub(super) stores: Stores,
    /// Who is where in these stores.
    pub(super) index: Index,
    /// How many ticks a second has after the next load.
    pub(super) chosen: NonZeroU32,
    pub(super) report: LoadReport,
}

impl Loader {
    /// Works out the state of a save, also when some of the sections `without` are damaged. See
    /// [`Simulation::load_without`](crate::Simulation::load_without), which does this and goes on from it.
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] with the part that is damaged, newer than this program or missing.
    pub fn load_without(&self, save: SaveFile, without: &[SectionId]) -> Result<Loaded, SaveError> {
        self.read(save, without, true)
    }

    /// With `free` it is a load of the player: the ids that nothing names any more are for new forms, and the domains do
    /// what they do at a load.
    pub(super) fn read(
        &self,
        mut save: SaveFile,
        without: &[SectionId],
        free: bool,
    ) -> Result<Loaded, SaveError> {
        let keys = SessionKeys::new(&self.order);
        let may_lack = |id: &SectionId| without.contains(id) && self.can_load_without(id);
        let mut report = LoadReport::default();
        // What was left out when the file was read, or by a program that did not know the part, and that was not played
        // since.
        for damaged in save.left_out()? {
            let id = damaged.owner();
            if save.section(id).is_some() || report.left_out.contains(id) {
                continue;
            }
            if may_lack(id) {
                report.left_out.push(id.clone());
            } else if self.version_of(id).is_some() {
                return Err(SaveError::Damaged {
                    part: Part::Section(id.clone()),
                    damage: damaged.damage(),
                });
            }
        }
        for section in save.sections() {
            let (id, version) = (section.owner(), section.version());
            match self.version_of(id) {
                Some(current) if version < current => {
                    report.brought_up.insert(id.clone(), version);
                }
                None if *id != SectionId::DAMAGED => report.unknown.push(id.clone()),
                _ => {}
            }
        }
        let mut met = Met::default();
        let core = save.get_noting::<Core>(&keys, &mut met.named)?;
        let core = core.ok_or(SaveError::Damaged {
            part: Part::Section(Core::ID),
            damage: Damage::Missing,
        })?;
        // First of all, so that the domains start from the forms with which the save was made.
        let mut changed = match self.load_changed(&mut save, keys, &mut met) {
            Err(SaveError::Damaged { .. }) if may_lack(&Changed::ID) => {
                save.leave_out(&Changed::ID)?;
                report.brought_up.remove(&Changed::ID);
                report.left_out.push(Changed::ID);
                RestoredOverrides::default()
            }
            loaded => loaded?,
        };
        report.outdated = std::mem::take(&mut changed.outdated);
        report.unread = std::mem::take(&mut changed.unread);
        let mut stores = self.first_stores(&changed.overrides);
        for section in &self.sections {
            match (section.load)(&mut save, &mut stores, &keys, &mut met) {
                Err(SaveError::Damaged { .. }) if may_lack(&section.id) => {
                    save.leave_out(&section.id)?;
                    report.brought_up.remove(&section.id);
                    report.left_out.push(section.id.clone());
                }
                loaded => loaded?,
            }
        }
        let chosen = core.per_second();
        if free {
            // The player chooses it for the next load. Whoever joins goes on at the one that the others have.
            take_rate(&mut stores, chosen);
            let all = self.sections.iter().filter_map(|section| section.on_load);
            all.for_each(|on_load| on_load(&mut stores));
        }
        // The loop counts at the rate of the clock, which is the chosen one after a load.
        let mut core = core.with_per_second(rate_in(&stores).per_second());
        // What nobody here can read could name any form, so none is freed then.
        let read = report.unknown.is_empty() && report.unread.is_empty();
        if free && read && save.section(&SectionId::DAMAGED).is_none() {
            core.free_all_but(&met.named);
        }
        report.note_missing(&save, &met.asleep, &self.order);
        let tick = core.tick();
        let index = Index::of(&Still {
            stores: &stores,
            tick,
        });
        Ok(Loaded {
            save,
            core,
            stores,
            index,
            chosen,
            report,
        })
    }

    /// See [`Simulation::can_load_without`](crate::Simulation::can_load_without).
    pub(super) fn can_load_without(&self, id: &SectionId) -> bool {
        self.owned(id)
            .is_none_or(|(_, can_start_empty)| can_start_empty)
    }

    /// The version of the section that this program writes, when a part of it owns the section.
    fn version_of(&self, id: &SectionId) -> Option<u32> {
        self.owned(id).map(|(version, _)| version)
    }

    /// The version of a section that some part of this program owns, and whether the part can start empty.
    fn owned(&self, id: &SectionId) -> Option<(u32, bool)> {
        if *id == Core::ID {
            return Some((Core::VERSION, Core::CAN_START_EMPTY));
        }
        if *id == Changed::ID {
            return Some((Changed::VERSION, Changed::CAN_START_EMPTY));
        }
        let section = self.sections.iter().find(|section| section.id == *id)?;
        Some((section.version, section.can_start_empty))
    }

    fn first_stores(&self, changed: &Overrides) -> Stores {
        let begins = (self.first_day, &self.rules);
        first_stores(&self.table, changed, &self.stores, begins)
            .expect("the game started with these stores")
    }

    /// The changed forms of a save. In the save stay those that have no place now.
    fn load_changed(
        &self,
        save: &mut SaveFile,
        keys: SessionKeys<'_>,
        met: &mut Met,
    ) -> Result<RestoredOverrides, SaveError> {
        let Some(section) = save.get_noting::<Changed>(&keys, &mut met.named)? else {
            return Ok(RestoredOverrides::default());
        };
        let mut restored = section.restore(&self.table, &keys)?;
        put_changed(save, &restored.asleep, keys)?;
        met.named.append(&mut restored.made_in_play);
        met.asleep.append(&mut restored.missing);
        Ok(restored)
    }
}
