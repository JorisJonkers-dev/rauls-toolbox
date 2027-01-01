// SPDX-License-Identifier: GPL-3.0-only

use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::Forms;
use nvsim_testkit::looks::{
    GarmentSpec, PersonSpec, SexSpec, children, garment, on_the_head, person, race,
};

use super::*;
use crate::values::testing::{World, id};

const RACE: u32 = 0x10;
const HAIR: u32 = 0x20;
const EYES: u32 = 0x21;
const BEARD: u32 = 0x22;

fn files(model: &str, texture: &str) -> PartFiles {
    let path =
        |folder: &str, path: &str| (!path.is_empty()).then(|| format!("{folder}\\{path}").into());
    PartFiles {
        model: path("meshes", model),
        texture: path("textures", texture),
    }
}

/// A part of a race with files that are named after it.
fn part(number: u32, name: &str) -> (u32, String, String) {
    (
        number,
        format!("made\\{name}.nif"),
        format!("made\\{name}.dds"),
    )
}

fn man() -> SexSpec {
    let mut man = SexSpec {
        head: vec![
            part(0, "head"),
            part(6, "left eye"),
            part(9, "no such part"),
        ],
        body: vec![part(0, "body"), part(1, "left hand"), part(2, "right hand")],
        height: 1.1,
        ..SexSpec::default()
    };
    man.body
        .push((3, "made\\skin.egt".to_owned(), String::new()));
    man.face.shape[3] = 0.5;
    man
}

fn woman() -> SexSpec {
    let mut woman = SexSpec {
        head: vec![part(0, "her head")],
        body: vec![(0, "made\\her body.nif".to_owned(), String::new())],
        height: 0.9,
        ..SexSpec::default()
    };
    woman.face.colour[49] = -2.0;
    woman
}

#[test]
fn a_race_has_its_own_parts_for_each_sex() {
    let young = children(RACE + 1, &[man(), woman()]);
    let world = World::of(&[race(RACE, &[man(), woman()]), young]);
    let forms = world.stores.forms();
    let [race, young]: [&RaceLook; 2] = [RACE, RACE + 1].map(|race| forms.get(id(race)).unwrap());
    assert!(!race.is_child && young.is_child && young.of(false) == race.of(false));
    let his = race.of(false);
    let head = [
        (HeadSlot::Head, files("made\\head.nif", "made\\head.dds")),
        (
            HeadSlot::LeftEye,
            files("made\\left eye.nif", "made\\left eye.dds"),
        ),
    ];
    assert_eq!(his.head, head.into());
    assert_eq!(his.body, files("made\\body.nif", "made\\body.dds"));
    let hands = ["left hand", "right hand"];
    let hand = |name| files(&format!("made\\{name}.nif"), &format!("made\\{name}.dds"));
    assert_eq!(his.hands, hands.map(hand));
    assert_eq!(his.shades.as_deref(), Some("meshes\\made\\skin.egt"));
    let hers = race.of(true);
    assert_eq!(
        hers.head[&HeadSlot::Head].model.as_deref(),
        Some("meshes\\made\\her head.nif")
    );
    assert_eq!(
        (hers.head.len(), &hers.body),
        (1, &files("made\\her body.nif", ""))
    );
    assert_eq!(
        (hers.hands.clone(), &hers.shades),
        (<[PartFiles; 2]>::default(), &None)
    );
    assert!((his.height - 1.1).abs() < 1e-6 && (hers.height - 0.9).abs() < 1e-6);
    // The numbers of the faces do not get mixed up either.
    let sums = [&his.face, &hers.face]
        .map(|face| [&face.shape, &face.colour].map(|list| list.iter().sum::<f32>()));
    assert_eq!(sums, [[0.5, 0.0], [0.0, -2.0]]);
}

#[test]
fn a_person_has_what_the_record_names_and_a_damaged_one_is_named_and_left_out() {
    let mut spec = PersonSpec {
        is_female: true,
        skeleton: "made\\bones.nif".to_owned(),
        race: RACE,
        hair: HAIR,
        eyes: EYES,
        hair_colour: [200, 90, 40],
        head_parts: vec![BEARD, 0x23],
        height: 0.95,
        ..PersonSpec::default()
    };
    spec.face.sides[29] = 1.5;
    let hair = on_the_head(b"HAIR", HAIR, "made\\hair.nif", "made\\hair.dds");
    let eyes = on_the_head(b"EYES", EYES, "", "made\\eyes.dds");
    let beard = on_the_head(b"HDPT", BEARD, "made\\beard.nif", "");
    let damaged = RecordSpec::new(b"NPC_", 0x31).sub(b"FGGS", &[1, 2, 3]);
    let records = [person(0x30, &spec), damaged, hair, eyes, beard];
    let (world, problems) = World::with_problems(&[("Base.esm", &[], &records)]);
    let [problem] = &problems[..] else {
        panic!("{problems:?}")
    };
    assert!(
        problem.contains("000031") && problem.contains("FGGS"),
        "{problem}"
    );
    let forms = world.stores.forms();
    assert_eq!(forms.get::<PersonLook>(id(0x31)), None);
    let look: &PersonLook = forms.get(id(0x30)).unwrap();
    assert!(look.is_female);
    assert_eq!(look.skeleton.as_deref(), Some("meshes\\made\\bones.nif"));
    let named = [look.race, look.hair, look.eyes];
    assert_eq!(named, [RACE, HAIR, EYES].map(|local| Some(id(local))));
    assert_eq!(look.head_parts, [BEARD, 0x23].map(id));
    assert_eq!(
        (look.hair_colour, look.height),
        (Some([200, 90, 40]), Some(0.95))
    );
    assert_eq!(
        (look.face.shape_sides[29], look.face.shape.len()),
        (1.5, 50)
    );
    let hair: &HairLook = forms.get(id(HAIR)).unwrap();
    let of_hair = files("made\\hair.nif", "made\\hair.dds");
    assert_eq!(
        (&hair.model, &hair.texture),
        (&of_hair.model, &of_hair.texture)
    );
    let eyes: &EyesLook = forms.get(id(EYES)).unwrap();
    assert_eq!(eyes.texture.as_deref(), Some("textures\\made\\eyes.dds"));
    let beard: &HeadPartLook = forms.get(id(BEARD)).unwrap();
    assert_eq!(beard.model.as_deref(), Some("meshes\\made\\beard.nif"));
}

#[test]
fn a_face_is_that_of_the_race_with_that_of_the_person_on_it() {
    let one = Face {
        shape: vec![1.0, 2.0],
        ..Face::default()
    };
    let race = Face {
        shape: vec![0.5, 0.0, 3.0],
        colour: vec![1.0],
        ..Face::default()
    };
    let both = one.on(&race);
    assert_eq!(
        (both.shape, both.shape_sides, both.colour),
        (vec![1.5, 2.0, 3.0], vec![], vec![1.0])
    );
}

/// Something to wear that covers these places.
fn cloth(local: u32, covers: Slots, threshold: f32, value: i32) -> RecordSpec {
    let spec = GarmentSpec {
        covers: covers.0,
        models: [format!("made\\{local:x}.nif"), String::new()],
        threshold,
        value,
        ..GarmentSpec::default()
    };
    garment(b"ARMO", local, &spec)
}

fn wears(forms: Forms<'_>, things: &[u32]) -> (Vec<u32>, Slots) {
    let (all, covered) = worn(forms, things.iter().map(|local| id(*local)));
    let known = |worn: &FormId| things.iter().copied().find(|local| id(*local) == *worn);
    let locals = all.iter().filter_map(|(id, _)| known(id));
    (locals.collect(), covered)
}

/// C7: of two garments for one place the better one is worn.
#[test]
fn c7_two_garments_for_one_place_go_by_what_they_hold_off_then_by_their_price() {
    let (body, hat) = (Slots::BODY, Slots::HAT);
    let world = World::of(&[
        cloth(0x40, body, 0.0, 5),
        cloth(0x41, body, 0.0, 30),
        cloth(0x42, body, 4.0, 1),
        // A suit that covers the hands and the body.
        cloth(0x43, body | Slots::HANDS[0] | Slots::HANDS[1], 2.0, 1),
        cloth(0x44, Slots::HANDS[1], 0.0, 1),
        cloth(0x45, hat, 0.0, 1),
        cloth(0x46, hat, 0.0, 1),
        cloth(0x47, Slots::default(), 50.0, 900),
        RecordSpec::new(b"MISC", 0x48),
        cloth(0x49, Slots::HANDS[0], 9.0, 1),
    ]);
    let forms = world.stores.forms();
    let cases: [(&[u32], &[u32], Slots); 7] = [
        (&[0x40, 0x41], &[0x41], body),
        (&[0x41, 0x42, 0x40], &[0x42], body),
        // The suit is worse than the armour, so the glove and the armour are on, and without the armour the suit is.
        (&[0x43, 0x42, 0x44], &[0x42, 0x44], body | Slots::HANDS[1]),
        (
            &[0x44, 0x43],
            &[0x43],
            body | Slots::HANDS[0] | Slots::HANDS[1],
        ),
        // A better glove leaves nobody without the suit.
        (
            &[0x49, 0x43],
            &[0x43],
            body | Slots::HANDS[0] | Slots::HANDS[1],
        ),
        // Of two that are alike it is always the same one, and the order in which somebody has them says nothing.
        (&[0x46, 0x45], &[0x45], hat),
        (&[0x47, 0x48, 0x99], &[], Slots::default()),
    ];
    for (things, on, covered) in cases {
        assert_eq!(wears(forms, things), (on.to_vec(), covered), "{things:x?}");
    }
}

#[test]
fn a_garment_has_a_model_for_each_sex_and_pieces_that_come_with_it() {
    let spec = GarmentSpec {
        covers: Slots::BODY.0,
        models: ["made\\his.nif", "made\\hers.nif"].map(str::to_owned),
        pieces: 0x50,
        other: Some(("Cloth".to_owned(), 0x60)),
        ..GarmentSpec::default()
    };
    let glove = GarmentSpec {
        covers: Slots::HANDS[0].0,
        models: ["made\\glove.nif".to_owned(), String::new()],
        ..GarmentSpec::default()
    };
    let list = [0x41_u32, 0x99]
        .iter()
        .fold(RecordSpec::new(b"FLST", 0x50), |list, id| {
            list.sub(b"LNAM", &id.to_le_bytes())
        });
    let set = RecordSpec::new(b"TXST", 0x60).sub(b"TX00", b"made\\blue.dds\0");
    let records = [
        garment(b"ARMO", 0x40, &spec),
        garment(b"ARMA", 0x41, &glove),
        list,
        set,
    ];
    let world = World::of(&records);
    let forms = world.stores.forms();
    let whole = Garment::of(forms, id(0x40)).unwrap();
    assert_eq!(whole.covers(forms), Slots::BODY | Slots::HANDS[0]);
    let model = |piece: &Garment, is_female| piece.on(is_female).unwrap().0.to_string();
    let models: Vec<_> = whole
        .pieces(forms)
        .map(|piece| [false, true].map(|sex| model(piece, sex)))
        .collect();
    // The glove has one model, and she wears it too.
    let glove = "meshes\\made\\glove.nif";
    assert_eq!(
        models,
        [
            ["meshes\\made\\his.nif", "meshes\\made\\hers.nif"],
            [glove; 2]
        ]
    );
    let (_, textures) = whole.on(false).unwrap();
    let [other] = textures else {
        panic!("{textures:?}")
    };
    assert_eq!(&*other.shape, "Cloth");
    let set: &TextureSet = forms.get(other.set).unwrap();
    assert_eq!(set.colours.as_deref(), Some("textures\\made\\blue.dds"));
    assert_eq!(whole.on(true).unwrap().1, []);
    assert_eq!(
        Garment::of(forms, id(0x41)),
        None,
        "a piece is worn with its garment alone"
    );
}

/// C8: the traits come from one template, the skeleton and the things from others.
#[test]
fn c8_a_template_gives_what_the_marks_say() {
    let named = |local: u32, height: f32, template| {
        let spec = PersonSpec {
            height,
            skeleton: format!("made\\{local:x}.nif"),
            template,
            ..PersonSpec::default()
        };
        person(local, &spec)
    };
    let list = |local: u32, people: &[(u16, u32)]| {
        people
            .iter()
            .fold(RecordSpec::new(b"LVLN", local), |list, (level, person)| {
                let [level, person] = [u32::from(*level), *person].map(u32::to_le_bytes);
                list.sub(b"LVLO", &[level, person, [1, 0, 0, 0]].concat())
            })
    };
    let world = World::of(&[
        named(0x10, 1.0, None),
        named(0x11, 2.0, Some((0x10, 1))),
        named(0x12, 3.0, Some((0x11, 1 | 64 | 256))),
        named(0x13, 4.0, Some((0x10, 2))),
        named(0x14, 5.0, Some((0x99, 1 | 64 | 256))),
        // A circle.
        named(0x15, 6.0, Some((0x15, 1))),
        named(0x16, 7.0, Some((0x21, 1))),
        list(0x20, &[(1, 0x10), (1, 0x13), (9, 0x14)]),
        list(0x21, &[(1, 0x20)]),
    ]);
    let forms = world.stores.forms();
    let of = |local, luck| {
        let look = Look::of(forms, id(local), luck).unwrap();
        let skeleton = look.skeleton.unwrap().trim_start_matches("meshes\\made\\");
        (
            look.person.height.unwrap(),
            skeleton.trim_end_matches(".nif").to_owned(),
            look.things_of,
        )
    };
    for (local, height, skeleton, things) in [
        (0x10, 1.0, "10", 0x10),
        (0x11, 1.0, "11", 0x11),
        // The template of the template counts for the mark that it has too.
        (0x12, 1.0, "11", 0x11),
        (0x13, 4.0, "13", 0x13),
        (0x14, 5.0, "14", 0x14),
        (0x15, 6.0, "15", 0x15),
    ] {
        assert_eq!(
            of(local, 0),
            (height, skeleton.to_owned(), id(things)),
            "{local:x}"
        );
    }
    // A list gives one of its people of the lowest level, always the same one for one number.
    let heights: Vec<_> = (0..40).map(|luck| of(0x16, luck).0).collect();
    assert_eq!(
        heights,
        (0..40).map(|luck| of(0x16, luck).0).collect::<Vec<_>>()
    );
    for (height, comes) in [(1.0, true), (4.0, true), (5.0, false), (7.0, false)] {
        assert_eq!(heights.contains(&height), comes, "{height}");
    }
    assert_eq!(Look::of(forms, id(0x20), 0), None);
}

#[test]
fn a_list_of_clothes_gives_one_of_them_and_always_the_same_one() {
    let list = |local: u32, nothing: u8, marks: u8, things: &[(u16, u32)]| {
        let list = RecordSpec::new(b"LVLI", local)
            .sub(b"LVLD", &[nothing])
            .sub(b"LVLF", &[marks]);
        things.iter().fold(list, |list, (level, thing)| {
            let [level, thing] = [u32::from(*level), *thing].map(u32::to_le_bytes);
            list.sub(b"LVLO", &[level, thing, [1, 0, 0, 0]].concat())
        })
    };
    let spec = PersonSpec {
        things: vec![0x40, 0x50, 0x51, 0x52, 0x53],
        ..PersonSpec::default()
    };
    let clothes = (0x40..0x47).map(|local| cloth(local, Slots::BODY, 0.0, 1));
    let world = World::of(
        &[
            person(0x10, &spec),
            list(0x50, 0, 0, &[(1, 0x41), (1, 0x42), (5, 0x43)]),
            // This one gives everything, and one of the things in it is a list.
            list(0x51, 0, 4, &[(1, 0x44), (1, 0x54), (9, 0x45)]),
            list(0x52, 100, 0, &[(1, 0x46)]),
            // A list in itself comes to an end.
            list(0x53, 0, 4, &[(1, 0x53), (1, 0x53)]),
            list(0x54, 0, 0, &[(1, 0x46)]),
        ]
        .into_iter()
        .chain(clothes)
        .collect::<Vec<_>>(),
    );
    let forms = world.stores.forms();
    let of = |luck| Look::of(forms, id(0x10), luck).unwrap().things(forms);
    let with = |one| [0x40, one, 0x44, 0x46, 0x45].map(id).to_vec();
    let mut both = [0; 2];
    for luck in 0..40 {
        let things = of(luck);
        assert_eq!(things, of(luck));
        let one = [0x41, 0x42].iter().position(|one| things == with(*one));
        both[one.unwrap_or_else(|| panic!("{things:?}"))] += 1;
    }
    assert!(both.iter().all(|times| *times > 5), "{both:?}");
}
