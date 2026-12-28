// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain, and how its state is cut.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_actors::Wishes;
use nvsim_actors::stores::wishes::{Asked, WISHES};
use nvsim_core::{DomainSection, Place, Sharding, Start, StoreKey, Stores, Tick};
use nvsim_save::{SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys};

use crate::doing::{Doing, Reader, Route, Writer};
use crate::seat::Seat;
use crate::stores::routes::ROUTES;
use crate::stores::seats::SEATS;
use crate::stores::tasks::TASKS;

/// The section `ai`: what everybody does whom no player plays, where he goes, and what he wants. Where he is belongs to the
/// domain that owns places.
///
/// Nothing in it sleeps. A person whose plugin is gone is not in it any more, and one whose task, marker, door or cell is
/// gone chooses again. Both lose no more than a decision, which they make again where they stand.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AiSection(BTreeMap<FormId, Kept>);

/// What is kept of a person.
#[derive(Debug, Clone, PartialEq)]
struct Kept {
    /// What he does and where he goes. Nothing when a form of it is gone.
    does: Option<(Doing, Option<Route>)>,
    /// What he wants. `nvsim-actors` keeps only the wishes of players.
    wish: Asked,
}

impl DomainSection for AiSection {
    fn of(stores: &Stores, _: &SessionKeys<'_>, _: Self) -> Result<Self, SaveError> {
        let (routes, wishes) = (stores.get(ROUTES), stores.get(WISHES));
        let kept = stores.get(TASKS).iter().map(|(id, doing)| {
            let does = Some((*doing, routes.get(id).cloned()));
            let wish = wishes.get(id).copied().unwrap_or_default();
            (id, Kept { does, wish })
        });
        Ok(Self(kept.collect()))
    }

    /// The wishes of players have to be there already, so the section `actors` comes before this one.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(self, stores: &mut Stores, _: &SessionKeys<'_>) -> Self {
        let (tick, by) = (Tick(0), &Start::ORIGIN);
        for (id, Kept { does, wish }) in self.0 {
            stores.get_mut(WISHES).at(tick, by).insert(id, wish);
            if let Some((doing, route)) = does {
                stores.get_mut(TASKS).at(tick, by).insert(id, doing);
                if let Some(route) = route {
                    stores.get_mut(ROUTES).at(tick, by).insert(id, route);
                }
            }
        }
        Self::default()
    }
}

/// Version 1 is a list of people: the person, his wish as the section `actors` writes one, what he does, whether he goes
/// somewhere, and then where.
impl SaveSection for AiSection {
    type State = Self;
    const ID: SectionId = SectionId::new("ai");
    const VERSION: u32 = 1;
    // Without it everybody chooses his task again and goes on from where he stands.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Self,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        // Somebody whose task is gone is only in what was read just now, and that is not written again.
        let whole = state.0.iter().filter_map(|(id, kept)| {
            let (doing, route) = kept.does.as_ref()?;
            Some((*id, kept.wish, doing, route))
        });
        out.list(whole, |out, (id, wish, doing, route)| {
            Writer { out, keys }.form(id)?;
            Wishes::write(&wish, keys, out)?;
            out.bool(route.is_some());
            let mut writer = Writer { out, keys };
            writer.doing(doing)?;
            route.as_ref().map_or(Ok(()), |route| writer.route(route))
        })
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut people = BTreeMap::new();
        input.list(|input| {
            let mut reader = Reader::new(input, keys);
            let id = reader.form()?;
            let is_there = reader.is_whole;
            let wish = Wishes::read(reader.input, keys)?;
            let has_route = reader.input.bool()?;
            let doing = reader.doing()?;
            let route = has_route.then(|| reader.route()).transpose()?;
            let does = reader.is_whole.then_some((doing, route));
            if is_there && people.insert(id, Kept { does, wish }).is_some() {
                return Err(input.wrong(format!("{id} does two things")));
            }
            Ok(())
        })?;
        Ok(Self(people))
    }
}

/// What everybody does, as one shard: a person does not say in which cell he is.
#[derive(Debug)]
pub struct Tasks;

/// Where everybody goes, as one shard.
#[derive(Debug)]
pub struct Routes;

/// Who is on which piece of furniture, as one shard.
#[derive(Debug)]
pub struct Seats;

macro_rules! sharding {
    ($($name:ident: $value:ty, $store:ident, $section:literal, $call:ident;)*) => {$(
        impl Sharding for $name {
            type Value = $value;
            const STORE: StoreKey<$value> = $store;
            const SECTION: SectionId = SectionId::new($section);

            fn place(_: FormId, _: &$value) -> Place {
                Place::Whole
            }

            fn write(
                value: &$value,
                keys: &SessionKeys<'_>,
                out: &mut SectionWriter,
            ) -> Result<(), SaveError> {
                Writer { out, keys }.$call(value)
            }

            fn read(
                input: &mut SectionReader<'_>,
                keys: &SessionKeys<'_>,
            ) -> Result<$value, SaveError> {
                let mut reader = Reader::new(input, keys);
                let value = reader.$call()?;
                if reader.is_whole {
                    return Ok(value);
                }
                Err(input.wrong("it names a form that is not in this game"))
            }
        }
    )*};
}

sharding! {
    Tasks: Doing, TASKS, "ai-tasks", doing;
    Routes: Route, ROUTES, "ai-routes", route;
    Seats: Seat, SEATS, "ai-seats", seat;
}

#[cfg(test)]
mod tests {
    use nvsim_save::{SaveFile, SaveHeader, Section};
    use nvsim_testkit::{Plugins, id};
    use nvsim_world::Space;

    use super::*;
    use crate::doing::{Now, Stage};
    use crate::grounds::Spot;
    use crate::way::Stop;

    /// Two plugins, or only the first of them.
    fn plugins(count: usize) -> Plugins {
        let all: [(&str, &[&str], &[_]); 2] =
            [("Base.esm", &[], &[]), ("Town.esp", &["Base.esm"], &[])];
        Plugins::new(&all[..count])
    }

    fn file(plugins: &Plugins) -> SaveFile {
        SaveFile::new(SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: plugins.order().iter().cloned().collect(),
            tick: 9,
        })
    }

    fn doing(task: FormId, now: Now) -> Doing {
        let at = [1.0, 2.5, -3.0];
        let space = Space::World(id(0, 5));
        Doing {
            task: Some(task),
            again: Tick(77),
            here: Spot { space, at },
            mark: Some((id(0, 6), true)),
            now,
        }
    }

    /// A route through this door.
    fn route(door: FormId) -> Route {
        let space = Space::Inside(id(0, 8));
        let stop = |door| Stop { at: [4.0; 3], door };
        Route {
            goal: Spot {
                space,
                at: [9.0; 3],
            },
            radius: 30.0,
            failed: 2,
            stage: Stage::Walks {
                stops: vec![stop(Some(door)), stop(None)],
                next: 1,
                space,
                left: 5.5,
                look_at: Tick(99),
            },
        }
    }

    fn seeks() -> Route {
        let route = route(id(0, 1));
        let (from, since, spent) = (route.goal, Tick(4), 800);
        let stage = Stage::Seeks { from, since, spent };
        Route { stage, ..route }
    }

    /// The section with these people, after it was written with two plugins and read with this many.
    fn read(people: &[(FormId, Doing, Option<Route>)], count: usize) -> AiSection {
        let kept = people.iter().map(|(id, doing, route)| {
            let does = Some((*doing, route.clone()));
            let wish = Asked::default();
            (*id, Kept { does, wish })
        });
        let section = AiSection(kept.collect());
        let two = plugins(2);
        let mut file = file(&two);
        file.put::<AiSection>(&section, &SessionKeys::new(two.order()))
            .unwrap();
        let now = plugins(count);
        let read = file.get::<AiSection>(&SessionKeys::new(now.order()));
        let read = read.unwrap().unwrap();
        assert_eq!(count == 2, read == section);
        read
    }

    #[test]
    fn everything_that_a_person_does_comes_back() {
        let nows = [
            Now::Begins,
            Now::Rests,
            Now::Goes,
            Now::Waits(Tick(3)),
            Now::GaveUp(Tick(4)),
        ];
        let people = (1..).zip(nows);
        let people = people.map(|(local, now)| {
            let routes = [None, Some(route(id(1, 9))), Some(seeks())];
            (
                id(1, local),
                doing(id(1, 7), now),
                routes[local as usize % 3].clone(),
            )
        });
        let mut people: Vec<_> = people.collect();
        let nothing = Doing {
            task: None,
            mark: None,
            ..people[0].1
        };
        people.push((id(0, 1), nothing, None));
        assert_eq!(read(&people, 2).0.len(), 6);
    }

    #[test]
    fn who_or_what_is_gone_with_a_plugin_is_not_kept() {
        let (base, town) = (id(0, 7), id(1, 7));
        let people = [
            (id(0, 1), doing(town, Now::Rests), None),
            (id(0, 2), doing(base, Now::Goes), Some(route(town))),
            (id(0, 3), doing(base, Now::Goes), Some(route(base))),
            (id(1, 4), doing(base, Now::Rests), None),
        ];
        let section = read(&people, 1);
        let does = section
            .0
            .iter()
            .map(|(id, kept)| (*id, kept.does.is_some()));
        let does: Vec<_> = does.collect();
        assert_eq!(
            does,
            [(id(0, 1), false), (id(0, 2), false), (id(0, 3), true)]
        );
    }

    #[test]
    fn a_damaged_section_is_refused_and_says_why() {
        let one = plugins(1);
        let keys = SessionKeys::new(one.order());
        let bytes = |people: &[u32], doing: Doing, route: Option<&Route>| {
            let people = people.iter().map(|local| {
                let (does, wish) = (Some((doing, route.cloned())), Asked::default());
                (id(0, *local), Kept { does, wish })
            });
            let mut file = file(&one);
            let section = AiSection(people.collect());
            file.put::<AiSection>(&section, &keys).unwrap();
            file.section(&AiSection::ID).unwrap().body().to_vec()
        };
        let refused = |body: Vec<u8>| {
            let mut file = file(&one);
            file.insert(Section::new(AiSection::ID, AiSection::VERSION, body));
            let read = file.get::<AiSection>(&keys);
            read.map(|_| ()).unwrap_err().to_string()
        };
        let fine = doing(id(0, 7), Now::Rests);
        let mut nowhere = fine;
        nowhere.here.at[1] = f32::NAN;
        let mut wide = seeks();
        wide.radius = f32::INFINITY;
        assert!(refused(bytes(&[1], nowhere, None)).contains("is no length"));
        assert!(refused(bytes(&[1], fine, Some(&wide))).contains("is no length"));
        // The kind of the step is the ninth byte from the end.
        let mut kind = bytes(&[1], fine, None);
        let at = kind.len() - 9;
        kind[at] = 9;
        assert!(refused(kind).contains("nobody is 9"));
        // Where two sections differ that have another second person is its number.
        let [mut two, other] = [2, 3].map(|local| bytes(&[1, local], fine, None));
        let at = two.iter().zip(&other).position(|(a, b)| a != b).unwrap();
        two[at] = 1;
        assert!(refused(two).contains("does two things"));
    }

    /// The hash of a value on its own.
    fn hash<T: nvsim_core::HashState>(value: &T) -> nvbase_digest::Sha256 {
        let mut hash = nvsim_core::StateHash::new(nvsim_core::Precision::Exact);
        hash.put(value);
        hash.finish()
    }

    #[test]
    fn whatever_differs_has_another_hash() {
        let spot = doing(id(0, 7), Now::Rests).here;
        let mut there = spot;
        there.at[2] = 60.0;
        let elsewhere = Spot {
            space: Space::Inside(id(0, 5)),
            ..spot
        };
        assert_ne!(hash(&spot), hash(&there));
        assert_ne!(hash(&spot), hash(&elsewhere));
        let base = doing(id(0, 7), Now::Rests);
        let mark = Some((id(0, 6), false));
        #[rustfmt::skip]
        let doings = [
            base,
            Doing { task: None, ..base },
            Doing { again: Tick(78), ..base },
            Doing { here: there, ..base },
            Doing { mark, ..base },
            Doing { mark: None, ..base },
            Doing { now: Now::Begins, ..base },
            Doing { now: Now::Waits(Tick(1)), ..base },
            Doing { now: Now::GaveUp(Tick(1)), ..base },
        ];
        let base = route(id(0, 9));
        let mut routes = vec![base.clone(), route(id(0, 3)), seeks()];
        routes.push(Route {
            goal: spot,
            ..base.clone()
        });
        routes.push(Route {
            radius: 31.0,
            ..base.clone()
        });
        routes.push(Route {
            failed: 3,
            ..base.clone()
        });
        for change in [
            |stops: &mut Vec<Stop>, _: &mut u32, _: &mut Tick| stops.truncate(1),
            |_: &mut Vec<Stop>, next: &mut u32, _: &mut Tick| *next = 0,
            |_: &mut Vec<Stop>, _: &mut u32, look_at: &mut Tick| *look_at = Tick(98),
        ] {
            let mut route = base.clone();
            if let Stage::Walks {
                stops,
                next,
                look_at,
                ..
            } = &mut route.stage
            {
                change(stops, next, look_at);
            }
            routes.push(route);
        }
        let mut hashes: Vec<_> = doings.iter().map(hash).collect();
        hashes.extend(routes.iter().map(hash));
        let count = hashes.len();
        hashes.sort_by_key(|hash| *hash.as_bytes());
        hashes.dedup();
        assert_eq!(hashes.len(), count);
    }
}
