// SPDX-License-Identifier: GPL-3.0-only

//! [`Seat`]: who sits, lies or leans where, with its hash and its bytes in a save.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, HashState, Start, StateHash, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, Upgrade,
};

use crate::doing::{Reader, Writer};
use crate::grounds::Spot;
use crate::stores::seats::SEATS;

/// The place of somebody on a piece of furniture. Nobody else has the same one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    /// The piece, as it stands in the world.
    pub furniture: FormId,
    /// Which mark of its model, counted from 0.
    pub mark: u8,
    /// The number of the kind of this mark: claim C4 of `specs/nif/furniture.md`.
    pub kind: u8,
    /// Whether people lie on this piece, and do not sit.
    pub lies: bool,
    /// How far they are with it.
    pub act: Act,
    /// The animation in which they rest. Nothing when the files give none, and then they stand at the mark.
    pub pose: Option<FormId>,
    /// Where the mark was when it was taken. Nothing when that was not kept, as in a save from before version 2, and
    /// then the mark counts as not moved.
    pub mark_at: Option<Spot>,
}

/// How far somebody is with a piece of furniture, by the numbers that `GetSitting` and `GetSleeping` give for it. What each
/// of them means is claim C5 of `specs/actors/idles-of-a-person.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// The number for which the files have the pose of somebody who rests.
    Rests = 1,
    /// He sits down.
    Comes = 2,
    /// He sits.
    Stays = 3,
    /// He gets up.
    Leaves = 4,
}

impl Act {
    const ALL: [Self; 4] = [Self::Rests, Self::Comes, Self::Stays, Self::Leaves];

    /// The number that the two functions give.
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8
    }
}

impl HashState for Seat {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.furniture);
        hash.put(&self.mark);
        hash.put(&self.kind);
        hash.put(&self.lies);
        hash.put(&self.act.number());
        hash.put(&self.pose);
        hash.put(&self.mark_at);
    }
}

impl Writer<'_, '_> {
    /// The piece, the mark, its kind, whether it is to lie on, how far they are, the animation, and where the mark was.
    pub fn seat(&mut self, seat: &Seat) -> Result<(), SaveError> {
        self.form(seat.furniture)?;
        self.out.u8(seat.mark);
        self.out.u8(seat.kind);
        self.out.bool(seat.lies);
        self.out.u8(seat.act.number());
        self.maybe(seat.pose)?;
        if let Some(spot) = seat.mark_at {
            self.out.bool(true);
            self.spot(spot)?;
        } else {
            self.out.bool(false);
        }
        Ok(())
    }
}

impl Reader<'_, '_, '_> {
    /// Reads what [`Writer::seat`] wrote.
    pub fn seat(&mut self) -> Result<Seat, SaveError> {
        let furniture = self.form()?;
        let (mark, kind) = (self.input.u8()?, self.input.u8()?);
        let lies = self.input.bool()?;
        let number = self.input.u8()?;
        let act = Act::ALL.into_iter().find(|act| act.number() == number);
        let act = act.ok_or_else(|| self.input.wrong(format!("nobody is {number} on a chair")))?;
        let pose = self.maybe()?;
        let mark_at = if self.input.bool()? {
            Some(self.spot()?)
        } else {
            None
        };
        Ok(Seat {
            furniture,
            mark,
            kind,
            lies,
            act,
            pose,
            mark_at,
        })
    }
}

/// The section `ai-furniture`: who is on which piece of furniture. A save from before it has none, and then everybody whose
/// place is there sits down again.
///
/// Nothing in it sleeps. Whoever needs a plugin that is gone stands, and looks for his place again.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeatsSection(BTreeMap<FormId, Seat>);

impl DomainSection for SeatsSection {
    fn of(stores: &Stores, _: &SessionKeys<'_>, _: Self) -> Result<Self, SaveError> {
        let seats = stores.get(SEATS).iter();
        Ok(Self(seats.map(|(id, seat)| (id, *seat)).collect()))
    }

    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(self, stores: &mut Stores, _: &SessionKeys<'_>) -> Self {
        for (id, seat) in self.0 {
            let mut store = stores.get_mut(SEATS).at(Tick(0), &Start::ORIGIN);
            store.insert(id, seat);
        }
        Self::default()
    }
}

/// From version 1 to version 2: where the mark was when it was taken was not kept, so it is not known, and nobody
/// stands up for that.
fn from_version_one(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    input.list_into(out, |input, out| {
        out.form(&input.form()?)?; // the person
        out.form(&input.form()?)?; // the piece
        out.u8(input.u8()?); // the mark
        out.u8(input.u8()?); // its kind
        out.bool(input.bool()?); // whether they lie on it
        out.u8(input.u8()?); // how far they are
        let pose = input.bool()?; // the animation
        out.bool(pose);
        if pose {
            out.form(&input.form()?)?;
        }
        out.bool(false); // where the mark was: not known
        Ok(())
    })
}

/// Version 1 is a list of people: the person and his seat. Version 2 keeps with it where the mark was when it was
/// taken.
impl SaveSection for SeatsSection {
    type State = Self;
    const ID: SectionId = SectionId::new("ai-furniture");
    const VERSION: u32 = 2;
    const UPGRADES: &'static [Upgrade] = &[from_version_one];
    // Without it everybody sits down again.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Self,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.0, |out, (id, seat)| {
            Writer { out, keys }.form(*id)?;
            Writer { out, keys }.seat(seat)
        })
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut seats = BTreeMap::new();
        input.list(|input| {
            let mut reader = Reader::new(input, keys);
            let id = reader.form()?;
            let seat = reader.seat()?;
            if reader.is_whole && seats.insert(id, seat).is_some() {
                return Err(input.wrong(format!("{id} sits twice")));
            }
            Ok(())
        })?;
        Ok(Self(seats))
    }
}

#[cfg(test)]
mod tests {
    use nvsim_core::Precision;
    use nvsim_save::{
        SaveFile, SaveHeader, SaveSection, Section, SectionId, SectionReader, SectionWriter,
        SessionKeys,
    };
    use nvsim_testkit::{Plugins, id};
    use nvsim_world::Space;

    use super::*;

    /// Two plugins, or only the first of them.
    fn plugins(count: usize) -> Plugins {
        let all: [(&str, &[&str], &[_]); 2] =
            [("Base.esm", &[], &[]), ("Town.esp", &["Base.esm"], &[])];
        Plugins::new(&all[..count])
    }

    fn seat(furniture: FormId, pose: Option<FormId>, act: Act) -> Seat {
        Seat {
            furniture,
            mark: 3,
            kind: 14,
            lies: act == Act::Rests,
            act,
            pose,
            mark_at: None,
        }
    }

    fn file(plugins: &Plugins) -> SaveFile {
        SaveFile::new(SaveHeader::new(
            plugins.order().iter().cloned().collect(),
            9,
        ))
    }

    /// These seats, written with two plugins and read with this many.
    fn read(seats: &[(FormId, Seat)], count: usize) -> SeatsSection {
        let (two, now) = (plugins(2), plugins(count));
        let mut file = file(&two);
        let section = SeatsSection(seats.iter().copied().collect());
        file.put::<SeatsSection>(&section, &SessionKeys::new(two.order()))
            .unwrap();
        let read = file.get::<SeatsSection>(&SessionKeys::new(now.order()));
        read.unwrap().unwrap()
    }

    #[test]
    fn everybody_sits_where_he_sat() {
        let seats = (1..).zip(Act::ALL).map(|(local, act)| {
            let pose = (local % 2 == 0).then(|| id(1, 8));
            let mark_at = (local % 3 == 0).then(|| Spot {
                space: Space::Inside(id(0, 9)),
                at: [1.0, 2.0, 3.0],
            });
            let seat = Seat {
                mark_at,
                ..seat(id(0, 40 + local), pose, act)
            };
            (id(1, local), seat)
        });
        let seats: Vec<_> = seats.collect();
        assert_eq!(read(&seats, 2), SeatsSection(seats.into_iter().collect()));
    }

    /// The section as version 1 wrote it: no mark was kept, so there is none in a seat.
    struct SeatsV1(BTreeMap<FormId, Seat>);

    impl SaveSection for SeatsV1 {
        type State = Self;
        const ID: SectionId = SectionId::new("ai-furniture");
        const VERSION: u32 = 1;
        const CAN_START_EMPTY: bool = true;

        fn write(
            state: &Self,
            keys: &SessionKeys<'_>,
            out: &mut SectionWriter,
        ) -> Result<(), SaveError> {
            out.list(&state.0, |out, (id, seat)| {
                let mut writer = Writer { out, keys };
                writer.form(*id)?;
                writer.form(seat.furniture)?;
                writer.out.u8(seat.mark);
                writer.out.u8(seat.kind);
                writer.out.bool(seat.lies);
                writer.out.u8(seat.act.number());
                writer.maybe(seat.pose)
            })
        }

        fn read(_: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
            unreachable!("a save of version 1 is only written here")
        }
    }

    #[test]
    fn a_save_from_before_the_mark_was_kept_lets_everybody_sit_on() {
        let two = plugins(2);
        let keys = SessionKeys::new(two.order());
        let mut file = file(&two);
        let seats = [
            (id(1, 1), seat(id(0, 7), Some(id(1, 8)), Act::Stays)),
            (
                id(0, 2),
                Seat {
                    mark_at: Some(Spot {
                        space: Space::Inside(id(0, 9)),
                        at: [1.0, 2.0, 3.0],
                    }),
                    ..seat(id(0, 7), None, Act::Rests)
                },
            ),
        ];
        let old = SeatsV1(seats.into_iter().collect());
        file.put::<SeatsV1>(&old, &keys).unwrap();
        let read = file.get::<SeatsSection>(&keys).unwrap().unwrap();
        // Nobody stands up: every seat is there, and where the mark was is not known, not even for one that had it,
        // because version 1 wrote no such place.
        let expected: Vec<_> = seats
            .into_iter()
            .map(|(id, mut seat)| {
                seat.mark_at = None;
                (id, seat)
            })
            .collect();
        assert_eq!(read, SeatsSection(expected.into_iter().collect()));
    }

    #[test]
    fn wherever_the_mark_was_changes_the_hash() {
        let hash = |seat: &Seat| {
            let mut hash = StateHash::new(Precision::Exact);
            hash.put(seat);
            hash.finish()
        };
        let one = seat(id(0, 7), None, Act::Stays);
        let other = Seat {
            mark_at: Some(Spot {
                space: Space::Inside(id(0, 9)),
                at: [1.0, 2.0, 3.0],
            }),
            ..one
        };
        assert_ne!(hash(&one), hash(&other));
    }

    #[test]
    fn who_needs_a_plugin_that_is_gone_stands() {
        let (chair, pose) = (id(0, 7), Some(id(0, 8)));
        let seats = [
            (id(0, 1), seat(chair, pose, Act::Stays)),
            (id(0, 2), seat(id(1, 7), pose, Act::Stays)),
            (id(0, 3), seat(chair, Some(id(1, 8)), Act::Stays)),
            (id(1, 4), seat(chair, pose, Act::Stays)),
        ];
        let kept: Vec<_> = read(&seats, 1).0.into_keys().collect();
        assert_eq!(kept, [id(0, 1)]);
    }

    #[test]
    fn a_damaged_section_is_refused_and_says_why() {
        let one = plugins(1);
        let keys = SessionKeys::new(one.order());
        let body = |people: &[u32]| {
            let mut file = file(&one);
            let seat = seat(id(0, 7), None, Act::Stays);
            let seats = people.iter().map(|local| (id(0, *local), seat));
            file.put::<SeatsSection>(&SeatsSection(seats.collect()), &keys)
                .unwrap();
            file.section(&SeatsSection::ID).unwrap().body().to_vec()
        };
        let refused = |body: Vec<u8>| {
            let mut file = file(&one);
            let version = SeatsSection::VERSION;
            file.insert(Section::new(SeatsSection::ID, version, body));
            let read = file.get::<SeatsSection>(&keys);
            read.map(|_| ()).unwrap_err().to_string()
        };
        // The last byte says that the mark was not kept, the one before it that there is no pose, and the one before
        // that how far he is.
        let mut act = body(&[1]);
        let at = act.len() - 3;
        act[at] = 9;
        assert!(refused(act).contains("nobody is 9 on a chair"));
        // Where two sections differ that have another second person is its number.
        let [mut two, other] = [2, 3].map(|local| body(&[1, local]));
        let at = two.iter().zip(&other).position(|(a, b)| a != b).unwrap();
        two[at] = 1;
        assert!(refused(two).contains("sits twice"));
    }
}
