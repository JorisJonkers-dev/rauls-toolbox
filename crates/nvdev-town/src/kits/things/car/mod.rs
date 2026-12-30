// SPDX-License-Identifier: GPL-3.0-only

//! Cars that nobody will drive again: four bodies, each on flat tyres, on its axles without glass, and burnt.
//!
//! A body is a smooth shell. Doors, windows, wheel arches and lamps are cut out of it, and every cut turns in, as pressed
//! steel does: so the gaps are deep, and an open door leaves a hole.

mod bodies;
pub(super) mod parts;

use bodies::Body;
use parts::{FLAT, RIM, TYRE};

use super::looks::{CHROME, Things, dull, paint};
use super::tools::{
    Dice, Edge, Net, Point, Tools, cross, outside, part, plus, real, unit, weather,
};
use crate::kit::{Kind, Material, Name, Part, Piece, Solid, State, Surface};
use crate::map::noise::noise;
use crate::write::Turn;

/// How far something is open, in radians. None: it is gone.
type Open = Option<f32>;
/// Where something hit a car: the place, how far around, and where it pushed to.
type Dent = (Point, f32, Point);

/// What has become of a car.
struct Fate {
    state: State,
    seed: u32,
    colour: [u8; 3],
    roof: [u8; 3],
    /// The colour of the first door on the right, which came from another car.
    odd: Option<[u8; 3]>,
    /// The doors on the right side and on the left.
    doors: [[Open; 2]; 2],
    bonnet: Open,
    boot: f32,
    dents: &'static [Dent],
    /// How it leans to the front and to the side.
    leans: [f32; 2],
}

const SHUT: Open = Some(0.0);
const ALL_SHUT: [[Open; 2]; 2] = [[SHUT; 2]; 2];

const GREEN: [u8; 3] = [104, 142, 132];
const CREAM: [u8; 3] = [198, 188, 160];
const RED: [u8; 3] = [132, 56, 40];
const OCHRE: [u8; 3] = [170, 142, 90];
const BLUE: [u8; 3] = [92, 118, 142];

#[rustfmt::skip]
#[allow(clippy::too_many_lines, reason = "a table of twelve cars")]
fn fates() -> Vec<(Body, [Fate; 3])> {
    use State::{Broken, Ruined, Worn};
    let fate = |state, seed, colours: [[u8; 3]; 2], odd, doors, bonnet, boot, dents, leans| Fate {
        state,
        seed,
        colour: colours[0],
        roof: colours[1],
        odd,
        doors,
        bonnet,
        boot,
        dents,
        leans,
    };
    vec![
        (
            bodies::sedan(),
            [
                fate(
                    Worn,
                    3,
                    [GREEN, CREAM],
                    None,
                    [[SHUT, SHUT], [Some(0.95), SHUT]],
                    SHUT,
                    0.0,
                    &[
                        ([0.95, 0.62, 1.55], 0.42, [-0.07, 0.0, 0.0]),
                        ([-0.80, 0.75, -2.25], 0.40, [0.05, -0.03, 0.10]),
                        ([0.2, 1.6, 0.3], 0.40, [0.0, -0.03, 0.0]),
                    ],
                    [0.006, 0.012],
                ),
                fate(
                    Broken,
                    5,
                    [GREEN, GREEN],
                    Some(CREAM),
                    [[SHUT, Some(0.5)], [SHUT, None]],
                    Some(0.95),
                    0.16,
                    &[([0.70, 0.80, -2.30], 0.55, [-0.10, -0.03, 0.20]), ([-0.95, 0.60, 0.40], 0.55, [0.09, 0.0, 0.0])],
                    [-0.012, -0.018],
                ),
                fate(
                    Ruined,
                    8,
                    [GREEN, GREEN],
                    None,
                    [[Some(1.05), None], [SHUT, SHUT]],
                    None,
                    0.55,
                    &[
                        ([0.0, 1.62, 0.2], 0.75, [0.05, -0.13, 0.0]),
                        ([0.95, 0.70, 1.9], 0.50, [-0.10, 0.02, 0.0]),
                        ([-0.90, 0.80, -1.6], 0.45, [0.06, -0.06, 0.0]),
                    ],
                    [0.010, -0.014],
                ),
            ],
        ),
        (
            bodies::pickup(),
            [
                fate(
                    Worn,
                    13,
                    [RED, RED],
                    None,
                    ALL_SHUT,
                    SHUT,
                    0.0,
                    &[([-0.92, 0.95, -1.7], 0.40, [0.05, -0.08, 0.02]), ([0.94, 0.80, 0.0], 0.45, [-0.06, 0.0, 0.0])],
                    [0.008, -0.010],
                ),
                fate(
                    Broken,
                    17,
                    [RED, RED],
                    Some(GREEN),
                    [[Some(0.7), SHUT], [SHUT, SHUT]],
                    Some(1.05),
                    0.0,
                    &[([-0.75, 0.90, -2.20], 0.50, [0.08, -0.06, 0.16]), ([0.2, 1.87, 0.1], 0.45, [0.0, -0.06, 0.0])],
                    [0.016, 0.016],
                ),
                fate(
                    Ruined,
                    19,
                    [RED, RED],
                    None,
                    [[SHUT, SHUT], [None, SHUT]],
                    None,
                    0.0,
                    &[([0.0, 1.87, 0.1], 0.60, [0.0, -0.10, 0.0]), ([0.90, 0.95, -1.5], 0.55, [-0.06, -0.10, 0.0])],
                    [-0.012, 0.012],
                ),
            ],
        ),
        (
            bodies::van(),
            [
                fate(
                    Worn,
                    23,
                    [OCHRE, OCHRE],
                    None,
                    [[SHUT, SHUT], [SHUT, Some(1.25)]],
                    SHUT,
                    0.0,
                    &[([0.93, 1.0, 1.0], 0.60, [-0.07, 0.0, 0.0]), ([0.0, 0.95, -2.2], 0.45, [0.0, -0.03, 0.07])],
                    [-0.006, -0.012],
                ),
                fate(
                    Broken,
                    29,
                    [OCHRE, OCHRE],
                    Some(RED),
                    [[SHUT, Some(1.9)], [Some(0.45), SHUT]],
                    None,
                    0.0,
                    &[([-0.90, 1.35, 1.3], 0.80, [0.10, 0.0, 0.0]), ([0.80, 0.80, -2.15], 0.45, [-0.08, 0.0, 0.14])],
                    [0.010, 0.014],
                ),
                fate(
                    Ruined,
                    31,
                    [OCHRE, OCHRE],
                    None,
                    [[None, None], [SHUT, Some(0.8)]],
                    Some(0.5),
                    0.0,
                    &[([0.1, 2.0, 1.2], 0.95, [0.0, -0.20, 0.0]), ([0.85, 1.4, 1.4], 0.80, [-0.08, 0.0, 0.0])],
                    [0.008, -0.016],
                ),
            ],
        ),
        (
            bodies::finned(),
            [
                fate(
                    Worn,
                    37,
                    [BLUE, CREAM],
                    None,
                    [[Some(0.35), SHUT], [SHUT, SHUT]],
                    SHUT,
                    0.0,
                    &[([-0.98, 0.65, 1.7], 0.50, [0.08, 0.0, 0.0]), ([0.3, 0.98, -1.5], 0.45, [0.0, -0.05, 0.0])],
                    [0.004, -0.010],
                ),
                fate(
                    Broken,
                    41,
                    [BLUE, BLUE],
                    Some(OCHRE),
                    [[SHUT, SHUT], [Some(1.1), SHUT]],
                    Some(0.8),
                    0.5,
                    &[([0.90, 0.75, 2.7], 0.60, [-0.12, 0.0, -0.10]), ([-0.6, 0.75, -2.5], 0.55, [0.04, 0.0, 0.16])],
                    [0.014, -0.014],
                ),
                fate(
                    Ruined,
                    43,
                    [BLUE, BLUE],
                    None,
                    [[None, SHUT], [SHUT, SHUT]],
                    Some(0.25),
                    0.7,
                    &[([0.0, 1.42, 0.2], 0.80, [0.0, -0.12, 0.0]), ([-0.98, 0.70, 0.3], 0.70, [0.10, 0.0, 0.0])],
                    [-0.010, 0.012],
                ),
            ],
        ),
    ]
}

/// All of them.
pub(super) fn pieces() -> Vec<Piece> {
    let all = fates();
    let all = all
        .iter()
        .flat_map(|(body, fates)| fates.iter().map(|fate| wreck(body, fate)));
    all.collect()
}

/// Where a point of the body goes when something has hit it. A fire makes the steel uneven everywhere.
fn bent(fate: &Fate, at: Point) -> Point {
    let mut now = at;
    for (hit, around, push) in fate.dents {
        let way = plus(at, *hit, -1.0);
        let part = 1.0 - (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]) / (around * around);
        if part > 0.0 {
            // Steel folds: a dent has waves in it.
            let fold =
                1.0 + 0.35 * (noise([at[2] * 11.0, at[1] * 11.0 + at[0] * 7.0], fate.seed) - 0.5);
            now = plus(now, *push, part * part * fold);
        }
    }
    let rough = match fate.state {
        State::Kept | State::Worn => 0.004,
        State::Broken => 0.008,
        State::Ruined => 0.022,
    };
    let wave = |seed| rough * (noise([at[2] * 3.1 + at[0], at[1] * 3.7 + at[0] * 2.0], seed) - 0.5);
    plus(now, [wave(1) + wave(2), wave(3) * 2.0, wave(4)], 1.0)
}

/// How far a point is outside an outline of a door, on the side of the car where that door is.
fn seen(door: &bodies::Door, outline: &[[f32; 2]], [x, y, z]: Point) -> f32 {
    match door.back {
        true if z > 1.9 => outside(outline, [x, y]),
        false if x > 0.45 => outside(outline, [z, y]),
        _ => 1.0,
    }
}

/// Half of a car as it is built: all that is cut out of the shell and the house on one side. It is built on the right, and
/// that of the left side is mirrored when it is done.
struct Half<'a> {
    body: &'a Body,
    fate: &'a Fate,
    left: bool,
    dice: Dice,
}

impl Half<'_> {
    fn bent(&self, at: Point) -> Point {
        let side = if self.left { -1.0 } else { 1.0 };
        let [x, y, z] = bent(self.fate, [at[0] * side, at[1], at[2]]);
        [x * side, y, z]
    }

    fn surface(&self) -> Surface {
        paint(self.fate.colour, self.fate.state)
    }

    fn shell(&self, cells: [usize; 2]) -> Part {
        let mut shell = part(self.surface());
        shell.sheet(cells, |a, b| self.bent(self.body.shell.at(a, b)));
        shell
    }

    fn house(&self, cells: [usize; 2]) -> Part {
        let mut house = part(paint(self.fate.roof, self.fate.state));
        house.sheet(cells, |a, b| self.bent(self.body.house.at(b, a)));
        house.laid(if self.left { -1.0 } else { 1.0 });
        house
    }

    /// The point of the side of the shell at this height and so far to the back, and where it faces.
    fn side(&self, high: f32, back: f32) -> (Point, Point) {
        let find = |most: f32, below: &dyn Fn(f32) -> bool| {
            let (mut low, mut high) = (0.0, most);
            for _ in 0..18 {
                let middle = f32::midpoint(low, high);
                *(if below(middle) { &mut low } else { &mut high }) = middle;
            }
            f32::midpoint(low, high)
        };
        let (mut along, mut around) = (0.5, 0.3);
        for _ in 0..4 {
            along = find(1.0, &|a| self.body.shell.at(a, around)[2] < back);
            around = find(0.52, &|b| self.body.shell.at(along, b)[1] < high);
        }
        let at = |a: f32, b: f32| self.bent(self.body.shell.at(a, b));
        let [a, b] = [
            plus(at(along + 0.01, around), at(along - 0.01, around), -1.0),
            plus(at(along, around + 0.01), at(along, around - 0.01), -1.0),
        ];
        (at(along, around), unit(cross(b, a)))
    }

    /// How far a point is from the holes that every car has: below 0 is in one.
    fn holes(&self, [x, y, z]: Point) -> f32 {
        let body = self.body;
        let round = |z0: f32| ((z - z0) * (z - z0) + (y - TYRE) * (y - TYRE)).sqrt() - body.arch;
        let front = round(body.axles[0]);
        let back = round(body.axles[1]).max(y - body.skirt);
        let lamp = if z < 0.0 {
            let [dx, dy] = [x - body.lamp[0], y - body.lamp[1]];
            (dx * dx + dy * dy).sqrt() - 0.100
        } else {
            1.0
        };
        front.min(back).min(lamp).min(outside(body.cabin, [x, z]))
    }

    fn build(&mut self) -> Things {
        let mut all = Things::default();
        let (body, fate) = (self.body, self.fate);
        let [shell, rough] = [[27, 12], [12, 6]].map(|cells| self.shell(cells));
        let [house, rough_house] = [[17, 8], [8, 5]].map(|cells| self.house(cells));
        // The house without its windows. What is cut out becomes glass.
        let screen = |[x, y, z]: Point| {
            if z < 0.0 {
                outside(&body.screen, [x, y])
            } else {
                1.0
            }
        };
        let back = |[x, y, z]: Point| {
            if z > 0.4 && !body.back.is_empty() {
                outside(&body.back, [x, y])
            } else {
                1.0
            }
        };
        let gap = 0.004;
        let at_door = |p: Point| {
            body.doors
                .iter()
                .map(|door| seen(door, &door.outline, p))
                .fold(1.0, f32::min)
        };
        let (pillars, edges) = house.cut(|p| at_door(p).min(screen(p)).min(back(p)) - gap, 0.03);
        let bright: Vec<Edge> = edges
            .into_iter()
            .filter(|[(a, _), _]| screen(*a).min(back(*a)) < 0.02)
            .collect();
        self.panel(&mut all, &pillars, false);
        trim(all.of(dull(CHROME, fate.state)), &bright, 0.016);
        self.inside(
            &mut all,
            &rough_house
                .cut(|p| at_door(p).min(screen(p)).min(back(p)) - gap, 0.0)
                .0,
            0.03,
        );

        // The shell without doors, bonnet and boot.
        let bonnet = |[x, y, z]: Point| {
            if z < 0.0 && y > 0.5 {
                outside(&body.bonnet, [x, z])
            } else {
                1.0
            }
        };
        let boot = |[x, y, z]: Point| {
            if z > 0.0 && y > 0.5 && !body.boot.is_empty() {
                outside(&body.boot, [x, z])
            } else {
                1.0
            }
        };
        let open = |p: Point| at_door(p).min(bonnet(p)).min(boot(p)) - gap;
        let (rest, _) = shell.cut(|p| open(p).min(self.holes(p)), 0.03);
        self.panel(&mut all, &rest, false);
        if fate.bonnet != SHUT || fate.boot > 0.0 {
            let inner = rough.cut(|p| open(p).min(self.holes(p)), 0.0).0;
            self.inside(&mut all, &inner, 0.025);
        }

        // The panels that move.
        let doors = fate.doors[usize::from(self.left)];
        for (number, angle) in doors.into_iter().enumerate().take(body.doors.len()) {
            let Some(angle) = angle else {
                continue;
            };
            let made = self.door(number, [&shell, &house, &rough, &rough_house], angle);
            all.join(made);
        }
        let ends = |lid: &[[f32; 2]]| {
            let all = lid.iter().map(|at| at[1]);
            all.fold([f32::MAX, f32::MIN], |[low, high], z| {
                [low.min(z), high.max(z)]
            })
        };
        if let Some(angle) = fate.bonnet {
            let hinge = [0.0, body.shell.at(0.4, 1.0)[1], ends(&body.bonnet)[1]];
            all.join(self.lid([&shell, &rough], &|p| -bonnet(p) - gap, hinge, angle));
        }
        if !body.boot.is_empty() {
            let hinge = [0.0, 1.02, ends(&body.boot)[0]];
            all.join(self.lid([&shell, &rough], &|p| -boot(p) - gap, hinge, -fate.boot));
        }

        // Glass of the windscreen and the back.
        self.glass(
            &mut all,
            &house,
            &screen,
            [0.28, 1.27 + body.seat, -0.6],
            0.30,
        );
        if !body.back.is_empty() {
            self.glass(&mut all, &house, &back, [0.1, 1.25 + body.seat, 1.2], 0.24);
        }
        self.lamp(&mut all);
        self.wells(&mut all);
        all
    }

    /// Half of the bonnet or of the boot, turned about its hinge.
    fn lid(
        &mut self,
        [shell, rough]: [&Part; 2],
        keep: &dyn Fn(Point) -> f32,
        hinge: Point,
        angle: f32,
    ) -> Things {
        let (mut lid, _) = shell.cut(keep, 0.03);
        lid.shifted(0, [0.37, 0.61]);
        if self.left {
            // The picture goes on over the middle of the car.
            let middle = shell.uv.last().map_or(0.0, |uv| uv[1]) + shell.surface.uv(0.0, 0.61)[1];
            for uv in &mut lid.uv {
                uv[1] = 2.0 * middle - uv[1];
            }
        }
        let mut made = Things::default();
        self.panel(&mut made, &lid, true);
        if angle != 0.0 {
            self.inside(&mut made, &rough.cut(keep, 0.0).0, 0.025);
        }
        let turn = Turn::new([angle, 0.0, 0.0]);
        made.moved(plus(hinge, turn.of(hinge), -1.0), &turn);
        made
    }

    /// Adds sheets of the body, cut where the works joined them. Each has its own place in the picture and its own cracks, so
    /// that no patch of rust comes twice. A lid lies over the middle of the car, and its two halves go on in each other.
    #[rustfmt::skip]
    fn panel(&mut self, all: &mut Things, whole: &Part, lid: bool) {
        let seams = if lid { &[][..] } else { self.body.seams };
        let edges: Vec<f32> = [-9.0].into_iter().chain(seams.iter().copied()).chain([9.0]).collect();
        for pair in edges.windows(2) {
            let mut one = if seams.is_empty() {
                whole.clone()
            } else {
                whole.cut(|[_, _, z]| (z - pair[0]).min(pair[1] - z) - 0.002, 0.008).0
            };
            if one.triangles.is_empty() {
                continue;
            }
            if !lid {
                let turned = self.dice.is(0.5);
                for uv in &mut one.uv {
                    uv[0] = if turned { -uv[0] } else { uv[0] };
                }
                one.shifted(0, [self.dice.part(), self.dice.part()]);
            }
            if self.fate.state != State::Ruined {
                one.shaded(|at, faces| self.aged(at, faces));
            }
            all.of(one.surface).append(&one);
        }
    }

    /// What sun and water did to the paint: it is bleached where it looks up, and it goes to rust where water stood, at the
    /// sill, around the wheels, below the roof and at the gaps of the doors.
    fn aged(&self, at: Point, faces: Point) -> [f32; 3] {
        let body = self.body;
        let [x, y, z] = at;
        let round = |z0: f32| ((z - z0) * (z - z0) + (y - TYRE) * (y - TYRE)).sqrt() - body.arch;
        let sill = y - body.shell.rows[7][0][1];
        let gaps = body
            .doors
            .iter()
            .map(|door| seen(door, &door.outline, at).abs() * 1.6 + 0.015);
        let gutter = if x > 0.4 {
            (y - body.high + 0.14).abs() + 0.01
        } else {
            1.0
        };
        let near = gaps.fold(
            sill.min(gutter)
                .min(round(body.axles[0]))
                .min(round(body.axles[1])),
            f32::min,
        );
        let ragged = noise([z * 9.0 + x * 5.0, y * 9.0], self.fate.seed + 3);
        let reach = if self.fate.state == State::Broken {
            0.17
        } else {
            0.10
        };
        let rust = (1.0 - near.max(0.0) / (reach * (0.4 + 1.2 * ragged))).clamp(0.0, 1.0);
        // The colour that the surface asks for is the bleached one.
        let sun = ((faces[1] - 0.25) * 2.2 + 0.5 * (ragged - 0.5)).clamp(0.0, 1.0);
        let deep = [0.72, 0.78, 0.80];
        [0, 1, 2].map(|n| {
            let paint = deep[n] + (1.0 - deep[n]) * sun;
            paint + ([0.60, 0.36, 0.24][n] - paint) * rust * 0.85
        })
    }

    /// What one sees from within: the back of a panel, so far behind it, in dull steel.
    fn inside(&self, all: &mut Things, panel: &Part, deep: f32) {
        let mut inner = panel.clone();
        inner.surface = dull(Material::Rust, self.fate.state);
        for (at, faces) in inner.at.iter_mut().zip(&mut inner.normals) {
            *at = plus(*at, *faces, -deep);
            *faces = faces.map(|n| -n);
        }
        for three in &mut inner.triangles {
            three.swap(1, 2);
        }
        all.of(inner.surface).append(&inner);
    }

    /// One door with its window, turned about its front edge.
    #[rustfmt::skip]
    fn door(&mut self, number: usize, [shell, house, rough, rough_house]: [&Part; 4], angle: f32) -> Things {
        let (body, fate) = (self.body, self.fate);
        let door = &body.doors[number];
        let mut made = Things::default();
        let within = |p: Point| -seen(door, &door.outline, p) - 0.004;
        let window = |p: Point| seen(door, &door.window, p);
        let (lower, _) = shell.cut(|p| within(p).min(self.holes(p)), 0.045);
        let (upper, edges) = house.cut(|p| within(p).min(window(p)), 0.045);
        let bright: Vec<Edge> = edges.into_iter().filter(|[(a, _), _]| window(*a) < 0.004).collect();
        let low_inner = rough.cut(|p| within(p).min(self.holes(p)), 0.0).0;
        let high_inner = rough_house.cut(|p| within(p).min(window(p)), 0.0).0;
        for (mut panel, colour, inner) in [(lower, fate.colour, low_inner), (upper, fate.roof, high_inner)] {
            let odd = fate.odd.filter(|_| !self.left && number == 0);
            panel.surface = paint(odd.unwrap_or(colour), fate.state);
            self.panel(&mut made, &panel, false);
            self.inside(&mut made, &inner, 0.045);
        }
        trim(made.of(dull(CHROME, fate.state)), &bright, 0.014);
        let ends = |n: usize| {
            let all = door.outline.iter().map(|at| at[n]);
            [all.clone().fold(f32::MAX, f32::min), all.fold(f32::MIN, f32::max)]
        };
        let [front, rear] = ends(0);
        let low = ends(1)[0];
        let chrome = dull(CHROME, fate.state);
        let hinge = if door.back {
            let high = 1.02;
            let z = self.body.long[1] + 0.012;
            let handle = [
                ([0.07, high, z - 0.02], 0.014),
                ([0.07, high, z + 0.02], 0.012),
                ([0.07, high - 0.03, z + 0.026], 0.010),
                ([0.07, high - 0.13, z + 0.02], 0.008),
            ];
            made.of(chrome).tube(&handle, 6);
            self.glass(&mut made, house, &|p| if p[2] > 1.5 { window(p) } else { 1.0 }, [0.34, 1.42, 2.3], 0.22);
            [rear, 0.0, z]
        } else {
            let belt = 0.86 + self.body.seat;
            let (at, faces) = self.side(belt, rear - 0.16);
            let stem = |z: f32, out: f32| plus([at[0], at[1], at[2] + z], faces, out);
            made.of(chrome).tube(
                &[
                    (stem(0.055, 0.0), 0.014),
                    (stem(0.055, 0.03), 0.012),
                    (stem(0.03, 0.036), 0.010),
                    (stem(-0.07, 0.030), 0.007),
                ],
                6,
            );
            if self.body.strip > 0.0 {
                self.spear(&mut made, front + 0.02, rear - 0.03);
            }
            let middle = [0.7, 1.22 + self.body.seat, f32::midpoint(front, rear)];
            self.glass(&mut made, house, &|p| if p[0] > 0.45 { window(p) } else { 1.0 }, middle, 0.26);
            // The panel inside.
            let along = [front + 0.07, rear - 0.14];
            made.of(dull(Material::Leather, fate.state)).sheet([4, 3], |a, b| {
                let z = along[1] + (along[0] - along[1]) * a;
                let ([x, y, z], faces) = self.side(low + 0.10 + (belt - low - 0.06) * b, z);
                plus([x, y, z], faces, -0.052)
            });
            self.side(0.7, front + 0.01).0
        };
        let turn = Turn::new([0.0, angle, 0.0]);
        made.moved(plus(hinge, turn.of(hinge), -1.0), &turn);
        made
    }

    /// The bright strip along the side, from here to there.
    #[rustfmt::skip]
    fn spear(&self, all: &mut Things, from: f32, to: f32) {
        let steps = 6;
        let path: Vec<Point> = (0..=steps)
            .map(|n| {
                let (at, faces) = self.side(self.body.strip, from + (to - from) * real(n) / real(steps));
                plus(at, faces, -0.002)
            })
            .collect();
        let profile = [[-0.004, -0.013], [-0.004, 0.013], [0.006, 0.011], [0.010, 0.0], [0.006, -0.011]];
        // Its outer side is to the left when one looks to the front.
        let path: Vec<Point> = path.into_iter().rev().collect();
        let profile = profile.map(|[out, up]| [-out, up]);
        let mut profile = profile.to_vec();
        profile.reverse();
        all.of(dull(CHROME, self.fate.state)).sweep(&path, [0.0, 1.0, 0.0], &profile);
    }

    /// The glass of a window: whole with a hole that has cracks, teeth in the frame, or nothing.
    #[rustfmt::skip]
    fn glass(&mut self, all: &mut Things, house: &Part, window: &dyn Fn(Point) -> f32, middle: Point, size: f32) {
        if self.fate.state == State::Ruined {
            return;
        }
        let (mut pane, _) = house.cut(|p| -window(p) + 0.004, 0.0);
        pane.surface = dull(Material::Glass, self.fate.state);
        let broken = self.fate.state == State::Broken;
        let teeth: Vec<f32> = (0..23).map(|_| self.dice.between(0.35, 1.0)).collect();
        let hole = if broken {
            size * 2.1
        } else if self.dice.is(0.4) {
            size * 0.5
        } else {
            0.0
        };
        if hole > 0.0 {
            let shift = [self.dice.about(0.1), self.dice.about(0.05)];
            let sideways = middle[0] > 0.5;
            let from = |p: Point| {
                let across = if sideways { p[2] - middle[2] } else { p[0] - middle[0] };
                [across - shift[0], (p[1] - middle[1] - shift[1]) * if broken { 1.7 } else { 1.0 }]
            };
            let (kept, _) = pane.cut(|p| parts::star(from(p), &teeth, hole), 0.0);
            pane = kept;
        }
        for n in 0..pane.at.len() {
            pane.at[n] = plus(pane.at[n], pane.normals[n], -0.014);
        }
        if !pane.triangles.is_empty() {
            pane.backs(0, 0.004);
            all.of(pane.surface).append(&pane);
        }
    }

    #[rustfmt::skip]
    fn lamp(&mut self, all: &mut Things) {
        let fate = self.fate;
        let [x, y] = self.body.lamp;
        // It stands a little out of the fender, whose front is steepest there.
        let nose = |a: f32| {
            let mut near = (f32::MAX, [0.0; 3]);
            for n in 0..40_u8 {
                for m in 0..20_u8 {
                    let at = self.body.shell.at(f32::from(n) / 40.0 * a, 0.2 + f32::from(m) / 40.0);
                    let far = (at[0] - x) * (at[0] - x) + (at[1] - y) * (at[1] - y);
                    if far < near.0 {
                        near = (far, at);
                    }
                }
            }
            near.1[2]
        };
        let at = self.bent([x, y, nose(0.25) + 0.004]);
        let turn = Turn::new([0.05, -0.10, 0.0]);
        let mut made = Things::default();
        made.of(paint(fate.colour, fate.state)).lathe(
            [0.0; 3],
            &parts::ahead(),
            &[[0.150, -0.20], [0.136, -0.10], [0.122, -0.025], [0.112, -0.016]],
            18,
        );
        parts::lamp_ring(made.of(dull(CHROME, fate.state)));
        parts::lamp_bowl(made.of(dull(if fate.state == State::Ruined { Material::Rust } else { CHROME }, State::Worn)));
        if fate.state != State::Ruined {
            let whole = self.dice.is(0.4);
            parts::lamp_glass(made.of(dull(Material::Glass, fate.state)), whole, &mut self.dice);
        }
        made.moved(at, &turn);
        all.join(made);
    }

    /// The drums in which the wheels turn, seen from below.
    #[rustfmt::skip]
    fn wells(&self, all: &mut Things) {
        let dark = all.of(dull(Material::Rust, self.fate.state));
        for axle in self.body.axles {
            let wide = self.body.arch + 0.02;
            let point = |angle: f32, x: f32| {
                let [sine, cosine] = crate::kit::sine_and_cosine(angle);
                [x, TYRE + wide * sine, axle + wide * cosine]
            };
            let inner = 0.50;
            dark.sheet([8, 1], |a, b| point(std::f32::consts::PI * (1.0 - a), inner + 0.36 * b));
            let ring: Vec<Point> = (0..=8_u8).map(|n| point(std::f32::consts::PI * f32::from(n) / 8.0, inner)).collect();
            dark.flat(&ring);
        }
    }
}

/// Lays a bright frame around a window, along the edges that a cut left.
fn trim(all: &mut Part, edges: &[Edge], wide: f32) {
    let start = all.triangles.len();
    for [(a, up_a), (b, up_b)] in edges {
        let way = plus(*b, *a, -1.0);
        // From the hole to the steel.
        let back = |up: &Point| unit(cross(*up, way));
        let place = |at: Point, up: &Point, over: f32, high: f32| {
            plus(plus(at, back(up), over * wide), *up, high)
        };
        let rows: Vec<Vec<Point>> = [(-0.35, -0.010), (-0.05, 0.010), (1.0, 0.001)]
            .map(|(over, high)| vec![place(*b, up_b, over, high), place(*a, up_a, over, high)])
            .into();
        all.net(&rows, 0.3);
    }
    all.soften(start, 0.3);
}

#[rustfmt::skip]
fn wreck(body: &Body, fate: &Fate) -> Piece {
    let mut all = Things::default();
    for left in [false, true] {
        let seed = fate.seed * 2 + u32::from(left);
        let mut half = Half { body, fate, left, dice: Dice::new(seed) };
        let made = half.build();
        all.join(if left { made.mirrored() } else { made });
    }
    let mut dice = Dice::new(fate.seed + 100);
    middle(body, fate, &mut all, &mut dice);

    // The body stands on what is left of its wheels.
    let axle = match fate.state {
        State::Kept | State::Worn => FLAT,
        State::Broken => 0.155,
        State::Ruined => RIM,
    };
    let turn = Turn::new([fate.leans[0], 0.0, fate.leans[1]]);
    all.moved([0.0, axle - TYRE, 0.0], &turn);
    wheels(body, fate, &mut all, axle, &mut dice);
    let burnt = fate.state == State::Ruined;
    let light = weather(fate.seed, 0.55);
    for one in &mut all.parts {
        one.shaded(|at, faces| {
            let light = light(at, faces);
            if !burnt {
                return light;
            }
            // Soot where the fire was, and pale steel where it was hottest.
            let patch = noise([at[2] * 1.6 + at[0], at[1] * 2.1 + at[0] * 0.7], fate.seed + 7);
            let soot = ((patch - 0.55) * 4.0).clamp(0.0, 1.0) * 0.6;
            light.map(|n| n * (1.0 - soot))
        });
    }
    all.settle();

    let name = Name::new("things", body.name, fate.state);
    let [front, back] = body.long;
    let half = (back - front) / 2.0;
    let low = Solid::Box { centre: [0.0, 0.5, f32::midpoint(front, back)], half: [0.92, 0.5, half], yaw: 0.0 };
    let cabin = body.cabin.iter().fold(0.0_f32, |most, at| most.max(at[1]));
    let high = Solid::Box {
        centre: [0.0, f32::midpoint(0.9, body.high), (cabin - 0.5) / 2.0],
        half: [0.70, (body.high - 0.9) / 2.0, f32::midpoint(cabin, 0.5)],
        yaw: 0.0,
    };
    Piece {
        kind: Kind::Static,
        near: all.parts,
        far: from_afar(body, fate, axle - TYRE),
        solid: vec![low, high],
        ..Piece::new(name)
    }
}

/// What is seen of it from more than 60 metres: the body, and a dark band where the windows are.
#[rustfmt::skip]
fn from_afar(body: &Body, fate: &Fate, lower: f32) -> Vec<Part> {
    let mut steel = part(paint(fate.colour, fate.state));
    steel.sheet([7, 3], |a, b| body.shell.at(a, b));
    let mut roof = part(steel.surface);
    roof.sheet([4, 1], |a, b| body.house.at(0.42 + 0.58 * b, a));
    steel.append(&roof);
    if body.bed {
        steel.block([0.0, 0.95, 1.6], [0.70, 0.22, 0.82], 0.0);
    }
    let mut dark = part(dull(Material::Rubber, State::Worn));
    dark.sheet([4, 1], |a, b| body.house.at(0.42 * b, a));
    dark.block(
        [0.0, f32::midpoint(body.bars[1][0], body.bars[3][0]), body.grille[0] + 0.12],
        [body.grille[2], 0.17, 0.02],
        0.0,
    );
    dark.tube(&[([0.60, 0.26, body.axles[1]], 0.27), ([0.84, 0.26, body.axles[1]], 0.27)], 5);
    dark.tube(&[([0.60, 0.26, body.axles[0]], 0.27), ([0.84, 0.26, body.axles[0]], 0.27)], 5);
    [steel, dark]
        .into_iter()
        .map(|mut one| {
            let other = one.mirrored();
            one.append(&other);
            one.moved(0, [0.0, lower, 0.0], &Turn::new([0.0; 3]));
            // The wheels do not go into the ground.
            for at in &mut one.at {
                at[1] = at[1].max(0.0);
            }
            one
        })
        .collect()
}

/// What lies on the middle of the car, which has no left and right half.
#[rustfmt::skip]
fn middle(body: &Body, fate: &Fate, all: &mut Things, dice: &mut Dice) {
    let burnt = fate.state == State::Ruined;
    let rust = dull(Material::Rust, fate.state);
    bumpers(body, fate, all, dice);
    tail(body, fate, all);
    grille(body, fate, all, dice);
    floor(body, all.of(rust));
    panel(body, fate, all);
    for (number, z) in body.benches.iter().enumerate() {
        let at = [0.0, 0.56 + body.seat - 0.07 * real(number), *z];
        if burnt {
            parts::springs(all.of(rust), at, 0.62);
        } else {
            parts::bench(all.of(dull(Material::Leather, fate.state)), at, 0.60, dice);
        }
    }
    if fate.bonnet != SHUT {
        parts::engine(all.of(dull(Material::Steel, State::Ruined)), [0.0, 0.62 + body.seat, -1.50], dice);
    }
    if body.bed {
        bed(fate, all, dice);
    }
}

/// The bumpers, with two horns each.
#[rustfmt::skip]
fn bumpers(body: &Body, fate: &Fate, all: &mut Things, dice: &mut Dice) {
    let chrome = dull(CHROME, fate.state);
    let rust = dull(Material::Rust, fate.state);
    for (number, half) in body.bumpers.iter().enumerate() {
        let sign = if number == 0 { 1.0 } else { -1.0 };
        let sag = [dice.between(0.0, 0.04), dice.between(0.0, 0.16)];
        let mirror = half[1..].iter().rev().map(|[x, y, z]| [-x, *y, *z]);
        let points: Vec<Point> = mirror.chain(half.iter().copied()).collect();
        let wide = half[half.len() - 1][0];
        let curve = Net { rows: vec![points.clone(), points], mirrored: [false; 2] };
        // It hangs down where a bolt is gone.
        let place = |part: f32| {
            let at = curve.at(0.0, part);
            let far = at[0] / wide;
            let down = if far > 0.0 { sag[1] } else { sag[0] } * far * far;
            bent(fate, plus(at, [0.0, -down, 0.0], 1.0))
        };
        let along = (0..=14_u8).map(|n| f32::from(n) / 14.0);
        let mut path: Vec<Point> = along.map(place).collect();
        if sign < 0.0 {
            path.reverse();
        }
        let profile = [
            [-0.012, -0.062],
            [-0.012, 0.062],
            [0.010, 0.070],
            [0.034, 0.044],
            [0.042, 0.0],
            [0.034, -0.044],
            [0.010, -0.070],
        ];
        all.of(chrome).sweep(&path, [0.0, 1.0, 0.0], &profile);
        for part in [0.38, 0.62] {
            let at = place(part);
            let one = all.of(chrome);
            let first = one.at.len();
            one.lump([0.036, 0.11, 0.045], 0.035, 3, |[a, b, c]| [a * (1.0 - b * 1.5), b, c]);
            one.moved(first, plus(at, [0.0, 0.03, -0.035 * sign], 1.0), &Turn::new([0.0; 3]));
            all.of(rust).block(plus(at, [0.0, 0.0, 0.14 * sign], 1.0), [0.02, 0.025, 0.14], 0.0);
        }
    }
}

/// The grille: bars across a dark hole, and the sheet below them.
#[rustfmt::skip]
fn grille(body: &Body, fate: &Fate, all: &mut Things, dice: &mut Dice) {
    let chrome = dull(CHROME, fate.state);
    let rust = dull(Material::Rust, fate.state);
    let dark = all.of(rust);
    let [bars, low, wide] = body.grille;
    let [bottom, top] = [body.bars[body.bars.len() - 1][0], body.bars[0][0]];
    dark.block([0.0, f32::midpoint(bottom, top), bars + 0.17], [wide, (top - bottom) / 2.0 + 0.09, 0.02], 0.0);
    let valance = all.of(paint(fate.colour, fate.state));
    let first = valance.at.len();
    valance.lump([wide, 0.07, 0.10], 0.06, 4, |p| p);
    valance.moved(first, [0.0, low, bars + 0.06], &Turn::new([0.0; 3]));
    let bright = all.of(chrome);
    for (number, [high, wide, thick]) in body.bars.iter().copied().enumerate() {
        if fate.state != State::Worn && number == 1 {
            continue;
        }
        let droop = if number == 3 { dice.about(0.05) } else { 0.0 };
        let path: Vec<(Point, f32)> = (0..=6_u8)
            .map(|n| {
                let part = f32::from(n) / 3.0 - 1.0;
                (bent(fate, [part * wide, high + droop * part, bars + 0.05 * part * part]), thick)
            })
            .collect();
        bright.tube(&path, 5);
    }
}

/// The floor, the wall before the feet, the shelf below the window at the back, and the pipe below.
#[rustfmt::skip]
fn floor(body: &Body, floor: &mut Part) {
    let up = body.seat * 0.7;
    let [front, back] = [body.axles[0] + 0.5, if body.bed { 0.62 } else { body.axles[1] - 0.44 }];
    if body.boot.is_empty() && !body.bed {
        // The floor for the load lies over the axle.
        floor.block(
            [0.0, 0.68, f32::midpoint(back, body.long[1]) - 0.2],
            [0.80, 0.015, (body.long[1] - back) / 2.0 + 0.16],
            0.0,
        );
    }
    floor.block([0.0, 0.33 + up, f32::midpoint(front, back)], [0.80, 0.015, (back - front) / 2.0], 0.0);
    floor.block(
        [0.0, 0.33 + up, f32::midpoint(body.long[0], body.long[1])],
        [0.44, 0.03, (body.long[1] - body.long[0]) / 2.0 - 0.12],
        0.0,
    );
    floor.block([0.0, 0.62 + up, -0.80], [0.68, 0.30 + up * 0.6, 0.015], 0.0);
    if !body.boot.is_empty() {
        floor.block([0.0, 0.62, 1.30], [0.62, 0.26, 0.015], 0.0);
        floor.block([0.0, 0.93, 1.24], [0.58, 0.008, 0.16], 0.0);
    }
    floor.tube(
        &[
            ([0.38, 0.26, -0.8], 0.028),
            ([0.40, 0.25, 1.0], 0.028),
            ([0.46, 0.33, 1.5], 0.028),
            ([0.46, 0.30, body.long[1] + 0.16], 0.026),
        ],
        7,
    );
}

/// The panel with its dials, and the steering wheel.
fn panel(body: &Body, fate: &Fate, all: &mut Things) {
    let burnt = fate.state == State::Ruined;
    let chrome = dull(CHROME, fate.state);
    let rust = dull(Material::Rust, fate.state);
    let shelf = all.of(if burnt {
        rust
    } else {
        paint(fate.colour, fate.state)
    });
    let path: Vec<Point> = (0..=8_u8)
        .map(|n| {
            let part = f32::from(n) / 4.0 - 1.0;
            [part * 0.70, 0.93 + body.seat, -0.60 + 0.10 * part * part]
        })
        .collect();
    shelf.sweep(
        &path,
        [0.0, 1.0, 0.0],
        &[
            [-0.05, -0.10],
            [-0.07, -0.02],
            [-0.05, 0.05],
            [0.0, 0.075],
            [0.10, 0.08],
            [0.10, 0.04],
            [0.0, -0.02],
        ],
    );
    let dial = all.of(chrome);
    for (x, wide) in [(-0.36, 0.075), (-0.20, 0.035), (0.0, 0.05)] {
        dial.lathe(
            [x, 0.95 + body.seat, -0.535],
            &Turn::new([std::f32::consts::FRAC_PI_2 - 0.15, 0.0, 0.0]),
            &[
                [wide, -0.02],
                [wide, 0.014],
                [wide * 0.84, 0.004],
                [0.0, 0.006],
            ],
            10,
        );
    }
    parts::steering(
        all.of(dull(
            if burnt {
                Material::Rust
            } else {
                Material::Rubber
            },
            fate.state,
        )),
        [-0.36, 0.97 + body.seat, -0.30],
    );
}

/// The open box behind the cab of a pickup, with two fenders beside it, and what somebody left on it.
#[rustfmt::skip]
fn bed(fate: &Fate, all: &mut Things, dice: &mut Dice) {
    let steel = paint(fate.colour, fate.state);
    let [front, back, floor, top, wide] = [0.76, 2.42, 0.74, 1.16, 0.66];
    let middle = f32::midpoint(front, back);
    let half = (back - front) / 2.0;
    let sides = all.of(steel);
    for side in [1.0, -1.0] {
        // A wall bends out at its upper edge, and two ribs run along it.
        let lean = |y: f32| {
            let rib = if (y - 0.90).abs() < 0.03 || (y - 1.03).abs() < 0.03 { 0.012 } else { 0.0 };
            wide + 0.03 + rib
        };
        let mut wall = part(steel);
        wall.sheet([6, 12], |a, b| {
            let y = floor - 0.06 + (top - floor + 0.06) * b;
            bent(fate, [lean(y), y, front + (back - front) * a])
        });
        wall.backs(0, 0.03);
        wall.tube(
            &[
                ([wide + 0.02, top, front], 0.026),
                ([wide + 0.03, top - 0.01, middle], 0.026),
                ([wide + 0.02, top, back], 0.026),
            ],
            7,
        );
        // The fender: half of a ring over the wheel, whose edge goes round to the outside.
        let fender = |part: f32, across: f32, high: f32| {
            let [sine, cosine] = crate::kit::sine_and_cosine(std::f32::consts::PI * (1.06 - 1.12 * part));
            bent(fate, [across, TYRE + high * sine, 1.45 + (high + 0.03) * cosine])
        };
        let profile = [[wide, 0.53], [0.84, 0.53], [0.91, 0.51], [0.945, 0.46], [0.94, 0.41]];
        let rows: Vec<Vec<Point>> = profile
            .iter()
            .rev()
            .map(|[x, high]| (0..=12_u8).map(|n| fender(f32::from(n) / 12.0, *x, *high)).collect())
            .collect();
        let first = wall.triangles.len();
        wall.net(&rows, 0.4);
        wall.backs(first, 0.012);
        sides.append(&if side > 0.0 { wall } else { wall.mirrored() });
    }
    sides.block([0.0, f32::midpoint(floor, top), front], [wide + 0.02, (top - floor) / 2.0, 0.012], 0.0);
    // The tailgate hangs on its chains, or lies half open.
    let first = sides.at.len();
    sides.block([0.0, 0.19, 0.0], [wide, 0.19, 0.012], 0.004);
    sides.block([0.0, 0.36, 0.012], [wide, 0.018, 0.018], 0.006);
    let open = if fate.state == State::Worn { 0.05 } else { 1.9 };
    sides.moved(first, [0.0, floor + 0.01, back], &Turn::new([open, 0.0, 0.0]));
    // Boards on the floor, with a gap where one is gone.
    let gone = dice.one_of(7);
    let boards = all.of(dull(Material::BareBoards, fate.state));
    for n in (0..7).filter(|n| *n != gone || fate.state == State::Worn) {
        let x = -wide + (real(n) + 0.5) * wide * 2.0 / 7.0;
        boards.plank(
            [x, floor, middle],
            [half, wide / 7.0 - 0.006, 0.012],
            &Turn::new([std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 0.0]),
            dice,
        );
    }
    let frame = all.of(dull(Material::Rust, fate.state));
    for x in [-0.40, 0.40] {
        frame.block([x, floor - 0.09, middle], [0.03, 0.05, half + 0.1], 0.0);
    }
    if fate.state != State::Ruined {
        for n in 0..3_u8 {
            let turn = Turn::new([std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2 + dice.about(0.12), 0.0]);
            let at = [
                -0.42 + 0.16 * f32::from(n) + dice.about(0.03),
                floor + 0.03 + 0.03 * f32::from(n % 2),
                middle + dice.about(0.05),
            ];
            all.of(dull(Material::BareBoards, fate.state)).plank(at, [0.62, 0.07, 0.013], &turn, dice);
        }
        let mut spare = part(dull(Material::Rubber, fate.state));
        parts::tyre(&mut spare, TYRE);
        spare.moved(0, [0.26, floor + 0.11, 1.98], &Turn::new([0.0, 0.0, std::f32::consts::FRAC_PI_2]));
        all.of(spare.surface).append(&spare);
    }
}

/// The end of the car: a sheet with a blank plate, and the lamps.
#[rustfmt::skip]
fn tail(body: &Body, fate: &Fate, all: &mut Things) {
    let [_, end] = body.long;
    let steel = paint(fate.colour, fate.state);
    let still = Turn::new([0.0; 3]);
    if !body.boot.is_empty() {
        let sheet = all.of(steel);
        sheet.block([0.0, 0.56, end + 0.075], [0.50, 0.10, 0.01], 0.0);
        let first = sheet.at.len();
        sheet.lump([0.60, 0.06, 0.10], 0.05, 4, |p| p);
        sheet.moved(first, [0.0, 0.43, end - 0.02], &still);
    }
    if fate.state != State::Ruined {
        let plate = all.of(dull(Material::PaintedMetal, fate.state).colour(CREAM));
        let at = if body.boot.is_empty() { [-0.52, 0.62, end + 0.02] } else { [0.02, 0.57, end + 0.092] };
        plate.block(at, [0.15, 0.075, 0.002], 0.0);
    }
    for side in [1.0, -1.0] {
        let back = Turn::new([std::f32::consts::FRAC_PI_2, 0.0, 0.0]);
        let at = bent(fate, [body.tail[0] * side, body.tail[1], body.tail[2]]);
        all.of(dull(CHROME, fate.state)).lathe(
            at,
            &back,
            &[[0.062, -0.10], [0.062, 0.02], [0.055, 0.028], [0.046, 0.022], [0.046, 0.0]],
            14,
        );
        let lens = dull(if fate.state == State::Ruined { Material::Rust } else { Material::PaintedMetal }, State::Worn);
        let lens = if fate.state == State::Ruined { lens } else { lens.colour([120, 22, 16]) };
        all.of(lens).lathe(at, &back, &[[0.047, 0.012], [0.040, 0.030], [0.022, 0.040], [0.0, 0.042]], 12);
    }
}

/// The wheels, on the ground.
#[rustfmt::skip]
fn wheels(body: &Body, fate: &Fate, all: &mut Things, axle: f32, dice: &mut Dice) {
    for (number, z) in body.axles.into_iter().enumerate() {
        for side in [1.0, -1.0] {
            let turn = Turn::new([
                0.0,
                if side > 0.0 { 0.0 } else { std::f32::consts::PI } + if number == 0 { 0.22 } else { 0.0 },
                0.0,
            ]);
            let at = [body.track * side, axle, z];
            let mut made = Things::default();
            let steel = dull(if fate.state == State::Ruined { Material::Rust } else { Material::PaintedMetal }, fate.state);
            match fate.state {
                State::Kept | State::Worn => {
                    parts::tyre(made.of(dull(Material::Rubber, fate.state)), FLAT);
                    parts::white_wall(made.of(dull(Material::Rubber, fate.state).colour([176, 168, 150])), FLAT);
                    parts::wheel(made.of(steel));
                    if dice.is(0.7) {
                        parts::cap(made.of(dull(CHROME, fate.state)));
                    }
                }
                State::Ruined => {
                    parts::wheel(made.of(steel));
                }
                State::Broken => {
                    let drum = [
                        [0.0, -0.05],
                        [0.12, -0.05],
                        [0.15, -0.045],
                        [0.155, 0.01],
                        [0.145, 0.02],
                        [0.06, 0.03],
                        [0.045, 0.07],
                        [0.0, 0.075],
                    ];
                    made.of(dull(Material::Rust, fate.state)).lathe(
                        [0.0; 3],
                        &Turn::new([0.0, 0.0, -std::f32::consts::FRAC_PI_2]),
                        &drum,
                        18,
                    );
                }
            }
            made.moved(at, &turn);
            all.join(made);
        }
        // The axle itself, with its middle in a round case at the back.
        let bar = all.of(dull(Material::Rust, fate.state));
        let ends = [-body.track, body.track].map(|x| x * 0.86).map(|x| ([x, axle, z], 0.04));
        bar.tube(&ends, 8);
        if number == 1 {
            bar.lathe(
                [0.0, axle, z],
                &Turn::new([-0.1, 0.0, 0.0]),
                &[[0.0, -0.13], [0.08, -0.10], [0.13, 0.0], [0.08, 0.10], [0.0, 0.13]],
                10,
            );
        }
    }
}
