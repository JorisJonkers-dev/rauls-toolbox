// SPDX-License-Identifier: GPL-3.0-only

//! All files that the kit brings: those of the races, which every record of a person names, and for each of the twelve a
//! folder with the whole person, for who does not read records yet. A model of a head has the files of a face beside it.

use std::collections::BTreeMap;

use nvdata_face::Moves;
use nvdata_face::egm::Shapes;
use nvdata_face::egt::{Colours, Shade};

use super::body::Cut;
use super::cast::{Cast, Drawn, Model, Picture, RACES, Tie};
use super::eyes;
use super::folk::{FOLK, Folk};
use super::hair::{self, Style};
use super::maths::V3;
use super::mesh::Points;
use super::nif::{self, Shape, UNITS, direction};
use super::pose::{RUN, WALK};
use super::sheet::{Painted, file, image};
use super::skin::{Skin, TINTS};
use super::strands::{self, Runs};
use crate::kit::Face;

/// How many pixels the sheet of a head has on a side. A stand-in has no pores that somebody could look for.
const fn sheet(cast: &Cast) -> usize {
    if cast.source.stands_in { 64 } else { 1024 }
}
/// How many the picture of what the numbers of a face do to the colour has.
const fn shades(cast: &Cast) -> usize {
    sheet(cast) / 4
}
/// The same for the rest of the body, which has one tone.
const TONE: usize = 16;
/// The two files of a face hold only for each other when they have the same number.
const BASIS: u32 = 0x712;
/// How often a second a movement has a key.
const KEYS: u8 = 24;

/// The folder of the models, below `meshes`.
pub const MODELS: &str = r"town\people";

/// The word of a sex in a path.
pub const fn sex(female: bool) -> &'static str {
    if female { "woman" } else { "man" }
}

/// The word of a race in a path.
pub const fn age(race: usize) -> &'static str {
    if race == 0 { "grown" } else { "old" }
}

/// Where a file of a race and a sex is, below `meshes` or `textures`.
pub fn of_race(race: usize, female: bool, name: &str) -> String {
    format!(r"{MODELS}\{}_{}\{name}", age(race), sex(female))
}

/// Where a file of a sex is.
pub fn of_sex(female: bool, name: &str) -> String {
    format!(r"{MODELS}\{}\{name}", sex(female))
}

/// Where a piece of hair for a race and a sex is.
pub fn of_hair(piece: &str, race: usize, female: bool) -> String {
    of_race(race, female, &format!("{piece}.nif"))
}

/// Where a file of all people is.
pub fn of_all(name: &str) -> String {
    format!(r"{MODELS}\{name}")
}

/// The colours that lie on a part, below `textures`.
pub fn picture(of: Picture) -> String {
    match of {
        Picture::Head { race, female } => of_race(race, female, "head.dds"),
        Picture::Hands { race, female } => of_race(race, female, "hands.dds"),
        Picture::Body { female } => of_sex(female, "body.dds"),
        Picture::Straight => of_all("hair_straight.dds"),
        Picture::Curled => of_all("hair_curled.dds"),
        Picture::Eyes(colour) => of_all(&format!("{}.dds", eyes::COLOURS[colour].0)),
        Picture::Lashes => of_all("lashes.dds"),
        Picture::Teeth => of_all("teeth.dds"),
        Picture::Tongue => of_all("tongue.dds"),
    }
}

/// The bumps that belong to it. Empty: it has none.
fn bumps(of: Picture) -> String {
    match of {
        Picture::Eyes(_) | Picture::Lashes | Picture::Teeth | Picture::Tongue => String::new(),
        _ => picture(of).replace(".dds", "_n.dds"),
    }
}

/// The files, in the order of their paths.
type Files = BTreeMap<String, Vec<u8>>;

fn put(into: &mut Files, folder: &str, path: &str, bytes: Vec<u8>) {
    into.insert(format!(r"{folder}\{path}"), bytes);
}

fn paint(into: &mut Files, path: &str, sheet: &Painted) {
    put(into, "textures", path, file(&sheet.colour, false));
    let bumps = path.replace(".dds", "_n.dds");
    put(into, "textures", &bumps, file(&sheet.bumps, true));
}

/// The textures of a part as the model names them.
fn textures(of: Picture) -> [String; 2] {
    let below = |path: String| {
        if path.is_empty() {
            path
        } else {
            format!(r"textures\{path}")
        }
    };
    [below(picture(of)), below(bumps(of))]
}

/// Every file of the kit.
pub fn all(cast: &Cast) -> Vec<(String, Vec<u8>)> {
    let mut files = Files::new();
    common(sheet(cast), &mut files);
    for female in [false, true] {
        of_a_sex(cast, female, &mut files);
        for race in 0..RACES.len() {
            of_a_race(cast, race, female, &mut files);
        }
    }
    for who in &FOLK {
        own(cast, who, &mut files);
    }
    files.into_iter().collect()
}

/// The pictures that all people share: hair, eyes, lashes and the mouth.
fn common(size: usize, files: &mut Files) {
    for (runs, of) in [
        (Runs::Straight, Picture::Straight),
        (Runs::Curled, Picture::Curled),
    ] {
        let sheet = strands::sheet(size, runs);
        put(files, "textures", &picture(of), file(&sheet.colour, true));
        put(files, "textures", &bumps(of), file(&sheet.bumps, true));
    }
    for (number, (_, edge, inner)) in eyes::COLOURS.into_iter().enumerate() {
        let iris = eyes::iris(size / 4, edge, inner);
        put(
            files,
            "textures",
            &picture(Picture::Eyes(number)),
            file(&iris, false),
        );
    }
    let lashes = eyes::lash_picture(size / 4);
    put(
        files,
        "textures",
        &picture(Picture::Lashes),
        file(&lashes, true),
    );
    for (of, colour) in [
        (Picture::Teeth, [205, 192, 165]),
        (Picture::Tongue, [150, 70, 66]),
    ] {
        let [red, green, blue] = colour;
        let one = image(8, &[[red, green, blue, 255]; 64]);
        put(files, "textures", &picture(of), file(&one, false));
    }
}

/// The body of a sex with the middle weight, its skeleton and its movements.
fn of_a_sex(cast: &Cast, female: bool, files: &mut Files) {
    let model = &cast.models[0][usize::from(female)];
    let body = model.of_skin(&cast.source, Cut::Body);
    let sheet = model.sheet(&cast.source, &[Cut::Body], sheet(cast));
    paint(
        files,
        &picture(body.picture),
        &sheet.paint(|spot| model.skin.paint(spot)),
    );
    put(
        files,
        "meshes",
        &of_sex(female, "body.nif"),
        one(model, "Body", &body),
    );
    let tones = tones(&model.skin);
    put(files, "meshes", &of_sex(female, "body.egt"), tones);
}

/// A model of one part.
fn one(model: &Model, name: &str, drawn: &Drawn) -> Vec<u8> {
    nif::model(
        &model.human.joints,
        &[Shape {
            name,
            part: &drawn.part,
            is: drawn.picture,
            textures: textures(drawn.picture),
        }],
    )
}

/// The head of a race and a sex with all that is in it, the hands, and the hair of everybody who is of them.
fn of_a_race(cast: &Cast, race: usize, female: bool, files: &mut Files) {
    let source = &cast.source;
    let model = &cast.models[race][usize::from(female)];
    let mut with_shapes = |name: &str, drawn: &Drawn| {
        put(
            files,
            "meshes",
            &of_race(race, female, &format!("{name}.nif")),
            one(model, name, drawn),
        );
        put(
            files,
            "meshes",
            &of_race(race, female, &format!("{name}.egm")),
            shapes(model, &drawn.ties),
        );
    };
    let head = model.of_skin(source, Cut::Head);
    with_shapes("head", &head);
    let [lower, upper, tongue] = model.mouth(source);
    with_shapes("lower_teeth", &lower);
    with_shapes("upper_teeth", &upper);
    with_shapes("tongue", &tongue);
    let [left, right] = model.eyes(source, 0);
    with_shapes("left_eye", &left);
    with_shapes("right_eye", &right);
    with_shapes("lashes", &model.lashes(source));
    for (name, cut) in [("left_hand", Cut::LeftHand), ("right_hand", Cut::RightHand)] {
        let hand = model.of_skin(source, cut);
        put(
            files,
            "meshes",
            &of_race(race, female, &format!("{name}.nif")),
            one(model, name, &hand),
        );
    }
    let size = sheet(cast);
    let sheet = model.sheet(source, &[Cut::Head], size);
    paint(
        files,
        &picture(head.picture),
        &sheet.paint(|spot| model.skin.paint(spot)),
    );
    let hands = Picture::Hands { race, female };
    let sheet = model.sheet(source, &[Cut::LeftHand, Cut::RightHand], size / 2);
    paint(
        files,
        &picture(hands),
        &sheet.paint(|spot| model.skin.paint(spot)),
    );
    put(
        files,
        "meshes",
        &of_race(race, female, "head.egt"),
        colours(cast, model),
    );

    for (piece, style) in pieces(race, female) {
        let path = of_hair(piece, race, female);
        let [bare, hat] = [false, true].map(|hat| model.hair(source, style, hat));
        let shape = |name, drawn: &'_ Drawn| (name, drawn.part.clone(), drawn.picture);
        // Only hair on the head knows of hats. A beard and brows are one shape.
        let both = if style.on_the_head() {
            vec![shape("NoHat", &bare), shape("Hat", &hat)]
        } else {
            vec![shape(piece, &bare)]
        };
        let both: Vec<Shape> = both
            .iter()
            .map(|(name, part, of)| Shape {
                name,
                part,
                is: *of,
                textures: textures(*of),
            })
            .collect();
        put(
            files,
            "meshes",
            &path,
            nif::model(&model.human.joints, &both),
        );
        let beside = |more: &str| path.replace(".nif", &format!("{more}.egm"));
        if style.on_the_head() {
            put(files, "meshes", &beside("nohat"), shapes(model, &bare.ties));
            put(files, "meshes", &beside("hat"), shapes(model, &hat.ties));
        } else {
            put(files, "meshes", &beside(""), shapes(model, &bare.ties));
        }
    }
}

/// The hairs, beards and brows that people of a race and a sex have, each once.
pub fn pieces(race: usize, female: bool) -> Vec<(&'static str, Style)> {
    let mine = FOLK
        .iter()
        .filter(|who| who.race == race && who.female == female);
    let mut names: Vec<&str> = mine
        .flat_map(|who| who.beside.iter().chain([&who.hair]).copied())
        .collect();
    names.sort_unstable();
    names.dedup();
    let all = hair::PIECES.iter().copied();
    all.filter(|(name, _)| names.contains(name)).collect()
}

/// What the numbers of a face do to a part whose points are tied to those of the model.
fn shapes(model: &Model, ties: &[Tie]) -> Vec<u8> {
    let follow = |way: &Points| {
        let moves: Vec<V3> = ties.iter().map(|tie| Drawn::along(tie, way)).collect();
        steps(&moves)
    };
    let shapes = Shapes {
        vertices: ties.len(),
        symmetric: model.ways.even.iter().map(follow).collect(),
        asymmetric: model.ways.uneven.iter().map(follow).collect(),
        basis: BASIS,
        trailing: 0,
    };
    shapes
        .write()
        .expect("every way has all points of the part")
}

/// Whole steps of the largest length with which the farthest point still fits.
fn steps(moves: &[V3]) -> Moves {
    let far = moves
        .iter()
        .flatten()
        .fold(0.0_f32, |far, n| far.max(n.abs()));
    let scale = (far / 32_000.0).max(1e-9);
    #[allow(clippy::cast_possible_truncation, reason = "no more than 32,000 steps")]
    let step = |n: f32| (n / scale).round() as i16;
    Moves {
        scale: scale * UNITS,
        steps: moves.iter().map(|by| direction(*by).map(step)).collect(),
    }
}

/// How the numbers of a face change the picture of a head: for each colour of the skin, what is added to every pixel.
fn colours(cast: &Cast, model: &Model) -> Vec<u8> {
    let size = shades(cast);
    let sheet = model.sheet(&cast.source, &[Cut::Head], size);
    let of = |skin: &Skin| sheet.colours(|spot| skin.paint(spot).colour);
    written(size, &model.skin, &of)
}

/// The same for the skin of a body, where one tone is enough: the mean over a hand's breadth of the chest.
fn tones(skin: &Skin) -> Vec<u8> {
    let of = |skin: &Skin| vec![skin.tone(); TONE * TONE];
    written(TONE, skin, &of)
}

fn written(side: usize, plain: &Skin, of: &dyn Fn(&Skin) -> Vec<V3>) -> Vec<u8> {
    let before = of(plain);
    // A file of colours has a mode for every number of a face, also for those this kit does not paint: they stay at zero.
    let modes = (0..Face::COLOURS).map(|tint| {
        let mut skin = *plain;
        if tint < TINTS {
            skin.tints[tint] = 1.0;
        }
        let after = of(&skin);
        let far: Vec<V3> = after
            .iter()
            .zip(&before)
            .map(|(after, before)| [0, 1, 2].map(|n| (after[n] - before[n]) * 255.0))
            .collect();
        let most = far
            .iter()
            .flatten()
            .fold(0.0_f32, |most, n| most.max(n.abs()));
        let scale = (most / 127.0).max(1e-6);
        #[allow(clippy::cast_possible_truncation, reason = "no more than 127 steps")]
        let one = |n: usize| far.iter().map(|by| (by[n] / scale).round() as i8).collect();
        Shade {
            scale,
            red: one(0),
            green: one(1),
            blue: one(2),
        }
    });
    let colours = Colours {
        rows: side,
        columns: side,
        symmetric: modes.collect(),
        basis: BASIS,
        ..Colours::default()
    };
    colours.write().expect("every colour has all pixels")
}

/// The folder of somebody: the skeleton, the movements, and the whole person with the face, the skin and the hair.
fn own(cast: &Cast, who: &Folk, files: &mut Files) {
    let model = cast.model(who);
    let joints = &model.human.joints;
    let path = |name: &str| of_all(&format!(r"{}\{name}", who.file()));
    put(
        files,
        "meshes",
        &path("skeleton.nif"),
        nif::skeleton(joints),
    );
    let seed = FOLK
        .iter()
        .position(|other| other.name == who.name)
        .unwrap_or(0);
    #[allow(clippy::cast_precision_loss, reason = "there are twelve")]
    let seed = seed as f32;
    // Nobody breathes as fast as the next one.
    let breath = 5.0 + 0.37 * seed;
    let stoop = if who.race == 1 { 8.0 } else { 0.0 };
    let stands = nif::movement(joints, KEYS, breath, 0.0, |share| {
        who.way.at(joints, share, seed)
    });
    put(files, "meshes", &path(r"locomotion\mtidle.kf"), stands);
    for (name, gait) in [("mtforward", WALK), ("mtfastforward", RUN)] {
        let goes = nif::movement(joints, KEYS, gait.seconds, gait.metres, |share| {
            gait.at(share, stoop)
        });
        put(
            files,
            "meshes",
            &path(&format!(r"locomotion\{name}.kf")),
            goes,
        );
    }

    let mut skin = model.skin;
    skin.tints = who.colours();
    let size = sheet(cast);
    let sheets = [
        ("skin", vec![Cut::Head], size),
        ("hands", vec![Cut::LeftHand, Cut::RightHand], size / 2),
        ("body", vec![Cut::Body], size / 2),
    ];
    for (name, cuts, size) in &sheets {
        let sheet = model.sheet(&cast.source, cuts, *size);
        paint(
            files,
            &path(&format!("{name}.dds")),
            &sheet.paint(|spot| skin.paint(spot)),
        );
    }
    let mut drawn = cast.whole(who);
    for one in &mut drawn {
        // The colour of the hair lies on its points here. A record says it with a number.
        if matches!(one.picture, Picture::Straight | Picture::Curled) {
            for tint in &mut one.part.tint {
                for (light, by) in tint.iter_mut().zip(who.hair_colour) {
                    *light = u8::try_from(u16::from(*light) * u16::from(by) / 255).unwrap_or(255);
                }
            }
        }
    }
    let names: Vec<String> = (0..drawn.len())
        .map(|number| format!("Person{number}"))
        .collect();
    let shapes: Vec<Shape> = drawn
        .iter()
        .zip(&names)
        .map(|(one, name)| {
            let own = |name: &str| {
                let of = |end: &str| format!(r"textures\{}", path(&format!("{name}{end}.dds")));
                [of(""), of("_n")]
            };
            let textures = match one.picture {
                Picture::Head { .. } => own("skin"),
                Picture::Hands { .. } => own("hands"),
                Picture::Body { .. } => own("body"),
                other => textures(other),
            };
            Shape {
                name,
                part: &one.part,
                is: one.picture,
                textures,
            }
        })
        .collect();
    put(
        files,
        "meshes",
        &path("looks.nif"),
        nif::model(joints, &shapes),
    );
}

/// The numbers of a face as a record has them: 50 of the shape, 30 of the sides, and 50 of the colour.
pub fn numbers(face: &Face) -> [Vec<u8>; 3] {
    let bytes = |all: &[f32]| all.iter().flat_map(|n| n.to_le_bytes()).collect();
    [
        bytes(&face.shape),
        bytes(&face.shape_uneven),
        bytes(&face.colour),
    ]
}
