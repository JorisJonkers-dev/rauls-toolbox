// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::fixtures::{FakeStore, sample};
use crate::{SavedCharacter, SavedClock};

const ADA: u64 = 0xA1;
const BEN: u64 = 0xB2;
/// Another one with the name of the first.
const OTHER_ADA: u64 = 0xC3;

/// A save of version 1, as the committed one is.
const VERSION_1: &str = include_str!("../../saves/version-1.hex");

/// A save of this character, made this many seconds after the start.
fn save_of(id: u64, name: &str, kind: SaveKind, saved: u64) -> SaveFile {
    let mut save = sample();
    save.header.card = Some(SaveCard {
        characters: vec![SavedCharacter {
            id,
            name: name.to_owned(),
            level: Some(3),
        }],
        kind,
        saved,
        played: saved / 2,
        game: "new-vegas".to_owned(),
        place: "Saltwell".to_owned(),
        ..SaveCard::default()
    });
    save
}

/// What a player sees: each character with its name and the names of its saves.
fn shown(store: &FakeStore) -> Vec<(Option<u64>, String, Vec<String>)> {
    let saves = list(store).unwrap();
    let all = characters(&saves).into_iter().map(|character| {
        let saves = character
            .saves
            .iter()
            .map(|save| save.name.base().to_owned());
        (character.id, character.name.to_owned(), saves.collect())
    });
    all.collect()
}

fn row(id: u64, name: &str, saves: &[&str]) -> (Option<u64>, String, Vec<String>) {
    let saves = saves.iter().map(|save| (*save).to_owned()).collect();
    (Some(id), name.to_owned(), saves)
}

fn version_1() -> Vec<u8> {
    let digits: Vec<_> = VERSION_1.bytes().filter(u8::is_ascii_hexdigit).collect();
    let pairs = digits
        .chunks(2)
        .map(|pair| std::str::from_utf8(pair).unwrap());
    pairs
        .map(|pair| u8::from_str_radix(pair, 16).unwrap())
        .collect()
}

#[test]
fn three_characters_have_their_saves_apart_and_whoever_played_last_is_the_first() {
    use SaveKind::{Auto, ByHand, Quick};
    let mut store = FakeStore::default();
    let made = [
        (ADA, "Ada", ByHand, 10),
        (BEN, "Ben", ByHand, 20),
        (ADA, "Ada", Quick, 30),
        (OTHER_ADA, "Ada", Auto, 40),
        (ADA, "Ada", ByHand, 50),
        (BEN, "Ben", Quick, 60),
        (OTHER_ADA, "Ada", ByHand, 45),
    ];
    for (id, name, kind, at) in made {
        save_next(&mut store, &save_of(id, name, kind, at), 5).unwrap();
    }
    let expected = [
        row(BEN, "Ben", &["quick-1", "save-1"]),
        row(ADA, "Ada", &["save-2", "quick-1", "save-1"]),
        row(OTHER_ADA, "Ada", &["save-1", "auto-1"]),
    ];
    assert_eq!(shown(&store), expected);
    assert_eq!(
        store.names()[0],
        "00000000000000a1/quick-1.nvsave",
        "each has a folder"
    );

    // A character that got another name has the one of its newest save.
    save_next(&mut store, &save_of(ADA, "Ada the Elder", ByHand, 70), 5).unwrap();
    assert_eq!(shown(&store)[0].1, "Ada the Elder");
}

#[test]
fn a_hundred_quick_saves_of_one_leave_those_of_the_other() {
    let mut store = FakeStore::default();
    for at in 1..=4 {
        save_next(&mut store, &save_of(BEN, "Ben", SaveKind::Quick, at), 5).unwrap();
    }
    save_next(&mut store, &save_of(ADA, "Ada", SaveKind::ByHand, 5), 5).unwrap();
    for at in 10..110 {
        save_next(&mut store, &save_of(ADA, "Ada", SaveKind::Quick, at), 5).unwrap();
    }
    let expected = [
        row(
            ADA,
            "Ada",
            &[
                "quick-5", "quick-4", "quick-3", "quick-2", "quick-1", "save-1",
            ],
        ),
        row(BEN, "Ben", &["quick-4", "quick-3", "quick-2", "quick-1"]),
    ];
    assert_eq!(shown(&store), expected);
    let saves = list(&store).unwrap();
    let times: Vec<_> = saves.iter().take(5).map(SaveEntry::saved).collect();
    assert_eq!(times, [109, 108, 107, 106, 105]);

    // With fewer turns nothing goes away by itself, and with more the free numbers come first.
    let mut next = |at, keep| {
        let save = save_of(ADA, "Ada", SaveKind::Quick, at);
        save_next(&mut store, &save, keep)
            .unwrap()
            .base()
            .to_owned()
    };
    assert_eq!(next(200, 2), "quick-1");
    assert_eq!(next(201, 7), "quick-6");
    assert_eq!(next(202, 0), "quick-2");
    let automatic = save_of(ADA, "Ada", SaveKind::Auto, 203);
    let name = save_next(&mut store, &automatic, 5).unwrap();
    assert_eq!(name.base(), "auto-1", "they have turns of their own");
}

#[test]
fn saves_by_hand_are_never_replaced_whatever_else_is_in_the_folder() {
    let mut store = FakeStore::default();
    let folder = "00000000000000a1";
    for name in ["save-7.nvsave", "save-x.nvsave", "save-9.jpg", "notes.txt"] {
        store.files.insert(format!("{folder}/{name}"), vec![1]);
    }
    let save = save_of(ADA, "Ada", SaveKind::ByHand, 5);
    let name = save_next(&mut store, &save, 0).unwrap();
    assert_eq!((name.folder(), name.base()), (Some(folder), "save-8"));
    assert_eq!(load(&store, &name).unwrap(), save);

    let nobody = save_next(&mut store, &sample(), 5).unwrap_err();
    assert!(matches!(nobody, StoreError::Nobody), "{nobody}");
}

#[test]
fn a_save_of_version_1_belongs_to_nobody_until_it_was_played_on() {
    let mut store = FakeStore::default();
    store.files.insert("newest.nvsave".to_owned(), version_1());
    save_next(&mut store, &save_of(BEN, "Ben", SaveKind::Quick, 9), 5).unwrap();
    let nobody = (None, String::new(), vec!["newest".to_owned()]);
    assert_eq!(shown(&store), [row(BEN, "Ben", &["quick-1"]), nobody]);

    let name: SaveName = "newest".parse().unwrap();
    let mut save = load(&store, &name).unwrap();
    assert_eq!((&save, save.header.card.as_ref()), (&sample(), None));
    // Whoever plays on gives it a character.
    save.header.card = save_of(ADA, "Ada", SaveKind::ByHand, 12).header.card;
    let name = save_next(&mut store, &save, 5).unwrap();
    assert_eq!(load(&store, &name).unwrap(), save);
    assert_eq!(shown(&store)[0], row(ADA, "Ada", &["save-1"]));
    assert_eq!(shown(&store).len(), 3);

    // It can get a title too, and has no character then either.
    give_title(&mut store, &"newest".parse().unwrap(), "Before the dam").unwrap();
    let saves = list(&store).unwrap();
    let old = saves.iter().find(|save| save.name.base() == "newest");
    let card = old.unwrap().card().unwrap();
    assert_eq!((&*card.title, card.owner()), ("Before the dam", None));
    assert_eq!(old.unwrap().character(), None);
}

#[test]
fn a_damaged_save_is_shown_with_its_reason_and_hides_no_other() {
    let mut store = FakeStore::default();
    for at in [1, 2, 3, 4] {
        save_next(&mut store, &save_of(ADA, "Ada", SaveKind::ByHand, at), 5).unwrap();
    }
    let file = |number| format!("00000000000000a1/save-{number}.nvsave");
    // One byte of the head, the end of the file, and all of it.
    store.files.get_mut(&file(1)).unwrap()[30] ^= 1;
    let cut = store.files.get_mut(&file(2)).unwrap();
    cut.truncate(cut.len() - 3);
    store.files.insert(file(4), Vec::new());
    let saves = list(&store).unwrap();
    let all = characters(&saves);
    let [ada] = &all[..] else { panic!("{all:?}") };
    assert_eq!((ada.id, ada.name, ada.saves.len()), (Some(ADA), "Ada", 4));
    assert_eq!(ada.newest().unwrap().name.base(), "save-3");
    let why: Vec<_> = saves
        .iter()
        .filter_map(|save| Some((save.name.base(), save.head.as_ref().err()?.as_str())))
        .collect();
    assert_eq!(why.len(), 3, "{why:?}");
    let of = |name| why.iter().find(|(save, _)| *save == name).unwrap().1;
    assert!(of("save-2").contains("weather-of-a-mod"), "{why:?}");
    assert!(of("save-4").contains("not a save"), "{why:?}");
    // The next one takes no name of theirs.
    let next = save_next(&mut store, &save_of(ADA, "Ada", SaveKind::ByHand, 9), 5);
    assert_eq!(next.unwrap().base(), "save-5");
}

/// A test cannot measure the time on a machine that does other things too. What costs it is what is read.
#[test]
fn a_list_of_many_saves_reads_the_first_bytes_of_each_and_no_more() {
    let mut store = FakeStore::default();
    let mut save = save_of(ADA, "Ada", SaveKind::ByHand, 1);
    save.insert(crate::Section::new(
        crate::SectionId::new("a-large-one"),
        1,
        vec![5; 200_000],
    ));
    let bytes = save.to_bytes().unwrap();
    for at in 0..40 {
        let file = format!("00000000000000a1/save-{at}.nvsave");
        store.files.insert(file, bytes.clone());
    }
    assert_eq!(list(&store).unwrap().len(), 40);
    let read: usize = store
        .done
        .borrow()
        .iter()
        .map(|(op, _)| usize::from(*op == crate::fixtures::Op::Read))
        .sum();
    assert_eq!(read, 40, "each is read once");

    // A head that is longer than usual is read whole.
    let long = "x".repeat(FIRST * 2);
    save.header.card.as_mut().unwrap().title.clone_from(&long);
    store.files.clear();
    save_next(&mut store, &save, 5).unwrap();
    let saves = list(&store).unwrap();
    assert_eq!(saves[0].card().unwrap().title, long);
}

#[test]
fn what_is_deleted_can_be_brought_back_until_there_is_too_much_of_it() {
    let mut store = FakeStore::default();
    for at in 1..=3 {
        let name = save_next(&mut store, &save_of(ADA, "Ada", SaveKind::ByHand, at), 5).unwrap();
        put_picture(&mut store, &name, &[7; 3]).unwrap();
    }
    let name = |text: &str| text.parse::<SaveName>().unwrap();
    let second = name("00000000000000a1/save-2");
    delete(&mut store, &[second], 1_700).unwrap();
    assert_eq!(shown(&store), [row(ADA, "Ada", &["save-3", "save-1"])]);
    let there = store.names();
    let gone = "deleted/0000001700-00000000000000a1-save-2";
    assert!(there.contains(&format!("{gone}.nvsave")), "{there:?}");
    assert!(there.contains(&format!("{gone}.jpg")), "{there:?}");
    // The file is whole, so it only has to go back.
    let file = store.files[&format!("{gone}.nvsave")].clone();
    store.files.insert("back.nvsave".to_owned(), file);
    assert_eq!(shown(&store)[0].2, ["save-3", "back", "save-1"]);

    // The same name in the same second.
    let again = save_of(BEN, "Ben", SaveKind::Quick, 5);
    for _ in 0..2 {
        let name = save_next(&mut store, &again, 5).unwrap();
        delete(&mut store, &[name], 1_800).unwrap();
    }
    let of_ben = store
        .names()
        .iter()
        .filter(|name| name.contains("b2-quick-1"))
        .count();
    assert_eq!(of_ben, 2);

    // A character with more saves than are kept goes there whole, and what was there before makes room.
    for at in 0..DELETED_KEPT as u64 + 20 {
        save_next(
            &mut store,
            &save_of(OTHER_ADA, "Ada", SaveKind::ByHand, at),
            5,
        )
        .unwrap();
    }
    let saves = list(&store).unwrap();
    let all = characters(&saves);
    let other = all.iter().find(|one| one.id == Some(OTHER_ADA)).unwrap();
    let names: Vec<_> = other.saves.iter().map(|save| save.name.clone()).collect();
    delete(&mut store, &names, 1_900).unwrap();
    let deleted = |store: &FakeStore| {
        let names = store.names().into_iter();
        names
            .filter(|name| name.starts_with("deleted/"))
            .collect::<Vec<_>>()
    };
    let there = deleted(&store);
    assert_eq!(there.len(), DELETED_KEPT + 20);
    assert!(there.iter().all(|name| name.contains("0000001900-")));
    // The next one that is deleted takes the place of these.
    delete(&mut store, &[name("00000000000000a1/save-1")], 2_000).unwrap();
    let there = deleted(&store);
    assert_eq!(there.len(), DELETED_KEPT + 1, "with a picture");
    assert_eq!(shown(&store).len(), 1);
}

#[test]
fn a_title_and_a_picture_stay_with_their_save() {
    let mut store = FakeStore::default();
    let mut save = save_of(ADA, "Ada", SaveKind::Quick, 5);
    save.header.card.as_mut().unwrap().clock = Some(SavedClock {
        year: 2281,
        month: 10,
        day: 19,
        hour: 9,
        minute: 30,
    });
    let name = save_next(&mut store, &save, 1).unwrap();
    put_picture(&mut store, &name, b"first").unwrap();
    let entry = |store: &FakeStore| list(store).unwrap().remove(0);
    assert!(entry(&store).has_picture);
    give_title(&mut store, &name, "The well").unwrap();
    let named = entry(&store);
    assert_eq!(named.card().unwrap().title, "The well");
    assert_eq!((named.has_picture, named.saved()), (true, 5));
    let title = |save: &mut SaveFile| save.header.card.as_mut().unwrap().title.clear();
    let mut there = load(&store, &name).unwrap();
    title(&mut there);
    assert_eq!(there, save, "nothing else is changed");

    // The next save in this place has no picture of another moment.
    save.header.card.as_mut().unwrap().saved = 9;
    assert_eq!(save_next(&mut store, &save, 1).unwrap(), name);
    assert!(!entry(&store).has_picture);
}
