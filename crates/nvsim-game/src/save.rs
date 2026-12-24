// SPDX-License-Identifier: GPL-3.0-only

//! Saving a game and going on from it.

use nvsim_core::{CoreSection, Stores};
use nvsim_save::{Damage, Part, SaveError, SaveFile, SaveHeader, SaveSection, SessionKeys};

use crate::simulation::first_stores;
use crate::{Command, Simulation};

/// The section of the loop.
type Core = CoreSection<Command>;

impl Simulation {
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
        for section in &self.sections {
            (section.save)(&mut save, self.sim.world().stores(), &keys)?;
        }
        save.put::<Core>(&self.sim.core(), &keys)?;
        Ok(save)
    }

    /// Goes on from a save, also when the plugins have another order now. Everything of the present game is gone, and
    /// every reader starts again.
    ///
    /// What has no place now is kept and is in every later save: the state of a form whose plugin is gone, and a
    /// section that no domain of this program owns.
    ///
    /// # Errors
    ///
    /// Returns a [`SaveError`] with the part that is damaged, newer than this program or missing. Then this simulation
    /// is as it was.
    pub fn load(&mut self, mut save: SaveFile) -> Result<(), SaveError> {
        let keys = SessionKeys::new(&self.order);
        let core = save.get::<Core>(&keys)?.ok_or(SaveError::Damaged {
            part: Part::Section(Core::ID),
            damage: Damage::Missing,
        })?;
        let mut stores = self.first_stores();
        for section in &self.sections {
            (section.load)(&mut save, &mut stores, &keys)?;
        }
        // Nothing fails from here on.
        save.header = self.asleep.header.clone();
        self.asleep = save;
        self.sim.load(core, stores);
        Ok(())
    }
    fn first_stores(&self) -> Stores {
        first_stores(&self.table, &self.stores).expect("the game started with these stores")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{moved, setup, simulation, two_places};
    use nvdata_resolve::FormId;
    use nvsim_core::{Answer, CommandEnvelope, CommandSource, NotTaken, Precision, Refusal, Tick};
    use nvsim_save::{Section, SectionId};
    use nvsim_testkit::{Plugin, Plugins, id, placed};
    use nvsim_world::WorldSection;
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
        played.insert(Section::new(SectionId::new("weather"), 1, vec![1]));

        let mut game = loaded(&[base], &played);
        game.load(new).unwrap();
        let save = game.save().unwrap();
        assert_eq!(save.sections().len(), 2, "the core and the world");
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
