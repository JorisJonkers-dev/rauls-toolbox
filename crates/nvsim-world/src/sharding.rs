// SPDX-License-Identifier: GPL-3.0-only

//! How the stores of the attended cells are cut, so that two machines repair what differs without a copy of the whole
//! state. Each is one piece, because it is small.
//!
//! The side of the square is not here. Only a command changes it, so a machine with another one has missed a command, and
//! needs the whole state.

use nvdata_resolve::FormId;
use nvsim_core::{Place, Sharding, StoreKey};
use nvsim_save::{SaveError, SectionId, SectionReader, SectionWriter, SessionKeys};

use crate::CellPlace;
use crate::stores::attended::{ATTENDED, CENTRES};

/// The cells that are near a player.
#[derive(Debug)]
pub struct Attended;

/// The cell in the middle of what each player attends.
#[derive(Debug)]
pub struct Centres;

impl Sharding for Attended {
    type Value = CellPlace;
    const STORE: StoreKey<CellPlace> = ATTENDED;
    const SECTION: SectionId = SectionId::new("attended-cells");

    fn place(_: FormId, _: &CellPlace) -> Place {
        Place::Whole
    }

    fn write(
        place: &CellPlace,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        place.write(*keys, out)
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<CellPlace, SaveError> {
        there(input, *keys)
    }
}

impl Sharding for Centres {
    type Value = CellPlace;
    const STORE: StoreKey<CellPlace> = CENTRES;
    const SECTION: SectionId = SectionId::new("attended-from");

    fn place(_: FormId, _: &CellPlace) -> Place {
        Place::Whole
    }

    fn write(
        place: &CellPlace,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        place.write(*keys, out)
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<CellPlace, SaveError> {
        there(input, *keys)
    }
}

/// A place whose plugin is there, which it is on all machines of a session.
fn there(input: &mut SectionReader<'_>, keys: SessionKeys<'_>) -> Result<CellPlace, SaveError> {
    let place = CellPlace::read(input, keys)?;
    place.ok_or_else(|| input.wrong("no plugin here has this cell"))
}

#[cfg(test)]
mod tests {
    use nvdata_resolve::LoadOrder;
    use nvsim_core::{ShardMap, ShardSnapshot, SimLoop};
    use nvsim_save::Packed;

    use super::*;
    use crate::testing::{Game, Hands, cell, id, looped, made, small_world};
    use crate::{Body, Position, Space, WorldCommand, WorldEvent};

    /// A machine after a tick with one player, who stands at this X.
    fn machine(game: &Game, x: f32) -> SimLoop<WorldCommand, WorldEvent> {
        let players = Hands::default();
        let (id, space) = (made(0), Space::World(id(0, 1)));
        let at = Position::new([x, 0.0, 0.0]).unwrap();
        players.0.lock().unwrap().push(Body { id, space, at });
        let mut sim = looped(game, players);
        sim.run(1, |_| ());
        sim
    }

    #[test]
    fn a_machine_that_attends_other_cells_is_repaired_without_the_whole_state() {
        let cells = (0..9).map(|x| (cell(0x20 + x, Some([x.cast_signed(), 0])), Vec::new()));
        let game = small_world(cells.collect());
        let (host, mut peer) = (machine(&game, 0.0), machine(&game, 20_000.0));
        let map = ShardMap::new().with::<Attended>().with::<Centres>();
        let hashes = |sim: &SimLoop<_, _>| map.hashes(sim.world().stores());
        let differing = hashes(&host).differing(&hashes(&peer));
        let stores: Vec<_> = differing.iter().map(|shard| shard.store).collect();
        assert_eq!(stores, [ATTENDED.id(), CENTRES.id()]);

        let (keys, tick) = (game.keys(), host.world().tick());
        let taken = map.take(host.world().stores(), tick, &differing, &keys);
        let taken = taken.unwrap().to_bytes().unwrap();
        let snapshot = ShardSnapshot::read(&taken).unwrap();
        peer.repair(&map, &snapshot, &keys).unwrap();
        assert_eq!(hashes(&host), hashes(&peer));
        let attended = peer.world().stores().get(ATTENDED).iter();
        let attended: Vec<_> = attended.map(|(cell, _)| cell).collect();
        assert_eq!(attended, [0x20, 0x21, 0x22].map(|cell| id(0, cell)));
    }

    #[test]
    fn what_cannot_be_is_not_read() {
        let (here, there) = (["B.esp", "C.esp"], ["B.esp", "D.esp"]);
        let [here, there] = [here, there].map(|names| LoadOrder::from_names(names).unwrap());
        let (here, there) = (SessionKeys::new(&here), SessionKeys::new(&there));
        let room = CellPlace::Room(id(1, 3));
        let packed = Packed::new(1, |out| Attended::write(&room, &here, out)).unwrap();
        let read = |keys: SessionKeys<'_>| {
            let read = packed.open(Attended::SECTION, &[], keys, |input| {
                Centres::read(input, &keys)
            });
            read.map(|opened| opened.value)
        };
        assert_eq!(read(here), Ok(room));
        let error = read(there).unwrap_err().to_string();
        assert!(error.contains("no plugin here has this cell"), "{error}");
    }
}
