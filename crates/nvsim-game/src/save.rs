// SPDX-License-Identifier: GPL-3.0-only

//! Saving a game and going on from it.

use nvbase_digest::Sha256;
use nvsim_core::{
    CoreSection, Overrides, OverridesSection, RepairReport, RestoredOverrides, ShardMap,
    ShardSnapshot, Stores,
};
use nvsim_save::{
    Damage, Part, SaveError, SaveFile, SaveHeader, SaveSection, SectionId, SessionKeys,
};
use nvsim_time::stores::rate::{rate_in, take_rate};

use crate::parts::Met;
use crate::simulation::first_stores;
use crate::{Command, LoadReport, Simulation};

/// The section of the loop.
type Core = CoreSection<Command>;

/// The section of the forms that play changed.
type Changed = OverridesSection;

impl Simulation {
    /// Turns the ids of this game into keys and back, for whoever writes a form for another program.
    #[must_use]
    pub const fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(&self.order)
    }

    /// The digest of the launch plan with which the game runs.
    #[must_use]
    pub const fn plan_digest(&self) -> &Sha256 {
        &self.asleep.header.plan_digest
    }

    /// The present state as a save, which is a copy: the game can go on while it is written. It is the state at the end
    /// of the last tick, because nothing can ask for it within one.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError::TooLarge`] when a section has more bytes than a save can hold, and
    /// [`SaveError::UnknownForm`] when a store has a form of no plugin, which is a fault in the code.
    pub fn save(&self) -> Result<SaveFile, SaveError> {
        let keys = SessionKeys::new(&self.order);
        let mut save = self.asleep.clone();
        save.header = SaveHeader {
            tick: self.sim.world().tick().0,
            ..self.asleep.header.clone()
        };
        let stores = self.sim.world().stores();
        let asleep = save.get::<Changed>(&keys)?.unwrap_or_default();
        put_changed(&mut save, &Changed::of(stores, &keys, asleep)?, keys)?;
        for section in &self.sections {
            (section.save)(&mut save, stores, &keys)?;
        }
        save.put::<Core>(&self.sim.core(), &keys)?;
        Ok(save)
    }

    /// Goes on from a save, also when the plugins have another order now. Everything of the present game is gone, and
    /// every reader starts again.
    ///
    /// What has no place now is kept and is in every later save: the state of a form whose plugin is gone, and a
    /// section that no domain of this program owns. The report names both. A form that play changed is as play left it,
    /// also when its plugin has another one now.
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] with the part that is damaged, newer than this program or missing. Then this simulation
    /// is as it was.
    pub fn load(&mut self, save: SaveFile) -> Result<LoadReport, SaveError> {
        self.load_without(save, &[])
    }

    /// Goes on from a save like [`Simulation::load`], also when some of the sections `without` are damaged. Their parts
    /// start from what the plugins say. Their bytes are in every later save, until somebody cleans up
    /// ([`SaveFile::left_out`]).
    ///
    /// Read the file with the same sections ([`SaveFile::read_without`]). One that can be read is loaded, and one
    /// whose part cannot start empty ([`Simulation::can_load_without`]) is refused by its name all the same.
    ///
    /// # Errors
    ///
    /// Like [`Simulation::load`].
    pub fn load_without(
        &mut self,
        save: SaveFile,
        without: &[SectionId],
    ) -> Result<LoadReport, SaveError> {
        self.go_on(save, without, true)
    }

    /// Takes the place of another machine that made this save and plays on, with the same plugins. In every later tick
    /// both do the same, so no id is free here that is not free there, as it is after [`Simulation::load`], and no
    /// constant global goes back to its first number.
    ///
    /// # Errors
    ///
    /// Like [`Simulation::load`].
    pub fn join(&mut self, save: SaveFile) -> Result<(), SaveError> {
        self.go_on(save, &[], false).map(drop)
    }

    /// Puts some shards of another machine in the place of these. See [`SimLoop::repair`](nvsim_core::SimLoop::repair).
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] when the snapshot is of another tick or cannot be read. Nothing is changed then.
    pub fn repair(
        &mut self,
        shards: &ShardMap,
        snapshot: &ShardSnapshot,
    ) -> Result<RepairReport, SaveError> {
        let keys = SessionKeys::new(&self.order);
        self.sim.repair(shards, snapshot, &keys)
    }

    /// Goes on from a save. With `free` it is a load of the player: the ids that nothing names any more are for new
    /// forms, and the domains do what they do at a load.
    fn go_on(
        &mut self,
        mut save: SaveFile,
        without: &[SectionId],
        free: bool,
    ) -> Result<LoadReport, SaveError> {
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
        // Nothing fails from here on.
        save.header = self.asleep.header.clone();
        self.asleep = save;
        self.go_on_from(core, stores);
        self.sim.set_rate_from_next_load(chosen);
        Ok(report)
    }

    /// Whether a load can go on without this section when it is damaged: its part can start from what the plugins say,
    /// or no part of this program owns it. Without the section [`SectionId::CORE`] none can.
    #[must_use]
    pub fn can_load_without(&self, id: &SectionId) -> bool {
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

/// Puts the changed forms into a save. A game in which none was changed has no such section, except when a damaged one
/// was left out: the section says that the game was played without it since.
fn put_changed(
    save: &mut SaveFile,
    changed: &Changed,
    keys: SessionKeys<'_>,
) -> Result<(), SaveError> {
    let left_out = save.left_out()?;
    if changed.is_empty()
        && left_out
            .iter()
            .all(|damaged| *damaged.owner() != Changed::ID)
    {
        save.take(&Changed::ID);
        Ok(())
    } else {
        save.put::<Changed>(changed, &keys)
    }
}

#[cfg(test)]
mod changed_tests;
#[cfg(test)]
mod damage_tests;
#[cfg(test)]
mod upgrade_tests;
#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::*;
    use crate::testing::{made, moved, one_object, room, setup, simulation, two_places};
    use nvdata_resolve::FormId;
    use nvsim_core::{
        Answer, CommandEnvelope, CommandSource, Creator, NotTaken, Precision, Refusal, Tick,
    };
    use nvsim_save::Section;
    use nvsim_testkit::{Plugin, Plugins, id, object, placed};
    use nvsim_world::WorldSection;
    use nvsim_world::forms::reference::ReferenceForm;
    use nvsim_world::rows::reference::ReferenceRow;
    use nvsim_world::stores::positions::POSITIONS;

    fn lab(seq: u64, tick: u64, reference: FormId, to: [f32; 3]) -> CommandEnvelope<Command> {
        CommandEnvelope {
            source: CommandSource::Lab,
            seq,
            tick: Tick(tick),
            command: moved(reference, to),
        }
    }

    fn at(simulation: &Simulation, id: FormId) -> [f32; 3] {
        let positions = simulation.sim().world().stores().get(POSITIONS);
        positions.get(id).unwrap().xyz()
    }

    /// Everything that a load could change, as the bytes of a save and a hash.
    fn all_of(simulation: &Simulation) -> (Vec<u8>, String) {
        let bytes = simulation.save().unwrap().to_bytes().unwrap();
        let hash = simulation.sim().world().hash(Precision::Exact);
        (bytes, hash.to_string())
    }

    /// The simulation of these plugins after the load of a save.
    fn loaded(plugins: &[Plugin<'_>], save: &SaveFile) -> Simulation {
        let mut simulation = simulation(&Plugins::new(plugins));
        simulation.load(save.clone()).unwrap();
        simulation
    }

    #[test]
    fn a_chosen_rate_counts_from_a_load_and_a_machine_that_joins_counts_as_the_others_do() {
        let mut first = simulation(&two_places());
        first.sim_mut().run(3, |_| ());
        let slower = NonZeroU32::new(30).unwrap();
        first.sim_mut().set_rate_from_next_load(slower);
        let save = first.save().unwrap();
        let (mut joined, mut again) = (simulation(&two_places()), simulation(&two_places()));
        joined.join(save.clone()).unwrap();
        again.load(save).unwrap();
        for game in [&mut first, &mut joined, &mut again] {
            game.sim_mut().run(9, |_| ());
        }
        assert_eq!(all_of(&joined), all_of(&first));
        // The loop of a machine counts at the same rate as the clock in the state.
        let rates = |game: &Simulation| {
            let state = rate_in(game.sim().world().stores()).per_second();
            (state.get(), game.sim().clock().per_second().get())
        };
        assert_eq!([&joined, &again].map(rates), [(60, 60), (30, 30)]);
        // What was chosen counts from the next load of the machine that joined as well.
        let mut later = simulation(&two_places());
        later.load(joined.save().unwrap()).unwrap();
        assert_eq!(rates(&later), (30, 30));

        // Whoever joins a game that was loaded at another rate counts at that one, tick by tick.
        let mut guest = simulation(&two_places());
        guest.join(again.save().unwrap()).unwrap();
        assert_eq!(rates(&guest), (30, 30));
        for game in [&mut again, &mut guest] {
            game.sim_mut().run(45, |_| ());
        }
        assert_eq!(all_of(&guest), all_of(&again));
    }

    #[test]
    fn a_waiting_command_applies_after_the_load() {
        let mut first = simulation(&two_places());
        let (one, two) = (id(0, 0x10), id(0, 0x11));
        // The later command arrives first, and one names a form of no plugin.
        first.sim_mut().queue(lab(1, 5, one, [5.0; 3])).unwrap();
        first.sim_mut().queue(lab(2, 4, two, [4.0; 3])).unwrap();
        let nowhere = lab(3, 4, id(9, 1), [4.0; 3]);
        first.sim_mut().queue(nowhere).unwrap();
        first.sim_mut().run(2, |_| ());

        let mut again = simulation(&two_places());
        again.load(first.save().unwrap()).unwrap();
        assert_eq!(all_of(&again), all_of(&first));
        assert_eq!(again.sim().next_tick(), Tick(3));
        // What was taken before is not taken twice.
        let repeated = again.sim_mut().queue(lab(2, 4, one, [9.0; 3]));
        assert_eq!(repeated, Err(NotTaken::Repeated));

        let mut answers = Vec::new();
        again.sim_mut().run(3, |stepped| {
            for answered in stepped.report.answers {
                answers.push((stepped.report.tick.0, answered.seq, answered.answer));
            }
        });
        let applied = |tick| Answer::Applied {
            tick: Tick(tick),
            created: None,
        };
        assert_eq!(answers.len(), 3);
        assert_eq!(answers[0], (4, 2, applied(4)));
        assert!(matches!(
            answers[1],
            (4, 3, Answer::Refused(Refusal::Impossible { .. }))
        ));
        assert_eq!(answers[2], (5, 1, applied(5)));
        assert_eq!((at(&again, one), at(&again, two)), ([5.0; 3], [4.0; 3]));
    }

    #[test]
    fn a_save_that_fails_to_load_leaves_the_game_as_it_was() {
        let mut playing = simulation(&two_places());
        playing
            .sim_mut()
            .queue(lab(1, 1, id(0, 0x10), [3.0; 3]))
            .unwrap();
        playing.sim_mut().run(3, |_| ());
        let good = playing.save().unwrap();
        // It played on, so every part of the save is another than that of the game.
        playing
            .sim_mut()
            .queue(lab(2, 4, id(0, 0x11), [4.0; 3]))
            .unwrap();
        playing
            .sim_mut()
            .queue(lab(3, 9, id(0, 0x11), [5.0; 3]))
            .unwrap();
        playing.sim_mut().run(1, |_| ());
        let before = all_of(&playing);
        let (mut reader, _) = playing.sim().world().subscribe::<ReferenceRow>();

        let with = |section: &Section| {
            let mut save = good.clone();
            save.insert(section.clone());
            save
        };
        let cut = |id: &SectionId| {
            let section = good.section(id).unwrap();
            let body = section.body()[..section.body().len() - 1].to_vec();
            with(&Section::new(id.clone(), section.version(), body))
        };
        let newer = |id: &SectionId| {
            let section = good.section(id).unwrap();
            let body = section.body().to_vec();
            with(&Section::new(id.clone(), section.version() + 1, body))
        };
        let missing = SaveFile::new(good.header.clone());
        let bad = [
            (
                missing,
                "the section `core` of the save cannot be read: it is not there",
            ),
            (
                cut(&Core::ID),
                "the section `core` of the save cannot be read",
            ),
            (newer(&Core::ID), "the section `core` of the save"),
            (
                cut(&WorldSection::ID),
                "the section `world` of the save cannot be read",
            ),
            (newer(&WorldSection::ID), "the section `world` of the save"),
        ];
        for (save, told) in bad {
            let error = playing.load(save).unwrap_err().to_string();
            assert!(error.starts_with(told), "{error}");
            assert_eq!(all_of(&playing), before, "after: {error}");
            assert!(!playing.sim().world().project(&mut reader).full);
        }
        playing.load(good).unwrap();
        assert_ne!(all_of(&playing), before);
        assert!(playing.sim().world().project(&mut reader).full);
    }

    #[test]
    fn a_reference_keeps_its_place_when_the_plugins_change_order() {
        let doors = ("Doors.esp", &[][..], &[placed(0x10, 7, [1.0; 3])][..]);
        let lamps = ("Lamps.esp", &[][..], &[placed(0x10, 7, [2.0; 3])][..]);
        let mut first = simulation(&Plugins::new(&[doors, lamps]));
        first
            .sim_mut()
            .queue(lab(1, 1, id(0, 0x10), [3.0; 3]))
            .unwrap();
        first
            .sim_mut()
            .queue(lab(2, 3, id(1, 0x10), [4.0; 3]))
            .unwrap();
        first.sim_mut().run(1, |_| ());

        let mut other = loaded(&[lamps, doors], &first.save().unwrap());
        assert_eq!(at(&other, id(1, 0x10)), [3.0; 3]);
        assert_eq!(at(&other, id(0, 0x10)), [2.0; 3]);
        // The command that waits names the lamp too, wherever its plugin stands now.
        other.sim_mut().run(2, |_| ());
        assert_eq!(at(&other, id(1, 0x10)), [3.0; 3]);
        assert_eq!(at(&other, id(0, 0x10)), [4.0; 3]);
        let plugins = other.save().unwrap().header.plugins;
        let names: Vec<_> = plugins.iter().map(ToString::to_string).collect();
        assert_eq!(names, ["Lamps.esp", "Doors.esp"]);
    }

    #[test]
    fn what_has_no_place_is_in_every_later_save() {
        let base = ("Base.esm", &[][..], &[placed(0x10, 7, [1.0; 3])][..]);
        let lamps = ("Lamps.esp", &[][..], &[placed(0x20, 7, [2.0; 3])][..]);
        let mut whole = simulation(&Plugins::new(&[base, lamps]));
        whole
            .sim_mut()
            .queue(lab(1, 1, id(1, 0x20), [3.0; 3]))
            .unwrap();
        whole.sim_mut().run(1, |_| ());
        let mut save = whole.save().unwrap();
        let weather = SectionId::new("weather-of-a-mod");
        let unknown = Section::new(weather.clone(), 9, b"rain".to_vec());
        save.insert(unknown.clone());

        // Two games in a row lack the plugin and the owner of the section, and both are played and saved.
        for seq in 2..4 {
            let mut without = loaded(&[base], &save);
            let next = without.sim().next_tick().0;
            let to = lab(seq, next, id(0, 0x10), [f32::from(9_u8); 3]);
            without.sim_mut().queue(to).unwrap();
            without.sim_mut().run(1, |_| ());
            save = without.save().unwrap();
            assert_eq!(save.section(&weather), Some(&unknown));
            assert_eq!(save.header.plugins.len(), 1);
        }
        let mut back = loaded(&[base, lamps], &save);
        assert_eq!(at(&back, id(1, 0x20)), [3.0; 3]);
        assert_eq!(at(&back, id(0, 0x10)), [9.0; 3]);

        // It is awake again: what play does with it now counts, and not what slept.
        let next = back.sim().next_tick().0;
        back.sim_mut()
            .queue(lab(9, next, id(1, 0x20), [2.0; 3]))
            .unwrap();
        back.sim_mut().run(1, |_| ());
        let again = loaded(&[base, lamps], &back.save().unwrap());
        assert_eq!(at(&again, id(1, 0x20)), [2.0; 3]);
    }

    /// The answer to a command of the lab that places a reference to `base` at `at` in the next tick.
    fn place(game: &mut Simulation, seq: u64, base: FormId, at: [f32; 3]) -> Answer {
        let command = CommandEnvelope {
            source: CommandSource::Lab,
            seq,
            tick: game.sim().next_tick(),
            command: made(base, at),
        };
        game.sim_mut().queue(command).unwrap();
        let mut answers = Vec::new();
        game.sim_mut()
            .run(1, |stepped| answers.extend(stepped.report.answers));
        assert_eq!(answers.len(), 1);
        answers.remove(0).answer
    }

    /// The same, and it is placed.
    fn placed_now(game: &mut Simulation, seq: u64, base: FormId, at: [f32; 3]) -> FormId {
        match place(game, seq, base, at) {
            Answer::Applied {
                created: Some(id), ..
            } => id,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_placed_reference_survives_a_save() {
        let base = ("Base.esm", &[][..], &[object(7), room()][..]);
        let lamps = ("Lamps.esp", &[][..], &[object(8)][..]);
        let mut first = simulation(&Plugins::new(&[base, lamps]));
        let chair = placed_now(&mut first, 1, id(0, 7), [1.0; 3]);
        let lamp = placed_now(&mut first, 2, id(1, 8), [2.0; 3]);
        let next = first.sim().next_tick().0;
        let to = [3.0; 3];
        first.sim_mut().queue(lab(3, next, lamp, to)).unwrap();
        // This command waits while the game is saved.
        let later = lab(4, next + 2, chair, to);
        first.sim_mut().queue(later).unwrap();
        first.sim_mut().run(1, |_| ());
        let save = first.save().unwrap();

        let mut again = loaded(&[base, lamps], &save);
        assert_eq!(all_of(&again), all_of(&first));
        let forms = again.sim().world().stores().forms();
        let form = forms.get::<ReferenceForm>(lamp).unwrap();
        assert_eq!((form.base, form.position.xyz()), (id(1, 8), [2.0; 3]));
        let by = Creator::Source(CommandSource::Lab);
        assert_eq!(forms.creator(lamp), Some(&by));
        assert_eq!((at(&again, chair), at(&again, lamp)), ([1.0; 3], to));
        again.sim_mut().run(2, |_| ());
        assert_eq!(at(&again, chair), to);
        let third = placed_now(&mut again, 5, id(0, 7), [4.0; 3]);
        assert!(third > lamp && lamp > chair, "{third} is new");

        // Without the plugin of its object the lamp sleeps, and nothing new gets its id.
        let mut without = loaded(&[base], &save);
        let forms = without.sim().world().stores().forms();
        assert_eq!(
            (forms.kind(lamp), forms.kind(chair).is_some()),
            (None, true)
        );
        let other = placed_now(&mut without, 5, id(0, 7), [5.0; 3]);
        assert_ne!(other, lamp);
        let back = loaded(&[lamps, base], &without.save().unwrap());
        assert_eq!((at(&back, lamp), at(&back, other)), (to, [5.0; 3]));
    }

    #[test]
    fn without_a_free_id_the_command_is_refused() {
        let mut game = simulation(&one_object());
        let mut save = game.save().unwrap();
        let core = save.section(&Core::ID).unwrap();
        // The section of a new game ends with two empty lists: the numbers that are spent, and who used them.
        let body = core.body().strip_suffix(&[0; 8]).unwrap();
        let every: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0];
        let core = Section::new(Core::ID, core.version(), [body, every].concat());
        save.insert(core);
        let weather = Section::new(SectionId::new("weather-of-a-mod"), 9, b"rain".to_vec());
        save.insert(weather);
        // What the unknown section names is not known, so the load frees nothing.
        game.load(save.clone()).unwrap();
        let refused = place(&mut game, 1, id(0, 7), [1.0; 3]);
        let told = "there is no id left for something new until a save is loaded";
        match refused {
            Answer::Refused(refusal) => assert_eq!(refusal.to_string(), told),
            other => panic!("{other:?}"),
        }
        assert_eq!(game.sim().world().stores().get(POSITIONS).len(), 1);

        // Everything in this one is known, and nothing in it names a form that was made.
        save.take_unknown(&[Core::ID, WorldSection::ID]);
        game.load(save).unwrap();
        let first = placed_now(&mut game, 1, id(0, 7), [1.0; 3]);
        assert_eq!(first.to_string(), "FF000000");
    }

    #[test]
    fn an_id_that_only_a_waiting_command_names_is_not_free() {
        let mut game = simulation(&one_object());
        let gone = placed_now(&mut game, 1, id(0, 7), [1.0; 3]);
        let tick = game.sim().next_tick().0 + 3;
        let waits = lab(2, tick, gone, [2.0; 3]);
        game.sim_mut().queue(waits).unwrap();
        // Without the section of the world the reference is not there any more.
        let mut save = game.save().unwrap();
        save.take_unknown(&[Core::ID]);
        game.load(save).unwrap();
        assert_eq!(game.sim().world().stores().forms().kind(gone), None);
        let new = placed_now(&mut game, 3, id(0, 7), [3.0; 3]);
        assert_ne!(new, gone);
        game.sim_mut().run(5, |_| ());
        assert_eq!(at(&game, new), [3.0; 3], "the command was not for this one");
    }

    #[test]
    fn a_machine_that_joins_frees_no_id_because_the_other_does_not() {
        let mut game = simulation(&one_object());
        let gone = placed_now(&mut game, 1, id(0, 7), [1.0; 3]);
        // Without the section of the world nothing names the form that was made.
        let mut save = game.save().unwrap();
        save.take_unknown(&[Core::ID]);
        let mut joined = simulation(&one_object());
        joined.join(save.clone()).unwrap();
        assert_ne!(placed_now(&mut joined, 2, id(0, 7), [1.0; 3]), gone);
        game.load(save).unwrap();
        assert_eq!(placed_now(&mut game, 2, id(0, 7), [1.0; 3]), gone);
    }

    #[test]
    fn a_load_leaves_nothing_of_the_game_before_it() {
        let base = ("Base.esm", &[][..], &[placed(0x10, 7, [1.0; 3])][..]);
        let lamps = ("Lamps.esp", &[][..], &[placed(0x20, 7, [2.0; 3])][..]);
        let mut whole = simulation(&Plugins::new(&[base, lamps]));
        let new = whole.save().unwrap();
        whole
            .sim_mut()
            .queue(lab(1, 1, id(1, 0x20), [3.0; 3]))
            .unwrap();
        whole.sim_mut().run(1, |_| ());
        let mut played = whole.save().unwrap();
        played.insert(Section::new(SectionId::new("tides"), 1, vec![1]));

        let mut game = loaded(&[base], &played);
        game.load(new.clone()).unwrap();
        let save = game.save().unwrap();
        let sections = |save: &SaveFile| {
            let sections = save.sections().map(Section::owner);
            sections.cloned().collect::<Vec<_>>()
        };
        assert_eq!(sections(&save), sections(&new));
        let whole = loaded(&[base, lamps], &save);
        assert_eq!(at(&whole, id(1, 0x20)), [2.0; 3]);
    }

    #[test]
    fn a_save_without_a_domain_starts_that_domain_from_the_plugins() {
        let mut played = simulation(&two_places());
        played
            .sim_mut()
            .queue(lab(1, 1, id(0, 0x10), [3.0; 3]))
            .unwrap();
        played.sim_mut().run(1, |_| ());
        let save = played.save().unwrap();
        let mut only_core = SaveFile::new(save.header.clone());
        only_core.insert(save.section(&Core::ID).unwrap().clone());
        played.load(only_core).unwrap();
        assert_eq!(played.sim().world().tick(), Tick(1));
        assert_eq!(at(&played, id(0, 0x10)), [1.0; 3]);
    }

    #[test]
    fn a_save_names_its_plan_its_plugins_and_its_tick() {
        let plugins = two_places();
        let mut played = simulation(&plugins);
        played.sim_mut().run(4, |_| ());
        let header = played.save().unwrap().header;
        assert_eq!(header.plan_digest, setup(&plugins).plan_digest);
        assert_eq!(header.plugins.len(), 1);
        assert_eq!(header.tick, 4);
    }
}
