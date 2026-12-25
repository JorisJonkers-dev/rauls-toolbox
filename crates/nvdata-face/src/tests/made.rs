// SPDX-License-Identifier: GPL-3.0-only
//! Made-up files of a made-up face: six vertices, two triangles, a quad and a picture of 3 by 2 pixels.

use nvdata_face::Moves;
use nvdata_face::ctl::{
    Control, Controls, Layout, Modes, PEOPLES, Reading, Spread, Usual, WAYS, Way,
};
use nvdata_face::egm::Shapes;
use nvdata_face::egt::{Colours, Shade};
use nvdata_face::tri::{Expression, FaceMesh, NamedPlace, NamedVertex, Target, Texture};

/// Numbers that differ from each other.
fn floats(count: usize, first: u8) -> Vec<f32> {
    let numbers = (0..=u8::MAX).cycle().take(count);
    let numbers = numbers.map(|number| f32::from(number) / 8.0 - f32::from(first));
    numbers.collect()
}

fn moves(first: i16) -> Moves {
    let steps = (0..6).map(|vertex| [first, vertex, -first]).collect();
    Moves { scale: 0.25, steps }
}

pub fn shapes() -> Shapes {
    Shapes {
        vertices: 6,
        symmetric: vec![moves(i16::MAX), moves(200), moves(3)],
        asymmetric: vec![moves(i16::MIN + 1), moves(-1)],
        basis: 77,
        trailing: 0,
    }
}

pub fn colours() -> Colours {
    let shade = |first: i8| Shade {
        scale: 0.5,
        red: (0..6).map(|pixel| first + pixel).collect(),
        green: vec![i8::MIN; 6],
        blue: vec![i8::MAX; 6],
    };
    Colours {
        rows: 2,
        columns: 3,
        symmetric: vec![shade(1), shade(-90)],
        asymmetric: vec![shade(50)],
        basis: 78,
        trailing: 0,
    }
}

pub fn mesh(texture: Texture) -> FaceMesh {
    FaceMesh {
        vertices: (0_u8..6).map(|x| [f32::from(x), 0.5, -1.0]).collect(),
        triangles: vec![[0, 1, 2], [2, 1, 3]],
        quads: vec![[2, 3, 4, 5]],
        named_vertices: vec![NamedVertex::new(4, "MadeTip")],
        named_places: vec![NamedPlace {
            number: 1,
            numbers: [0.25, 0.25, 0.5],
            name: "MadeSpot".to_owned(),
        }],
        texture,
        expressions: ["MadeSmile", "MadeOh"]
            .map(|name| Expression {
                name: name.to_owned(),
                moves: moves(40),
            })
            .to_vec(),
        targets: vec![
            Target {
                name: "MadeBlink".to_owned(),
                vertices: vec![(5, [1.0, 2.0, 3.0]), (0, [4.0, 5.0, 6.0])],
            },
            Target {
                name: "MadeNothing".to_owned(),
                vertices: Vec::new(),
            },
            Target {
                name: "MadeLook".to_owned(),
                vertices: vec![(3, [7.0, 8.0, 9.0])],
            },
        ],
        trailing: 0,
    }
}

pub fn of_corners() -> Texture {
    Texture::OfCorners {
        points: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        triangles: vec![[0, 1, 2], [2, 3, 0]],
        quads: vec![[0, 1, 2, 3]],
    }
}

pub fn of_vertices() -> Texture {
    Texture::OfVertices(vec![[0.5, 0.25]; 6])
}

pub fn controls(newer: bool) -> Controls {
    let modes = Modes {
        shape: 3,
        shape_sides: 2,
        colour: 2,
        colour_sides: 0,
    };
    let control = |modes, name: &str| Control {
        axis: floats(modes, 9),
        name: name.to_owned(),
    };
    let reading = |first| Reading {
        shape: floats(3, first),
        shape_offset: 0.5,
        colour: floats(2, first),
        colour_offset: -0.5,
    };
    let way = Way {
        shape: floats(3, 4),
        colour: floats(2, 5),
        offset: 6.0,
    };
    let spread = |first| Spread {
        mean: floats(5, first),
        columns: floats(25, first),
    };
    let usual = Usual {
        both: spread(1),
        shape: floats(9, 2),
        colour: floats(4, 3),
    };
    Controls {
        shape_basis: 77,
        colour_basis: 78,
        modes,
        shape: vec![control(3, "Made nose wider"), control(3, "Made chin")],
        shape_sides: vec![control(2, "Made tilt")],
        colour: vec![control(2, "")],
        colour_sides: Vec::new(),
        age_and_sex: vec![[reading(7), reading(8)]; PEOPLES],
        ways: vec![way; WAYS],
        usual: vec![usual; PEOPLES],
        layout: if newer {
            Layout::Newer([spread(10), spread(11)])
        } else {
            Layout::Older
        },
        trailing: 0,
    }
}
