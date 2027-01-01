// SPDX-License-Identifier: GPL-3.0-only

//! From made-up records to the files that they name.

use std::collections::BTreeSet;

use bevy::ecs::schedule::Schedules;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_assets::Layers;
use nvengine_render::{ModelChanges, PartsOf, SkinModel};
use nvsim_actors::forms::looks::Slots;
use nvsim_core::Grants;
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::looks::{
    CreatureSpec, GarmentSpec, PersonSpec, SexSpec, creature, garment, on_the_head, person, race,
};
use nvsim_testkit::records::ground;
use nvsim_testkit::{Plugins, id, placed, schema};

use super::*;
use crate::bystander::tests::{app, game_with, pass};
use crate::pose::{Does, PersonFiles};

const RACE: u32 = 0x10;
const HAIR: u32 = 0x20;
const EYES: u32 = 0x21;
const BEARD: u32 = 0x22;
const SHIRT: u32 = 0x30;
const HAT: u32 = 0x31;
const COAT: u32 = 0x32;

/// A game with these records and nobody in it.
fn game(records: Vec<RecordSpec>) -> RunningGame {
    let group = records
        .into_iter()
        .fold(GroupSpec::top(b"NPC_"), GroupSpec::record);
    let plugins = Plugins::from_files(&[("Base.esm", PluginFile::new().group(group))]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let (simulation, problems) = started.unwrap();
    assert!(problems.is_empty(), "{problems:?}");
    RunningGame::new(simulation)
}

/// A race with other files for each sex, a hair, eyes, a beard, a shirt that shows skin, a hat and a coat.
fn records() -> Vec<RecordSpec> {
    let part = |number, sex: &str, name: &str| {
        let path = |ending| format!("made\\{sex}\\{name}.{ending}");
        (number, path("nif"), path("dds"))
    };
    let of = |sex: &str| {
        let mut of = SexSpec {
            head: vec![
                part(0, sex, "head"),
                part(2, sex, "mouth"),
                part(6, sex, "eye"),
            ],
            body: vec![
                part(0, sex, "body"),
                part(1, sex, "left"),
                part(2, sex, "right"),
            ],
            ..SexSpec::default()
        };
        of.body
            .push((3, format!("made\\{sex}\\body.egt"), String::new()));
        of
    };
    let [mut he, mut she] = ["he", "she"].map(of);
    he.height = 1.1;
    he.face.shape[0] = 0.25;
    she.height = 0.9;
    let cloth = |local, covers: Slots, name: &str, other: Option<(&str, u32)>| {
        let spec = GarmentSpec {
            covers: covers.0,
            models: ["he", "she"].map(|sex| format!("made\\{sex}\\{name}.nif")),
            value: 1,
            other: other.map(|(shape, set)| (shape.to_owned(), set)),
            ..GarmentSpec::default()
        };
        garment(b"ARMO", local, &spec)
    };
    vec![
        race(RACE, &[he, she]),
        on_the_head(b"HAIR", HAIR, "made\\hair.nif", "made\\hair.dds"),
        on_the_head(b"EYES", EYES, "", "made\\green.dds"),
        on_the_head(b"HDPT", BEARD, "made\\beard.nif", ""),
        cloth(SHIRT, Slots::BODY, "shirt", Some(("Cloth", 0x40))),
        cloth(HAT, Slots::HAT, "hat", None),
        cloth(COAT, Slots::BODY | Slots::HANDS[0], "coat", None),
        RecordSpec::new(b"TXST", 0x40).sub(b"TX00", b"made\\blue.dds\0"),
    ]
}

fn look() -> PersonSpec {
    let mut look = PersonSpec {
        skeleton: "made\\bones.nif".to_owned(),
        race: RACE,
        hair: HAIR,
        eyes: EYES,
        hair_colour: [120, 60, 20],
        things: vec![SHIRT, HAT],
        ..PersonSpec::default()
    };
    look.face.shape[0] = 1.0;
    look.face.sides[2] = -1.0;
    look.face.colour[4] = 2.0;
    look
}

/// The files of a person when these files are there.
fn files(game: &RunningGame, local: u32, there: &[&str]) -> Option<PersonFiles> {
    let has = |path: &str| there.contains(&path);
    let mut records = Records {
        forms: game.world().stores().forms(),
        has: &has,
        moves: &mut HashMap::new(),
        missing: &mut BTreeSet::new(),
    };
    records.files(id(0, local), 0)
}

fn paths(files: &PersonFiles) -> BTreeSet<String> {
    let paths = files.models.iter().map(|model| {
        let path = model.path.strip_prefix("meshes\\made\\");
        path.unwrap_or_else(|| panic!("{}", model.path)).to_owned()
    });
    let all: BTreeSet<_> = paths.collect();
    assert_eq!(all.len(), files.models.len(), "a model is there twice");
    all
}

fn changes<'a>(files: &'a PersonFiles, path: &str) -> &'a ModelChanges {
    let is = |model: &&SkinModel| model.path.ends_with(path);
    let model = files.models.iter().find(is);
    model
        .unwrap_or_else(|| panic!("{path}"))
        .changes
        .as_deref()
        .unwrap()
}

/// The first test of the ticket: exactly the files that the records name, for both sexes and through a template.
#[test]
fn a_person_has_the_files_that_the_records_name() {
    let mut all = records();
    let her = PersonSpec {
        is_female: true,
        height: 1.1,
        ..look()
    };
    let guard = PersonSpec {
        skeleton: "made\\others.nif".to_owned(),
        things: vec![COAT],
        // The traits and nothing else.
        template: Some((0x51, 1)),
        ..PersonSpec::default()
    };
    let nobody = PersonSpec { race: 0, ..look() };
    // Their looks come from elsewhere, and what they name is no skeleton.
    let stands_in = PersonSpec {
        skeleton: "marker_creature.nif".to_owned(),
        ..look()
    };
    all.extend([
        person(0x50, &look()),
        person(0x51, &her),
        person(0x52, &guard),
        person(0x53, &nobody),
        person(0x54, &stands_in),
    ]);
    let game = game(all);
    let idle = r"meshes\made\locomotion\mtidle.kf";
    let of = |local| files(&game, local, &[idle]).unwrap();
    let set = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    };

    let his = of(0x50);
    let named = [
        r"he\left.nif",
        r"he\right.nif",
        r"he\head.nif",
        r"he\mouth.nif",
        r"he\eye.nif",
        "hair.nif",
        r"he\shirt.nif",
        r"he\hat.nif",
    ];
    assert_eq!(paths(&his), set(&named));
    assert_eq!(his.moves.skeleton, r"meshes\made\bones.nif");
    assert_eq!(
        his.moves.animations,
        [(Does::Stands, idle.to_owned())].into()
    );
    assert!((his.size - 1.1).abs() < 1e-6);

    let hers = of(0x51);
    assert_eq!(
        paths(&hers),
        named.map(|name| name.replace(r"he\", r"she\")).into()
    );
    assert!((hers.size - 0.99).abs() < 1e-6);

    // The guard is her with other clothes and other bones. The coat covers one hand, and there is no hat.
    let guard = of(0x52);
    let named = [
        r"she\right.nif",
        r"she\head.nif",
        r"she\mouth.nif",
        r"she\eye.nif",
        "hair.nif",
        r"she\coat.nif",
    ];
    assert_eq!(paths(&guard), set(&named));
    assert_eq!(guard.moves.skeleton, r"meshes\made\others.nif");
    assert_eq!(files(&game, 0x53, &[idle]), None);
    let usual = files(&game, 0x54, &[names::SKELETON]).unwrap();
    assert_eq!(usual.moves.skeleton, names::SKELETON);
    assert_eq!(paths(&usual), paths(&his));
}

#[test]
fn a_creature_has_the_models_beside_its_skeleton_as_their_files_say() {
    let spec = |skeleton: &str, template| CreatureSpec {
        skeleton: skeleton.to_owned(),
        models: vec!["body.nif".to_owned(), "eyes.nif".to_owned()],
        size: 1.5,
        template,
    };
    let game = game(vec![
        creature(0x10, &spec("made\\hound\\bones.nif", None)),
        // The model comes from the template, and what this one names itself is no skeleton.
        creature(0x11, &spec("marker_creature.nif", Some((0x10, 64)))),
        creature(0x12, &spec("marker_creature.nif", None)),
    ]);
    let there = [
        r"meshes\made\hound\mtidle.kf",
        r"meshes\made\hound\locomotion\mtforward.kf",
        names::SKELETON,
    ];
    let of = files(&game, 0x10, &there).unwrap();
    let set = [r"hound\body.nif", r"hound\eyes.nif"].map(str::to_owned);
    assert_eq!(paths(&of), set.into());
    assert!(of.models.iter().all(|model| model.changes.is_none()));
    assert_eq!(of.moves.skeleton, r"meshes\made\hound\bones.nif");
    assert_eq!(of.moves.animations.len(), 2);
    assert!((of.size - 1.5).abs() < 1e-6);
    assert_eq!(files(&game, 0x11, &there), Some(of));
    assert_eq!(files(&game, 0x12, &there), None);

    // One of the models is there and the other one is not, so the creature does without that. Above none is there, and
    // both are asked for: something stands in the place of a creature without any.
    let of = files(&game, 0x10, &[r"meshes\made\hound\body.nif"]).unwrap();
    assert_eq!(paths(&of), [r"hound\body.nif".to_owned()].into());
}

#[test]
fn what_is_changed_in_each_file_follows_from_the_records() {
    let bearded = PersonSpec {
        head_parts: vec![BEARD],
        ..look()
    };
    let bare = PersonSpec {
        things: vec![],
        ..bearded.clone()
    };
    let mut all = records();
    all.extend([person(0x50, &bearded), person(0x51, &bare)]);
    let game = game(all);
    let there = [
        r"meshes\made\he\head.egm",
        r"meshes\made\he\head.egt",
        r"meshes\made\he\mouth.egt",
        r"meshes\made\hairhat.egm",
        r"meshes\made\hairnohat.egm",
        r"meshes\made\beard.egm",
        r"meshes\made\he\hat.egm",
        r"meshes\made\he\shirt.egm",
    ];
    let of = files(&game, 0x50, &there).unwrap();
    let texture = |parts, name: &str| (parts, Arc::from(format!("textures\\made\\{name}.dds")));

    let head = changes(&of, r"he\head.nif");
    assert_eq!(head.textures, [texture(PartsOf::All, r"he\head")]);
    assert_eq!((head.tint, &head.without), (None, &None));
    let shape = head.shape.as_ref().unwrap();
    // The race and the person together.
    assert_eq!(
        (&*shape.file, shape.both_sides[0], shape.one_side[2]),
        (there[0], 1.25, -1.0)
    );
    let (parts, colour) = head.shade.as_ref().unwrap();
    assert_eq!(
        (parts, &*colour.file, colour.both_sides[4]),
        (&PartsOf::All, there[1], 2.0)
    );
    // A mouth is no skin, whatever lies beside it, and an eye has the texture of the eyes.
    assert_eq!(changes(&of, "mouth.nif").shade, None);
    assert_eq!(
        changes(&of, "eye.nif").textures,
        [texture(PartsOf::All, "green")]
    );

    let shirt = changes(&of, "shirt.nif");
    let blue = texture(PartsOf::Named("Cloth".into()), "blue");
    assert_eq!(shirt.textures, [texture(PartsOf::Skin, r"he\body"), blue]);
    let (parts, skin) = shirt.shade.as_ref().unwrap();
    assert_eq!(
        (parts, &*skin.file),
        (&PartsOf::Skin, r"meshes\made\he\body.egt")
    );
    // The hand has the same colour, also in memory.
    assert!(Arc::ptr_eq(
        skin,
        &changes(&of, "left.nif").shade.as_ref().unwrap().1
    ));

    let shape = |changes: &ModelChanges| changes.shape.as_ref().unwrap().file.to_string();
    let under = changes(&of, "hair.nif");
    assert_eq!(
        (under.tint, under.without.as_deref()),
        (Some([120, 60, 20]), Some("nohat"))
    );
    assert_eq!(shape(under), there[3]);
    let beard = changes(&of, "beard.nif");
    assert_eq!(
        (beard.tint, shape(beard).as_str()),
        (Some([120, 60, 20]), there[5])
    );

    // A hat goes with the shape of the head, and a shirt does not.
    let hat = changes(&of, "hat.nif");
    assert_eq!(
        (shape(hat).as_str(), hat.on_head.as_deref()),
        (there[6], Some(names::HEAD))
    );
    assert_eq!((&shirt.shape, &shirt.on_head), (&None, &None));

    let bare = files(&game, 0x51, &there).unwrap();
    let free = changes(&bare, "hair.nif");
    assert_eq!(
        (free.without.as_deref(), shape(free).as_str()),
        (Some("hat"), there[4])
    );
    assert!(paths(&bare).contains(r"he\body.nif"));
}

#[test]
fn nobody_of_the_old_game_is_looked_up_in_the_next_one() {
    let stands = |local, x: f32| placed(local, 9, [x, 1500.0, ground([x, 1500.0, 0.0])]);
    let mut app = app(game_with(vec![stands(0x60, 1000.0)], Vec::new()));
    let files = AssetSource::mount(&Layers::default());
    app.insert_resource(GameFiles(Arc::new(files)));
    for milliseconds in [0, 17, 17, 17] {
        pass(&mut app, milliseconds);
    }
    let is_known = |app: &App| {
        let known = &app.world().resource::<Known>().people;
        known.contains_key(&id(0, 0x60))
    };
    assert!(is_known(&app));
    // The next one takes its place without a frame between them, as after a load in the pause. The same person is far away in it.
    app.insert_resource(game_with(Vec::new(), vec![stands(0x60, 9000.0)]));
    pass(&mut app, 17);
    assert!(!is_known(&app));
}

/// The hand-written list of who makes people and things finds the steps it names, each in one schedule.
#[test]
fn the_list_of_who_makes_finds_the_steps_it_names() {
    let mut app = app(game_with(Vec::new(), Vec::new()));
    pass(&mut app, 17);
    let mut people = Vec::new();
    let mut things = Vec::new();
    for (label, schedule) in app.world().resource::<Schedules>().iter() {
        for (name, _) in LooksPlugin::makers_of_people_in(schedule) {
            people.push((name, format!("{label:?}")));
        }
        for (name, _) in LooksPlugin::makers_of_things_in(schedule) {
            things.push((name, format!("{label:?}")));
        }
    }
    people.sort_unstable();
    things.sort_unstable();
    assert_eq!(
        people,
        [
            ("apply of nvengine-mirror", "Update".to_owned()),
            ("stand of bystander", "Update".to_owned()),
        ]
    );
    assert_eq!(things, [("apply of nvengine-mirror", "Update".to_owned())]);
}
