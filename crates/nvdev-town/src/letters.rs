// SPDX-License-Identifier: GPL-3.0-only

//! Letters drawn by code: lines of a pen, from which trays of steel with glass tubes in them and painted words are made. A
//! sign says a name of the plan or a part of one, or digits, and nothing else.

use std::f32::consts::{PI, TAU};

use crate::form::{Build, Flat, Plane, Point, Step, Tint, band, face, places};
use crate::kit::{Part, Surface, sine_and_cosine};

/// The names of the plan, which are all our own.
pub(crate) const NAMES: [&str; 29] = [
    "TAMARISK JUNCTION",
    "ALDER STREET",
    "SECOND STREET",
    "COUNTY ROAD 7",
    "DOT'S DINER",
    "PALLAS GASOLINE",
    "SUNUP",
    "ORRIN & SONS HARDWARE",
    // Those of the city.
    "MERIDIAN AVENUE",
    "HOTEL PERIHELION",
    "VESPER",
    "TAMARISK TRUST",
    "BRINDLE GROCERY",
    "LINDEN RADIO",
    "ODELL SHOES",
    "THE LAST ORCHARD",
    // Those of the future that did not come.
    "MESA ARROW",
    "HELLO GLASS",
    "THE MERIDIAN CALL",
    "LITTLE DIPPER",
    "COMET ROOM",
    "NOVA CLEANERS",
    // Words that are nobody's.
    "TONIGHT",
    "PARKING",
    "BUS",
    "TELEPHONE",
    "COLD",
    "POLICE",
    "TOMORROW",
];

/// Whether a sign may say this: words of one name in their order, or digits, as on a board of prices.
pub(crate) fn may_say(text: &str) -> bool {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let words: Vec<&str> = text.split(' ').collect();
    digits
        || NAMES.iter().any(|name| {
            let name: Vec<&str> = name.split(' ').collect();
            name.windows(words.len()).any(|part| part == words)
        })
}

/// One line of the pen. The last point of a closed one is joined to the first.
#[derive(Debug, Clone)]
pub(crate) struct Stroke {
    pub(crate) points: Vec<Flat>,
    pub(crate) closed: bool,
    /// The number of its letter in the text.
    pub(crate) letter: usize,
}

/// A text as lines, with the middle of its foot at 0, 0.
#[derive(Debug, Clone)]
pub(crate) struct Text {
    pub(crate) strokes: Vec<Stroke>,
    pub(crate) wide: f32,
}

/// Part of an oval, the angles in quarters against the clock from the right.
fn arc([x, y]: Flat, [wide, high]: Flat, [from, to]: Flat) -> Vec<Flat> {
    let steps = if (to - from).abs() > 1.5 { 8 } else { 4 };
    let round = places(from * PI / 2.0, to * PI / 2.0, steps).map(|angle| {
        let [sine, cosine] = sine_and_cosine(angle);
        [x + cosine * wide, y + sine * high]
    });
    round.collect()
}

/// A soft line through these points.
pub(crate) fn curve(points: &[Flat], steps: usize) -> Vec<Flat> {
    let last = points.len() - 1;
    let mut all = Vec::new();
    for n in 0..last {
        let four = [n.saturating_sub(1), n, n + 1, (n + 2).min(last)].map(|n| points[n]);
        for t in places(0.0, 1.0, steps).take(steps) {
            all.push([0, 1].map(|axis| {
                let [a, b, c, d] = four.map(|point| point[axis]);
                let bent = 2.0 * a - 5.0 * b + 4.0 * c - d;
                let twist = 3.0 * (b - c) + d - a;
                f32::midpoint(2.0 * b, t * (c - a + t * (bent + t * twist)))
            }));
        }
    }
    all.push(points[last]);
    all
}

/// How wide a letter is and its lines, when it is 1 high.
#[allow(clippy::too_many_lines, reason = "one list of letters")]
fn letter(which: char) -> (f32, Vec<Vec<Flat>>) {
    let bowl = |y: f32, turn: Flat| arc([0.28, y], [0.28, 0.28], turn);
    let line = |points: &[Flat]| points.to_vec();
    let both = |a: Vec<Flat>, b: &[Flat]| [a.as_slice(), b].concat();
    let round = || {
        let ring = both(bowl(0.72, [0.0, 2.0]), &bowl(0.28, [2.0, 4.0]));
        both(ring, &[[0.56, 0.72]])
    };
    let head = || {
        let bow = arc([0.3, 0.745], [0.255, 0.255], [1.0, -1.0]);
        both(
            [line(&[[0.0, 0.0], [0.0, 1.0]]), bow].concat(),
            &[[0.0, 0.49]],
        )
    };
    let snake = |start: f32| {
        let up = arc([0.27, 0.745], [0.27, 0.255], [start, 3.0]);
        both(up, &arc([0.27, 0.245], [0.27, 0.245], [0.92, -1.75]))
    };
    let lines = match which {
        'A' => vec![
            line(&[[0.0, 0.0], [0.29, 1.0], [0.58, 0.0]]),
            line(&[[0.09, 0.32], [0.49, 0.32]]),
        ],
        'B' => {
            let up = arc([0.27, 0.755], [0.24, 0.245], [1.0, -1.0]);
            let low = arc([0.27, 0.255], [0.29, 0.255], [1.0, -1.0]);
            vec![
                both(line(&[[0.0, 0.0], [0.0, 1.0]]), &up),
                [line(&[[0.0, 0.51]]), low, line(&[[0.0, 0.0]])].concat(),
            ]
        }
        'C' => vec![both(bowl(0.72, [0.1, 2.0]), &bowl(0.28, [2.0, 3.9]))],
        'D' => {
            let bow = arc([0.24, 0.7], [0.32, 0.3], [1.0, 0.0]);
            let bow = both(bow, &arc([0.24, 0.3], [0.32, 0.3], [0.0, -1.0]));
            vec![both(line(&[[0.0, 0.0], [0.0, 1.0]]), &bow), Vec::new()]
        }
        'E' => vec![
            line(&[[0.5, 1.0], [0.0, 1.0], [0.0, 0.0], [0.5, 0.0]]),
            line(&[[0.0, 0.52], [0.42, 0.52]]),
        ],
        'G' => {
            let ring = both(bowl(0.72, [0.1, 2.0]), &bowl(0.28, [2.0, 4.0]));
            vec![both(ring, &[[0.56, 0.46], [0.32, 0.46]])]
        }
        'H' => vec![
            line(&[[0.0, 0.0], [0.0, 1.0]]),
            line(&[[0.54, 0.0], [0.54, 1.0]]),
            line(&[[0.0, 0.52], [0.54, 0.52]]),
        ],
        'I' => vec![line(&[[0.0, 0.0], [0.0, 1.0]])],
        'J' => {
            let hook = arc([0.23, 0.24], [0.23, 0.24], [0.0, -1.9]);
            vec![both(line(&[[0.46, 1.0]]), &hook)]
        }
        'K' => vec![
            line(&[[0.0, 0.0], [0.0, 1.0]]),
            line(&[[0.52, 1.0], [0.0, 0.42]]),
            line(&[[0.18, 0.62], [0.55, 0.0]]),
        ],
        'L' => vec![line(&[[0.0, 1.0], [0.0, 0.0], [0.48, 0.0]])],
        'M' => vec![line(&[
            [0.0, 0.0],
            [0.0, 1.0],
            [0.34, 0.3],
            [0.68, 1.0],
            [0.68, 0.0],
        ])],
        'N' => vec![
            line(&[[0.0, 0.0], [0.0, 1.0]]),
            line(&[[0.0, 1.0], [0.54, 0.0]]),
            line(&[[0.54, 0.0], [0.54, 1.0]]),
        ],
        'O' | '0' => vec![round(), Vec::new()],
        'P' => vec![head()],
        'R' => vec![head(), line(&[[0.27, 0.49], [0.56, 0.0]])],
        'S' => vec![snake(0.15)],
        'T' => vec![
            line(&[[0.0, 1.0], [0.56, 1.0]]),
            line(&[[0.28, 1.0], [0.28, 0.0]]),
        ],
        'U' => vec![both(
            both(line(&[[0.0, 1.0]]), &bowl(0.28, [2.0, 4.0])),
            &[[0.56, 1.0]],
        )],
        'V' => vec![line(&[[0.0, 1.0], [0.29, 0.0], [0.58, 1.0]])],
        'W' => vec![line(&[
            [0.0, 1.0],
            [0.19, 0.0],
            [0.39, 0.72],
            [0.59, 0.0],
            [0.78, 1.0],
        ])],
        'Y' => vec![
            line(&[[0.0, 1.0], [0.28, 0.48], [0.56, 1.0]]),
            line(&[[0.28, 0.48], [0.28, 0.0]]),
        ],
        '&' => vec![curve(
            &[
                [0.62, 0.0],
                [0.17, 0.68],
                [0.18, 0.9],
                [0.3, 1.0],
                [0.42, 0.88],
                [0.36, 0.68],
                [0.08, 0.38],
                [0.05, 0.16],
                [0.22, 0.0],
                [0.44, 0.1],
                [0.6, 0.38],
            ],
            3,
        )],
        '1' => vec![line(&[[0.0, 0.8], [0.18, 1.0], [0.18, 0.0]])],
        '2' => {
            let bow = arc([0.27, 0.73], [0.27, 0.27], [1.85, -0.4]);
            vec![both(bow, &[[0.0, 0.0], [0.54, 0.0]])]
        }
        '3' => {
            let up = arc([0.26, 0.745], [0.25, 0.255], [1.8, -1.0]);
            vec![both(up, &arc([0.26, 0.245], [0.28, 0.245], [1.0, -1.8]))]
        }
        '4' => vec![line(&[[0.42, 0.0], [0.42, 1.0], [0.0, 0.3], [0.58, 0.3]])],
        '5' => {
            let bow = arc([0.26, 0.31], [0.28, 0.31], [1.5, -1.7]);
            vec![both(line(&[[0.5, 1.0], [0.08, 1.0], [0.04, 0.52]]), &bow)]
        }
        '6' | '9' => {
            let ring = arc([0.28, 0.3], [0.28, 0.3], [2.0, -2.0]);
            let six = both(line(&[[0.46, 1.0], [0.1, 0.62]]), &ring);
            let nine = six.iter().map(|[x, y]| [0.56 - x, 1.0 - y]);
            vec![if which == '6' { six } else { nine.collect() }]
        }
        '7' => vec![line(&[[0.0, 1.0], [0.54, 1.0], [0.18, 0.0]])],
        '8' => vec![
            arc([0.28, 0.76], [0.22, 0.24], [3.0, -1.0]),
            arc([0.28, 0.26], [0.28, 0.26], [1.0, -3.0]),
        ],
        '\'' => vec![line(&[[0.0, 1.0], [0.0, 0.72]])],
        _ => Vec::new(),
    };
    let points = lines.iter().flatten();
    let wide = points.map(|point| point[0]).fold(0.0, f32::max);
    (if which == ' ' { 0.28 } else { wide }, lines)
}

/// A text in letters that are so high, with `apart` between them when they are 1 high.
///
/// # Panics
///
/// Panics when a sign may not say that.
pub(crate) fn text(says: &str, high: f32, apart: f32) -> Text {
    assert!(may_say(says), "no sign of the town says {says}");
    let mut strokes = Vec::new();
    let mut x = 0.0;
    for (number, which) in says.chars().enumerate() {
        let (wide, lines) = letter(which);
        // An empty line after another one says that the first is closed.
        let closed = lines.last().is_some_and(Vec::is_empty);
        for points in lines.into_iter().filter(|line| !line.is_empty()) {
            let moved = points
                .iter()
                .map(|point| [(point[0] + x) * high, point[1] * high]);
            let mut points: Vec<Flat> = moved.collect();
            if closed && points.first() == points.last() {
                points.pop();
            }
            strokes.push(Stroke {
                points,
                closed,
                letter: number,
            });
        }
        x += wide + apart;
    }
    let wide = (x - apart) * high;
    for point in strokes.iter_mut().flat_map(|stroke| &mut stroke.points) {
        point[0] -= wide / 2.0;
    }
    Text { strokes, wide }
}

impl Stroke {
    /// The line with where its left side is, longer in a bend, so that an edge beside it stays as far away.
    pub(crate) fn steps(&self) -> Vec<Step> {
        let size = self.points.len();
        let at = |n: usize| self.points[n % size];
        let way = |n: usize| {
            let [x, y] = [0, 1].map(|axis| at(n + 1)[axis] - at(n)[axis]);
            let long = (x * x + y * y).sqrt().max(1e-6);
            ([-y / long, x / long], long)
        };
        let ends = if self.closed { size + 1 } else { size };
        let mut long = 0.0;
        let steps = (0..ends).map(|n| {
            let before = (self.closed || n > 0).then(|| way(n + size - 1));
            let after = (self.closed || n + 1 < size).then(|| way(n));
            let [one, other] = match (before, after) {
                (Some((a, _)), Some((b, _))) => [a, b],
                (Some((a, _)), None) | (None, Some((a, _))) => [a, a],
                (None, None) => [[0.0, 1.0]; 2],
            };
            let sum = [one[0] + other[0], one[1] + other[1]];
            // Both ways are one long: the sum has to reach both sides, but not a long way out of a sharp corner.
            let square = (sum[0] * sum[0] + sum[1] * sum[1]).max(0.9);
            if n > 0 {
                long += way(n + size - 1).1;
            }
            Step {
                at: at(n),
                out: sum.map(|n| n * 2.0 / square),
                long,
            }
        });
        steps.collect()
    }

    /// A tray or a flat letter along the line, with a section that goes from its left side over the top to its right side.
    pub(crate) fn solid(&self, part: &mut Part, plane: &Plane, section: &[Flat]) {
        let steps = self.steps();
        band(part, plane, &steps, section);
        if self.closed {
            return;
        }
        for (step, sign) in [(steps.first(), -1.0), (steps.last(), 1.0)] {
            let Some(step) = step else { continue };
            // Ahead is to the right of the left side.
            let ahead = plane.point([step.out[1] * sign, -step.out[0] * sign], 0.0);
            let ahead = [0, 1, 2].map(|n| ahead[n] - plane.from[n]);
            let across = section
                .iter()
                .map(|[out, up]| plane.point([0, 1].map(|n| step.at[n] + step.out[n] * out), *up));
            face(part, &across.collect::<Vec<_>>(), ahead);
        }
    }

    /// A glass tube along the line, this far in front of the plane.
    pub(crate) fn tube(&self, part: &mut Part, plane: &Plane, front: f32, radius: f32, sides: u32) {
        let mut path: Vec<(Point, f32)> = self
            .points
            .iter()
            .map(|point| (plane.point(*point, front), radius))
            .collect();
        if self.closed {
            path.push(path[0]);
        }
        part.tube(&path, sides);
    }
}

/// The section of a letter that lies flat and has cut edges.
pub(crate) fn plate(wide: f32, deep: f32, cut: f32) -> Vec<Flat> {
    let x = wide / 2.0;
    vec![
        [x, 0.0],
        [x, deep - cut],
        [x - cut, deep],
        [cut - x, deep],
        [-x, deep - cut],
        [-x, 0.0],
    ]
}

/// The section of an open tray in which a tube lies.
pub(crate) fn tray(wide: f32, deep: f32) -> Vec<Flat> {
    let [x, thick] = [wide / 2.0, 0.006];
    vec![
        [x, 0.0],
        [x, deep],
        [x - thick, deep],
        [x - thick, 0.012],
        [thick - x, 0.012],
        [thick - x, deep],
        [-x, deep],
        [-x, 0.0],
    ]
}

/// A ring of points, against the clock.
pub(crate) fn ring(middle: Flat, [wide, high]: Flat, steps: usize) -> Vec<Flat> {
    let round = places(0.0, TAU, steps).take(steps).map(|angle| {
        let [sine, cosine] = sine_and_cosine(angle);
        [middle[0] + cosine * wide, middle[1] + sine * high]
    });
    round.collect()
}

/// Words that a brush put on a wall long ago: thin paint of the wall's own surface.
pub(crate) fn on_a_wall(
    b: &mut Build,
    plane: &Plane,
    surface: Surface,
    says: &str,
    [high, thick]: Flat,
    tint: Tint,
) {
    let letters = text(says, high, 0.24);
    b.on(surface, tint, |part| {
        for stroke in &letters.strokes {
            stroke.solid(part, plane, &plate(thick, 0.002, 0.0005));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::{OUT, UP, dot};
    use crate::kit::{Material, State, Surface};

    #[test]
    fn a_sign_says_names_of_the_plan_and_digits_and_nothing_else() {
        for sound in ["DOT'S DINER", "DINER", "PALLAS", "ORRIN & SONS", "299"] {
            assert!(may_say(sound), "{sound}");
        }
        for other in [
            "",
            " ",
            "EAT",
            "DINER DOT'S",
            "DOT",
            "OPEN 24",
            "sunup",
            "SUNUP DINER",
        ] {
            assert!(!may_say(other), "{other}");
        }
    }

    #[test]
    #[should_panic(expected = "no sign of the town says GAS")]
    fn another_text_is_refused() {
        text("GAS", 1.0, 0.2);
    }

    #[test]
    fn every_letter_of_the_names_and_every_digit_is_drawn() {
        let all = NAMES.iter().flat_map(|name| name.chars()).chain('0'..='9');
        for which in all.filter(|which| *which != ' ') {
            let (wide, lines) = letter(which);
            assert!(lines.iter().any(|line| line.len() > 1), "{which}");
            for [x, y] in lines.into_iter().flatten() {
                let inside = (-0.01..=wide + 0.01).contains(&x) && (-0.01..=1.01).contains(&y);
                assert!(inside && wide < 0.8, "{which}: {x}, {y}");
            }
        }
    }

    #[test]
    fn a_letter_faces_who_reads_it_and_is_sound() {
        let plane = Plane {
            from: [0.0; 3],
            right: [-1.0, 0.0, 0.0],
            on: UP,
            up: OUT,
        };
        let mut part = Part::new(Surface::new(Material::Steel, State::Kept));
        for stroke in &text("ORRIN & SONS HARDWARE", 0.5, 0.2).strokes {
            stroke.solid(&mut part, &plane, &plate(0.08, 0.02, 0.004));
        }
        assert_eq!(part.problem(), None);
        // The ends of a stroke reach the front too, but no triangle of them lies in it.
        let corners = part.triangles.iter().map(|three| three.map(|n| n as usize));
        let front = corners.filter(|three| three.iter().all(|n| part.at[*n][2] < -0.0199));
        let faces: Vec<f32> = front.flatten().map(|n| dot(part.normals[n], OUT)).collect();
        assert!(!faces.is_empty() && faces.iter().all(|part| *part > 0.6));
    }
}
