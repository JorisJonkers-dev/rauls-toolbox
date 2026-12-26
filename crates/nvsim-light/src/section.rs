// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Forms, HashState, Start, StoreKey, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};
use nvsim_world::forms::reference::find;

use crate::changed::finite;
use crate::forms::cell::SET_IN_PLAY;
use crate::near::begin;
use crate::stores::lamps::{LAMPS, RADII, is_lamp};
use crate::stores::rooms::{CELLS, LINKS, TEMPLATES, is_room, is_template};
use crate::{Changed, LampValue, Marks, Numbered, RoomValue};

/// The section `light`: what play has set of the light, and nothing that a plugin says.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightSection {
    cells: BTreeMap<StableKey, Changed<RoomValue>>,
    templates: BTreeMap<StableKey, Changed<RoomValue>>,
    lamps: BTreeMap<StableKey, Changed<LampValue>>,
    links: BTreeMap<StableKey, Option<StableKey>>,
    radii: BTreeMap<StableKey, f32>,
}

impl DomainSection for LightSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let mut section = asleep;
        add(&mut section.cells, stores, CELLS, *keys)?;
        add(&mut section.templates, stores, TEMPLATES, *keys)?;
        add(&mut section.lamps, stores, LAMPS, *keys)?;
        add(&mut section.radii, stores, RADII, *keys)?;
        for (id, link) in stores.get(LINKS).iter() {
            let link = link.map(|link| keys.to_stable(link)).transpose()?;
            section.links.insert(keys.to_stable(id)?, link);
        }
        Ok(section)
    }

    /// What was set of a form goes with its plugin, and is back with it. A bond sleeps when either end is gone, and the
    /// room or the template follows its plugin meanwhile. What play makes of it then counts.
    ///
    /// The light near the players is worked out again from all of it, and from where every reference is. So this section
    /// comes after those that put references somewhere or take them out of the world: those of `nvsim-world`,
    /// `nvsim-actors` and `nvsim-items`.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        put_back(&mut self.cells, stores, CELLS, *keys, is_room);
        put_back(&mut self.templates, stores, TEMPLATES, *keys, is_template);
        put_back(&mut self.lamps, stores, LAMPS, *keys, is_lamp);
        put_back(&mut self.radii, stores, RADII, *keys, |forms, id| {
            find(forms, id).is_some()
        });
        self.links.retain(|key, link| {
            let forms = stores.forms();
            let Some(id) = keys.from_stable(key) else {
                return true;
            };
            let is_end = match (is_room(forms, id), is_template(forms, id)) {
                (true, _) => is_template,
                (_, true) => is_room,
                _ => return true,
            };
            let there = |key: &StableKey| keys.from_stable(key).filter(|id| is_end(forms, *id));
            let end = link.as_ref().map(there);
            if end == Some(None) {
                return true;
            }
            let mut links = stores.get_mut(LINKS).at(Tick(0), &Start::ORIGIN);
            links.insert(id, end.flatten());
            false
        });
        begin(stores);
        self
    }
}

/// Adds what a store holds, by names that outlast a load order.
fn add<T: Clone + 'static>(
    all: &mut BTreeMap<StableKey, T>,
    stores: &Stores,
    store: StoreKey<T>,
    keys: SessionKeys<'_>,
) -> Result<(), SaveError> {
    for (id, value) in stores.get(store).iter() {
        all.insert(keys.to_stable(id)?, value.clone());
    }
    Ok(())
}

/// Puts back what belongs to a form that is there, and leaves the rest.
fn put_back<T: Clone + HashState + 'static>(
    all: &mut BTreeMap<StableKey, T>,
    stores: &mut Stores,
    store: StoreKey<T>,
    keys: SessionKeys<'_>,
    is_there: impl Fn(Forms<'_>, FormId) -> bool,
) {
    all.retain(|key, value| {
        let id = keys.from_stable(key);
        let Some(id) = id.filter(|id| is_there(stores.forms(), *id)) else {
            return true;
        };
        let mut store = stores.get_mut(store).at(Tick(0), &Start::ORIGIN);
        store.insert(id, value.clone());
        false
    });
}

/// Version 1 has five lists, each in the order of the names. An item of the first three is a cell, a template or a lamp
/// with a [`Changed`]. An item of the fourth is a cell or a template, whether it follows something, and what. An item of
/// the fifth is a reference and its radius as `f32`.
impl SaveSection for LightSection {
    type State = Self;
    const ID: SectionId = SectionId::new("light");
    const VERSION: u32 = 1;
    // Without it every light is as its plugin has it, and the game can go on.
    const CAN_START_EMPTY: bool = true;

    fn write(state: &Self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_all(&state.cells, out, Changed::write)?;
        write_all(&state.templates, out, Changed::write)?;
        write_all(&state.lamps, out, Changed::write)?;
        write_all(&state.links, out, |link, out| {
            out.bool(link.is_some());
            link.as_ref().map_or(Ok(()), |link| out.form(link))
        })?;
        write_all(&state.radii, out, |radius, out| {
            out.f32(*radius);
            Ok(())
        })
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
        Ok(Self {
            cells: read_changed(input, SET_IN_PLAY)?,
            templates: read_changed(input, Marks::default())?,
            lamps: read_changed(input, Marks(u32::MAX))?,
            links: read_all(input, |input| {
                let is_one = input.bool()?;
                is_one.then(|| input.form()).transpose()
            })?,
            radii: read_all(input, |input| {
                let radius = finite(input.f32()?).ok().filter(|radius| *radius >= 0.0);
                radius.ok_or_else(|| input.wrong("a radius is not a number from 0 on"))
            })?,
        })
    }
}

fn write_all<T>(
    all: &BTreeMap<StableKey, T>,
    out: &mut SectionWriter,
    write: impl Fn(&T, &mut SectionWriter) -> Result<(), SaveError>,
) -> Result<(), SaveError> {
    out.list(all, |out, (key, value)| {
        out.form(key)?;
        write(value, out)
    })
}

fn read_all<T>(
    input: &mut SectionReader<'_>,
    read: impl Fn(&mut SectionReader<'_>) -> Result<T, SaveError>,
) -> Result<BTreeMap<StableKey, T>, SaveError> {
    let mut all = BTreeMap::new();
    input.list(|input| {
        let key = input.form()?;
        let value = read(input)?;
        if all.contains_key(&key) {
            return Err(input.wrong(format!("the light of {key} is there twice")));
        }
        all.insert(key, value);
        Ok(())
    })?;
    Ok(all)
}

fn read_changed<V: Numbered>(
    input: &mut SectionReader<'_>,
    can: Marks,
) -> Result<BTreeMap<StableKey, Changed<V>>, SaveError> {
    read_all(input, |input| Changed::read(input, can))
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvsim_core::Precision;
    use nvsim_save::SaveFile;
    use nvsim_testkit::{CellSpec, Plugins, inner_cells};

    use super::*;
    use crate::stores::lamps::{Lamps, set_lamp_mark, set_lamp_value, set_radius};
    use crate::stores::rooms::{
        Rooms, copy_room, set_room_value, set_template, set_template_value,
    };
    use crate::testing::{Game, at, id, lamp, light, placed, room, shines, template};

    const ROOM: u32 = 0x10;
    const TEMPLATE: u32 = 0x50;
    const LAMP: u32 = 0x40;
    const HANGS: u32 = 0x30;
    /// The byte that a file has before its own forms, behind one master.
    const OWN: u32 = 0x0100_0000;

    /// A room with a lamp in it, and a template, for a file whose own forms begin like this.
    fn file(own: u32) -> PluginFile {
        let of = |mut record: RecordSpec| {
            record.form_id += own;
            record
        };
        let hangs = placed(HANGS, own + LAMP, [0.0; 3]);
        let inside = CellSpec::new(of(room(ROOM, &light(1))), vec![of(hangs)]);
        let file = PluginFile::new()
            .group(GroupSpec::top(b"LGTM").record(of(template(TEMPLATE, &light(100)))))
            .group(GroupSpec::top(b"LIGH").record(of(lamp(LAMP, &shines(512.0)))));
        file.group(inner_cells(vec![inside]))
    }

    /// The same twice: in a plugin that is always there, and in one that can be missing or come later.
    fn game(plugins: &[&str]) -> Game {
        let files = plugins.iter().map(|name| match *name {
            "Base.esm" => (*name, file(0)),
            "Lamps.esp" => (*name, file(OWN).master("Base.esm")),
            _ => (*name, PluginFile::new()),
        });
        let game = Game::new(&Plugins::from_files(&files.collect::<Vec<_>>()));
        assert_eq!(game.told(), [""; 0]);
        game
    }

    const RED: RoomValue = RoomValue::Ambient(crate::Part::Red);

    /// Sets something of everything that the plugin in this place has.
    fn plays(stores: &mut Stores, slot: u32) {
        let of = |local| id(slot, local);
        at(stores, 1, |change| {
            set_room_value(change, of(ROOM), RED, 9.0).unwrap();
            set_template(change, of(ROOM), Some(of(TEMPLATE))).unwrap();
            set_template_value(change, of(TEMPLATE), RoomValue::FogFar, 0.5).unwrap();
            copy_room(change, of(TEMPLATE), Some(of(ROOM))).unwrap();
            set_lamp_value(change, of(LAMP), LampValue::Fade, 0.25).unwrap();
            set_lamp_mark(change, of(LAMP), 5, true).unwrap();
            set_radius(change, of(HANGS), 33.5).unwrap();
        });
    }

    /// Saves and loads into a new game, and returns what sleeps there.
    fn load(
        from: &Game,
        stores: &Stores,
        asleep: LightSection,
        to: &Game,
    ) -> (Stores, LightSection) {
        let mut file = SaveFile::new(from.header());
        let section = LightSection::of(stores, &from.keys(), asleep).unwrap();
        file.put::<LightSection>(&section, &from.keys()).unwrap();
        let file = SaveFile::read(&file.to_bytes().unwrap()).unwrap();
        let section = file.get::<LightSection>(&to.keys()).unwrap().unwrap();
        let mut stores = to.stores();
        let asleep = section.restore(&mut stores, &to.keys());
        (stores, asleep)
    }

    fn hash(stores: &Stores) -> [Option<nvbase_digest::Sha256>; 5] {
        let ids = [
            CELLS.id(),
            TEMPLATES.id(),
            LAMPS.id(),
            LINKS.id(),
            RADII.id(),
        ];
        ids.map(|id| stores.digest_of(id, Precision::Exact))
    }

    #[test]
    fn what_a_script_has_set_is_there_after_a_load_also_in_another_order() {
        let game = game(&["Base.esm", "Lamps.esp"]);
        let mut stores = game.stores();
        plays(&mut stores, 1);
        let (loaded, asleep) = load(&game, &stores, LightSection::default(), &game);
        assert_eq!(asleep, LightSection::default());
        assert_eq!(hash(&loaded), hash(&stores));

        let later = self::game(&["Base.esm", "Other.esp", "Lamps.esp"]);
        let (mut moved, asleep) = load(&game, &stores, LightSection::default(), &later);
        assert_eq!(asleep, LightSection::default());
        at(&mut moved, 1, |change| {
            let (rooms, lamps) = (Rooms::of(change), Lamps::of(change));
            let cell = rooms.cell(id(2, ROOM)).unwrap();
            assert_eq!(cell.own.unwrap().ambient[0], 9);
            assert_eq!(cell.template, Some(id(2, TEMPLATE)));
            assert_eq!(rooms.copied(id(2, TEMPLATE)), Some(id(2, ROOM)));
            let lamp = lamps.hanging(id(2, HANGS)).unwrap();
            assert_eq!([lamp.radius, lamp.fade], [33.5, 0.25]);
            assert_eq!(lamp.marks.0, 0x21);
            // The same forms of the other plugin are as they were.
            assert_eq!(rooms.light(id(0, ROOM)), Some(light(1)));
            assert_eq!(lamps.hanging(id(0, HANGS)), Some(shines(512.0)));
        });
    }

    #[test]
    fn what_a_script_has_set_goes_with_its_plugin_and_comes_back_with_it() {
        let whole = game(&["Base.esm", "Lamps.esp"]);
        let alone = game(&["Base.esm"]);
        let mut stores = whole.stores();
        plays(&mut stores, 1);
        // The room that stays follows the template that goes.
        at(&mut stores, 2, |change| {
            set_template(change, id(0, ROOM), Some(id(1, TEMPLATE))).unwrap();
            set_room_value(change, id(0, ROOM), RED, 8.0).unwrap();
        });
        let before = hash(&stores);
        let (mut without, asleep) = load(&whole, &stores, LightSection::default(), &alone);
        at(&mut without, 1, |change| {
            let cell = Rooms::of(change).cell(id(0, ROOM)).unwrap();
            assert_eq!(cell.own.unwrap().ambient[0], 8);
            assert_eq!(cell.template, None);
        });
        assert_eq!(asleep.links.len(), 3);
        assert_eq!(without.get(CELLS).len(), 1);
        assert!(without.get(LAMPS).is_empty() && without.get(RADII).is_empty());

        let (back, asleep) = load(&alone, &without, asleep, &whole);
        assert_eq!(asleep, LightSection::default());
        assert_eq!(hash(&back), before);
    }

    #[test]
    fn a_template_that_the_room_got_meanwhile_counts() {
        let whole = game(&["Base.esm", "Lamps.esp"]);
        let alone = game(&["Base.esm"]);
        let mut stores = whole.stores();
        let gives = |stores: &mut Stores, template| {
            at(stores, 1, |change| {
                set_template(change, id(0, ROOM), Some(template)).unwrap();
            });
        };
        gives(&mut stores, id(1, TEMPLATE));
        let (mut without, asleep) = load(&whole, &stores, LightSection::default(), &alone);
        gives(&mut without, id(0, TEMPLATE));
        let (back, _) = load(&alone, &without, asleep, &whole);
        assert_eq!(
            back.get(LINKS).get(id(0, ROOM)),
            Some(&Some(id(0, TEMPLATE)))
        );
    }

    /// The same section, with bytes that a test writes.
    struct ByHand;
    type Bytes = Box<dyn Fn(&mut SectionWriter) -> Result<(), SaveError>>;

    impl SaveSection for ByHand {
        type State = Bytes;
        const ID: SectionId = LightSection::ID;
        const VERSION: u32 = LightSection::VERSION;
        const CAN_START_EMPTY: bool = true;

        fn write(
            state: &Bytes,
            _: &SessionKeys<'_>,
            out: &mut SectionWriter,
        ) -> Result<(), SaveError> {
            state(out)
        }

        fn read(_: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Bytes, SaveError> {
            unreachable!("only the section itself is read")
        }
    }

    fn nothing(out: &mut SectionWriter) -> Result<(), SaveError> {
        out.list([0_u8; 0], |_, _| Ok(()))
    }

    #[test]
    fn a_section_that_no_game_wrote_is_refused() {
        let game = game(&["Base.esm"]);
        let key = game.keys().to_stable(id(0, ROOM)).unwrap();
        let cells = |count: usize, values: &'static [(u8, f32)], marks: [u32; 2]| -> Bytes {
            let keys = vec![key.clone(); count];
            Box::new(move |out| {
                out.list(&keys, |out, key| {
                    out.form(key)?;
                    out.list(values, |out, (which, to)| {
                        out.u8(*which);
                        out.f32(*to);
                        Ok(())
                    })?;
                    let [decided, on] = marks;
                    out.u32(decided);
                    out.u32(on);
                    Ok(())
                })?;
                (0..4).try_for_each(|_| nothing(out))
            })
        };
        let place = key.clone();
        let radius: Bytes = Box::new(move |out| {
            (0..4).try_for_each(|_| nothing(out))?;
            out.list([&place], |out, key| {
                out.form(key)?;
                out.f32(-1.0);
                Ok(())
            })
        });
        let read = |bytes: &Bytes| {
            let mut file = SaveFile::new(game.header());
            file.put::<ByHand>(bytes, &game.keys()).unwrap();
            file.get::<LightSection>(&game.keys())
        };
        assert!(
            read(&cells(1, &[(15, 1.0)], [0x180, 0x80]))
                .unwrap()
                .is_some()
        );
        let bad = [
            (cells(1, &[(16, 1.0)], [0; 2]), "a light has no such number"),
            (
                cells(1, &[(1, f32::NAN)], [0; 2]),
                "NaN is no number of a light",
            ),
            (
                cells(1, &[(1, 1.0), (1, 2.0)], [0; 2]),
                "Ambient(Green) was set twice",
            ),
            (cells(1, &[], [1, 3]), "a mark is set that nobody has set"),
            (
                cells(1, &[], [1 << 17, 0]),
                "a mark was set that nobody can set",
            ),
            (cells(1, &[], [1, 1]), "a mark was set that nobody can set"),
            (cells(2, &[], [0; 2]), "is there twice"),
            (radius, "a radius is not a number from 0 on"),
        ];
        for (bytes, why) in &bad {
            let told = read(bytes).unwrap_err().to_string();
            assert!(told.contains(why), "{told}");
        }
    }
}
