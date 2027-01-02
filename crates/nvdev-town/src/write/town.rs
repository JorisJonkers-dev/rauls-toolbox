// SPDX-License-Identifier: GPL-3.0-only

//! What the kits put into the town.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::resume_unwind;
use std::thread;

use nvdata_testkit::plugin_file::RecordSpec;

use super::pictures::Pictures;
use super::records::{FIRST_PUT, first, is_sown, known_as, own_id, recorded, room_id};
use crate::kit::{Bone, Frame, IDS, Kit, Map, Name, Person, Piece, Solid, With};

/// The open, or an inner room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Space {
    /// The town under the sky.
    #[default]
    Open,
    /// An inner room, by its number in [`Town::rooms`].
    Room(u32),
}

/// Something that was put into the town: its number in [`Town::puts`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Placed(pub(super) u32);

/// A piece in its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Put {
    /// Which piece.
    pub piece: Name,
    /// Where. The height counts from 0 and not from the ground.
    pub at: [f32; 3],
    /// Its turn in radians: see [`Town::put_free`].
    pub turn: [f32; 3],
    /// How large: 1 is as it was made.
    pub scale: f32,
    /// In the open or in a room.
    pub space: Space,
    /// Where it leads, for a door.
    pub leads_to: Option<Placed>,
}

/// Everything that stands in the town.
#[derive(Debug, Clone)]
pub struct Town {
    map: Map,
    puts: Vec<Put>,
    rooms: Vec<&'static str>,
    /// The kits that were asked for, and none other.
    asked: BTreeSet<&'static str>,
    /// Those that a kit has made, and not only asked for.
    made: BTreeSet<&'static str>,
    people: Vec<(Person, Frame, Space)>,
    records: Vec<RecordSpec>,
}

impl Town {
    /// An empty town on this land.
    #[must_use]
    pub const fn new(map: Map) -> Self {
        Self {
            map,
            puts: Vec::new(),
            rooms: Vec::new(),
            asked: BTreeSet::new(),
            made: BTreeSet::new(),
            people: Vec::new(),
            records: Vec::new(),
        }
    }

    /// Puts a piece there. Its height counts from the ground, and in a room from the floor.
    pub fn put(&mut self, piece: &Name, at: Frame, space: Space) -> Placed {
        let [x, y, z] = at.at;
        let ground = match space {
            Space::Open => self.map.height(x, z),
            Space::Room(_) => 0.0,
        };
        self.put_free(piece, [x, ground + y, z], [0.0, at.yaw, 0.0], 1.0, space)
    }

    /// Puts a piece anywhere, at any angle and in any size. The height counts from 0 and not from the ground. The angles are
    /// in radians about X, Y and Z, each against the clock when seen from the positive end of its axis; the piece is turned
    /// about Z first, then about X, then about Y, so `[0, yaw, 0]` is the turn of a [`Frame`].
    ///
    /// # Panics
    ///
    /// Panics when there are 2^32 things.
    pub fn put_free(
        &mut self,
        piece: &Name,
        at: [f32; 3],
        turn: [f32; 3],
        scale: f32,
        space: Space,
    ) -> Placed {
        let number = u32::try_from(self.puts.len()).expect("a town has fewer things");
        self.puts.push(Put {
            piece: piece.clone(),
            at,
            turn,
            scale,
            space,
            leads_to: None,
        });
        Placed(number)
    }

    /// A new inner room. Its floor is at height 0.
    ///
    /// # Panics
    ///
    /// Panics when a kit has made a room with this name before.
    pub fn room(&mut self, name: &'static str) -> Space {
        assert!(self.made.insert(name), "two rooms are called {name}");
        self.in_room(name)
    }

    /// The room with this name, which another kit makes, before or after this one: for the furniture and the people in it.
    /// The rooms of the views are `house-5` and `diner`.
    ///
    /// # Panics
    ///
    /// Panics when there are 2^32 rooms.
    pub fn in_room(&mut self, name: &'static str) -> Space {
        let found = self.rooms.iter().position(|room| *room == name);
        let number = found.unwrap_or_else(|| {
            self.rooms.push(name);
            self.rooms.len() - 1
        });
        Space::Room(u32::try_from(number).expect("a town has few rooms"))
    }

    /// Whether a kit is one of those that were asked for, so a piece of it can stand in the town.
    #[must_use]
    pub fn has_kit(&self, kit: &str) -> bool {
        self.asked.contains(kit)
    }

    /// Whether a kit has made the room with this name.
    #[must_use]
    pub fn has_room(&self, name: &str) -> bool {
        self.made.contains(name)
    }

    /// Two doors lead to each other. Who comes through one stands a metre before the front of the other, on its -Z side and in
    /// the middle of its width, with the back to it. So a door in the open looks to the street, and one in a room into the room.
    pub fn leads(&mut self, door: Placed, to: Placed) {
        self.puts[door.0 as usize].leads_to = Some(to);
        self.puts[to.0 as usize].leads_to = Some(door);
    }

    /// Puts somebody there. The height counts as in [`Town::put`].
    pub fn person(&mut self, who: Person, at: Frame, space: Space) {
        self.people.push((who, at, space));
    }

    /// Adds a record for which there is no word yet. Its id is one of the kit's own; the pieces have the first ones in their
    /// order, so take one from half of [`IDS`] on.
    pub fn record(&mut self, raw: RecordSpec) {
        self.records.push(raw);
    }

    /// The land.
    #[must_use]
    pub const fn map(&self) -> &Map {
        &self.map
    }

    /// The pieces in their places, in the order in which they came.
    #[must_use]
    pub fn puts(&self) -> &[Put] {
        &self.puts
    }

    /// The names of the rooms, with those that a kit only asked for.
    #[must_use]
    pub fn rooms(&self) -> &[&'static str] {
        &self.rooms
    }

    /// The people with their places.
    #[must_use]
    pub fn people(&self) -> &[(Person, Frame, Space)] {
        &self.people
    }

    /// The records that kits wrote themselves.
    #[must_use]
    pub fn records(&self) -> &[RecordSpec] {
        &self.records
    }
}

/// The editor ids that are taken, and who has each. Large and small letters are the same there, and what lies between two
/// words is left out: `wall_2` and `wall2` are two files and one editor id.
#[derive(Default)]
struct EditorIds(BTreeMap<String, String>);

impl EditorIds {
    /// Takes one, and says who had it before.
    fn take(&mut self, id: &str, who: &str) -> Option<String> {
        let before = self.0.insert(id.to_ascii_lowercase(), who.to_owned())?;
        Some(format!("{who}: it has the editor id {id}, as {before} has"))
    }
}

/// What is wrong with a piece alone: its name, its parts, their bones and its solids.
fn wrong_piece(piece: &Piece, bones: &[Bone]) -> Vec<String> {
    let mut found = Vec::new();
    let sound = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    if piece.name.piece.is_empty() || !piece.name.piece.chars().all(sound) {
        found.push("small letters, digits and `_` only".to_owned());
    }
    for part in piece.near.iter().chain(&piece.far) {
        found.extend(part.problem());
        let own = part.skin.iter().flat_map(|skin| &skin.bones);
        let lost = own.filter(|name| !bones.iter().any(|bone| bone.name == **name));
        found.extend(lost.map(|name| format!("no body has the bone {name}")));
    }
    found.extend(piece.solid.iter().filter_map(Solid::problem));
    found
}

/// What is wrong with the files that the kit with this name brings itself. `paths` holds those of its pieces and of the kits
/// before it.
fn wrong_files(
    name: &str,
    files: &[(String, Vec<u8>)],
    paths: &mut BTreeSet<String>,
) -> Vec<String> {
    let own = format!(r"\town\{name}\");
    let mut found = Vec::new();
    for (path, bytes) in files {
        if !path.contains(&own) || path.to_ascii_lowercase() != *path || path.contains('/') {
            found.push(format!(
                r"{name}: {path} is not a path like meshes{own}file.nif in small letters"
            ));
        }
        if bytes.is_empty() {
            found.push(format!("{name}: {path} is empty"));
        }
        if !paths.insert(path.clone()) {
            found.push(format!("{name}: there are two of {path}"));
        }
    }
    found
}

/// What is wrong with these kits, each line with the name of the kit or the piece. The test of a kit calls it with
/// itself alone, or with one part of it when the kit is divided for its tests.
#[must_use]
pub fn problems(kits: &[&dyn Kit], with: &With) -> Vec<String> {
    made(kits, with).wrong
}

/// What the kits made.
pub(super) struct Made {
    /// The pieces of all of them, each with its id.
    pub(super) pieces: Vec<(u32, Piece)>,
    /// The files that they bring themselves.
    pub(super) files: Vec<(String, Vec<u8>)>,
    /// Everything in its place.
    pub(super) town: Town,
    /// What is wrong with it: see [`problems`].
    pub(super) wrong: Vec<String>,
}

/// The pieces of each kit. Every kit makes its own on a thread, and the order stays.
fn pieces(kits: &[&dyn Kit], with: &With) -> Vec<Vec<Piece>> {
    thread::scope(|scope| {
        let hands = kits.iter().map(|kit| scope.spawn(|| kit.pieces(with)));
        let hands: Vec<_> = hands.collect();
        let made = hands.into_iter().map(thread::ScopedJoinHandle::join);
        made.map(|made| made.unwrap_or_else(|why| resume_unwind(why)))
            .collect()
    })
}

/// Two people with one name, and those who have the name of something else.
fn wrong_people(town: &Town, editor_ids: &mut EditorIds) -> Vec<String> {
    let mut found = Vec::new();
    let mut people = BTreeSet::new();
    for (person, ..) in &town.people {
        let id = known_as(person.name);
        if !people.insert(person.name) {
            found.push(format!("two people are called {}", person.name));
        } else if !town
            .records
            .iter()
            .any(|record| record.sig == *b"NPC_" && own_id(record).as_ref() == Some(&id))
        {
            found.extend(editor_ids.take(&id, person.name));
        }
    }
    found
}

/// Rooms in which nothing stands, and those that have the name of something else.
fn wrong_rooms(town: &Town, editor_ids: &mut EditorIds) -> Vec<String> {
    let mut found = Vec::new();
    for (room, number) in town.rooms.iter().zip(0..) {
        found.extend(editor_ids.take(&room_id(room), &format!("the room {room}")));
        let here = Space::Room(number);
        if town.has_room(room) && !town.puts.iter().any(|put| put.space == here) {
            found.push(format!("the room {room} is empty"));
        }
    }
    found
}

/// What is wrong with the records that a kit added to the town: their ids and their editor ids.
fn wrong_records(
    name: &str,
    ids: u32,
    records: &[RecordSpec],
    own: &mut BTreeSet<u32>,
    editor_ids: &mut EditorIds,
) -> Vec<String> {
    let mut found = Vec::new();
    for record in records {
        let id = record.form_id;
        let sig = String::from_utf8_lossy(&record.sig);
        let which = format!("the {sig} {id:#x} of {name}");
        if id < ids + IDS / 2 || id >= ids + IDS {
            found.push(format!(
                "{which}: its id is not in the second half of the kit's"
            ));
        }
        if !own.insert(id) {
            found.push(format!("{which}: there are two of it"));
        }
        if let Some(editor_id) = own_id(record) {
            found.extend(editor_ids.take(&editor_id, &which));
        }
    }
    found
}

/// What stands in the town and is none of these pieces, or a piece that cannot stand. Only the names that somebody asks for.
fn wrong_stands(
    town: &Town,
    pieces: &[(u32, Piece)],
    asks_for: impl Fn(&Name) -> bool,
) -> Vec<String> {
    let made: BTreeMap<_, _> = pieces
        .iter()
        .map(|(_, piece)| (&piece.name, &piece.kind))
        .collect();
    let stands: BTreeSet<_> = town.puts.iter().map(|put| &put.piece).collect();
    let stands = stands.into_iter().filter(|name| asks_for(name));
    let wrong = stands.filter_map(|name| {
        let why = match made.get(name) {
            None => "it stands in the town and nobody makes it",
            // What people have on them: files without a record.
            Some(kind) if !recorded(kind) => "it stands in the town and has no record",
            Some(kind) if is_sown(kind) => "it is put there, and it grows by itself",
            Some(_) => return None,
        };
        Some(format!("{}: {why}", name.file()))
    });
    wrong.collect()
}

/// What is wrong with the pieces of one kit that stand in the whole town. Another kit can put them there, and does it only
/// when both are asked for, so the kit alone does not show it. These are all the pieces of the kit, or of a part of it: then
/// nothing of the kit may stand anywhere but what is in this part, because no part knows the others.
#[cfg(test)]
pub(super) fn wrong_among_all(kit: &str, pieces: &[(u32, Piece)]) -> Vec<String> {
    let map = Map::tamarisk();
    let mut town = Town::new(map.clone());
    let all = crate::kits::all();
    town.asked = all.iter().map(|(_, kit)| kit.name()).collect();
    for (_, kit) in &all {
        kit.place(&map, &mut town);
    }
    wrong_stands(&town, pieces, |name| name.kit == kit)
}

/// Asks each kit once for all that it has, and looks at it.
pub(super) fn made(kits: &[&dyn Kit], with: &With) -> Made {
    let map = Map::tamarisk();
    let (mut all, mut brought) = (Vec::new(), Vec::new());
    let mut town = Town::new(map.clone());
    town.asked = kits.iter().map(|kit| kit.name()).collect();
    let mut found = Vec::new();
    let mut ids: BTreeMap<u32, &str> = BTreeMap::new();
    let mut names = BTreeSet::new();
    let mut editor_ids = EditorIds::default();
    for record in first(&[], &[], &mut Pictures::default()) {
        if let Some(id) = own_id(&record) {
            found.extend(editor_ids.take(&id, "the town itself"));
        }
    }
    let mut own = BTreeSet::new();
    let mut paths = BTreeSet::new();
    let bones = with.bodies.body(false, 0.5).bones;
    for (kit, pieces) in kits.iter().zip(pieces(kits, with)) {
        let name = kit.name();
        // The ids below the first kit are those of the land and the cells, and what is placed has its ids above the kits.
        if kit.ids() == 0 || !kit.ids().is_multiple_of(IDS) || kit.ids() >= FIRST_PUT {
            found.push(format!("{name}: its ids begin at {:#x}", kit.ids()));
        }
        if let Some(other) = ids.insert(kit.ids(), name) {
            found.push(format!("{name}: it has the ids of {other}"));
        }
        for piece in &pieces {
            let file = piece.name.file();
            if piece.name.kit != name {
                found.push(format!("{file}: it is a piece of {name}"));
            }
            let wrong = wrong_piece(piece, &bones);
            found.extend(wrong.iter().map(|problem| format!("{file}: {problem}")));
            if names.contains(&piece.name) {
                found.push(format!("{file}: there are two of it"));
            } else {
                found.extend(editor_ids.take(&piece.name.editor_id(), &file));
            }
            if !piece.far.is_empty() {
                paths.insert(piece.name.far_file());
            }
            paths.insert(file);
            names.insert(piece.name.clone());
        }
        all.extend((kit.ids()..).zip(pieces));
        let files = kit.files();
        found.extend(wrong_files(name, &files, &mut paths));
        brought.extend(files);
        let before = town.records.len();
        kit.place(&map, &mut town);
        found.extend(wrong_records(
            name,
            kit.ids(),
            &town.records[before..],
            &mut own,
            &mut editor_ids,
        ));
    }
    found.extend(wrong_people(&town, &mut editor_ids));
    found.extend(wrong_stands(&town, &all, |_| true));
    found.extend(wrong_rooms(&town, &mut editor_ids));
    Made {
        pieces: all,
        files: brought,
        town,
        wrong: found,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{Budget, Kind, Material, Part, Skin, State, Surface};

    /// A kit without a piece, which every test changes a little.
    struct Empty {
        ids: u32,
        pieces: fn() -> Vec<Piece>,
        place: fn(&Map, &mut Town),
        files: fn() -> Vec<(String, Vec<u8>)>,
    }

    impl Default for Empty {
        fn default() -> Self {
            Self {
                ids: 0x7f_0000,
                pieces: Vec::new,
                place: |_, _| {},
                files: Vec::new,
            }
        }
    }

    impl Kit for Empty {
        fn name(&self) -> &'static str {
            "empty"
        }

        fn ids(&self) -> u32 {
            self.ids
        }

        fn pieces(&self, _with: &With) -> Vec<Piece> {
            (self.pieces)()
        }

        fn place(&self, map: &Map, town: &mut Town) {
            (self.place)(map, town);
        }

        fn files(&self) -> Vec<(String, Vec<u8>)> {
            (self.files)()
        }

        fn budget(&self) -> Budget {
            Budget {
                triangles: 0,
                drawn: 0,
                texture_mib: 0,
            }
        }
    }

    fn post() -> Name {
        Name::new("empty", "post_1", State::Kept)
    }

    fn piece() -> Piece {
        let mut part = Part::new(Surface::new(Material::PoleWood, State::Kept));
        part.block([0.0, 1.0, 0.0], [0.05, 1.0, 0.05], 0.01);
        Piece {
            near: vec![part],
            ..Piece::new(post())
        }
    }

    fn said(kits: &[&dyn Kit]) -> String {
        // The bodies that `files` gives the kits, so that the clothes are cut for the bodies the town writes them
        // for, and only once: with other bodies every garment is cut a second time.
        let with = With {
            seed: 1,
            bodies: kits
                .iter()
                .find_map(|kit| kit.bodies())
                .unwrap_or(&crate::write::Tubes),
        };
        problems(kits, &with).join("\n")
    }

    #[test]
    fn two_kits_share_a_room_that_one_of_them_makes() {
        let mut town = Town::new(Map::tamarisk());
        let chair = town.in_room("diner");
        assert!(!town.has_room("diner"));
        let walls = town.room("diner");
        assert_eq!([chair, walls], [Space::Room(0); 2]);
        assert_eq!(town.in_room("diner"), walls);
        assert!(town.has_room("diner"));
        assert_ne!(town.room("house-5"), walls);
        assert_eq!(town.rooms(), ["diner", "house-5"]);
    }

    #[test]
    fn an_empty_kit_is_a_kit() {
        assert_eq!(said(&[&Empty::default()]), "");
    }

    /// Each kit is tested by itself in the test that the build writes for it, which also asks for its pieces in the whole
    /// town. This one asks what only shows between kits: that their ids, their records, the people and the rooms that they
    /// put together do not collide, and that whatever stands is a piece of one of them. The pieces are not made here.
    #[test]
    fn every_kit_that_the_build_found_is_sound() {
        let all = crate::kits::all();
        assert!(!all.is_empty());
        let map = Map::tamarisk();
        let mut town = Town::new(map.clone());
        town.asked = all.iter().map(|(_, kit)| kit.name()).collect();
        let mut found = Vec::new();
        let mut editor_ids = EditorIds::default();
        for record in first(&[], &[], &mut Pictures::default()) {
            if let Some(id) = own_id(&record) {
                found.extend(editor_ids.take(&id, "the town itself"));
            }
        }
        let mut ids: BTreeMap<u32, &str> = BTreeMap::new();
        let mut own = BTreeSet::new();
        for (folder, kit) in &all {
            assert_eq!(*folder, kit.name(), "a kit is called like its folder");
            if kit.ids() == 0 || !kit.ids().is_multiple_of(IDS) || kit.ids() >= FIRST_PUT {
                found.push(format!("{}: its ids begin at {:#x}", kit.name(), kit.ids()));
            }
            if let Some(other) = ids.insert(kit.ids(), kit.name()) {
                found.push(format!("{}: it has the ids of {other}", kit.name()));
            }
            let before = town.records.len();
            kit.place(&map, &mut town);
            found.extend(wrong_records(
                kit.name(),
                kit.ids(),
                &town.records[before..],
                &mut own,
                &mut editor_ids,
            ));
        }
        found.extend(wrong_people(&town, &mut editor_ids));
        found.extend(wrong_rooms(&town, &mut editor_ids));
        let of_no_kit = |put: &&Put| !town.has_kit(put.piece.kit);
        let of_no_kit = town.puts().iter().filter(of_no_kit);
        found.extend(of_no_kit.map(|put| format!("{}: no kit has it", put.piece.file())));
        assert!(found.is_empty(), "{found:#?}");
    }

    #[test]
    fn a_kit_with_something_wrong_is_named() {
        let one = Empty::default();
        assert_eq!(said(&[&one, &one]), "empty: it has the ids of empty");
        let odd = Empty {
            ids: 0x1_0001,
            ..Empty::default()
        };
        assert_eq!(said(&[&odd]), "empty: its ids begin at 0x10001");
        let twice = Empty {
            pieces: || vec![piece(), piece()],
            ..Empty::default()
        };
        assert_eq!(
            said(&[&twice]),
            r"meshes\town\empty\post_1_kept.nif: there are two of it"
        );
        let lost = Empty {
            place: |_, town| {
                town.put(&post(), Frame::default(), Space::Open);
                town.room("cellar");
            },
            ..Empty::default()
        };
        assert_eq!(
            said(&[&lost]),
            "meshes\\town\\empty\\post_1_kept.nif: it stands in the town and nobody makes it\n\
             the room cellar is empty"
        );
    }

    #[test]
    fn what_people_have_on_them_stands_nowhere() {
        let hair = Empty {
            pieces: || {
                let kind = Kind::Hair;
                vec![Piece { kind, ..piece() }]
            },
            place: |_, town| {
                town.put(&post(), Frame::default(), Space::Open);
            },
            ..Empty::default()
        };
        assert_eq!(
            said(&[&hair]),
            r"meshes\town\empty\post_1_kept.nif: it stands in the town and has no record"
        );
    }

    #[test]
    fn what_a_file_cannot_hold_is_named_and_does_not_stop_the_program() {
        let odd = Empty {
            pieces: || {
                let mut odd = piece();
                let points = odd.near[0].at.len();
                odd.near[0].skin = Some(Skin {
                    bones: vec!["Left Hand", "Left Hnad"],
                    weights: vec![[(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; points],
                });
                odd.solid = vec![Solid::Mesh(vec![[0.0; 3]; 3], vec![[0, 1, 70_000]])];
                vec![odd]
            },
            // The model of the piece is written to the same place.
            files: || vec![(post().file(), vec![1])],
            ..Empty::default()
        };
        assert_eq!(
            said(&[&odd]),
            "meshes\\town\\empty\\post_1_kept.nif: no body has the bone Left Hnad\n\
             meshes\\town\\empty\\post_1_kept.nif: a solid mesh with point 70000 of 3\n\
             empty: there are two of meshes\\town\\empty\\post_1_kept.nif"
        );
    }

    #[test]
    fn two_things_do_not_have_one_editor_id() {
        let alike = Empty {
            pieces: || {
                let mut other = piece();
                other.name.piece = "post1".to_owned();
                vec![piece(), other]
            },
            ..Empty::default()
        };
        assert_eq!(
            said(&[&alike]),
            "meshes\\town\\empty\\post1_kept.nif: it has the editor id TownEmptyPost1Kept, as \
             meshes\\town\\empty\\post_1_kept.nif has"
        );
        let rooms = Empty {
            place: |_, town| {
                town.in_room("house-5");
                town.in_room("house_5");
            },
            ..Empty::default()
        };
        assert_eq!(
            said(&[&rooms]),
            "the room house_5: it has the editor id TownRoomHouse5, as the room house-5 has"
        );
        let pond = Empty {
            place: |_, town| {
                let pond = RecordSpec::new(b"WATR", 0x7f_8000).sub(b"EDID", b"TownPond\0");
                town.record(pond);
            },
            ..Empty::default()
        };
        assert_eq!(
            said(&[&pond]),
            "the WATR 0x7f8000 of empty: it has the editor id TownPond, as the town itself has"
        );
    }

    #[test]
    fn a_record_of_a_kit_has_a_number_and_a_name_of_its_own() {
        let records = Empty {
            place: |_, town| {
                let record = |id, name: &[u8]| RecordSpec::new(b"HAIR", id).sub(b"EDID", name);
                town.record(record(0x7f_8000, b"TownHairOne\0"));
                town.record(record(0x7f_8000, b"TownHairTwo\0"));
                town.record(record(0x7f_0001, b"townhairtwo\0"));
            },
            ..Empty::default()
        };
        assert_eq!(
            said(&[&records]),
            "the HAIR 0x7f8000 of empty: there are two of it\n\
             the HAIR 0x7f0001 of empty: its id is not in the second half of the kit's\n\
             the HAIR 0x7f0001 of empty: it has the editor id townhairtwo, as the HAIR 0x7f8000 of empty has"
        );
    }

    #[test]
    fn the_files_of_a_kit_lie_in_its_folder_and_are_there_once() {
        let with = |files| {
            let kit = Empty {
                files,
                ..Empty::default()
            };
            said(&[&kit])
        };
        assert_eq!(
            with(|| vec![(r"meshes\town\empty\walk.kf".to_owned(), vec![1])]),
            ""
        );
        let twice = || vec![(r"meshes\town\empty\a.kf".to_owned(), vec![1]); 2];
        assert_eq!(
            with(twice),
            r"empty: there are two of meshes\town\empty\a.kf"
        );
        let nothing = || vec![(r"meshes\town\empty\a.kf".to_owned(), Vec::new())];
        assert_eq!(with(nothing), r"empty: meshes\town\empty\a.kf is empty");
        let elsewhere = with(|| vec![(r"meshes\town\streets\a.kf".to_owned(), vec![1])]);
        assert!(elsewhere.contains("is not a path like"), "{elsewhere}");
        let large = with(|| vec![(r"meshes\town\empty\A.kf".to_owned(), vec![1])]);
        assert!(large.contains("in small letters"), "{large}");
    }

    #[test]
    fn a_thing_stands_on_the_ground_and_a_door_leads_there_and_back() {
        let mut town = Town::new(Map::tamarisk());
        let room = town.room("cellar");
        let outer = town.put(&post(), Frame::at(0.0, 0.2, -245.0), Space::Open);
        let inner = town.put(&post(), Frame::at(0.0, 0.2, -245.0), room);
        town.leads(outer, inner);
        let [out, inside] = town.puts() else {
            panic!("two things were put");
        };
        assert!((out.at[1] + 5.3).abs() < 0.06, "{:?}", out.at);
        assert!((inside.at[1] - 0.2).abs() < 1e-6);
        assert_eq!([out.leads_to, inside.leads_to], [Some(inner), Some(outer)]);
    }
}
