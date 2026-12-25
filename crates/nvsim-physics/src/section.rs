// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Place, Sharding, Start, StoreKey, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use crate::motion::Motion;
use crate::stores::motion::MOTION;

/// The section `physics`: how every body moves. Where it is belongs to the domain that owns places.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhysicsSection {
    motion: BTreeMap<StableKey, Motion>,
}

impl DomainSection for PhysicsSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let mut section = asleep;
        for (body, motion) in stores.get(MOTION).iter() {
            section.motion.insert(keys.to_stable(body)?, *motion);
        }
        Ok(section)
    }

    /// The motion of a body whose plugin is gone sleeps.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        let mut store = stores.get_mut(MOTION).at(Tick(0), &Start::ORIGIN);
        self.motion.retain(|key, motion| {
            let body = keys.from_stable(key);
            body.map(|body| store.insert(body, *motion)).is_none()
        });
        self
    }
}

/// Version 1 is the list of the bodies: each with its speed along X, Y and Z as `f32`, and whether something holds it.
impl SaveSection for PhysicsSection {
    type State = Self;
    const ID: SectionId = SectionId::new("physics");
    const VERSION: u32 = 1;
    // Without it every body is where it was and falls until something holds it. Only a jump ends early.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.motion, |out, (body, motion)| {
            out.form(body)?;
            write(motion, out);
            Ok(())
        })
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut motions = BTreeMap::new();
        input.list(|input| {
            let body = input.form()?;
            let motion = read(input)?;
            if motions.contains_key(&body) {
                return Err(input.wrong(format!("{body} moves twice")));
            }
            motions.insert(body, motion);
            Ok(())
        })?;
        Ok(Self { motion: motions })
    }
}

/// How the motion of the bodies is cut, so that two machines of a session find and repair what differs. It is one shard:
/// a motion is a few bytes and does not say whose it is.
#[derive(Debug)]
pub struct Motions;

impl Sharding for Motions {
    type Value = Motion;
    const STORE: StoreKey<Motion> = MOTION;
    const SECTION: SectionId = SectionId::new("motion");

    fn place(_: FormId, _: &Motion) -> Place {
        Place::Whole
    }

    fn write(
        motion: &Motion,
        _: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        write(motion, out);
        Ok(())
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Motion, SaveError> {
        read(input)
    }
}

fn write(motion: &Motion, out: &mut SectionWriter) {
    motion.speed.iter().for_each(|number| out.f32(*number));
    out.bool(motion.on_ground);
}

fn read(input: &mut SectionReader<'_>) -> Result<Motion, SaveError> {
    let speed = [input.f32()?, input.f32()?, input.f32()?];
    let on_ground = input.bool()?;
    if !speed.iter().all(|number| number.is_finite()) {
        return Err(input.wrong(format!("{speed:?} is not a speed")));
    }
    Ok(Motion { speed, on_ground })
}

#[cfg(test)]
mod tests {
    use nvsim_save::{SaveFile, SaveHeader};
    use nvsim_testkit::{Plugins, id};

    use super::*;
    use crate::testing::stores;

    const FALLS: Motion = Motion {
        speed: [1.5, -20.25, -300.0],
        on_ground: false,
    };
    const STANDS: Motion = Motion {
        speed: [0.0; 3],
        on_ground: true,
    };

    fn plugins(names: &[&str]) -> Plugins {
        let plugins: Vec<_> = names.iter().map(|name| (*name, &[][..], &[][..])).collect();
        Plugins::new(&plugins)
    }

    fn file(plugins: &Plugins, section: &PhysicsSection) -> SaveFile {
        let mut file = SaveFile::new(SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: plugins.order().iter().cloned().collect(),
            tick: 7,
        });
        let keys = SessionKeys::new(plugins.order());
        file.put::<PhysicsSection>(section, &keys).unwrap();
        file
    }

    #[test]
    fn the_motion_of_a_body_whose_plugin_is_gone_sleeps_and_comes_back() {
        let both = plugins(&["Base.esm", "Mod.esp"]);
        let keys = SessionKeys::new(both.order());
        let mut before = stores();
        let mut motion = before.get_mut(MOTION).at(Tick(0), &Start::ORIGIN);
        motion.insert(id(0, 1), STANDS);
        motion.insert(id(1, 1), FALLS);
        let section = PhysicsSection::of(&before, &keys, PhysicsSection::default()).unwrap();
        let file = file(&both, &section);

        let alone = plugins(&["Base.esm"]);
        let keys = SessionKeys::new(alone.order());
        let mut stores = stores();
        let read = file.get::<PhysicsSection>(&keys).unwrap().unwrap();
        let asleep = read.restore(&mut stores, &keys);
        let left: Vec<_> = stores.get(MOTION).iter().collect();
        assert_eq!(left, [(id(0, 1), &STANDS)]);
        assert_eq!(asleep.motion.len(), 1);
        // The next save has both again.
        let again = PhysicsSection::of(&stores, &keys, asleep).unwrap();
        assert_eq!(again, section);
    }

    #[test]
    fn a_speed_that_is_none_is_not_read() {
        let plugins = plugins(&["Base.esm"]);
        let keys = SessionKeys::new(plugins.order());
        let body = keys.to_stable(id(0, 1)).unwrap();
        let speed = [0.0, f32::NAN, 0.0];
        let motion = [(body, Motion { speed, ..FALLS })].into();
        let file = file(&plugins, &PhysicsSection { motion });
        let error = file.get::<PhysicsSection>(&keys).unwrap_err().to_string();
        assert!(error.contains("[0.0, NaN, 0.0] is not a speed"), "{error}");
    }
}
