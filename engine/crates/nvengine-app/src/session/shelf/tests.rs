// SPDX-License-Identifier: GPL-3.0-only

use jiff::tz::Offset;
use nvdata_testkit::TempDir;
use nvengine_loop::SaveFolder;
use nvsim_save::{
    SaveCard, SaveFile, SaveHeader, SaveKind, SavedCharacter, put_picture, save_next,
};

use super::*;

/// Noon of a day in UTC, so many days after another one.
const fn noon(day: u64) -> u64 {
    (20_000 + day) * 86_400 + 43_200
}

const ADA: u64 = 0x9d2c_5680_1f3a_7be4;
const OTHER_ADA: u64 = 0x1111_2222_3333_4444;
const BEN: u64 = 0xffff_0000_ffff_0001;

fn saved_by(id: u64, name: &str, kind: SaveKind, saved: u64) -> SaveFile {
    let card = SaveCard {
        characters: vec![SavedCharacter {
            id,
            name: name.to_owned(),
            level: None,
        }],
        kind,
        saved,
        place: "Saltwell".to_owned(),
        ..SaveCard::default()
    };
    let mut header = SaveHeader::new(Vec::new(), 0);
    header.card = Some(card);
    SaveFile::new(header)
}

fn shelf() -> Shelf {
    Shelf {
        zone: TimeZone::UTC,
        ..Shelf::default()
    }
}

/// The names and the numbers of saves of every character.
fn all(shelf: &Shelf) -> Vec<(&str, bool, usize)> {
    let all = shelf.characters.iter();
    all.map(|one| (&*one.name, one.is_played, one.saves.len()))
        .collect()
}

#[test]
fn the_character_of_the_game_that_runs_is_first_and_then_the_one_played_last() {
    let folder = TempDir::new("shelf");
    let mut store = SaveFolder::new(folder.path());
    let mut puts = |id, name, kind, day| {
        save_next(&mut store, &saved_by(id, name, kind, noon(day)), 2).unwrap()
    };
    for day in 0..4 {
        puts(ADA, "Ada", SaveKind::Quick, day);
    }
    puts(OTHER_ADA, "Ada", SaveKind::ByHand, 5);
    puts(BEN, "Ben", SaveKind::Auto, 6);
    let last = puts(BEN, "Ben", SaveKind::ByHand, 7);
    put_picture(&mut store, &last, b"a picture").unwrap();
    let mut saves = Saves::in_folder(folder.path());
    let mut shelf = shelf();
    assert!(!shelf.follow(&saves, None, noon(8)));
    assert_eq!((shelf.saves, newest(&saves, None)), (0, None));
    saves.look();
    saves.wait();
    assert!(shelf.follow(&saves, None, noon(8)));
    // Nothing is new, so nothing is made again.
    let before = Arc::clone(&shelf.characters);
    assert!(!shelf.follow(&saves, None, noon(8)));
    assert!(Arc::ptr_eq(&before, &shelf.characters));

    assert_eq!(
        all(&shelf),
        [("Ben", false, 2), ("Ada", false, 1), ("Ada", false, 2)]
    );
    assert_eq!((shelf.saves, how_many(&saves)), (5, 3));
    assert_eq!(newest(&saves, None), Some(last.clone()));
    let next = shelf.newest.clone().unwrap();
    assert_eq!((&*next.name, &*next.place), ("Ben", "Saltwell"));
    assert_eq!(
        next.saved,
        Some(SavedAt {
            days_ago: 1,
            clock: [12, 0]
        })
    );
    let pictures: Vec<_> = shelf.pictures(folder.path()).collect();
    let file = folder.path().join("ffff0000ffff0001").join("save-1.jpg");
    assert_eq!(pictures, [(next.picture.unwrap(), file)]);

    // In a running game the one who plays is on top, and his keys go on with his own save.
    assert!(!shelf.follow(&saves, Some(CharacterId(ADA)), noon(8)));
    assert_eq!(
        all(&shelf),
        [("Ada", true, 2), ("Ben", false, 2), ("Ada", false, 1)]
    );
    let own = newest(&saves, Some(CharacterId(ADA))).unwrap();
    assert_eq!(own.to_string(), "9d2c56801f3a7be4/quick-2");
    let made: Vec<_> = shelf.characters[0]
        .saves
        .iter()
        .map(|one| one.made.clone())
        .collect();
    assert_eq!(made, [Made::Quick(2), Made::Quick(1)]);
    assert_eq!(all_of(&saves, &shelf.characters[2].key).len(), 1);
}

#[test]
fn a_time_is_that_of_the_player_and_changes_at_his_midnight() {
    let west = TimeZone::fixed(Offset::constant(-5));
    let one_in_the_night = noon(3) - 11 * 3_600;
    let there = saved_at(one_in_the_night, noon(3), &west);
    assert_eq!(
        there,
        SavedAt {
            days_ago: 1,
            clock: [20, 0]
        }
    );
    let here = saved_at(one_in_the_night, noon(3), &TimeZone::UTC);
    assert_eq!(
        here,
        SavedAt {
            days_ago: 0,
            clock: [1, 0]
        }
    );
    // Somebody put his clock back.
    assert_eq!(saved_at(noon(9), noon(3), &west).days_ago, 0);
    assert_eq!(saved_at(u64::MAX, noon(3), &west).days_ago, 0);
}
