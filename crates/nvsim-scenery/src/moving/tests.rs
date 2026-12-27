// SPDX-License-Identifier: GPL-3.0-only

//! A model of each kind, and one of each that looks like it and is not.

use nvdata_nif::figure::{Figure, FigurePart};
use nvdata_nif::model::ModelPart;
use nvdata_nif::motion::{Channel, Curve, Key, Movement, Sequence, Target, Track, TransformTrack};
use nvdata_nif::solid::{JointKind, SolidModel, WindFlags};
use nvdata_nif::surface::{ShaderFlag, ShaderKind};
use nvsim_core::FormKind;

use super::testing::{
    CLOTH, METAL, Made, STONE, WOOD, cards, crossed_cards, cuboid, cut_out, shaded, sheet,
};
use super::*;

mod fastened;
mod marks;

/// How a model moves, why, and which of its parts.
fn said(made: &Made) -> (Moves, Reason, Vec<usize>) {
    let answer = made.answer();
    (answer.moves, answer.reason, answer.parts)
}

const fn still(reason: Reason) -> (Moves, Reason, Vec<usize>) {
    (Moves::Nothing, reason, Vec::new())
}

const POLE: [[f32; 3]; 2] = [[-2.0, -2.0, 0.0], [2.0, 2.0, 300.0]];
const BLOCK: [[f32; 3]; 2] = [[-50.0, -40.0, 0.0], [50.0, 40.0, 60.0]];

fn flag_on_a_pole(material: u32) -> Made {
    Made::default()
        .part("Made Pole", cuboid(POLE))
        .part("Made Sheet", sheet([2.0, 80.0], [250.0, 300.0]))
        .body("Made Pole", METAL, POLE)
        .body(
            "Made Sheet",
            material,
            [[2.0, -1.0, 250.0], [80.0, 1.0, 300.0]],
        )
}

#[test]
fn a_flag_waves_and_its_pole_does_not() {
    assert_eq!(
        said(&flag_on_a_pole(CLOTH)),
        (Moves::Cloth, Reason::Cloth, vec![1])
    );
    // The same of metal is a sign, and a stone is a stone.
    assert_eq!(said(&flag_on_a_pole(METAL)), still(Reason::NoSign));
    let stone = Made::default()
        .part("", cuboid(BLOCK))
        .body("", STONE, BLOCK);
    assert_eq!(said(&stone), still(Reason::NoSign));
    assert_eq!(said(&Made::default()), still(Reason::NoSign));
}

/// The four corners of a sheet that lies level.
const fn level([x, y]: [f32; 2], [far_x, far_y]: [f32; 2], z: f32) -> [[f32; 3]; 4] {
    [[x, y, z], [far_x, y, z], [far_x, far_y, z], [x, far_y, z]]
}

#[test]
fn only_what_is_at_the_solid_of_cloth_waves() {
    // A shack of thin boards with a roof of cloth, all of it one body on one node.
    let board = |x: f32| cuboid([[x, -100.0, 0.0], [x + 2.0, 100.0, 200.0]]);
    let mut roof = cards(&[level([-100.0, -100.0], [100.0, 100.0], 210.0)]);
    roof.double_sided = true;
    let mut shack = Made::default()
        .part("Made Board", board(-100.0))
        .part("Made Board", board(98.0))
        .part("Made Roof", roof)
        .body("", WOOD, [[-100.0, -100.0, 0.0], [100.0, 100.0, 200.0]])
        .body("", CLOTH, [[-100.0, -100.0, 209.0], [100.0, 100.0, 211.0]]);
    let of_cloth = shack.solid.bodies.pop().unwrap();
    shack.solid.bodies[0].shapes.extend(of_cloth.shapes);
    assert_eq!(said(&shack), (Moves::Cloth, Reason::Cloth, vec![2]));

    // A small flag waves on the largest house, which can be hung with thin boards too.
    let house = flag_on_a_pole(CLOTH)
        .part(
            "Made House",
            cuboid([[-900.0, -900.0, 0.0], [-100.0, 900.0, 900.0]]),
        )
        .part(
            "Made Board",
            cuboid([[-99.0, 0.0, 0.0], [-98.0, 90.0, 200.0]]),
        );
    assert_eq!(said(&house), (Moves::Cloth, Reason::Cloth, vec![1]));

    // When the solid is somewhere else, the name of its node says it.
    let mut away = flag_on_a_pole(CLOTH);
    away.solid.bodies[1].shapes[0].place.translation[0] += 5000.0;
    assert_eq!(said(&away), (Moves::Cloth, Reason::Cloth, vec![1]));
}

#[test]
fn cloth_that_does_not_hang_stays_still() {
    let chair = Made::default()
        .part("", cuboid(BLOCK))
        .body("", CLOTH, BLOCK);
    assert_eq!(said(&chair), still(Reason::ThickCloth));

    let floor = level([-50.0, -40.0], [50.0, 40.0], 0.0);
    let solid = [[-50.0, -40.0, -1.0], [50.0, 40.0, 0.0]];
    let carpet = Made::default()
        .part("", cards(&[floor]))
        .body("", CLOTH, solid);
    assert_eq!(said(&carpet), still(Reason::FlatCloth));
    // One that is seen from below too is a roof.
    let mut roof = carpet;
    roof.figure.parts[0].part.double_sided = true;
    assert_eq!(said(&roof), (Moves::Cloth, Reason::Cloth, vec![0]));

    let shirt = Made::default().part("", sheet([0.0, 30.0], [0.0, 40.0]));
    let shirt = shirt
        .body("", CLOTH, [[0.0, -1.0, 0.0], [30.0, 1.0, 40.0]])
        .free();
    assert_eq!(said(&shirt), still(Reason::LooseCloth));
}

const BEAM: [[f32; 3]; 2] = [[-60.0, -3.0, 200.0], [60.0, 3.0, 206.0]];
const BOARD: [[f32; 3]; 2] = [[-40.0, -1.0, 150.0], [40.0, 1.0, 195.0]];
const LEVEL: Option<[f32; 3]> = Some([1.0, 0.0, 0.0]);

/// A beam that stays, and a board that can be pushed.
fn beam_and_board() -> Made {
    Made::default()
        .part("Made Beam", cuboid(BEAM))
        .part("Made Board", cuboid(BOARD))
        .body("Made Beam", WOOD, BEAM)
        .body("Made Board", WOOD, BOARD)
        .free()
}

#[test]
fn a_sign_on_a_hinge_swings() {
    let sign = beam_and_board().joint(JointKind::Hinge, 0, [0.0, 0.0, 200.0], LEVEL);
    assert_eq!(said(&sign), (Moves::Hanging, Reason::Joint, vec![1]));
    // What the file says of the wind is a better reason.
    let sign = sign.but(|body| body.wind = WindFlags::MOVES);
    assert_eq!(said(&sign), (Moves::Hanging, Reason::Wind, vec![1]));
    // A lamp on a chain of two, of which the second hangs from the first.
    let lamp = [[-5.0, -5.0, 100.0], [5.0, 5.0, 120.0]];
    let chain = beam_and_board()
        .joint(JointKind::Ball, 0, [0.0, 0.0, 200.0], None)
        .part("Made Lamp", cuboid(lamp))
        .body("Made Lamp", METAL, lamp)
        .free()
        .joint(JointKind::Ragdoll, 1, [0.0, 0.0, 150.0], None);
    assert_eq!(said(&chain), (Moves::Hanging, Reason::Joint, vec![1, 2]));
}

#[test]
fn what_hangs_is_found_by_its_place_when_its_node_has_no_name() {
    let mut sign = beam_and_board().joint(JointKind::Hinge, 0, [0.0, 0.0, 200.0], LEVEL);
    sign.solid.bodies[1].node.clear();
    assert_eq!(said(&sign), (Moves::Hanging, Reason::Joint, vec![1]));
    // And all of it swings when nothing is drawn there.
    sign.solid.bodies[1].shapes[0].place.translation[0] += 5000.0;
    assert_eq!(said(&sign), (Moves::Hanging, Reason::Joint, vec![0, 1]));
}

#[test]
fn what_a_joint_holds_in_another_way_stays_still() {
    let place = [-40.0, 0.0, 200.0];
    let door = beam_and_board().joint(JointKind::LimitedHinge, 0, place, Some([0.0, 0.1, 2.0]));
    assert_eq!(said(&door), still(Reason::Upright));
    let drawer = beam_and_board().joint(JointKind::Slide, 0, place, None);
    assert_eq!(said(&drawer), still(Reason::NotHanging));
    // A board that stands on its joint, as a weather vane does.
    let vane = beam_and_board().joint(JointKind::Ball, 0, [0.0, 0.0, 150.0], None);
    assert_eq!(said(&vane), still(Reason::NotHanging));
    // Two links of a chain that lies on the ground.
    let mut loose = beam_and_board().joint(JointKind::Ball, 0, [0.0, 0.0, 200.0], None);
    (loose.solid.bodies[0].motion, loose.solid.bodies[0].mass) = (3, 1.0);
    assert_eq!(said(&loose), still(Reason::LooseJoint));
    // Two boards that both stay.
    let mut nailed = beam_and_board().joint(JointKind::Ball, 0, [0.0, 0.0, 200.0], None);
    nailed.solid.bodies[1].motion = 7;
    assert_eq!(said(&nailed), still(Reason::NotHanging));
    // A joint of a body that is not there holds nothing.
    let lost = beam_and_board().joint(JointKind::Ball, 7, [0.0, 0.0, 200.0], None);
    assert_eq!(said(&lost), still(Reason::NoSign));
    // A body without a joint that the wind may push is a thing that rolls, and that is not for the picture.
    let ball = beam_and_board().but(|body| body.wind = WindFlags::MOVES);
    assert_eq!(said(&ball), still(Reason::NoSign));
}

/// The same of a model with a name.
fn called(made: &Made, file: &str) -> (Moves, Reason, Vec<usize>) {
    let answer = made.named(file);
    (answer.moves, answer.reason, answer.parts)
}

#[test]
fn a_carpet_and_its_room_stay_still() {
    // The walls of a room are thin boards on the node of its carpet, and one is larger than the carpet.
    let wall = |x: f32| cuboid([[x, -64.0, 0.0], [x + 8.0, 64.0, 192.0]]);
    let floor = level([-64.0, -64.0], [64.0, 64.0], 0.0);
    let carpet = [[-64.0, -64.0, -1.0], [64.0, 64.0, 0.0]];
    let room = |floor: ModelPart| {
        Made::default()
            .part("Made Room", floor)
            .part("Made Room", wall(-64.0))
            .part("Made Room", wall(56.0))
            .body("Made Room", CLOTH, carpet)
    };
    assert_eq!(
        said(&room(cards(&[floor]))),
        still(Reason::FlatCloth),
        "the walls are no carpet"
    );
    // Without a floor of its size nothing of it is cloth.
    let large = cuboid([[-900.0, -900.0, -90.0], [900.0, 900.0, 0.0]]);
    assert_eq!(said(&room(large)), still(Reason::ThickCloth));

    // A solid of cloth as large as the room, for its papered walls.
    let papered = Made::default().part("Made Room", wall(-64.0)).body(
        "Made Room",
        CLOTH,
        [[-64.0, -64.0, 0.0], [64.0; 3]],
    );
    assert_eq!(said(&papered), still(Reason::ThickCloth));

    // An effect in the place of a curtain is a light and no cloth.
    let mut light = sheet([2.0, 80.0], [250.0, 300.0]);
    light.unlit = true;
    let curtain =
        Made::default()
            .part("", light)
            .body("", CLOTH, [[2.0, -1.0, 250.0], [80.0, 1.0, 300.0]]);
    assert_eq!(said(&curtain), still(Reason::ThickCloth));
}

const TRUNK: [[f32; 3]; 2] = [[-4.0, -4.0, 0.0], [4.0, 4.0, 70.0]];

#[test]
fn a_tree_has_leaves_around_wood_and_a_name_for_it() {
    let tree = |material, solid| {
        Made::default()
            .part("", crossed_cards())
            .body("", material, solid)
    };
    let word = |moves, reason| (moves, reason, vec![0]);
    // A solid can also be as wide as the crown.
    for solid in [TRUNK, BLOCK] {
        let made = tree(WOOD, solid);
        let expected = word(Moves::Tree, Reason::Trunk("tree"));
        assert_eq!(called(&made, "made/MadeTree01.nif"), expected);
        // The folder says it too, and no name says it of a cage of wood.
        assert_eq!(called(&made, "made\\trees\\up.nif"), expected);
        assert_eq!(said(&made), still(Reason::OnlyCards));
    }
    // A name does not make a tree of a thing of iron, but a bush can have a solid of any kind in the layer of what is seen
    // through.
    let iron = tree(METAL, TRUNK);
    assert_eq!(called(&iron, "made/tree.nif"), still(Reason::HardCards));
    let bush = iron.but(|body| body.filter.layer = 26);
    assert_eq!(
        called(&bush, "made/tree.nif"),
        word(Moves::Bush, Reason::Cards("tree"))
    );
    // What can be pushed lies about.
    let picked = tree(WOOD, TRUNK).free();
    assert_eq!(
        called(&picked, "made/flower.nif"),
        still(Reason::LooseCards)
    );
}

#[test]
fn the_layer_of_the_trees_is_enough_for_what_stands() {
    let in_layer = |part, solid| {
        let made = Made::default().part("", part).body("", WOOD, solid);
        made.but(|body| body.filter.layer = 9)
    };
    let tree = (Moves::Tree, Reason::TreeLayer, vec![0]);
    assert_eq!(said(&in_layer(crossed_cards(), BLOCK)), tree);
    // A dead one without leaves.
    assert_eq!(said(&in_layer(cuboid(TRUNK), TRUNK)), tree);
    // The same in another layer is a post.
    let post = in_layer(cuboid(TRUNK), TRUNK).but(|body| body.filter.layer = 1);
    assert_eq!(said(&post), still(Reason::NoSign));
    // A stump, and a fallen tree with its leaves.
    let stump = [[-50.0, -40.0, 0.0], [50.0, 40.0, 99.0]];
    assert_eq!(said(&in_layer(cuboid(stump), stump)), still(Reason::NoSign));
    let fallen = cut_out(cuboid([[-300.0, -80.0, 0.0], [300.0, 80.0, 160.0]]));
    assert_eq!(said(&in_layer(fallen, BLOCK)), still(Reason::LyingCards));
}

#[test]
fn a_bush_is_made_of_cards_and_has_a_name_for_it() {
    let bush = |part| Made::default().part("Made Bush", part);
    let of_word = (Moves::Bush, Reason::Cards("bush"), vec![0]);
    assert_eq!(said(&bush(crossed_cards())), of_word);
    let nameless = Made::default().part("Made Grate", crossed_cards());
    assert_eq!(said(&nameless), still(Reason::OnlyCards));
    let tall = shaded(ShaderKind::TallGrass, cuboid(BLOCK));
    assert_eq!(said(&bush(tall)), (Moves::Bush, Reason::Leaves, vec![0]));
    let mut leaves = shaded(ShaderKind::Plain, cuboid(BLOCK));
    let shader = leaves.surface.as_mut().unwrap().shader.as_mut().unwrap();
    shader.flags = shader.flags.with(ShaderFlag::new(22).unwrap());
    assert_eq!(said(&bush(leaves)), (Moves::Bush, Reason::Leaves, vec![0]));

    // Each of these has the name of a bush: a fence, a poster, an effect, a decal, and a thing without holes.
    let fence = bush(crossed_cards()).body("", METAL, BLOCK);
    assert_eq!(said(&fence), still(Reason::HardCards));
    let poster = cut_out(sheet([0.0, 50.0], [0.0, 70.0]));
    assert_eq!(said(&bush(poster)), still(Reason::OneCard));
    let mut effect = crossed_cards();
    effect.unlit = true;
    assert_eq!(said(&bush(effect)), still(Reason::NoSign));
    let mut decal = shaded(ShaderKind::Plain, crossed_cards());
    let shader = decal.surface.as_mut().unwrap().shader.as_mut().unwrap();
    shader.flags = shader.flags.with(ShaderFlag::DECAL);
    assert_eq!(said(&bush(decal)), still(Reason::NoSign));
    assert_eq!(said(&bush(cuboid(BLOCK))), still(Reason::NoSign));
    // Leaves that are a small part of a wall, and a branch on the ground.
    let wall = bush(crossed_cards()).part("", cuboid([[-200.0; 3], [200.0; 3]]));
    assert_eq!(said(&wall), still(Reason::NoSign));
    let branch = cut_out(cuboid([[0.0; 3], [100.0, 60.0, 30.0]]));
    assert_eq!(said(&bush(branch)), still(Reason::LyingCards));
    // When the solids do not read, nobody knows that there are none.
    let made = bush(crossed_cards());
    let facts = Facts::new(&made.figure, None, Some(&made.motion));
    let answer = what_moves("", Record::Other, &facts, &Marks::default());
    assert_eq!(answer.reason, Reason::NoSign);
}

fn track(controller: &str, movement: Option<Movement>) -> Track {
    Track {
        target: Target {
            controller: controller.to_owned(),
            ..Target::default()
        },
        movement,
        ..Track::default()
    }
}

/// A move with so many keys.
fn going(keys: u8) -> Movement {
    let key = |time| Key {
        time: f32::from(time),
        value: [0.0; 3],
    };
    let curve = Some(Curve::Linear((0..keys).map(key).collect()));
    let translation = Channel { rest: None, curve };
    Movement::Transform(TransformTrack {
        translation,
        ..TransformTrack::default()
    })
}

#[test]
fn a_movement_of_the_file_is_left_alone() {
    let own = (Moves::OwnMovement, Reason::OwnMovement, Vec::new());
    for kind in ["NiTransformController", "NiGeomMorpherController"] {
        assert_eq!(said(&flag_on_a_pole(CLOTH).controller(kind)), own, "{kind}");
    }
    // What turns with the camera, shows, colours or blends something moves nothing, and neither does an unknown type.
    let flag = (Moves::Cloth, Reason::Cloth, vec![1]);
    for kind in [
        "NiBillboardNode",
        "NiVisController",
        "NiBlendFloatInterpolator",
        "Made",
    ] {
        assert_eq!(
            said(&flag_on_a_pole(CLOTH).controller(kind)),
            flag,
            "{kind}"
        );
    }
    // Sequences move something when a track of them does.
    let shape = "NiGeomMorpherController";
    for (track, expected) in [
        (track("NiTransformController", Some(going(2))), &own),
        (track("NiTransformController", Some(going(1))), &flag),
        (track("NiTransformController", None), &own),
        (
            track(
                "NiAlphaController",
                Some(Movement::Number(Channel::default())),
            ),
            &flag,
        ),
        (
            track(shape, Some(Movement::Number(Channel::default()))),
            &own,
        ),
    ] {
        let mut made = flag_on_a_pole(CLOTH).controller("NiControllerManager");
        made.motion.sequences.push(Sequence {
            tracks: vec![track],
            ..Sequence::default()
        });
        assert_eq!(said(&made), *expected);
        let facts = Facts::new(&made.figure, Some(&made.solid), None);
        assert_eq!(facts.movers(), ["NiControllerManager"]);
    }
}

#[test]
fn a_word_counts_when_nothing_else_does_and_the_shape_fits() {
    let word = |moves, word, parts| (moves, Reason::Word(word), parts);
    let part = |name: &str| {
        let made = Made::default().part("Made Post", cuboid(POLE));
        made.part(name, sheet([2.0, 80.0], [250.0, 300.0]))
    };
    assert_eq!(
        said(&part("Made Flag 01")),
        word(Moves::Cloth, "flag", vec![1])
    );
    assert_eq!(said(&part("Made Sheet")), still(Reason::NoSign));
    let flag = word(Moves::Cloth, "flag", vec![1]);
    assert_eq!(called(&part("Made Sheet"), "made\\MadeFlag.nif"), flag);
    // The folder does not count, nor a word in a longer one, nor a shape that no cloth has.
    assert_eq!(
        called(&part("Made Sheet"), "flags/made.nif"),
        still(Reason::NoSign)
    );
    assert_eq!(
        called(&part("Made Sheet"), "flagship.nif"),
        still(Reason::NoSign)
    );
    let pole = Made::default().part("Made Flag", cuboid(POLE));
    assert_eq!(said(&pole), still(Reason::NoSign));

    let rope = |size: [[f32; 3]; 2]| Made::default().part("Made Rope", cuboid(size));
    let line = [[0.0, -1.0, 90.0], [400.0, 1.0, 100.0]];
    assert_eq!(said(&rope(line)), word(Moves::Line, "rope", vec![0]));
    assert_eq!(said(&rope(BLOCK)), still(Reason::NoSign));
    let rail = rope(line).body("", METAL, line);
    assert_eq!(said(&rail), still(Reason::NoSign));
    let chime = Made::default().part("Made Chime", cuboid(BOARD));
    assert_eq!(said(&chime), word(Moves::Hanging, "chime", vec![0]));
    let loose = chime.body("", METAL, BOARD).free();
    assert_eq!(said(&loose), still(Reason::NoSign));
}

#[test]
fn a_record_of_grass_or_of_a_tree_says_it_of_every_model() {
    let stone = Made::default().part("", cuboid(BLOCK)).facts();
    for (kind, moves, reason) in [
        (*b"GRAS", Moves::Grass, Reason::GrassRecord),
        (*b"TREE", Moves::Tree, Reason::TreeRecord),
        (*b"STAT", Moves::Nothing, Reason::NoSign),
    ] {
        let answer = what_moves("", FormKind::new(kind).into(), &stone, &Marks::default());
        assert_eq!((answer.moves, answer.reason), (moves, reason));
    }
}

#[test]
fn a_file_is_read_and_what_it_hides_does_not_count() {
    let bush = FigurePart {
        name: "Made Bush".to_owned(),
        part: crossed_cards(),
        ..FigurePart::default()
    };
    let hidden = FigurePart {
        part: cuboid([[-900.0; 3], [900.0; 3]]),
        hidden: true,
        ..FigurePart::default()
    };
    // The parts at the top come in the order of the file.
    let figure = Figure {
        parts: vec![hidden, bush],
        ..Figure::default()
    };
    let facts = Facts::read(&figure.to_file().unwrap()).unwrap();
    let answer = what_moves("made/up.nif", Record::Other, &facts, &Marks::default());
    assert_eq!((answer.moves, answer.parts), (Moves::Bush, vec![1]));
    // A file with solids alone has nothing that can move.
    let post = flag_on_a_pole(CLOTH).solid;
    let solids = SolidModel {
        bodies: post.bodies,
        left_out: Vec::new(),
    };
    let facts = Facts::read(&solids.to_file().unwrap()).unwrap();
    assert_eq!(
        what_moves("", Record::Other, &facts, &Marks::default()).moves,
        Moves::Nothing
    );
}

#[test]
fn every_answer_says_why_in_words() {
    assert_eq!(
        Reason::Word("flag").to_string(),
        "a word in a name says so: flag"
    );
    assert_eq!(Reason::Joint.to_string(), "it hangs from a joint");
    let tree = "it is made of cut-out cards around wood, and a name is that of a plant: palm";
    assert_eq!(Reason::Trunk("palm").to_string(), tree);
    let mut words = Moves::ALL.map(Moves::word).to_vec();
    words.dedup();
    assert_eq!(words.len(), Moves::ALL.len());
}
