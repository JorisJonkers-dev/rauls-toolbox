// SPDX-License-Identifier: GPL-3.0-only

//! Every garment: how it is cut, and what is sewn on it.

use super::cloth::Stuff;
use super::feet::{self, Last};
use super::form::{Form, Limb};
use super::legs::{self, Legs, crotch};
use super::math::{V, apart, plus, real};
use super::mesh::{Mesh, Patch, steps, welt};
use super::over::{apron, bib, chest, over_shoulder, tape, tied};
use super::sewn::{
    Collar, Pocket, around_limb, around_trunk, band, cuff, five_pockets, hem, on_trunk, placket,
    strap, trousers,
};
use super::top::{self, Sleeve, Top};
use super::worn::Worn;
use super::{hats, things};
use crate::kit::{Material, State};

/// Some triangles of a garment in one material and colour, still without wear.
pub(super) struct Sheet {
    pub(super) mesh: Mesh,
    pub(super) kind: Material,
    pub(super) colour: [u8; 3],
}

impl Sheet {
    const fn new(mesh: Mesh, kind: Material, colour: [u8; 3]) -> Self {
        Self { mesh, kind, colour }
    }
}

/// Who is dressed: the body, what is on it already, and how old the new thing is.
pub(super) struct Dress<'a> {
    pub(super) form: &'a Form,
    pub(super) worn: &'a Worn,
    pub(super) state: State,
}

const COTTON: Stuff = Stuff {
    shear: 0.2,
    bend: 0.03,
    weight: 0.0007,
};
const DENIM: Stuff = Stuff {
    shear: 0.4,
    bend: 0.1,
    weight: 0.0008,
};
const CANVAS: Stuff = Stuff {
    shear: 0.45,
    bend: 0.14,
    weight: 0.0009,
};
const LEATHER: Stuff = Stuff {
    shear: 0.55,
    bend: 0.28,
    weight: 0.0010,
};

const HORN: V = [0.42, 0.36, 0.3];
/// How long a cloth hangs before it lies still.
const LONG: usize = 160;
/// How far below the crotch trousers have their fork, and how high they go above it.
const RISE: f32 = 0.262;

/// How high a belt sits: the lower edge of a waistband.
pub(super) fn belt(form: &Form) -> f32 {
    crotch(form) - legs::DROP + RISE - 0.03
}

/// The belt of trousers whose upper edge is at `top`.
fn leather_belt(form: &Form, top: f32) -> Mesh {
    let mut mesh = strap(form, top - 0.0015, 0.0145);
    mesh.held_by(form, belt(form));
    mesh
}

fn whole_arm(form: &Form, side: usize) -> f32 {
    let joints = form.arm(side);
    apart(joints[0], joints[1]) + apart(joints[1], joints[2])
}

fn sew(top: &Top) -> Mesh {
    let mut mesh = Mesh::default();
    let panels = &top.panels;
    for panel in panels
        .front
        .iter()
        .flatten()
        .chain(&panels.back)
        .chain(&panels.sleeves)
    {
        mesh.panel(&top.cloth, *panel);
    }
    mesh.cloth = mesh.corners.len();
    mesh
}

/// The seams around the arms: a darker line, because a welt there would sink into the folds of a raised arm.
fn holes(mesh: &mut Mesh, top: &Top) {
    mesh.sewn_at(
        top.holes
            .iter()
            .flatten()
            .map(|three| top.cloth.at[three[1] as usize]),
    );
}

/// The height on the flat cloth of the neck and of the hem at the middle of the front.
fn front(top: &Top) -> [f32; 2] {
    let [above, below] = top.panels.front[1];
    let last = top.cloth.panels[below].high - 1;
    [
        top.cloth.flat(above, 0, 0)[1],
        top.cloth.flat(below, last, 0)[1],
    ]
}

/// A band along the edge of a neck: how wide, and how far it goes up from the edge.
fn neckband(mesh: &mut Mesh, dress: &Dress, top: &Top, wide: f32, thick: f32) {
    let line: Vec<(V, V)> = top
        .neck
        .iter()
        .map(|id| {
            let at = top.cloth.at[*id as usize];
            let (_, out) = dress.form.far(&[Limb::Trunk], at);
            (plus(at, out, 0.0012), out)
        })
        .collect();
    let own = |at: V| {
        let far = |id: &&u32| {
            let way = super::math::less(top.cloth.at[**id as usize], at);
            super::math::dot(way, way)
        };
        let near = top.neck.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        near.map_or([(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)], |id| {
            top.cloth.weights[*id as usize]
        })
    };
    tape(mesh, &line, [wide, thick], [0.97; 3], own);
}

/// A shirt for work: buttons, two pockets with flaps, a collar, a yoke. Its sleeves end in cuffs, or are rolled up over the
/// elbows.
#[allow(
    clippy::too_many_lines,
    reason = "one garment from the first cut to the last button"
)]
pub(super) fn work_shirt(dress: &Dress, colour: [u8; 3], rolled: bool) -> Vec<Sheet> {
    let form = dress.form;
    let belt = belt(form);
    let arm = form.sides[1].arm[1];
    let sleeve = if rolled {
        Sleeve {
            end: 0.50,
            girths: [0.375, 0.335, 0.325],
            cuff: Some(0.012),
            long: 1.0,
        }
    } else {
        Sleeve {
            end: 0.93,
            girths: [0.375, 0.335, 0.265],
            cuff: Some(0.009),
            long: 1.0,
        }
    };
    let top = Top::new(
        form,
        &top::Cut {
            girths: vec![(arm - 0.135, 0.12), (belt + 0.12, 0.13), (belt, 0.09)],
            rows: 11,
            held: Some((belt, 0.005)),
            long: 1.008,
            sleeve: Some(sleeve),
            neck: [0.27, 0.068],
            open: None,
            stuff: COTTON,
            folds: 0.006,
            creased: 1.0,
            gap: 0.005,
            seed: 9,
        },
        LONG,
        &|at| at,
    );
    let mut mesh = sew(&top);
    let panels = top.panels.clone();
    for (side, limb) in [Limb::Left, Limb::Right].into_iter().enumerate() {
        let end = whole_arm(form, side) * sleeve.end;
        if rolled {
            // Three turns of the cuff, each a little further down than the last one.
            let rolls = [
                (-0.004, -0.002, 0.5),
                (0.0, 0.004, 0.9),
                (0.006, 0.0072, 1.05),
                (0.028, 0.0078, 1.0),
                (0.031, 0.0052, 0.6),
                (0.034, 0.0062, 1.05),
                (0.052, 0.0058, 0.98),
                (0.056, 0.003, 0.8),
                (0.052, -0.001, 0.4),
            ];
            around_limb(
                &mut mesh,
                form,
                limb,
                form.arm(side),
                [end - 0.030, 0.010],
                &rolls,
                20,
            );
        } else {
            around_limb(
                &mut mesh,
                form,
                limb,
                form.arm(side),
                [end - 0.004, 0.009],
                &cuff(0.062, 0.004),
                16,
            );
        }
    }
    holes(&mut mesh, &top);
    placket(&mut mesh, &top, front(&top), 0.033, 0.085, HORN);
    let pocket = |right: f32| Pocket {
        at: [right, -0.02],
        wide: 0.105,
        high: 0.13,
        point: 0.018,
        wider: 0.0,
        thick: 0.0018,
        full: 0.003,
        flap: Some(0.05),
        button: Some(HORN),
    };
    pocket(0.088).sew(&mut mesh, &top.cloth, &panels.front[0]);
    pocket(-0.088).sew(&mut mesh, &top.cloth, &panels.front[1]);
    // The yoke: a second layer over the shoulders at the back.
    let line = steps(&[[0.17, -0.105], [0.0, -0.1], [-0.17, -0.105]], 0.025);
    mesh.ribbon(&top.cloth, &panels.back, &line, &welt(0.009, 0.0016));
    if dress.state == State::Ruined {
        patch(&mut mesh, &top, 1, [0.075, 0.13]);
        patch(&mut mesh, &top, 0, [-0.10, 0.19]);
    }
    Collar {
        high: 0.027,
        wide: [0.034, 0.053],
        apart: 0.014,
        thick: 0.004,
    }
    .sew(&mut mesh, form, &top);
    mesh.held_by(form, belt);
    vec![Sheet::new(mesh, Material::Cotton, colour)]
}

/// Another piece of cloth over a hole in a front.
fn patch(mesh: &mut Mesh, top: &Top, side: usize, at: [f32; 2]) {
    let outline = |x: f32, y: f32| {
        [
            at[0] + 0.052 * (0.5 - x) + 0.008 * y,
            at[1] + 0.06 * y + 0.007 * x,
        ]
    };
    let patch = Patch {
        outline: &outline,
        fields: [3, 3],
        thick: 0.0016,
        bulge: 0.0006,
        mouth: 0.0,
        tint: [0.70, 0.74, 0.82],
        shift: [0.23, 0.31],
    };
    mesh.patch(&top.cloth, &top.panels.front[side], &patch);
}

/// A shirt without a collar and with short sleeves, three buttons at the neck.
pub(super) fn undershirt(dress: &Dress, colour: [u8; 3]) -> Vec<Sheet> {
    let form = dress.form;
    let belt = belt(form);
    let arm = form.sides[1].arm[1];
    let top = Top::new(
        form,
        &top::Cut {
            girths: vec![(arm - 0.135, 0.055), (belt + 0.12, 0.075), (belt, 0.06)],
            rows: 11,
            held: Some((belt, 0.005)),
            long: 1.006,
            sleeve: Some(Sleeve {
                end: 0.34,
                girths: [0.35, 0.34, 0.335],
                cuff: None,
                long: 1.0,
            }),
            neck: [0.34, 0.078],
            open: None,
            stuff: COTTON,
            folds: 0.004,
            creased: 0.8,
            gap: 0.004,
            seed: 17,
        },
        LONG,
        &|at| at,
    );
    let mut mesh = sew(&top);
    let panels = top.panels.clone();
    for panel in &panels.sleeves {
        hem(&mut mesh, &top.cloth, *panel, 0.016, 0.0016);
    }
    holes(&mut mesh, &top);
    let [neck, _] = front(&top);
    placket(
        &mut mesh,
        &top,
        [neck, neck + 0.12],
        0.026,
        0.036,
        [0.85, 0.82, 0.74],
    );
    neckband(&mut mesh, dress, &top, 0.019, 0.0024);
    mesh.held_by(form, belt);
    vec![Sheet::new(mesh, Material::Cotton, colour)]
}

/// A dress to below the knees with short sleeves, a small collar, buttons down to the waist and an apron over it.
pub(super) fn dress(dress: &Dress, colour: [u8; 3], over: Option<[u8; 3]>) -> Vec<Sheet> {
    let form = dress.form;
    let waist = belt(form) + 0.075;
    let arm = form.sides[1].arm[1];
    let knee = form.sides[0].knee[1];
    let end = knee - 0.105;
    let top = Top::new(
        form,
        &top::Cut {
            girths: vec![
                (arm - 0.135, 0.07),
                (waist + 0.05, 0.05),
                (waist, 0.035),
                (waist - 0.10, 0.13),
                (waist - 0.22, 0.24),
                (end, 0.95),
            ],
            rows: 28,
            held: Some((waist, 0.007)),
            long: 1.004,
            sleeve: Some(Sleeve {
                end: 0.40,
                girths: [0.37, 0.35, 0.345],
                cuff: None,
                long: 1.0,
            }),
            neck: [0.32, 0.076],
            open: None,
            stuff: COTTON,
            folds: 0.006,
            creased: 0.55,
            gap: 0.005,
            seed: 23,
        },
        LONG,
        &|at| at,
    );
    let mut mesh = sew(&top);
    let panels = top.panels.clone();
    for panel in
        panels
            .sleeves
            .iter()
            .chain([&panels.front[0][1], &panels.front[1][1], &panels.back[1]])
    {
        hem(&mut mesh, &top.cloth, *panel, 0.020, 0.0018);
    }
    holes(&mut mesh, &top);
    let [neck, _] = front(&top);
    placket(
        &mut mesh,
        &top,
        [neck, arm - 0.135 - waist],
        0.030,
        0.062,
        [0.9, 0.86, 0.76],
    );
    // Two darts from the waist up.
    for (side, right) in [(0, 0.075), (1, -0.075)] {
        let line = steps(&[[right * 1.15, 0.06], [right, arm - 0.135 - waist]], 0.03);
        mesh.ribbon(&top.cloth, &panels.front[side], &line, &welt(0.006, 0.0012));
    }
    Collar {
        high: 0.012,
        wide: [0.044, 0.052],
        apart: 0.020,
        thick: 0.0035,
    }
    .sew(&mut mesh, form, &top);
    around_trunk(
        &mut mesh,
        form,
        waist + 0.016,
        0.0085,
        &band(0.032, 0.003),
        40,
    );
    let mut all = Vec::new();
    if let Some(colour) = over {
        let mut below = Worn::nothing();
        below.add(form, &mesh);
        let dress = Dress {
            form,
            worn: &below,
            state: dress.state,
        };
        let mut mesh = Mesh::default();
        let shell = apron(&mut mesh, &dress, [waist + 0.004, end + 0.085], 1.15);
        let mut spot = shell.spot(6.5, 6.0);
        spot.at = plus(spot.at, spot.normal, 0.0005);
        mesh.pouch(&spot, [0.15, 0.13, 0.006]);
        tied(&mut mesh, &dress, waist + 0.006, 0.034);
        all.push(Sheet::new(mesh, Material::Cotton, colour));
    }
    all.insert(0, Sheet::new(mesh, Material::Cotton, colour));
    all
}

fn sew_legs(legs: &Legs) -> Mesh {
    let mut mesh = Mesh::default();
    for side in legs.sides {
        for panel in side.upper.iter().chain(&side.leg) {
            mesh.panel(&legs.cloth, *panel);
        }
    }
    mesh.cloth = mesh.corners.len();
    mesh
}

/// Jeans with five pockets and a belt.
pub(super) fn jeans(dress: &Dress, colour: [u8; 3]) -> Vec<Sheet> {
    let form = dress.form;
    let mut legs = Legs::new(
        form,
        &legs::Cut {
            rise: RISE,
            seat: 0.075,
            girths: [0.605, 0.445, 0.385],
            end: 0.050,
            long: 1.0,
            stuff: DENIM,
            folds: 0.005,
            seed: 5,
            gap: 0.005,
        },
        LONG,
    );
    let mut mesh = sew_legs(&legs);
    trousers(&mut mesh, form, &mut legs, 0.0016, true);
    five_pockets(&mut mesh, &legs);
    if dress.state == State::Ruined {
        knee_patch(&mut mesh, form, &legs, 0);
        knee_patch(&mut mesh, form, &legs, 1);
    }
    mesh.held_by(form, belt(form));
    vec![
        Sheet::new(mesh, Material::Denim, colour),
        Sheet::new(
            leather_belt(form, legs.top),
            Material::Leather,
            [168, 140, 98],
        ),
    ]
}

/// A patch over a knee, that somebody cut out with bad scissors.
fn knee_patch(mesh: &mut Mesh, form: &Form, legs: &Legs, side: usize) {
    let sign = if side == 1 { 1.0 } else { -1.0 };
    let down = legs.top - form.sides[side].knee[1];
    let at = [-sign * 0.115, down - 0.06 + 0.02 * sign];
    let outline = |x: f32, y: f32| {
        let turned = 0.12 * sign;
        [
            at[0] + 0.115 * (0.5 - x) + turned * 0.1 * (y - 0.5),
            at[1] + 0.14 * y + 0.012 * x * sign,
        ]
    };
    let tint = if side == 1 {
        [0.62, 0.66, 0.74]
    } else {
        [0.95, 0.86, 0.74]
    };
    let patch = Patch {
        outline: &outline,
        fields: [5, 6],
        thick: 0.0018,
        bulge: 0.001,
        mouth: 0.0,
        tint,
        shift: [0.2, 0.11],
    };
    let front = [legs.sides[side].upper[0], legs.sides[side].leg[0]];
    mesh.patch(&legs.cloth, &front, &patch);
}

/// Wide trousers for work with slanted pockets. They hang on braces over the shirt, or on a belt.
pub(super) fn work_trousers(dress: &Dress, colour: [u8; 3], braces: Option<[u8; 3]>) -> Vec<Sheet> {
    let form = dress.form;
    let mut legs = Legs::new(
        form,
        &legs::Cut {
            rise: RISE + 0.012,
            seat: 0.105,
            girths: [0.660, 0.500, 0.425],
            end: 0.046,
            long: 1.0,
            stuff: CANVAS,
            folds: 0.006,
            seed: 31,
            gap: 0.006,
        },
        LONG,
    );
    let mut mesh = sew_legs(&legs);
    trousers(&mut mesh, form, &mut legs, 0.0018, braces.is_none());
    slanted_pockets(&mut mesh, &legs);
    if dress.state == State::Ruined {
        knee_patch(&mut mesh, form, &legs, 1);
    }
    mesh.held_by(form, belt(form));
    let mut all = vec![Sheet::new(mesh, Material::Canvas, colour)];
    if let Some(colour) = braces {
        let mut mesh = Mesh::default();
        let mut brass = Mesh::default();
        let moves = |at: V| dress.worn.weights(form, at);
        let top = legs.top;
        for (number, sign) in [(0.0, 1.0_f32), (1.0, -1.0)] {
            // They cross at the back, one over the other.
            let line = over_shoulder(
                dress,
                [0.092 * sign, 0.098 * sign, -0.055 * sign],
                [top - 0.012, top - 0.012],
                0.0030 + 0.0022 * number,
            );
            tape(&mut mesh, &line, [0.034, 0.0022], [1.0; 3], moves);
            // Two buttons at each end, and a clasp of brass on the chest.
            for angle in [0.46_f32, 0.62].map(|angle| angle * sign) {
                let mut spot = on_trunk(form, top - 0.018, 0.0145, angle);
                spot.at[1] = top - 0.018;
                brass.button(&spot, [0.0; 2], 0.0075, [0.45, 0.38, 0.30]);
            }
            let (at, out) = line[4];
            let spot = super::sewn::spot_of(plus(at, out, 0.0022), out, moves(at));
            brass.block(&spot, [0.0; 2], [0.042, 0.030, 0.0030], [0.95; 3]);
            brass.block(&spot, [0.0; 2], [0.030, 0.012, 0.0042], [0.75; 3]);
        }
        all.push(Sheet::new(mesh, Material::Canvas, colour));
        all.push(Sheet::new(brass, Material::Steel, [176, 146, 92]));
    } else {
        all.push(Sheet::new(
            leather_belt(form, legs.top),
            Material::Leather,
            [150, 124, 88],
        ));
    }
    all
}

/// Two pockets at the sides with slanted mouths, and one at the back with a button.
fn slanted_pockets(mesh: &mut Mesh, legs: &Legs) {
    let cloth = &legs.cloth;
    for (side, sign) in legs.sides.iter().zip([1.0_f32, -1.0]) {
        let [front, back] = [0, 1].map(|n| [side.upper[n], side.leg[n]]);
        let mouth = steps(&[[-sign * 0.052, 0.002], [-sign * 0.014, 0.165]], 0.025);
        let edge = [
            (-0.007, 0.0002, 0.35),
            (-0.0045, 0.0004, 0.4),
            (-0.004, 0.0024, 1.12),
            (0.006, 0.0022, 1.0),
            (0.0075, 0.0002, 0.6),
        ];
        let edge = if sign > 0.0 {
            edge
        } else {
            [edge[4], edge[3], edge[2], edge[1], edge[0]].map(|(a, h, t)| (-a, h, t))
        };
        mesh.ribbon(cloth, &front, &mouth, &edge);
        let behind = back
            .iter()
            .flat_map(|panel| &cloth.panels[*panel].flat)
            .map(|at| at[0].abs())
            .fold(0.0, f32::max);
        let pocket = Pocket {
            at: [sign * behind.min(0.24) * 0.52, 0.085],
            wide: 0.125,
            high: 0.14,
            point: 0.0,
            wider: 0.0,
            thick: 0.0018,
            full: 0.003,
            flap: (sign > 0.0).then_some(0.045),
            button: Some(HORN),
        };
        pocket.sew(mesh, cloth, &back);
    }
}

/// An overall: trousers with a bib, a pocket on it, and straps with buckles of brass.
pub(super) fn overall(dress: &Dress, kind: Material, colour: [u8; 3]) -> Vec<Sheet> {
    let form = dress.form;
    let mut legs = Legs::new(
        form,
        &legs::Cut {
            rise: RISE + 0.020,
            seat: 0.12,
            girths: [0.670, 0.505, 0.430],
            end: 0.050,
            long: 1.0,
            stuff: DENIM,
            folds: 0.006,
            seed: 41,
            gap: 0.007,
        },
        LONG,
    );
    let mut mesh = sew_legs(&legs);
    trousers(&mut mesh, form, &mut legs, 0.0018, false);
    slanted_pockets(&mut mesh, &legs);
    if dress.state == State::Ruined {
        knee_patch(&mut mesh, form, &legs, 0);
    }
    mesh.held_by(form, belt(form));
    let waist = legs.top - 0.008;
    let high = (chest(form) - waist) + 0.015;
    let bib = bib(dress, waist, high, [0.105, 0.150]);
    let wide = bib.wide;
    let edges = |row: usize, column: usize| row == 0 || column == 0 || column == wide - 1;
    bib.draw(&mut mesh, [0.24, 0.0], |row, column| {
        [if edges(row, column) { 0.6 } else { 1.0 }; 3]
    });
    let moves = |at: V| dress.worn.weights(form, at);
    let forward: V = [0.0, 0.0, -1.0];
    let rows = bib.high();
    // Its edges are folded over twice.
    let upper: Vec<(V, V)> = bib.at[..wide]
        .iter()
        .map(|at| (plus(*at, [0.0, -1.0, 0.0], 0.010), forward))
        .collect();
    tape(&mut mesh, &upper, [0.026, 0.0024], [1.0; 3], moves);
    for (column, sign) in [(0, 1.0), (wide - 1, -1.0)] {
        let side: Vec<(V, V)> = (0..rows)
            .map(|row| {
                (
                    plus(bib.at[row * wide + column], [1.0, 0.0, 0.0], 0.006 * sign),
                    forward,
                )
            })
            .collect();
        tape(&mut mesh, &side, [0.016, 0.0018], [1.0; 3], moves);
    }
    let mut spot = bib.spot(4.2, real(wide - 1) / 2.0);
    spot.at = plus(spot.at, spot.normal, 0.0006);
    mesh.pouch(&spot, [0.15, 0.125, 0.0055]);
    mesh.block(
        &{
            let mut one = spot;
            one.at = plus(plus(spot.at, spot.normal, 0.0045), spot.down, -0.052);
            one
        },
        [0.0; 2],
        [0.148, 0.018, 0.0024],
        [1.05; 3],
    );
    let mut brass = Mesh::default();
    let start = waist + high - 0.018;
    for (number, sign) in [(0.0, 1.0_f32), (1.0, -1.0)] {
        let line = over_shoulder(
            dress,
            [0.082 * sign, 0.092 * sign, -0.060 * sign],
            [start - 0.03, legs.top - 0.014],
            0.0050 + 0.0026 * number,
        );
        tape(&mut mesh, &line, [0.036, 0.0026], [1.0; 3], moves);
        // The buckle: a frame of wire that hangs on a button of the bib.
        let (at, out) = line[1];
        let spot = super::sewn::spot_of(plus(at, out, 0.0030), out, moves(at));
        let at = |right: f32, down: f32| {
            let mut one = spot;
            one.at = plus(plus(spot.at, spot.right, right), spot.down, down);
            one
        };
        brass.button(&at(0.0, 0.016), [0.0; 2], 0.0088, [0.9; 3]);
        for (right, down, size) in [
            (0.0, -0.022, [0.050, 0.0045, 0.0045]),
            (0.0, -0.008, [0.050, 0.0040, 0.0040]),
            (0.022, -0.002, [0.0045, 0.040, 0.0045]),
            (-0.022, -0.002, [0.0045, 0.040, 0.0045]),
            (0.0, 0.019, [0.036, 0.0045, 0.0045]),
        ] {
            brass.block(&at(right, down), [0.0; 2], size, [1.0; 3]);
        }
    }
    for angle in [0.98_f32, 1.18, -0.98, -1.18] {
        let mut spot = on_trunk(form, legs.top - 0.02, 0.0140, angle);
        spot.at[1] = legs.top - 0.02;
        brass.button(&spot, [0.0; 2], 0.0075, [0.9; 3]);
    }
    vec![
        Sheet::new(mesh, kind, colour),
        Sheet::new(brass, Material::Steel, [176, 146, 92]),
    ]
}

/// The edges of a front that hangs open: doubled cloth from the neck to the hem.
fn facings(mesh: &mut Mesh, top: &Top, wide: f32, thick: f32) {
    let [neck, end] = front(top);
    let line = |x: f32| steps(&[[x, neck + 0.004], [x, end]], 0.035);
    mesh.ribbon(
        &top.cloth,
        &top.panels.front[0],
        &line(wide / 2.0),
        &welt(wide, thick),
    );
    mesh.ribbon(
        &top.cloth,
        &top.panels.front[1],
        &line(-wide / 2.0),
        &welt(wide, thick),
    );
}

/// What is below something that hangs open: a shirt and what was there before. Afterwards only what one sees of the shirt is
/// left, so that no pose brings it through the coat.
struct Below {
    shirt: Vec<Sheet>,
    worn: Worn,
}

impl Below {
    fn new(dress: &Dress, shirt: Vec<Sheet>) -> Self {
        let mut worn = dress.worn.clone();
        for sheet in &shirt {
            worn.add(dress.form, &sheet.mesh);
        }
        Self { shirt, worn }
    }

    /// The shirt as far as one sees it between the edges of a front and in its neck.
    fn seen(self, form: &Form, over: &Top) -> Vec<Sheet> {
        let mut edges: Vec<(f32, f32)> = Vec::new();
        for (panels, column) in over.panels.front.iter().zip([usize::MAX, 0]) {
            for panel in panels.map(|panel| &over.cloth.panels[panel]) {
                let column = column.min(panel.wide - 1);
                edges.extend((0..panel.high).map(|row| {
                    let at = over.cloth.at[panel.id(row, column)];
                    (at[1], at[0].abs())
                }));
            }
        }
        let open = |y: f32| {
            let near = edges
                .iter()
                .filter(|(there, _)| (there - y).abs() < 0.05)
                .map(|(_, x)| *x);
            near.fold(0.0, f32::max) + 0.055
        };
        let neck = form.neck;
        let seen = |at: V| {
            (at[2] < neck[2] && at[0].abs() < open(at[1]))
                || (at[1] > neck[1] - 0.035 && at[0].abs() < 0.10)
        };
        self.shirt
            .into_iter()
            .map(|mut sheet| {
                sheet.mesh.keep(seen);
                sheet
            })
            .collect()
    }
}

/// A long coat of canvas that hangs open over a shirt, for the dust of the road.
pub(super) fn long_coat(dress: &Dress, colour: [u8; 3], shirt: [u8; 3]) -> Vec<Sheet> {
    let form = dress.form;
    let below = Below::new(dress, work_shirt(dress, shirt, false));
    let worn = below.worn.clone();
    let belt = belt(form);
    let arm = form.sides[1].arm[1];
    let end = form.sides[0].knee[1] - 0.13;
    let over = |at: V| worn.out(form, at, 0.0065);
    let top = Top::new(
        form,
        &top::Cut {
            girths: vec![
                (arm - 0.135, 0.20),
                (belt + 0.10, 0.22),
                (belt - 0.08, 0.31),
                (end, 0.70),
            ],
            rows: 26,
            held: None,
            long: 1.0,
            sleeve: Some(Sleeve {
                end: 0.985,
                girths: [0.455, 0.42, 0.365],
                cuff: None,
                long: 1.0,
            }),
            neck: [0.36, 0.080],
            open: Some(0.055),
            stuff: CANVAS,
            folds: 0.007,
            creased: 0.8,
            gap: 0.010,
            seed: 53,
        },
        LONG,
        &over,
    );
    let mut mesh = sew(&top);
    let panels = top.panels.clone();
    for panel in
        panels
            .sleeves
            .iter()
            .chain([&panels.front[0][1], &panels.front[1][1], &panels.back[1]])
    {
        hem(&mut mesh, &top.cloth, *panel, 0.030, 0.0026);
    }
    holes(&mut mesh, &top);
    facings(&mut mesh, &top, 0.042, 0.0028);
    // A second layer over the shoulders against the rain.
    for (side, sign) in [(0, 1.0), (1, -1.0)] {
        let line = steps(
            &[
                [sign * 0.03, -0.055],
                [sign * 0.12, -0.035],
                [sign * 0.20, -0.06],
            ],
            0.025,
        );
        mesh.ribbon(&top.cloth, &panels.front[side], &line, &welt(0.012, 0.0026));
    }
    let line = steps(&[[0.19, -0.06], [0.0, -0.045], [-0.19, -0.06]], 0.025);
    mesh.ribbon(&top.cloth, &panels.back, &line, &welt(0.012, 0.0026));
    let hip = arm - 0.135 - belt + 0.07;
    for (side, sign) in [(0, 1.0), (1, -1.0)] {
        let pocket = Pocket {
            at: [sign * 0.155, hip],
            wide: 0.16,
            high: 0.18,
            point: 0.0,
            wider: 0.0,
            thick: 0.0026,
            full: 0.005,
            flap: Some(0.062),
            button: Some([0.30, 0.25, 0.2]),
        };
        pocket.sew(&mut mesh, &top.cloth, &panels.front[side]);
    }
    let [neck, _] = front(&top);
    buttons(
        &mut mesh,
        &top,
        neck + 0.06,
        hip + 0.16,
        5,
        [0.30, 0.25, 0.2],
    );
    Collar {
        high: 0.034,
        wide: [0.066, 0.092],
        apart: 0.030,
        thick: 0.007,
    }
    .sew(&mut mesh, form, &top);
    let mut all = vec![Sheet::new(mesh, Material::Canvas, colour)];
    all.extend(below.seen(form, &top));
    all
}

/// Buttons on the left edge of an open front.
fn buttons(mesh: &mut Mesh, top: &Top, from: f32, to: f32, count: usize, tint: V) {
    for n in 0..count {
        let at = [
            -0.022,
            super::math::mix(from, to, real(n) / real(count - 1)),
        ];
        let mut spot = top.cloth.spot(&top.panels.front[1], at);
        spot.at = plus(spot.at, spot.normal, 0.0030);
        mesh.button(&spot, at, 0.0098, tint);
    }
}

/// A short jacket of leather over a shirt, with a zip that nobody has closed for years.
pub(super) fn leather_jacket(dress: &Dress, colour: [u8; 3], shirt: [u8; 3]) -> Vec<Sheet> {
    let form = dress.form;
    let below = Below::new(dress, undershirt(dress, shirt));
    let worn = below.worn.clone();
    let belt = belt(form);
    let arm = form.sides[1].arm[1];
    let over = |at: V| worn.out(form, at, 0.0065);
    let top = Top::new(
        form,
        &top::Cut {
            girths: vec![
                (arm - 0.135, 0.17),
                (belt + 0.10, 0.17),
                (belt - 0.055, 0.115),
            ],
            rows: 13,
            held: None,
            long: 1.0,
            sleeve: Some(Sleeve {
                end: 0.965,
                girths: [0.42, 0.385, 0.30],
                cuff: Some(0.016),
                long: 1.0,
            }),
            neck: [0.36, 0.078],
            open: Some(0.030),
            stuff: LEATHER,
            folds: 0.006,
            creased: 1.0,
            gap: 0.009,
            seed: 61,
        },
        LONG,
        &over,
    );
    let mut mesh = sew(&top);
    let panels = top.panels.clone();
    for panel in [&panels.front[0][1], &panels.front[1][1], &panels.back[1]] {
        hem(&mut mesh, &top.cloth, *panel, 0.048, 0.0042);
    }
    for (side, limb) in [Limb::Left, Limb::Right].into_iter().enumerate() {
        let end = whole_arm(form, side) * 0.965;
        around_limb(
            &mut mesh,
            form,
            limb,
            form.arm(side),
            [end - 0.012, 0.0145],
            &cuff(0.036, 0.005),
            18,
        );
    }
    holes(&mut mesh, &top);
    facings(&mut mesh, &top, 0.030, 0.0030);
    let pocket = |side: usize, sign: f32| {
        // Slanted, with a welt.
        let down = arm - 0.135 - belt - 0.10;
        let line = steps(&[[sign * 0.105, down], [sign * 0.145, down + 0.125]], 0.025);
        (side, line)
    };
    for (side, line) in [pocket(0, 1.0), pocket(1, -1.0)] {
        mesh.ribbon(&top.cloth, &panels.front[side], &line, &welt(0.017, 0.0034));
    }
    let line = steps(&[[0.18, -0.09], [0.0, -0.08], [-0.18, -0.09]], 0.025);
    mesh.ribbon(&top.cloth, &panels.back, &line, &welt(0.008, 0.0022));
    Collar {
        high: 0.030,
        wide: [0.050, 0.072],
        apart: 0.024,
        thick: 0.007,
    }
    .sew(&mut mesh, form, &top);
    mesh.held_by(form, belt);
    let mut zip = Mesh::default();
    let [neck, end] = front(&top);
    for (side, sign) in [(0, 1.0), (1, -1.0)] {
        let line = steps(
            &[[sign * 0.0025, neck + 0.02], [sign * 0.0025, end - 0.01]],
            0.03,
        );
        zip.ribbon(
            &top.cloth,
            &panels.front[side],
            &line,
            &welt(0.0062, 0.0040),
        );
    }
    zip.held_by(form, belt);
    let mut all = vec![
        Sheet::new(mesh, Material::Leather, colour),
        Sheet::new(zip, Material::Steel, [150, 142, 128]),
    ];
    all.extend(below.seen(form, &top));
    all
}

/// Boots with laces and a thick sole.
pub(super) fn boots(dress: &Dress, colour: [u8; 3]) -> Vec<Sheet> {
    let last = Last {
        top: 0.215,
        shaft: 7,
        laces: (6, 1.35),
        folds: 0.0022,
    };
    vec![Sheet::new(
        feet::pair(dress.form, last),
        Material::Leather,
        colour,
    )]
}

/// Low shoes, and socks in them.
pub(super) fn shoes(dress: &Dress, colour: [u8; 3], socks: Option<[u8; 3]>) -> Vec<Sheet> {
    let last = Last {
        top: 0.092,
        shaft: 2,
        laces: (4, 1.15),
        folds: 0.0012,
    };
    let mut all = vec![Sheet::new(
        feet::pair(dress.form, last),
        Material::Leather,
        colour,
    )];
    if let Some(colour) = socks {
        let mut mesh = Mesh::default();
        feet::socks(&mut mesh, dress.form, 0.20, 0.0022);
        all.push(Sheet::new(mesh, Material::Wool, colour));
    }
    all
}

/// A hat with a brim.
pub(super) fn hat(dress: &Dress, colour: [u8; 3]) -> Vec<Sheet> {
    let mut mesh = hats::brimmed(dress.form);
    // Felt is far finer than the wool of a coat.
    mesh.finer(2.5);
    vec![Sheet::new(mesh, Material::Wool, colour)]
}

/// A cap with a peak.
pub(super) fn cap(dress: &Dress, colour: [u8; 3]) -> Vec<Sheet> {
    vec![Sheet::new(hats::cap(dress.form), Material::Cotton, colour)]
}

/// Goggles that are pushed up to the forehead.
pub(super) fn goggles(dress: &Dress) -> Vec<Sheet> {
    let [leather, metal] = hats::goggles(dress.form);
    vec![
        Sheet::new(leather, Material::Leather, [96, 70, 48]),
        Sheet::new(metal, Material::Steel, [168, 146, 108]),
    ]
}

/// A scarf.
pub(super) fn scarf(dress: &Dress, colour: [u8; 3]) -> Vec<Sheet> {
    vec![Sheet::new(
        things::scarf(dress.form, dress.worn),
        Material::Cotton,
        colour,
    )]
}

/// A belt with pouches.
pub(super) fn pouches(dress: &Dress) -> Vec<Sheet> {
    let belt = belt(dress.form);
    let mut mesh = things::pouches(dress.form, dress.worn, belt + 0.03);
    mesh.held_by(dress.form, belt);
    vec![Sheet::new(mesh, Material::Leather, [178, 146, 104])]
}

/// Work gloves.
pub(super) fn gloves(dress: &Dress, colour: [u8; 3]) -> Vec<Sheet> {
    vec![Sheet::new(
        things::gloves(dress.form),
        Material::Leather,
        colour,
    )]
}
