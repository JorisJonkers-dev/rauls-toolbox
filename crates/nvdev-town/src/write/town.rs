// SPDX-License-Identifier: GPL-3.0-only

//! What the kits put into the town.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_testkit::plugin_file::RecordSpec;

use crate::kit::{Frame, IDS, Kit, Map, Name, Part, Person, With};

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
pub struct Placed(u32);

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
    /// Panics when there is a room with this name.
    pub fn room(&mut self, name: &'static str) -> Space {
        assert!(!self.rooms.contains(&name), "two rooms are called {name}");
        self.rooms.push(name);
        Space::Room(u32::try_from(self.rooms.len() - 1).expect("a town has few rooms"))
    }

    /// Two doors lead to each other.
    pub fn leads(&mut self, door: Placed, to: Placed) {
        self.puts[door.0 as usize].leads_to = Some(to);
        self.puts[to.0 as usize].leads_to = Some(door);
    }

    /// Puts somebody there. The height counts as in [`Town::put`].
    pub fn person(&mut self, who: Person, at: Frame, space: Space) {
        self.people.push((who, at, space));
    }

    /// Adds a record for which there is no word yet. Its id is one of the kit's own.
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

    /// The names of the rooms.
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

/// What is wrong with these kits, each line with the name of the kit or the piece. The test of a kit calls it with itself
/// alone, and that of the town with every kit.
#[must_use]
pub fn problems(kits: &[&dyn Kit], with: &With) -> Vec<String> {
    let map = Map::tamarisk();
    let mut town = Town::new(map.clone());
    let mut found = Vec::new();
    let mut ids: BTreeMap<u32, &str> = BTreeMap::new();
    let mut names = BTreeSet::new();
    let mut paths = BTreeSet::new();
    for kit in kits {
        let name = kit.name();
        // The ids below the first kit are those of the land and the cells, and a plugin has 2^24.
        if kit.ids() == 0 || !kit.ids().is_multiple_of(IDS) || kit.ids() >= 0x100_0000 {
            found.push(format!("{name}: its ids begin at {:#x}", kit.ids()));
        }
        if let Some(other) = ids.insert(kit.ids(), name) {
            found.push(format!("{name}: it has the ids of {other}"));
        }
        for piece in kit.pieces(with) {
            let file = piece.name.file();
            if piece.name.kit != name {
                found.push(format!("{file}: it is a piece of {name}"));
            }
            let sound = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
            if piece.name.piece.is_empty() || !piece.name.piece.chars().all(sound) {
                found.push(format!("{file}: small letters, digits and `_` only"));
            }
            let parts = piece.near.iter().chain(&piece.far);
            let wrong = parts.filter_map(Part::problem);
            found.extend(wrong.map(|problem| format!("{file}: {problem}")));
            if !names.insert(piece.name) {
                found.push(format!("{file}: there are two of it"));
            }
        }
        for (path, bytes) in kit.files() {
            let own = format!(r"\town\{name}\");
            if !path.contains(&own) || path.to_ascii_lowercase() != path || path.contains('/') {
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
        kit.place(&map, &mut town);
    }
    let missing: BTreeSet<_> = town.puts.iter().map(|put| &put.piece).collect();
    let missing = missing.into_iter().filter(|name| !names.contains(name));
    found.extend(missing.map(|name| {
        let file = name.file();
        format!("{file}: it stands in the town and nobody makes it")
    }));
    for (room, number) in town.rooms.iter().zip(0..) {
        let here = Space::Room(number);
        if !town.puts.iter().any(|put| put.space == here) {
            found.push(format!("the room {room} is empty"));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{Budget, Material, Piece, State, Surface};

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
                ids: 0xff_0000,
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
        problems(kits, &With::plain()).join("\n")
    }

    #[test]
    fn an_empty_kit_is_a_kit() {
        assert_eq!(said(&[&Empty::default()]), "");
    }

    #[test]
    fn every_kit_that_the_build_found_is_sound() {
        let all = crate::kits::all();
        for (folder, kit) in &all {
            assert_eq!(*folder, kit.name(), "a kit is called like its folder");
        }
        let kits: Vec<_> = all.into_iter().map(|(_, kit)| kit).collect();
        assert!(!kits.is_empty());
        assert_eq!(said(&kits), "");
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
