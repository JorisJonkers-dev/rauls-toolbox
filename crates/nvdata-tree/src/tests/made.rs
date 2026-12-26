// SPDX-License-Identifier: GPL-3.0-only
//! A made-up tree: a trunk, branches and leaves of two kinds, with one of everything that is described.

use nvdata_tree::section::{Section, Value};

/// Sections by their number and what they hold: `m` nothing, `b` a byte, `i` a whole number, `t` a text, `c` a curve,
/// `q` two pieces of a picture, and `f` one number or as many as the digits behind it say. The numbers in them follow
/// from the number of the section.
pub fn list(text: &str) -> Vec<Section> {
    let one = |word: &str| {
        let kind = word.find(char::is_alphabetic).unwrap();
        let number: u32 = word[..kind].parse().unwrap();
        let first = f32::from(u16::try_from(number % 1000).unwrap());
        let value = match &word[kind..] {
            "m" => Value::Mark,
            "b" => Value::Byte(1),
            "i" => Value::Int(i32::try_from(number % 1000).unwrap()),
            "t" => Value::Text(format!("made-{number}").into_bytes()),
            "c" => Value::Text(curve(first).into_bytes()),
            "q" => Value::Quads(vec![[first; 8], [0.5; 8]]),
            "f" => Value::Floats(vec![first]),
            many => {
                let count: u8 = many[1..].parse().unwrap();
                Value::Floats((0..count).map(|more| first + f32::from(more)).collect())
            }
        };
        section(number, value, Vec::new())
    };
    text.split_whitespace().map(one).collect()
}

/// A curve of two points as text, from this number.
pub fn curve(from: f32) -> String {
    let points = "0 1 0.707107 -0.707107 0.25\n1 0 1 0 0.5";
    format!("BezierSpline {from} 90.5 0\n{{\n2\n{points}\n}}\n")
}

pub fn section(number: u32, value: Value, inside: Vec<Section>) -> Section {
    Section {
        number,
        value,
        inside,
        at: 0,
    }
}

pub fn block(number: u32, inside: Vec<Section>) -> Section {
    section(number, Value::Mark, inside)
}

/// A whole number that says how many there are of something.
fn count(number: u32, count: usize) -> Section {
    let count = Value::Int(i32::try_from(count).unwrap());
    section(number, count, Vec::new())
}

fn repeated(times: usize, part: &[Section]) -> Vec<Section> {
    std::iter::repeat_n(part, times)
        .flatten()
        .cloned()
        .collect()
}

const LEVEL: &str = "6000c 6001c 6002c 6003c 6004c 6005c 6006c 6007c 6008i 6009i 6010f 6011f 6012f 6013f 6014f \
    6015b 6016b 6017c";
const FLARE: &str = "16002f 16003i 16004f 16005f 16006f 16007f 16008f 16009f 16010f 16011f 16012f";
const SURFACE: &str = "26004f 26015f 26016f 26017f 26005f 26006f 26007f 26008i 26009b 26010f 26011f 26012i 26013c \
    26014c 26018c 26019c";
const LEVELS: usize = 3;

/// All that an old file has.
pub fn old_tree() -> Vec<Section> {
    let levels = vec![block(1016, list(LEVEL)); LEVELS];
    let levels = Section {
        value: count(0, LEVELS).value,
        ..block(1014, levels)
    };
    let mut wood = list("2000t 2001f 2002b 2003f 2005i 2006f 2004i 2007f");
    wood.push(levels);
    let kind = "4000b 4001f3 4002f 4003t 4004f3 4005f3 4006f3 4007f";
    let mut kinds = vec![count(1006, 2)];
    kinds.extend(repeated(2, &[block(1007, list(kind))]));
    let mut leaves = list("3000f 3001i 3002f 3003b 3004f 3009b 3010f 3005f 3006b 3007f 3008i");
    leaves.push(block(1009, kinds));
    let unknown = list("5000f3 5001f3 5002f3 5003f3 5004f3 5005f 5006b");
    let growth = vec![block(1002, wood), block(1004, leaves), block(1011, unknown)];

    let mut detail = list("9002i 9003f 9004f 9009f");
    let steps = list("9007i 9008f 9010f 9011i 9012f 9013f 9014f");
    detail.push(block(9005, steps));
    let mut fronds = list(
        "13002i 13003i 13004i 13005c 13006i 13007b 13009i 13010f 13011f 13012f 13013f 14007i 14008i",
    );
    fronds.push(count(13008, 1));
    fronds.push(block(14000, list("14002t 14003f 14004f 14005f 14006f")));
    vec![
        section(1000, Value::Text(b"__IdvSpt_02_".to_vec()), growth),
        block(
            8000,
            list("8002i 8003f13 8004i 8005f13 8006f 8007i 8008i 8009f13"),
        ),
        block(9000, detail),
        block(11000, list("11002i")),
        block(10000, list("10002q 10003q 10004q")),
        block(12000, list("12003f5 12002f4 12004f6 12003f5")),
        block(13000, fronds),
        block(15000, repeated(LEVELS, &list("15002b 15003f"))),
    ]
}

/// All that is described.
pub fn tree() -> Vec<Section> {
    let mut tree = old_tree();
    tree.push(block(16000, repeated(LEVELS + 1, &list(FLARE))));
    tree.extend(list("16013i 16014f"));
    tree.push(block(18000, list("18002f3 18003f3 18004f3 18005t")));
    tree.push(block(19000, list("19002i")));
    tree.push(block(20000, list("20002t 20003b 20004b 20005f8")));
    tree.extend(list("21000f 21001f 22000b"));
    let rules = "25003i 25002f 25004i 25005i 25006i 25007b";
    tree.push(block(25000, list(rules)));

    let of_branch = [list(SURFACE), list("26020c 26022c 26021f 26023b")].concat();
    let of_trunk = [list(SURFACE), list("26022c 26021f")].concat();
    let mut surfaces = vec![block(26002, of_trunk)];
    surfaces.extend(repeated(LEVELS - 1, &[block(26002, of_branch.clone())]));
    tree.push(block(26000, surfaces));
    tree.push(block(27000, list("27002b 27003f 27004i 27005f 27006f")));
    tree.push(block(28000, list("28002b 28003f 28004i")));
    tree.push(block(29000, list("29002i")));
    let strengths = "30002f 30003f 30004f 30005f 30006f 30007f 30008f 30009f";
    tree.push(block(30000, list(strengths)));

    let mut roots = list("40002i 40003f 40004f 40005f");
    roots.push(block(40006, vec![block(1016, list(LEVEL))]));
    let surface = [
        list("15003f 15002b"),
        list(FLARE),
        list("23002f 23003f"),
        of_branch,
    ]
    .concat();
    roots.push(block(40007, surface));
    tree.push(block(40000, roots));

    let place = "50004f 50005f 50006b 50007b 50009b 50008f 50010f 50017f 50011b 50012b 50013f 50014f 50015f 50016f 50018b";
    let places = repeated(LEVELS * 7, &[block(50002, list(place))]);
    tree.push(block(50000, places));

    let layers = [block(
        70000,
        list("70002t 70003t 70004t 70005t 70006t 70007t 70008t"),
    )];
    let marks = |number: u32| list(&format!("{number}m"));
    let pictures = [
        marks(60002),
        layers.to_vec(),
        marks(60003),
        vec![count(60007, 2)],
        repeated(2, &layers),
        marks(60004),
        vec![count(60008, 1)],
        layers.to_vec(),
        marks(60005),
        layers.to_vec(),
        marks(60009),
        layers.to_vec(),
        list("60006t"),
    ];
    tree.push(block(60000, pictures.concat()));

    let vertex = block(71005, list("71006f3 71007f3 71008f3 71009f3 71010f2"));
    let mut mesh = list("71003t");
    mesh.push(count(71004, 4));
    mesh.extend(repeated(4, &[vertex]));
    mesh.push(count(71012, 6));
    mesh.extend([0, 1, 2, 2, 1, 3].map(|corner| count(71013, corner)));
    tree.push(block(71000, vec![count(71001, 1), block(71002, mesh)]));
    let form = block(7000, list("72001b 72003i 72005f 72006f"));
    tree.push(block(72000, repeated(2, &[form])));
    let turn = block(73002, list("73004f 73005f 73006f"));
    tree.push(block(73000, repeated(2, &[turn])));
    tree.push(block(74000, list("74002f")));
    tree.push(block(75000, list("75002f 75003f 75004b 75005f")));
    tree
}
