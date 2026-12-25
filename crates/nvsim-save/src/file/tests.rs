// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::fixtures::{Journey, Stop, any_save, any_stops, order, sample};
use nvdata_resolve::LoadOrder;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

fn damaged(part: Part, damage: Damage) -> SaveError {
    SaveError::Damaged { part, damage }
}

fn section(id: &'static str) -> Part {
    Part::Section(SectionId::new(id))
}

/// Where the head ends, and the parts after it with the place where each ends.
fn layout(save: &SaveFile, bytes: &[u8]) -> (usize, Vec<(Part, usize)>) {
    let bodies: usize = save.sections().map(|section| section.body().len()).sum();
    let head = bytes.len() - bodies;
    let mut end = head;
    let parts = save.sections().map(|section| {
        end += section.body().len();
        (Part::Section(section.owner().clone()), end)
    });
    (head, parts.collect())
}

/// The part whose bytes hold the place `at`.
fn part_at(save: &SaveFile, bytes: &[u8], at: usize) -> Part {
    let (head, parts) = layout(save, bytes);
    if at < head {
        return Part::Head;
    }
    let part = parts.into_iter().find(|(_, end)| at < *end);
    part.expect("a place in the file").0
}

/// Whether the error of a changed byte at `at` names the part that holds it.
fn names_the_part(error: &SaveError, save: &SaveFile, bytes: &[u8], at: usize) -> bool {
    match error {
        SaveError::NotASave => at < MAGIC.len(),
        SaveError::Version { part, .. } => {
            *part == Part::Head && (MAGIC.len()..MAGIC.len() + 4).contains(&at)
        }
        SaveError::Damaged { part, .. } => *part == part_at(save, bytes, at),
        _ => false,
    }
}

#[test]
fn a_file_begins_with_its_name_and_its_version() {
    let bytes = sample().to_bytes().unwrap();
    assert_eq!(bytes[..12], *b"NVENSAVE\x01\0\0\0");
}

#[test]
fn a_changed_byte_is_found_wherever_it_is() {
    let save = sample();
    let bytes = save.to_bytes().unwrap();
    for at in 0..bytes.len() {
        for change in [1, 0x80, 0xFF] {
            let mut other = bytes.clone();
            other[at] ^= change;
            let error = SaveFile::read(&other).expect_err("a changed byte");
            assert!(names_the_part(&error, &save, &bytes, at), "{at}: {error}");
        }
    }
}

#[test]
fn a_file_that_was_cut_off_names_the_part_in_which_it_ends() {
    let save = sample();
    let bytes = save.to_bytes().unwrap();
    for end in 0..bytes.len() {
        let expected = if end < MAGIC.len() {
            SaveError::NotASave
        } else {
            damaged(part_at(&save, &bytes, end), Damage::Short)
        };
        assert_eq!(SaveFile::read(&bytes[..end]), Err(expected), "{end}");
    }
}

#[test]
fn a_section_with_a_wrong_digest_is_refused_by_name() {
    let mut bytes = sample().to_bytes().unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    let error = SaveFile::read(&bytes).unwrap_err();
    assert_eq!(error, damaged(section("weather-of-a-mod"), Damage::Digest));
    assert_eq!(
        error.to_string(),
        "the section `weather-of-a-mod` of the save cannot be read: its bytes were changed after it was written"
    );
}

#[test]
fn bytes_after_the_last_section_are_refused() {
    let mut bytes = sample().to_bytes().unwrap();
    bytes.extend([0, 0]);
    assert_eq!(
        SaveFile::read(&bytes),
        Err(damaged(Part::End, Damage::TooMuch(2)))
    );
}

#[test]
fn an_unknown_section_is_carried_along_byte_for_byte() {
    let stranger = SectionId::new("weather-of-a-mod");
    let mut old = SaveFile::read(&sample().to_bytes().unwrap()).unwrap();
    let before = old.section(&stranger).unwrap().clone();
    let carried = old.take_unknown(&[SectionId::CORE, Journey::ID]);
    assert_eq!(old.sections().len(), 1);

    // The next save of a program that does not know the section, with another load order.
    let order = LoadOrder::from_names(["Other.esm"]).unwrap();
    let mut next = SaveFile::new(SaveHeader {
        plugins: order.iter().cloned().collect(),
        ..old.header
    });
    next.put::<Journey>(&vec![], &SessionKeys::new(&order))
        .unwrap();
    for section in carried {
        assert_eq!(next.insert(section), None);
    }
    let next = SaveFile::read(&next.to_bytes().unwrap()).unwrap();
    assert_eq!(next.section(&stranger), Some(&before));
}

/// The door of the only stop in `save`, read by a game with these plugins.
fn door(save: &SaveFile, plugins: &[&str]) -> Result<u64, SaveError> {
    let order = LoadOrder::from_names(plugins).unwrap();
    let stops = save.get::<Journey>(&SessionKeys::new(&order))?;
    Ok(stops.expect("a journey")[0].door.as_u64())
}

#[test]
fn a_section_that_was_carried_along_names_its_forms_by_itself() {
    // Written with one load order, carried through a save with another one, and read with a third.
    let mut old = sample();
    let carried = old.take_unknown(&[]);
    let mut next = SaveFile::new(SaveHeader {
        plugins: Vec::new(),
        ..old.header
    });
    for section in carried {
        next.insert(section);
    }
    let next = SaveFile::read(&next.to_bytes().unwrap()).unwrap();
    assert_eq!(
        door(&next, &["New.esm", "Lamps.esp", "Base.esm", "doors.ESP"]),
        Ok(0x0300_0801)
    );
}

#[test]
fn a_section_that_its_owner_refuses_is_named() {
    let error = door(&sample(), &["Base.esm"]).unwrap_err();
    assert!(
        error.to_string().starts_with("the section `journey`"),
        "{error}"
    );
    assert!(error.to_string().contains("Doors.esp:000801"), "{error}");
}

#[test]
fn a_section_tells_which_forms_made_in_play_it_names() {
    let (order, mut save) = (order(), sample());
    let keys = SessionKeys::new(&order);
    let [four, nine] = [4, 9].map(|number| LocalId::new(number).unwrap());
    let mut named = BTreeSet::from([four]);
    let stops = save.get_noting::<Journey>(&keys, &mut named);
    assert_eq!(stops, save.get::<Journey>(&keys));
    assert_eq!(
        named,
        [four, nine].into(),
        "forms of plugins are not among them"
    );

    // One that is refused tells nothing.
    let mut body = save.section(&Journey::ID).unwrap().body().to_vec();
    body.push(0);
    save.insert(Section::new(Journey::ID, 3, body));
    let mut named = BTreeSet::new();
    save.get_noting::<Journey>(&keys, &mut named).unwrap_err();
    assert_eq!(named, [].into());
}

#[test]
fn a_section_that_is_written_tells_which_forms_of_plugins_it_names() {
    let order = order();
    let keys = SessionKeys::new(&order);
    let mut save = sample();
    let stops = save.get::<Journey>(&keys).unwrap().unwrap();
    let mut named = BTreeSet::new();
    save.put_noting::<Journey>(&stops, &keys, &mut named)
        .unwrap();
    assert_eq!(save, sample());
    let named: Vec<_> = named.iter().map(ToString::to_string).collect();
    // Not the one that was made in play, and the door only once.
    let expected = ["Doors.esp:000801", "Doors.esp:000802", "Lamps.esp:FFFFFF"];
    assert_eq!(named, expected);

    // One that cannot be written tells nothing.
    let small = LoadOrder::from_names(["Base.esm"]).unwrap();
    let mut named = BTreeSet::new();
    save.put_noting::<Journey>(&stops, &SessionKeys::new(&small), &mut named)
        .unwrap_err();
    assert_eq!((named, save), (BTreeSet::new(), sample()));
}

#[test]
fn a_section_that_is_not_there_is_none() {
    let mut save = sample();
    save.take_unknown(&[]);
    assert!(matches!(
        save.get::<Journey>(&SessionKeys::new(&order())),
        Ok(None)
    ));
}

#[test]
fn a_section_of_a_newer_program_is_refused_with_both_versions() {
    for (version, accepted) in [(0, false), (Journey::VERSION, true), (4, false)] {
        let mut save = sample();
        let body = save.section(&Journey::ID).unwrap().body().to_vec();
        save.insert(Section::new(Journey::ID, version, body));
        match save.get::<Journey>(&SessionKeys::new(&order())) {
            Ok(_) => assert!(accepted, "{version}"),
            Err(SaveError::Version { part, refused }) => {
                assert!(!accepted, "{version}");
                assert_eq!(part, section("journey"));
                assert_eq!((refused.found, refused.current), (version, 3));
            }
            Err(other) => panic!("{version}: {other}"),
        }
    }
}

#[test]
fn a_section_of_an_older_program_is_read_by_its_version() {
    let order = order();
    let keys = SessionKeys::new(&order);
    let mut save = sample();
    let mut stops = save.get::<Journey>(&keys).unwrap().unwrap();
    stops[0].items.clear();
    save.put::<Journey>(&stops, &keys).unwrap();
    // Without the count of the items, which the older version did not have.
    let body = save.section(&Journey::ID).unwrap().body();
    let mut body = body[..body.len() - 4].to_vec();
    let second = Section::new(Journey::ID, 2, body.clone());
    save.insert(second.clone());
    assert_eq!(save.get::<Journey>(&keys), Ok(Some(stops.clone())));
    // Reading changes nothing in the save.
    assert_eq!(save.section(&Journey::ID), Some(&second));

    // The first version has no balance either, which stands before the two bytes of the drawing and their length.
    body.drain(body.len() - 6 - 8..body.len() - 6);
    save.insert(Section::new(Journey::ID, 1, body.clone()));
    stops[0].balance = 0;
    assert_eq!(save.get::<Journey>(&keys), Ok(Some(stops)));

    // A step has to read every byte, and what it cannot read is told like any other damage.
    body.push(0);
    save.insert(Section::new(Journey::ID, 1, body.clone()));
    let error = damaged(section("journey"), Damage::TooMuch(1));
    assert_eq!(save.get::<Journey>(&keys), Err(error));
    save.insert(Section::new(Journey::ID, 1, body[..9].to_vec()));
    let error = damaged(section("journey"), Damage::Short);
    assert_eq!(save.get::<Journey>(&keys), Err(error));
}

#[test]
fn a_section_that_is_not_read_to_its_end_is_refused() {
    let mut save = sample();
    let mut body = save.section(&Journey::ID).unwrap().body().to_vec();
    body.push(0);
    save.insert(Section::new(Journey::ID, 3, body));
    let state = save.get::<Journey>(&SessionKeys::new(&order()));
    assert_eq!(state, Err(damaged(section("journey"), Damage::TooMuch(1))));
}

#[test]
fn a_state_that_cannot_be_written_leaves_the_save_as_it_was() {
    let small = LoadOrder::from_names(["Base.esm"]).unwrap();
    let mut save = sample();
    let stops: Vec<Stop> = save
        .get::<Journey>(&SessionKeys::new(&order()))
        .unwrap()
        .unwrap();
    let error = save.put::<Journey>(&stops, &SessionKeys::new(&small));
    assert_eq!(error, Err(SaveError::UnknownForm { id: stops[0].door }));
    assert_eq!(save, sample());
}

#[test]
fn a_file_beyond_the_limit_is_refused() {
    // The memory is never touched, so the system never provides it.
    let bytes = vec![0; SaveFile::MAX_BYTES + 1];
    assert_eq!(SaveFile::read(&bytes), Err(SaveError::TooLarge));
    assert_eq!(allowed(SaveFile::MAX_BYTES), Ok(SaveFile::MAX_BYTES));
}

/// A file with this head, a right digest and nothing after it.
fn with_head(head: &[u8]) -> Vec<u8> {
    let mut bytes = [&MAGIC[..], &1_u32.to_le_bytes()].concat();
    bytes.extend(u32::try_from(head.len()).unwrap().to_le_bytes());
    bytes.extend(head);
    bytes.extend(Sha256::of(&bytes).as_bytes());
    bytes
}

#[test]
fn a_head_beyond_its_limit_is_neither_read_nor_written() {
    let most = SaveFile::MAX_HEAD_BYTES;
    assert_eq!(
        SaveFile::read(&with_head(&vec![0; most + 1])),
        Err(SaveError::TooLarge)
    );
    // At the limit it is read, and what it says is refused.
    assert!(matches!(
        SaveFile::read(&with_head(&vec![0; most])),
        Err(SaveError::Damaged { .. })
    ));
    let mut save = sample();
    let long = format!("{}.esp", "a".repeat(most));
    save.header.plugins = vec![PluginKey::new(&long).unwrap()];
    assert_eq!(save.to_bytes(), Err(SaveError::TooLarge));
}

#[test]
fn sections_out_of_order_or_twice_are_refused() {
    for (first, second, accepted) in [("a", "b", true), ("b", "a", false), ("a", "a", false)] {
        let mut head = SectionWriter::default();
        head.raw(&[0; 32]);
        head.u64(1);
        head.list([""; 0], |_, _| Ok(())).unwrap();
        head.list([first, second], |head, name| {
            head.text(name)?;
            head.u32(1);
            head.u32(0);
            head.raw(Sha256::of(b"").as_bytes());
            Ok(())
        })
        .unwrap();
        let read = SaveFile::read(&with_head(&head.into_bytes()));
        assert_eq!(read.is_ok(), accepted, "{first} {second}: {read:?}");
    }
}

proptest! {
    #[test]
    fn what_is_written_reads_back(save in any_save()) {
        let bytes = save.to_bytes().unwrap();
        let read = SaveFile::read(&bytes).unwrap();
        prop_assert_eq!(&read, &save);
        prop_assert_eq!(read.to_bytes().unwrap(), bytes);
    }

    #[test]
    fn a_state_comes_back_as_it_was(stops in any_stops()) {
        let order = order();
        let keys = SessionKeys::new(&order);
        let mut save = sample();
        save.put::<Journey>(&stops, &keys).unwrap();
        prop_assert_eq!(save.get::<Journey>(&keys).unwrap(), Some(stops));
    }

    #[test]
    fn a_changed_byte_is_refused_and_its_part_is_named(
        save in any_save(),
        at in any::<Index>(),
        change in 1_u8..,
    ) {
        let bytes = save.to_bytes().unwrap();
        let at = at.index(bytes.len());
        let mut other = bytes.clone();
        other[at] ^= change;
        let error = SaveFile::read(&other).expect_err("a changed byte");
        prop_assert!(names_the_part(&error, &save, &bytes, at), "{at}: {error}");
    }

    #[test]
    fn no_bytes_make_the_reader_panic(
        bytes in vec(any::<u8>(), 0..200),
        head in any::<bool>(),
    ) {
        let bytes = if head { with_head(&bytes) } else { bytes };
        if let Ok(save) = SaveFile::read(&bytes) {
            prop_assert_eq!(save.to_bytes().unwrap(), bytes);
        }
    }

    #[test]
    fn no_body_makes_a_section_panic(
        version in 1..=Journey::VERSION,
        body in vec(prop_oneof![0_u8..4, any::<u8>()], 0..200),
    ) {
        let mut save = sample();
        save.insert(Section::new(Journey::ID, version, body));
        let _ = save.get::<Journey>(&SessionKeys::new(&order()));
    }
}
